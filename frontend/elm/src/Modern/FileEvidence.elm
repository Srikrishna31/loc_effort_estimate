module Modern.FileEvidence exposing (Index, Range, Removal(..), decoder, forPr, removalsForFile, view, viewCopySources, viewCopyWarnings, viewJustifications, viewMoveSource)

{-| Original-scan evidence for inclusive ranges recorded by the scorer.
The payload contains scores and coordinates, not file contents.
-}

import Dict exposing (Dict)
import Html exposing (Html, text)
import Html.Attributes as A
import Html.Events
import Json.Decode as D exposing (Decoder)
import Modern.Format as F
import Modern.Ui as Ui
import Set


type alias Index =
    Dict ( String, Int ) PrEvidence


type alias PrEvidence =
    { files : Dict String (List Range)
    , removals : Dict String (Dict Int Removal)
    , copyWarnings : List String
    , justifications : Dict String Justifications
    }


type alias Justifications =
    { polyspaceLines : Int, ctcLines : Int, polyspacePoints : Float, ctcPoints : Float }


type Removal
    = Allocated (List { lineTokens : Int, rangeTokens : Int, rangePoints : Float })
    | Legacy Float


type alias CopySource =
    { path : String
    , commit : String
    , lines : ( Int, Int )
    , kind : String
    , url : String
    }


type alias Range =
    { start : Int
    , end : Int
    , bucket : String
    , sizeUnits : Float
    , weight : Float
    , complexity : Float
    , points : Float
    , wholeFileMove : Bool
    , copySources : List CopySource
    , moveWeightScale : Float
    , movedFrom : Maybe String
    }


decoder : Decoder Index
decoder =
    D.list
        (D.map6 (\repo id files removals warnings justifications -> ( ( repo, id ), PrEvidence files removals warnings justifications ))
            (D.field "repo" D.string)
            (D.field "pr_id" D.int)
            (D.field "files" (D.dict rangeList))
            (D.oneOf [ D.field "removals" (D.dict (D.keyValuePairs removalDecoder |> D.map numberedPoints)), D.succeed Dict.empty ])
            (D.oneOf [ D.field "copy_warnings" (D.list D.string), D.succeed [] ])
            (D.oneOf
                [ D.field "justifications"
                    (D.dict
                        (D.map4 Justifications
                            (D.field "polyspace_lines" D.int)
                            (D.field "ctc_lines" D.int)
                            (D.field "polyspace_points" D.float)
                            (D.field "ctc_points" D.float)
                        )
                    )
                , D.succeed Dict.empty
                ]
            )
        )
        |> D.map Dict.fromList


viewJustifications : Maybe Index -> ( String, Int ) -> Maybe String -> Dict String Float -> (String -> String -> msg) -> List (Html msg)
viewJustifications index pr path overrides change =
    let
        files =
            index |> Maybe.andThen (Dict.get pr) |> Maybe.map .justifications |> Maybe.withDefault Dict.empty

        selected =
            case path of
                Nothing ->
                    Dict.values files

                Just file ->
                    Dict.get file files |> Maybe.map List.singleton |> Maybe.withDefault []

        show name count scanned =
            if count == 0 then
                []

            else
                let
                    weight =
                        Dict.get name overrides |> Maybe.withDefault (scanned / toFloat count)
                in
                [ Html.p []
                    [ Html.label []
                        [ Html.text (name ++ " points per changed line ")
                        , Html.input
                            [ A.type_ "number"
                            , A.min "0"
                            , A.step "any"
                            , A.value (String.fromFloat weight)
                            , Html.Events.onInput (change name)
                            ]
                            []
                        ]
                    , Html.text (" · " ++ String.fromInt count ++ " changed lines · Scanned: " ++ F.decimal 2 scanned ++ " · What-if: " ++ F.decimal 2 (toFloat count * weight))
                    ]
                ]

        lines =
            show "Polyspace" (List.sum (List.map .polyspaceLines selected)) (List.sum (List.map .polyspacePoints selected))
                ++ show "CTC" (List.sum (List.map .ctcLines selected)) (List.sum (List.map .ctcPoints selected))
    in
    if List.isEmpty lines then
        []

    else
        [ Html.section []
            ([ Html.h3 [] [ Html.text "Tool justification points" ]
             , Html.p [] [ Html.text "Scored separately from Added and Removed Points. Preview weights do not change the scan." ]
             ]
                ++ lines
            )
        ]


