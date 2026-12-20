module Modern.SourceReview exposing (File, Index, SourceLine, decoder, filesDecoder, hasFile, view)

{-| Allocates range scores over added lines, without pretending those
lines were independently scored. The PR's preview remains the authority.
-}

import Dict exposing (Dict)
import Html exposing (Html, div, p, text)
import Html.Attributes as A
import Json.Decode as D exposing (Decoder)
import Model exposing (WeightedLocBreakdown)
import Modern.Data as Data exposing (Pr)
import Modern.Diff as Diff
import Modern.FileEvidence exposing (Range, Removal(..))
import Modern.Format as F
import Modern.Stats as Stats
import Modern.Ui as Ui


type alias Index =
    Dict ( String, Int ) (Dict String File)


type alias File =
    { isTest : Bool, hasSourceText : Bool, rows : List SourceLine }


type alias SourceLine =
    Diff.Line


decoder : Decoder Index
decoder =
    D.list
        (D.map3 (\repo id files -> ( ( repo, id ), files ))
            (D.field "repo" D.string)
            (D.field "pr_id" D.int)
            (D.oneOf [ D.field "source" filesDecoder, D.succeed Dict.empty ])
        )
        |> D.map Dict.fromList


filesDecoder : Decoder (Dict String File)
filesDecoder =
    D.dict
        (D.map3 File
            (D.field "is_test" D.bool)
            (D.oneOf [ D.field "has_source_text" D.bool, D.succeed True ])
            (D.field "rows"
                (D.list
                    (D.map6 Diff.Line
                        (D.field "kind" D.string)
                        (D.field "old" (D.nullable D.int))
                        (D.field "new" (D.nullable D.int))
                        (D.oneOf [ D.field "text" D.string, D.succeed "" ])
                        (D.field "tokens" D.int)
                        (D.oneOf [ D.field "inline_comment_tokens" D.int, D.succeed 0 ])
                    )
                )
            )
        )


hasFile : Index -> Pr -> String -> Bool
hasFile index pr path =
    Dict.get ( pr.repo, pr.id ) index |> Maybe.map (Dict.member path) |> Maybe.withDefault False


type alias Points =
    { scanned : Float, live : Float }


type alias FilePoints =
    { isTest : Bool, lines : Dict Int (List Contribution) }


type alias Contribution =
    { range : Range
    , lineTokens : Float
    , rangeTokens : Float
    , inlineCommentTokens : Int
    , basis : Float
    , denominator : Float
    , liveBucket : Float
    , points : Points
    }


zero : Points
zero =
    Points 0 0


add : Points -> Points -> Points
add a b =
    Points (a.scanned + b.scanned) (a.live + b.live)


pointFor : String -> WeightedLocBreakdown -> Float
pointFor bucket b =
    case bucket of
        "Formatting" ->
            b.formattingPoints

        "Low" ->
            b.lowPoints

        "MediumLow" ->
            b.mediumLowPoints

        "MediumHigh" ->
            b.mediumHighPoints

        "High" ->
            b.highPoints

        "Move" ->
            b.movePoints

        "Copy" ->
            b.copyPoints

        "New" ->
            b.newPoints

        _ ->
            0


units : Range -> Float
units range =
    if range.weight == 0 then
        range.sizeUnits * range.complexity * range.moveWeightScale

    else
        range.points


inlineCommentWeight : Float
inlineCommentWeight =
    0.25


weightedTokens : SourceLine -> Float
weightedTokens line =
    toFloat (line.tokens - line.inlineCommentTokens) + inlineCommentWeight * toFloat line.inlineCommentTokens


