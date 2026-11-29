module Modern.FileEvidence exposing (Index, Range, decoder, forPr, view)

{-| Original-scan evidence for inclusive ranges recorded by the scorer.
The payload contains scores and coordinates, not file contents.
-}

import Dict exposing (Dict)
import Html exposing (Html, text)
import Html.Attributes as A
import Json.Decode as D exposing (Decoder)
import Modern.Format as F
import Modern.Ui as Ui


type alias Index =
    Dict ( String, Int ) (Dict String (List Range))


type alias Range =
    { start : Int
    , end : Int
    , bucket : String
    , sizeUnits : Float
    , weight : Float
    , complexity : Float
    , points : Float
    , wholeFileMove : Bool
    }


decoder : Decoder Index
decoder =
    D.list
        (D.map3 (\repo id files -> ( ( repo, id ), files ))
            (D.field "repo" D.string)
            (D.field "pr_id" D.int)
            (D.field "files" (D.dict rangeList))
        )
        |> D.map Dict.fromList


rangeList : Decoder (List Range)
rangeList =
    D.list
        (D.map8 Range
            (D.field "start" D.int)
            (D.field "end" D.int)
            (D.field "bucket" D.string)
            (D.field "size_units" D.float)
            (D.field "weight" D.float)
            (D.field "complexity" D.float)
            (D.field "points" D.float)
            (D.oneOf [ D.field "whole_file_move" D.bool, D.succeed False ])
        )


forPr : Maybe Index -> ( String, Int ) -> Dict String (List Range)
forPr index pr =
    index |> Maybe.andThen (Dict.get pr) |> Maybe.withDefault Dict.empty


view : Maybe Index -> ( String, Int ) -> String -> Html msg
view evidence pr path =
    case evidence of
        Nothing ->
            Html.p [ A.class "muted" ] [ text "This report doesn't include scoring ranges. Generate a modern HTML report with --weighted-loc and --file-details to view them." ]

        Just index ->
            case Dict.get pr index |> Maybe.andThen (Dict.get path) of
                Just ranges ->
                    Html.div []
                        [ Html.p [] [ text "Scanned Added Points by range. Line numbers usually refer to the new side of the scored diff; rename evidence can summarize reused content across a whole file. Points apply to the range as a whole. Overlapping entries can represent separate contributions." ]
                        , Html.p [ A.class "muted" ] [ text "These values use the original scan weights, not What-if settings. Regenerate with --embed-source for live line previews when diff text is available. Removed points and traceability are not shown here." ]
                        , Ui.listTable [ "Lines", "Bucket", "Size units", "Weight", "Complexity", "Added points" ]
                            (List.map rangeRow ranges)
                        , Html.p [] [ Html.strong [] [ text "Recorded range subtotal: " ], text (F.decimal 3 (List.sum (List.map .points ranges))) ]
                        ]

                Nothing ->
                    Html.p [ A.class "muted" ] [ text "No added-point ranges were recorded for this file. This does not imply a zero score: the report may have incomplete diffs or no weighted scan for this PR, and removal-only changes have no added range." ]


rangeRow : Range -> List (Html msg)
rangeRow range =
    let
        lines : String
        lines =
            if range.start <= 0 || range.end < range.start then
                "Not recorded"

            else if range.start == range.end then
                F.int range.start

            else
                F.int range.start ++ "–" ++ F.int range.end

        bucket : String
        bucket =
            case range.bucket of
                "MediumLow" ->
                    "Medium-low"

                "MediumHigh" ->
                    "Medium-high"

                other ->
                    other
    in
    List.map text [ lines, bucket, F.decimal 3 range.sizeUnits, F.decimal 3 range.weight, F.decimal 3 range.complexity, F.decimal 3 range.points ]
