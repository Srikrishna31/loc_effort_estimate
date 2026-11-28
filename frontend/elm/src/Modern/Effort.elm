module Modern.Effort exposing (panel, view)

import Html exposing (Html, div, p, text)
import Html.Attributes as A
import Html.Events exposing (onClick)
import Model exposing (EffortWeights, WeightedLocBreakdown)
import Modern.Chart as Chart
import Modern.Data as Data exposing (Pr, PrState(..))
import Modern.Format as F
import Modern.Stats as Stats
import Modern.Ui as Ui
import Set
import WeightsPanel


view : msg -> (Pr -> msg) -> List Pr -> List Pr -> Html msg
view open inspect original scoped =
    if List.isEmpty (List.filterMap Data.breakdownOf scoped) then
        Ui.heading "Effort" "No scored breakdowns in this selection. Change the filters or generate the report with --weighted-loc."

    else
        viewScores open inspect original scoped


viewScores : msg -> (Pr -> msg) -> List Pr -> List Pr -> Html msg
viewScores open inspect original scoped =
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
        , addedPointsComparison original merged
        , Ui.grid
            [ Ui.card 6 "Novelty mix" "Share of added points" [ Chart.composition "nv" (Stats.noveltySegments merged) ]
            , Ui.card 6 "Content mix" "Share of content-type points; traceability is separate." [ Chart.composition "ct" (Stats.contentSegments merged) ]
            , Ui.card 12 "Composition by contributor" "Merged PRs only" (List.map person users)
            , Ui.card 12 "Top merged PRs by points" "Select a PR for its files and score status." [ Ui.listTable [ "Pull request", "Contributor", "Added points", "Added lines" ] (List.map (\p -> [ Ui.action ("#" ++ String.fromInt p.id ++ " " ++ p.title) (inspect p), text p.user, text (Maybe.map (F.decimal 1) (Stats.points p) |> Maybe.withDefault "—"), text (F.int p.added) ]) (List.take 15 ranked)) ]
            ]
        ]


addedPointsComparison : List Pr -> List Pr -> Html msg
addedPointsComparison original merged =
    if List.isEmpty merged then
        text ""

    else
        let
            scanned : Float
            scanned =
                original |> Stats.ofState Merged |> List.filterMap Data.breakdownOf |> Stats.sumBy .addedPoints

            adjusted : Float
            adjusted =
                Stats.sumBy (\pr -> Maybe.withDefault (Stats.points pr |> Maybe.withDefault 0) pr.adjustedAddedPoints) merged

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
            "Scored merged PRs in the current filters. Adjusted points apply Production and Test factors to their estimated shares of the novelty total. The original report score is unchanged."
            [ Ui.kpis
                [ Ui.metric "Original added points" (F.decimal 1 scanned) "From the scan" Nothing
                , Ui.metric "Adjusted added points" (F.decimal 1 adjusted) "With the current What-if weights" Nothing
                , Ui.metric "Change from scan" changeLabel "Adjusted minus original" Nothing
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
