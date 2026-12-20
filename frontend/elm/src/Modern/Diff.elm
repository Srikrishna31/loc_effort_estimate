module Modern.Diff exposing (Layout(..), Line, Score, SizeGrouping, view)

{-| Presentation only: one set of line scores, with different ways to arrange
the same diff. Pairing in the split view is positional within a change block,
never a claim that two lines have the same meaning.
-}

import Html exposing (Html, button, code, div, p, span, text)
import Html.Attributes as A
import Html.Events exposing (onClick)
import Modern.Format as F


type Layout
    = SideBySide
    | Integrated
    | OverUnder


type alias Score =
    { scanned : Float, live : Float, explanation : List String, calculation : List String, sizeGroups : List SizeGrouping }


type alias SizeGrouping =
    { label : String, units : Float, lineTokens : Float, rangeTokens : Float }


viewSizeGrouping : SizeGrouping -> Html msg
viewSizeGrouping grouping =
    let
        whole =
            floor grouping.units

        fraction =
            grouping.units - toFloat whole

        cell fill =
            span [ A.class "size-unit-cell" ]
                [ span [ A.style "width" (String.fromFloat (fill * 100) ++ "%") ] [] ]

        cells =
            List.repeat (min 8 whole) (cell 1)
                ++ (if whole > 8 then
                        [ text (" +" ++ F.int (whole - 8) ++ " full units ") ]

                    else
                        []
                   )
                ++ (if fraction > 0.000001 then
                        [ cell fraction ]

                    else
                        []
                   )
    in
    div [ A.class "size-grouping" ]
        [ p [] [ text (grouping.label ++ " · " ++ F.decimal 2 grouping.units ++ " size units") ]
        , div [ A.class "size-unit-strip", A.attribute "aria-hidden" "true" ] cells
        , p [] [ text ("Range size: " ++ F.int whole ++ " full units" ++ (if fraction > 0.000001 then " + " ++ F.decimal 2 fraction ++ " of a unit." else ".")) ]
        , p [] [ text ("Line’s share of the range score: " ++ String.fromFloat grouping.lineTokens ++ " of " ++ String.fromFloat grouping.rangeTokens ++ " weighted tokens.") ]
        , div [ A.class "size-share-track", A.attribute "aria-hidden" "true" ]
            [ span [ A.style "width" (String.fromFloat (100 * grouping.lineTokens / grouping.rangeTokens) ++ "%") ] [] ]
        ]


type alias Line =
    { kind : String, old : Maybe Int, new : Maybe Int, source : String, tokens : Int, inlineCommentTokens : Int }


type Row
    = Hunk Line
    | Single Line
    | Pair (Maybe Line) (Maybe Line)
    | Section String


view :
    { layout : Layout, hasSource : Bool, score : Line -> Maybe Score, scoredOnly : Bool, limit : Int }
    -> (Layout -> msg)
    -> msg
    -> msg
    -> List Line
    -> Html msg
view options select toggle more lines =
    let
        layoutButton : Layout -> String -> Html msg
        layoutButton layout label =
            button
                [ A.class "btn"
                , A.type_ "button"
                , A.attribute "aria-pressed" (pressed (layout == options.layout))
                , onClick (select layout)
                ]
                [ text label ]

        visible : Line -> Bool
        visible line =
            not options.scoredOnly
                || (options.score line
                        |> Maybe.map (\score -> score.scanned /= 0 || score.live /= 0)
                        |> Maybe.withDefault False
                   )

        rows : List Row
        rows =
            hunks lines
                |> List.concatMap
                    (\( hunk, body ) ->
                        case layoutRows options.layout visible body of
                            [] ->
                                []

                            rendered ->
                                Maybe.withDefault [] (Maybe.map (Hunk >> List.singleton) hunk) ++ rendered
                    )

        page : List Row
        page =
            -- Don't leave a section or hunk title without its next line.
            rows |> List.take options.limit |> List.reverse |> dropHeadings |> List.reverse
    in
    div []
        [ div [ A.class "diff-toolbar" ]
            [ div [ A.class "diff-layouts", A.attribute "role" "group", A.attribute "aria-label" "Diff layout" ]
                [ layoutButton SideBySide "Side by side"
                , layoutButton Integrated "Integrated"
                , layoutButton OverUnder "Over/under"
                ]
            , button
                [ A.class "btn"
                , A.type_ "button"
                , A.attribute "aria-pressed" (pressed options.scoredOnly)
                , onClick toggle
                ]
                [ text "Scored lines only" ]
            ]
        , if List.isEmpty rows then
            p [ A.class "muted" ] [ text "No lines match this view." ]

          else
            div
                [ A.classList [ ( "source-diff", True ), ( "source-diff-split", options.layout == SideBySide ) ]
                , A.attribute "role" "region"
                , A.attribute "aria-label" "File diff"
                , A.tabindex 0
                ]
                [ if options.layout == SideBySide then
                    div [ A.class "diff-pair diff-heading" ] [ span [] [ text "Before" ], span [] [ text "After" ] ]

                  else
                    text ""
                , div [] (List.map (viewRow options.hasSource options.score) page)
                ]
        , if List.length rows > List.length page then
            button [ A.class "btn", A.type_ "button", onClick more ] [ text "Show more lines" ]

          else
            text ""
        ]


pressed : Bool -> String
pressed active =
    if active then
        "true"

    else
        "false"


dropHeadings : List Row -> List Row
dropHeadings rows =
    case rows of
        (Hunk _) :: rest ->
            dropHeadings rest

        (Section _) :: rest ->
            dropHeadings rest

        _ ->
            rows