allocate : Pr -> Pr -> Dict String (List Range) -> Dict String File -> Dict String FilePoints
allocate original live ranges files =
    let
        totals : Dict String Float
        totals =
            Dict.values ranges
                |> List.concat
                |> List.foldl
                    (\range -> Dict.update range.bucket (Maybe.withDefault 0 >> (+) (units range) >> Just))
                    Dict.empty

        allocateFile : String -> File -> FilePoints
        allocateFile path file =
            let
                addedLines : Dict Int SourceLine
                addedLines =
                    file.rows
                        |> List.filterMap
                            (\line ->
                                if line.kind == "+" then
                                    Maybe.map (\n -> ( n, line )) line.new

                                else
                                    Nothing
                            )
                        |> Dict.fromList

                place : Range -> Dict Int (List Contribution) -> Dict Int (List Contribution)
                place range acc =
                    let
                        candidates : List ( Int, SourceLine )
                        candidates =
                            if range.wholeFileMove || range.start < 1 || range.end - range.start >= Dict.size addedLines then
                                []

                            else
                                List.range range.start range.end
                                    |> List.filterMap (\n -> Dict.get n addedLines |> Maybe.map (Tuple.pair n))

                        tokenCount : Float
                        tokenCount =
                            List.sum (List.map (Tuple.second >> weightedTokens) candidates)
                    in
                    if tokenCount == 0 || List.length candidates /= range.end - range.start + 1 then
                        acc

                    else
                        let
                            denominator : Float
                            denominator =
                                max
                                    (Data.breakdownOf original |> Maybe.map (pointFor range.bucket) |> Maybe.withDefault 0)
                                    (Dict.get range.bucket totals |> Maybe.withDefault 0)

                            preview : Float
                            preview =
                                if denominator > 0 then
                                    units range
                                        / denominator
                                        * liveBucket

                                else
                                    0

                            liveBucket : Float
                            liveBucket =
                                Data.breakdownOf live |> Maybe.map (pointFor range.bucket) |> Maybe.withDefault 0
                        in
                        List.foldl
                            (\( n, line ) ->
                                let
                                    count =
                                        weightedTokens line
                                in
                                if count > 0 then
                                    let
                                        share : Float
                                        share =
                                            count / tokenCount
                                    in
                                    Dict.update n
                                        (Maybe.withDefault []
                                            >> (::) (Contribution range count tokenCount line.inlineCommentTokens (units range) denominator liveBucket (Points (share * range.points) (share * preview)))
                                            >> Just
                                        )

                                else
                                    identity
                            )
                            acc
                            candidates
            in
            { isTest = file.isTest
            , lines = Dict.get path ranges |> Maybe.withDefault [] |> List.foldl place Dict.empty
            }
    in
    Dict.map allocateFile files


total : Dict Int Points -> Points
total =
    Dict.values >> List.foldl add zero


scaled : Float -> Dict Int Points -> Dict Int Points
scaled factor =
    Dict.map (\_ points -> { points | live = points.live * factor })


contributionPoints : List Contribution -> Points
contributionPoints =
    List.foldr (\part -> add part.points) zero


type alias Adjustment =
    { base : Float, adjusted : Float, eligible : Float, factor : Float }


explanation : Bool -> Adjustment -> List Contribution -> Points -> List String
explanation isTest adjustment parts points =
    let
        describe part =
            let
                range =
                    part.range
            in
            range.bucket
                ++ " change, lines "
                ++ String.fromInt range.start
                ++ "–"
                ++ String.fromInt range.end
                ++ ": The scorer converts the token count it uses for this range into "
                ++ String.fromFloat range.sizeUnits
                ++ " size units (tokens ÷ configured tokens per unit). "
                ++ "The change weight ("
                ++ String.fromFloat range.weight
                ++ ") and complexity multiplier ("
                ++ String.fromFloat range.complexity
                ++ ") give the range "
                ++ F.decimal 3 range.points
                ++ " points."

        allocation part =
            "This line contains "
                ++ String.fromFloat part.lineTokens
                ++ " of the range’s "
                ++ String.fromFloat part.rangeTokens
                ++ " weighted tokens, so it gets "
                ++ F.decimal 3 part.points.scanned
                ++ " of those points."
                ++ (if part.inlineCommentTokens > 0 then
                        " Its " ++ F.int part.inlineCommentTokens ++ " trailing comment tokens each count as " ++ String.fromFloat inlineCommentWeight ++ " of a code token."

                    else
                        ""
                   )

        fileType =
            if isTest then
                "test"

            else
                "production"

        preview =
            if F.decimal 3 points.scanned == F.decimal 3 points.live then
                "What-if: the line score still displays as " ++ F.decimal 3 points.live ++ " points."

            else
                "What-if: the current preview weights give this line " ++ F.decimal 3 points.live ++ " points."

        adjustmentNote =
            if adjustment.factor == 1 then
                "The " ++ fileType ++ " adjustment doesn’t change this preview."

            else
                "The preview distributes changes in the PR’s "
                    ++ fileType
                    ++ " points across reviewed lines of that type. For this line it applies a ×"
                    ++ F.decimal 3 adjustment.factor
                    ++ " multiplier."
    in
    [ "Original line score: "
        ++ F.decimal 3 points.scanned
        ++ (if List.length parts > 1 then
                " points (the sum of this line’s shares from the ranges below)."

            else
                " points. This is the line’s share of a scored range, not a score calculated for the line in isolation."
           )
    ]
        ++ List.concatMap (\part -> [ describe part, allocation part ]) parts
        ++ [ preview ++ " " ++ adjustmentNote ]


