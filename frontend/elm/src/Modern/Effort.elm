module Modern.Effort exposing (panel, view)

import Html exposing (Html, div, p, text)
import Html.Attributes as A
import Html.Events exposing (onClick)
import Model exposing (BucketWeights, ComplexityWeights, EffortWeights, WeightedLocBreakdown)
import Modern.Chart as Chart
import Modern.Data as Data exposing (Pr, PrState(..))
import Modern.Format as F
import Modern.Stats as Stats
import Modern.Ui as Ui
import Set
import WeightsPanel


view : EffortWeights -> WeightsPanel.State -> msg -> (Pr -> msg) -> List Pr -> List Pr -> Html msg
view weights sliders open inspect original scoped =
    if List.isEmpty (List.filterMap Data.breakdownOf scoped) then
        Ui.heading "Effort" "No scored breakdowns in this selection. Change the filters or generate the report with --weighted-loc."

    else
        viewScores weights sliders open inspect original scoped


viewScores : EffortWeights -> WeightsPanel.State -> msg -> (Pr -> msg) -> List Pr -> List Pr -> Html msg
viewScores weights sliders open inspect original scoped =
    let
        merged : List Pr
        merged =
            Stats.ofState Merged scoped |> List.filter (Data.breakdownOf >> (/=) Nothing)

        bs : List WeightedLocBreakdown
        bs =
            List.filterMap Data.breakdownOf merged

        tally : (WeightedLocBreakdown -> number) -> number
        tally f =
            Stats.sumBy f bs

        users : List String
        users =
            List.map .user merged |> Set.fromList |> Set.toList

        partial : Int
        partial =
            List.filter (\p -> Maybe.map .status p.weighted == Just "partial") scoped |> List.length

        card : String -> String -> String -> Html msg
        card label value note =
            Ui.metric label value note Nothing

        ranked : List Pr
        ranked =
            List.sortBy (Stats.points >> Maybe.withDefault 0 >> negate) merged

        person : String -> Html msg
        person u =
            div [ A.class "mix-person" ] [ Html.h4 [] [ text u ], Chart.composition "nv" (Stats.noveltySegments (List.filter (\p -> p.user == u) merged)) ]
    in
    div []
        [ Ui.heading "Effort" "Weighted change points describe the shape of a diff. They are not hours or a measure of a person's productivity."
        , Html.button [ A.class "btn primary", onClick open ] [ text "What-if weights" ]
        , Ui.kpis [ card "Added points" (F.decimal 1 (tally .addedPoints)) "Novelty buckets · scored merged PRs", card "Removed points" (F.decimal 1 (tally .removedPoints)) "Scored merged PRs", card "Moved lines" (F.int (tally .movedLines)) "Raw lines, not points", card "Partial scores" (F.int partial) "All PR states in scope" ]
        , addedPointsComparison weights sliders original merged
        , Ui.grid
            [ Ui.card 6 "Novelty mix" "Share of added points" [ Chart.composition "nv" (Stats.noveltySegments merged) ]
            , Ui.card 6 "Content mix" "Share of content-type points; traceability is separate." [ Chart.composition "ct" (Stats.contentSegments merged) ]
            , Ui.card 12 "Composition by contributor" "Merged PRs only" (List.map person users)
            , Ui.card 12 "Top merged PRs by points" "Select a PR for its files and score status." [ Ui.listTable [ "Pull request", "Contributor", "Added points", "Added lines" ] (List.map (\p -> [ Ui.action ("#" ++ String.fromInt p.id ++ " " ++ p.title) (inspect p), text p.user, text (Maybe.map (F.decimal 1) (Stats.points p) |> Maybe.withDefault "—"), text (F.int p.added) ]) (List.take 15 ranked)) ]
            ]
        ]