removalDecoder : Decoder Removal
removalDecoder =
    D.oneOf
        [ D.map Allocated
            (D.list
                (D.map3
                    (\lineTokens rangeTokens rangePoints -> { lineTokens = lineTokens, rangeTokens = rangeTokens, rangePoints = rangePoints })
                    (D.field "line_tokens" D.int)
                    (D.field "range_tokens" D.int)
                    (D.field "range_points" D.float)
                )
            )
        , D.map Legacy D.float
        ]


numberedPoints : List ( String, a ) -> Dict Int a
numberedPoints =
    List.filterMap (\( number, points ) -> String.toInt number |> Maybe.map (\n -> ( n, points )))
        >> Dict.fromList


rangeList : Decoder (List Range)
rangeList =
    D.list
        (D.map4 (\makeRange sources moveScale movedFrom -> makeRange sources moveScale movedFrom)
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
            (D.oneOf [ D.field "copy_sources" (D.list copySourceDecoder), D.succeed [] ])
            (D.oneOf [ D.field "move_weight_scale" D.float, D.succeed 1 ])
            (D.maybe (D.field "moved_from" D.string))
        )


copySourceDecoder : Decoder CopySource
copySourceDecoder =
    D.map5 CopySource
        (D.field "path" D.string)
        (D.field "commit" D.string)
        (D.field "line_range" (D.map2 Tuple.pair (D.index 0 D.int) (D.index 1 D.int)))
        (D.field "kind" D.string)
        (D.field "url" D.string)


forPr : Maybe Index -> ( String, Int ) -> Dict String (List Range)
forPr index pr =
    index |> Maybe.andThen (Dict.get pr) |> Maybe.map .files |> Maybe.withDefault Dict.empty


removalsForFile : Maybe Index -> ( String, Int ) -> String -> Dict Int Removal
removalsForFile index pr path =
    index
        |> Maybe.andThen (Dict.get pr)
        |> Maybe.andThen (.removals >> Dict.get path)
        |> Maybe.withDefault Dict.empty


viewCopyWarnings : Maybe Index -> ( String, Int ) -> List (Html msg)
viewCopyWarnings index pr =
    index
        |> Maybe.andThen (Dict.get pr)
        |> Maybe.map .copyWarnings
        |> Maybe.withDefault []
        |> List.map (\warning -> Html.p [ A.class "muted" ] [ text warning ])


viewMoveSource : Maybe Index -> ( String, Int ) -> String -> Html msg
viewMoveSource index pr path =
    case forPr index pr |> Dict.get path |> Maybe.withDefault [] |> List.filterMap .movedFrom |> Set.fromList |> Set.toList of
        [] ->
            text ""

        paths ->
            Html.p []
                [ Html.strong [] [ text "Moved from: " ]
                , text (String.join ", " paths)
                ]


viewCopySources : Maybe Index -> ( String, Int ) -> String -> Html msg
viewCopySources index pr path =
    let
        matching =
            forPr index pr
                |> Dict.get path
                |> Maybe.withDefault []
                |> List.filter (\range -> not (List.isEmpty range.copySources))

        sourceRow source =
            let
                ( first, last ) =
                    source.lines

                kind =
                    case source.kind of
                        "integer_suffix_rewrite" ->
                            "same ordered values; uniform unsigned suffix rewrite"

                        "integer_initializer" ->
                            "same ordered integer values"

                        "aligned_tokens" ->
                            "unchanged tokens in an adapted file"

                        _ ->
                            "exact token match"
            in
            Html.li []
                [ Html.a [ A.href source.url ] [ text source.path ]
                , text (" · " ++ F.int first ++ "–" ++ F.int last ++ " · ")
                , Html.code [] [ text source.commit ]
                , text (" · " ++ kind)
                ]

        rangeRowWithSources range =
            Html.li []
                [ text ("Destination lines " ++ F.int range.start ++ "–" ++ F.int range.end)
                , if List.length range.copySources > 1 then
                    text " · Multiple matching sources"

                  else
                    text ""
                , Html.ul [] (List.map sourceRow range.copySources)
                ]
    in
    if List.isEmpty matching then
        text ""

    else
        Html.div []
            [ Html.h4 [] [ text "Copied from" ]
            , Html.ul [] (List.map rangeRowWithSources matching)
            ]


view : Maybe Index -> ( String, Int ) -> String -> Html msg
view evidence pr path =
    case evidence of
        Nothing ->
            Html.p [ A.class "muted" ] [ text "This report doesn't include scoring ranges. Generate a modern HTML report with --weighted-loc and --file-details to view them." ]

        Just _ ->
            case Dict.get path (forPr evidence pr) of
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