calculation : Adjustment -> List Contribution -> Points -> List String
calculation adjustment parts points =
    let
        number =
            String.fromFloat

        steps part =
            let
                range =
                    part.range

                share =
                    "(" ++ number part.lineTokens ++ " ÷ " ++ number part.rangeTokens ++ ")"
            in
            [ range.bucket ++ " range " ++ String.fromInt range.start ++ "–" ++ String.fromInt range.end
            , "Range points: " ++ number range.sizeUnits ++ " size units × " ++ number range.weight ++ " effective bucket weight × " ++ number range.complexity ++ " complexity = " ++ number range.points
            , "Scanned contribution: " ++ share ++ " × " ++ number range.points ++ " = " ++ number part.points.scanned
            , if part.denominator > 0 then
                "What-if contribution before file-type adjustment: " ++ share ++ " × (" ++ number part.basis ++ " ÷ " ++ number part.denominator ++ ") × " ++ number part.liveBucket ++ " = " ++ number part.points.live

              else
                "What-if contribution: 0 (no bucket allocation basis)."
            ]

        sum field =
            parts |> List.map (.points >> field >> number) |> String.join " + "
    in
    List.concatMap steps parts
        ++ [ "Scanned line total: " ++ sum .scanned ++ " ≈ " ++ F.decimal 3 points.scanned
           , if max adjustment.base adjustment.eligible > 0 then
                "File-type adjustment: max(0, 1 + (" ++ number adjustment.adjusted ++ " − " ++ number adjustment.base ++ ") ÷ max(" ++ number adjustment.base ++ ", " ++ number adjustment.eligible ++ ")) = " ++ number adjustment.factor

             else
                "File-type adjustment: 1 (no points to redistribute)."
           , "What-if line total: (" ++ sum .live ++ ") × " ++ number adjustment.factor ++ " ≈ " ++ F.decimal 3 points.live
           ]


removalScore : Removal -> Diff.Score
removalScore removal =
    case removal of
        Legacy points ->
            Diff.Score points points [ "Recorded removal charge: " ++ F.decimal 3 points, "This older report does not include the removal allocation inputs. Refresh to publish them." ] [] []

        Allocated parts ->
            let
                charge part =
                    toFloat part.lineTokens / toFloat part.rangeTokens * part.rangePoints

                points =
                    List.sum (List.map charge parts)
            in
            Diff.Score points
                points
                [ "Removal charge: " ++ F.decimal 3 points ++ " points. This line gets a share of the removed range’s points based on its token count. What-if does not change this charge." ]
                (List.map
                    (\part -> "Removal contribution: (" ++ String.fromInt part.lineTokens ++ " ÷ " ++ String.fromInt part.rangeTokens ++ ") × " ++ String.fromFloat part.rangePoints ++ " range points = " ++ String.fromFloat (charge part))
                    parts
                    ++ [ "Total removal charge ≈ " ++ F.decimal 3 points ++ " (unchanged by What-if)." ]
                )
                []


view :
    { index : Index, evidence : Dict String (List Range), removals : Dict Int Removal, original : Pr, live : Pr, neutral : Pr, path : String, layout : Diff.Layout, scoredOnly : Bool, limit : Int }
    -> (Diff.Layout -> msg)
    -> msg
    -> msg
    -> Html msg