hunks : List Line -> List ( Maybe Line, List Line )
hunks =
    List.foldl
        (\line ( hunk, body, done ) ->
            if line.kind == "@" then
                ( Just line, [], ( hunk, List.reverse body ) :: done )

            else
                ( hunk, line :: body, done )
        )
        ( Nothing, [], [] )
        >> (\( hunk, body, done ) -> List.reverse (( hunk, List.reverse body ) :: done))


layoutRows : Layout -> (Line -> Bool) -> List Line -> List Row
layoutRows layout visible lines =
    if layout == Integrated then
        List.filter visible lines |> List.map Single

    else
        let
            isChange : Line -> Bool
            isChange line =
                line.kind == "-" || line.kind == "+"

            flush : List Line -> List Row -> List Row
            flush changes done =
                let
                    ( old, new ) =
                        List.reverse changes |> List.partition (\line -> line.kind == "-")

                    section : String -> List Line -> List Row -> List Row
                    section label group acc =
                        case List.filter visible group of
                            [] ->
                                acc

                            shown ->
                                List.foldl (\line -> (::) (Single line)) (Section label :: acc) shown
                in
                if layout == SideBySide then
                    align visible old new done

                else
                    done |> section "Before" old |> section "After" new
        in
        lines
            |> List.foldl
                (\line ( changes, done ) ->
                    if isChange line then
                        ( line :: changes, done )

                    else
                        let
                            acc =
                                flush changes done
                        in
                        ( []
                        , if visible line then
                            (if layout == SideBySide then
                                Pair (Just line) (Just line)

                             else
                                Single line
                            )
                                :: acc

                          else
                            acc
                        )
                )
                ( [], [] )
            |> (\( changes, done ) -> flush changes done |> List.reverse)


align : (Line -> Bool) -> List Line -> List Line -> List Row -> List Row
align visible old new acc =
    let
        add : Maybe Line -> Maybe Line -> List Row
        add left right =
            if (Maybe.map visible left == Just True) || (Maybe.map visible right == Just True) then
                Pair left right :: acc

            else
                acc
    in
    case ( old, new ) of
        ( before :: older, after :: newer ) ->
            align visible older newer (add (Just before) (Just after))

        ( before :: older, [] ) ->
            align visible older [] (add (Just before) Nothing)

        ( [], after :: newer ) ->
            align visible [] newer (add Nothing (Just after))

        ( [], [] ) ->
            acc


viewRow : Bool -> (Line -> Maybe Score) -> Row -> Html msg
viewRow hasSource score row =
    case row of
        Hunk line ->
            div [ A.class "diff-hunk" ]
                [ code []
                    [ text
                        (if hasSource then
                            line.source

                         else
                            "Changed range"
                        )
                    ]
                ]

        Section label ->
            div [ A.class "diff-heading" ] [ text label ]

        Single line ->
            viewLine hasSource score [ line.old, line.new ] line

        Pair old new ->
            let
                pane : (Line -> Maybe Int) -> Maybe Line -> Html msg
                pane number =
                    Maybe.map (\line -> viewLine hasSource score [ number line ] line)
                        >> Maybe.withDefault (div [ A.class "diff-empty", A.attribute "aria-hidden" "true" ] [])
            in
            div [ A.class "diff-pair" ] [ pane .old old, pane .new new ]


viewLine : Bool -> (Line -> Maybe Score) -> List (Maybe Int) -> Line -> Html msg
viewLine hasSource score numbers line =
    let
        ( kind, label ) =
            case line.kind of
                "+" ->
                    ( "diff-added", "Added" )

                "-" ->
                    ( "diff-removed", "Removed" )

                _ ->
                    ( "diff-context", "Context" )

        numberCell : Maybe Int -> Html msg
        numberCell =
            Maybe.map (String.fromInt >> text)
                >> Maybe.withDefault (text "")
                >> List.singleton
                >> span [ A.class "diff-number" ]

        detail : String
        detail =
            if hasSource then
                line.source

            else if line.kind == "+" then
                label ++ " · " ++ F.int line.tokens ++ " tokens"

            else
                label
    in
    div [ A.class ("diff-line " ++ kind) ]
        (List.map numberCell numbers
            ++ [ span [ A.class "diff-marker", A.title label ] [ text line.kind ]
               , code [ A.class "diff-code" ] [ text detail ]
               , case score line of
                    Just points ->
                        let
                            original =
                                F.decimal 3 points.scanned

                            live =
                                F.decimal 3 points.live
                        in
                        Html.details [ A.class "diff-calculation" ]
                            [ Html.summary [ A.class "diff-points", A.title "Show line score calculation" ]
                                [ text
                                    (if original == live then
                                        original

                                     else
                                        original ++ " → " ++ live
                                    )
                                ]
                            , div [ A.class "diff-explanation" ]
                                (List.map (\step -> p [] [ text step ]) points.explanation
                                    ++ List.map viewSizeGrouping points.sizeGroups
                                    ++ (if List.isEmpty points.calculation then
                                            []

                                        else
                                            [ Html.details []
                                                [ Html.summary [] [ text "Detailed calculation" ]
                                                , Html.ul [] (List.map (\step -> Html.li [] [ text step ]) points.calculation)
                                                ]
                                            ]
                                       )
                                )
                            ]

                    Nothing ->
                        if line.kind == "+" || line.kind == "-" then
                            span [ A.class "diff-points diff-unscored", A.title "No separate line score recorded" ] [ text "—" ]

                        else
                            text ""
               ]
        )
