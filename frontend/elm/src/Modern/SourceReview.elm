module Modern.SourceReview exposing (File, Index, SourceLine, decoder, filesDecoder, hasFile, view)

{-| Allocates range scores over added lines, without pretending those
lines were independently scored. The PR's preview remains the authority.
-}

import Dict exposing (Dict)
import Html exposing (Html, button, div, p, text)
import Html.Attributes as A
import Html.Events exposing (onClick)
import Json.Decode as D exposing (Decoder)
import Model exposing (WeightedLocBreakdown)
import Modern.Data as Data exposing (Pr)
import Modern.FileEvidence exposing (Range)
import Modern.Format as F
import Modern.Stats as Stats
import Modern.Ui as Ui


type alias Index =
    Dict ( String, Int ) (Dict String File)


type alias File =
    { isTest : Bool, hasSourceText : Bool, rows : List SourceLine }


type alias SourceLine =
    { kind : String, old : Maybe Int, new : Maybe Int, source : String, tokens : Int }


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
                    (D.map5 SourceLine
                        (D.field "kind" D.string)
                        (D.field "old" (D.nullable D.int))
                        (D.field "new" (D.nullable D.int))
                        (D.oneOf [ D.field "text" D.string, D.succeed "" ])
                        (D.field "tokens" D.int)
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
    { isTest : Bool, lines : Dict Int Points }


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
                addedLines : Dict Int Int
                addedLines =
                    file.rows
                        |> List.filterMap
                            (\line ->
                                if line.kind == "+" then
                                    Maybe.map (\n -> ( n, line.tokens )) line.new

                                else
                                    Nothing
                            )
                        |> Dict.fromList

                place : Range -> Dict Int Points -> Dict Int Points
                place range acc =
                    let
                        candidates : List ( Int, Int )
                        candidates =
                            if range.wholeFileMove || range.start < 1 || range.end - range.start >= Dict.size addedLines then
                                []

                            else
                                List.range range.start range.end
                                    |> List.filterMap (\n -> Dict.get n addedLines |> Maybe.map (Tuple.pair n))

                        tokenCount : Int
                        tokenCount =
                            List.sum (List.map Tuple.second candidates)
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
                                        * (Data.breakdownOf live |> Maybe.map (pointFor range.bucket) |> Maybe.withDefault 0)

                                else
                                    0
                        in
                        List.foldl
                            (\( n, count ) ->
                                if count > 0 then
                                    let
                                        share : Float
                                        share =
                                            toFloat count / toFloat tokenCount
                                    in
                                    Dict.update n (Maybe.withDefault zero >> add (Points (share * range.points) (share * preview)) >> Just)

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


view :
    { index : Index, evidence : Dict String (List Range), original : Pr, live : Pr, neutral : Pr, path : String, scoredOnly : Bool, limit : Int }
    -> msg
    -> msg
    -> Html msg
view model toggle more =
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

        factor : Bool -> Float -> Float -> Float
        factor isTest base adjustedPart =
            let
                eligible : Float
                eligible =
                    Dict.values allocated
                        |> List.filter (\entry -> entry.isTest == isTest)
                        |> List.map (.lines >> total >> .live)
                        |> List.sum

                denominator : Float
                denominator =
                    max base eligible
            in
            if denominator > 0 then
                max 0 (1 + (adjustedPart - base) / denominator)

            else
                1

        productionFactor : Float
        productionFactor =
            factor False neutral.production adjusted.production

        testFactor : Float
        testFactor =
            factor True neutral.test adjusted.test

        preview : Dict String (Dict Int Points)
        preview =
            Dict.map
                (\_ entry ->
                    scaled
                        (if entry.isTest then
                            testFactor

                         else
                            productionFactor
                        )
                        entry.lines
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
                |> List.filter
                    (\line ->
                        not model.scoredOnly
                            || (allocatedLine pointsForFile line |> Maybe.map (\points -> points.scanned > 0 || points.live > 0) |> Maybe.withDefault False)
                    )

        hasSourceText : Bool
        hasSourceText =
            Dict.get model.path files |> Maybe.map .hasSourceText |> Maybe.withDefault False
    in
    div [ A.class "source-review" ]
        [ p [] [ text "Points are allocated from scored ranges by token count. Context and removed lines are shown for orientation, not charged Added Points. The preview uses the PR’s current weights; any points without line evidence are shown separately." ]
        , Ui.listTable [ "Scope", "Original", "What-if", "Change" ]
            [ pointsRow "This file · attributed lines" fileTotal
            , pointsRow "PR · all attributed lines" mappedTotal
            , pointsRow "PR · not attributed to reviewed lines" (Points (prTotal.scanned - mappedTotal.scanned) (prTotal.live - mappedTotal.live))
            , pointsRow "PR · total" prTotal
            ]
        , p [ A.class "muted" ] [ text "The preview apportions Production/Test adjustments over available lines of that file type. Unmatched ranges, unavailable lines and any remaining adjustments stay in the PR remainder." ]
        , button
            [ A.class "btn"
            , onClick toggle
            , A.attribute "aria-pressed"
                (if model.scoredOnly then
                    "true"

                 else
                    "false"
                )
            ]
            [ text "Scored lines only" ]
        , if hasSourceText then
            text ""

          else
            p [ A.class "muted" ] [ text "Showing line numbers and significant token counts. Source text is not included in this report." ]
        , div [ A.class "source-diff" ]
            [ Ui.listTable
                [ "Old"
                , "New"
                , if hasSourceText then
                    "Source"

                  else
                    "Line detail"
                , "Original"
                , "What-if"
                , "Change"
                ]
                (List.map (sourceRow hasSourceText pointsForFile) (List.take model.limit rows))
            ]
        , if List.length rows > model.limit then
            button [ A.class "btn", onClick more ] [ text "Show more lines" ]

          else
            text ""
        ]


allocatedLine : Dict Int Points -> SourceLine -> Maybe Points
allocatedLine points line =
    if line.kind == "+" then
        line.new |> Maybe.andThen (\n -> Dict.get n points)

    else
        Nothing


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


sourceRow : Bool -> Dict Int Points -> SourceLine -> List (Html msg)
sourceRow hasSourceText points line =
    let
        number : Maybe Int -> Html msg
        number =
            Maybe.map (F.int >> text) >> Maybe.withDefault (text "")

        kindClass : String
        kindClass =
            case line.kind of
                "+" ->
                    "source-added"

                "-" ->
                    "source-removed"

                "@" ->
                    "source-hunk"

                _ ->
                    ""

        values : List (Html msg)
        values =
            allocatedLine points line |> Maybe.map pointCells |> Maybe.withDefault (List.repeat 3 (text "—"))

        detail : String
        detail =
            if hasSourceText then
                line.kind ++ line.source

            else
                case line.kind of
                    "+" ->
                        "+ Added · " ++ F.int line.tokens ++ " tokens"

                    "-" ->
                        "− Removed"

                    "@" ->
                        "Changed range"

                    _ ->
                        "Context"
    in
    number line.old
        :: number line.new
        :: Html.code [ A.class kindClass ] [ text detail ]
        :: values