addedPointsComparison : EffortWeights -> WeightsPanel.State -> List Pr -> List Pr -> Html msg
addedPointsComparison weights sliders original merged =
    if List.isEmpty merged then
        text ""

    else
        let
            scanned : Float
            scanned =
                original |> Stats.ofState Merged |> List.filterMap Data.breakdownOf |> Stats.sumBy .addedPoints

            split : Data.AddedPoints
            split =
                merged
                    |> List.filterMap .adjustedAddedPoints
                    |> List.foldl
                        (\pr running ->
                            { production = running.production + pr.production
                            , test = running.test + pr.test
                            , other = running.other + pr.other
                            }
                        )
                        (Data.AddedPoints 0 0 0)

            adjusted : Float
            adjusted =
                Data.addedPointsTotal split

            novelty : Float
            novelty =
                merged |> List.filterMap Stats.points |> List.sum

            delta : Float
            delta =
                adjusted - scanned

            signedDecimal : Int -> Float -> String
            signedDecimal precision amount =
                if amount > 0 then
                    "+" ++ F.decimal precision amount

                else
                    F.decimal precision amount

            changeLabel : String
            changeLabel =
                signedDecimal 1 delta
                    ++ (if scanned > 0 then
                            " (" ++ signedDecimal 2 (100 * delta / scanned) ++ "%)"

                        else
                            ""
                       )
        in
        Ui.card 12
            "What-if total · Preview only"
            "Scored merged PRs in the current filters. The original report score is unchanged."
            [ Ui.kpis
                [ Ui.metric "Original added points" (F.decimal 1 scanned) "From the scan" Nothing
                , Ui.metric "Adjusted added points" (F.decimal 1 adjusted) "With the current What-if weights" Nothing
                , Ui.metric "Change from scan" changeLabel "Adjusted minus original" Nothing
                ]
            , Ui.addedPointsTable split
            , div [ A.class "scoring-explanation" ]
                [ Html.h4 [] [ text "How the weights change the total" ]
                , noveltyFormula
                    (WeightsPanel.effectiveBuckets weights.buckets sliders)
                    (WeightsPanel.effectiveComplexity weights.complexity sliders)
                , p []
                    [ text "Added Points sums the novelty buckets. Complexity changes how many points each bucket earns, not which bucket a change belongs to. A bucket’s share grows when it gains points faster than the total."
                    ]
                , p []
                    [ Html.strong [] [ text "Adjusted Added Points: " ]
                    , text "live novelty points + Production/Test adjustment. The adjustment applies each factor’s change from 1.0 to its estimated share of the novelty points."
                    ]
                , p [ A.class "scoring-equation" ]
                    [ Html.code []
                        [ text (F.decimal 1 novelty ++ " novelty points · " ++ signedDecimal 1 (adjusted - novelty) ++ " content adjustment → " ++ F.decimal 1 adjusted ++ " adjusted points") ]
                    ]
                ]
            ]


noveltyFormula : BucketWeights -> ComplexityWeights -> Html msg
noveltyFormula buckets complexity =
    let
        effective : Float -> Float
        effective =
            min complexity.complexityCap

        fmt : Float -> String
        fmt =
            F.decimal 2

        multiplier : String -> Float -> Html msg
        multiplier shape configured =
            Html.li []
                [ Html.strong [] [ text (shape ++ ": ") ]
                , text
                    (fmt configured
                        ++ (if effective configured < configured then
                                " → " ++ fmt (effective configured) ++ " (capped)"

                            else
                                ""
                           )
                    )
                ]

        exampleSize : Float
        exampleSize =
            10
    in
    div []
        [ p [ A.class "scoring-equation" ]
            [ Html.code [] [ text "Novelty points = size units × novelty weight × min(shape multiplier, Cap)" ] ]
        , p []
            [ text ("Cap (" ++ fmt complexity.complexityCap ++ ") limits each shape’s multiplier, not the total. Effective multipliers:")
            ]
        , Html.ul [ A.class "scoring-multipliers" ]
            [ multiplier "Plain" complexity.complexityPlain
            , multiplier "Branching" complexity.complexityBranch
            , multiplier "Nested" complexity.complexityNested
            ]
        , p [ A.class "scoring-example" ]
            [ Html.strong [] [ text "Live example — High novelty, Nested: " ]
            , text ("10 size units × " ++ fmt buckets.bucketHigh ++ " × " ++ fmt (effective complexity.complexityNested) ++ " = " ++ fmt (exampleSize * buckets.bucketHigh * effective complexity.complexityNested) ++ " points.")
            ]
        ]


panel : EffortWeights -> WeightsPanel.State -> Bool -> Bool -> (WeightsPanel.Msg -> msg) -> msg -> msg -> msg -> List (Html msg)
panel w state copied saved change save restore forget =
    [ p [] [ text "Saving remembers your slider values, not the calculated points. When these defaults load, the viewer recalculates the preview from the opened report. Saved values do not change future scans or generated scores. Detection settings require a new scan." ]
    , div [ A.class "drawer-actions" ]
        [ Html.button [ A.class "btn primary", onClick save ] [ text "Save as my defaults" ]
        , Html.button [ A.class "btn", A.disabled (not saved), onClick restore ] [ text "Restore my defaults" ]
        , Html.button [ A.class "btn", A.disabled (not saved), onClick forget ] [ text "Forget saved defaults" ]
        ]
    , Html.map change (WeightsPanel.view w.buckets w.complexity w.content w.traceability.traceabilityWeight w.moveDetect.moveMatchThreshold w.copyDetect.copyDetectMatchThreshold copied False state)
    ]