view model select toggle more =
    let
        key : ( String, Int )
        key =
            ( model.original.repo, model.original.id )

        files : Dict String File
        files =
            Dict.get key model.index |> Maybe.withDefault Dict.empty

        allocated : Dict String FilePoints
        allocated =
            allocate model.original model.live model.evidence files

        adjusted : Data.AddedPoints
        adjusted =
            Maybe.withDefault (Data.AddedPoints 0 0 0) model.live.adjustedAddedPoints

        neutral : Data.AddedPoints
        neutral =
            Maybe.withDefault adjusted model.neutral.adjustedAddedPoints

        adjustment : Bool -> Float -> Float -> Adjustment
        adjustment isTest base adjustedPart =
            let
                eligible : Float
                eligible =
                    Dict.values allocated
                        |> List.filter (\entry -> entry.isTest == isTest)
                        |> List.map (.lines >> Dict.map (\_ -> contributionPoints) >> total >> .live)
                        |> List.sum

                denominator : Float
                denominator =
                    max base eligible
            in
            Adjustment base
                adjustedPart
                eligible
                (if denominator > 0 then
                    max 0 (1 + (adjustedPart - base) / denominator)

                 else
                    1
                )

        productionFactor : Adjustment
        productionFactor =
            adjustment False neutral.production adjusted.production

        testFactor : Adjustment
        testFactor =
            adjustment True neutral.test adjusted.test

        preview : Dict String (Dict Int Points)
        preview =
            Dict.map
                (\_ entry ->
                    scaled
                        (if entry.isTest then
                            testFactor.factor

                         else
                            productionFactor.factor
                        )
                        (Dict.map (\_ -> contributionPoints) entry.lines)
                )
                allocated

        pointsForFile : Dict Int Points
        pointsForFile =
            Dict.get model.path preview |> Maybe.withDefault Dict.empty

        fileTotal : Points
        fileTotal =
            total pointsForFile

        mappedTotal : Points
        mappedTotal =
            Dict.values preview |> List.map total |> List.foldl add zero

        prTotal : Points
        prTotal =
            Points
                (Stats.points model.original |> Maybe.withDefault 0)
                (model.live.adjustedAddedPoints
                    |> Maybe.map Data.addedPointsTotal
                    |> Maybe.withDefault (Stats.points model.live |> Maybe.withDefault 0)
                )

        rows : List SourceLine
        rows =
            Dict.get model.path files
                |> Maybe.map .rows
                |> Maybe.withDefault []

        score : SourceLine -> Maybe Diff.Score
        score line =
            case line.kind of
                "+" ->
                    line.new
                        |> Maybe.andThen
                            (\n ->
                                Maybe.map2
                                    (\points parts ->
                                        let
                                            isTest =
                                                Dict.get model.path files |> Maybe.map .isTest |> Maybe.withDefault False

                                            fileAdjustment =
                                                if isTest then
                                                    testFactor

                                                else
                                                    productionFactor

                                            orderedParts =
                                                List.reverse parts
                                        in
                                        Diff.Score points.scanned
                                            points.live
                                            (explanation isTest fileAdjustment orderedParts points)
                                            (calculation fileAdjustment orderedParts points)
                                            (List.map
                                                (\part ->
                                                    Diff.SizeGrouping
                                                        (part.range.bucket ++ " · lines " ++ F.int part.range.start ++ "–" ++ F.int part.range.end)
                                                        part.range.sizeUnits
                                                        part.lineTokens
                                                        part.rangeTokens
                                                )
                                                orderedParts
                                            )
                                    )
                                    (Dict.get n pointsForFile)
                                    (Dict.get model.path allocated |> Maybe.andThen (.lines >> Dict.get n))
                            )

                "-" ->
                    line.old
                        |> Maybe.andThen (\n -> Dict.get n model.removals)
                        |> Maybe.map removalScore

                _ ->
                    Nothing

        hasSourceText : Bool
        hasSourceText =
            Dict.get model.path files |> Maybe.map .hasSourceText |> Maybe.withDefault False
    in
    div [ A.class "source-review" ]
        [ p [ A.class "muted" ] [ text "Select a line score to see its calculation. Added lines share the range score in proportion to their weighted tokens. Recognized trailing comment tokens count as one quarter of a code token. What-if uses the range’s share of the PR bucket and then adjusts by file type. Removed lines show a separate charge; — means no line score is available." ]
        , if hasSourceText then
            text ""

          else
            p [ A.class "muted" ] [ text "Showing line numbers and significant token counts. Source text is not included in this report." ]
        , Diff.view
            { layout = model.layout, hasSource = hasSourceText, score = score, scoredOnly = model.scoredOnly, limit = model.limit }
            select
            toggle
            more
            rows
        , Html.details [ A.class "source-range-details" ]
            [ Html.summary [] [ text "How line scores add up" ]
            , Ui.listTable [ "Added Points", "Scanned", "What-if", "Change" ]
                [ pointsRow "This file · attributed lines" fileTotal
                , pointsRow "PR · all attributed lines" mappedTotal
                , pointsRow "PR · not attributed to reviewed lines" (Points (prTotal.scanned - mappedTotal.scanned) (prTotal.live - mappedTotal.live))
                , pointsRow "PR · total" prTotal
                ]
            , p [ A.class "muted" ] [ text "The preview apportions Production/Test adjustments over available lines of that file type. Unmatched ranges, unavailable lines and any remaining adjustments stay in the PR remainder. Removal charges and traceability are not part of Added Points." ]
            ]
        ]


pointsRow : String -> Points -> List (Html msg)
pointsRow label points =
    text label :: pointCells points


pointCells : Points -> List (Html msg)
pointCells points =
    let
        delta : Float
        delta =
            points.live - points.scanned
    in
    List.map text
        [ F.decimal 3 points.scanned
        , F.decimal 3 points.live
        , (if delta >= 0.0005 then
            "+"

           else
            ""
          )
            ++ F.decimal 3 delta
        ]
