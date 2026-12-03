module Modern.PullRequests exposing (Columns(..), Order(..), fileOverview, overview, view)

import Html exposing (Html, button, div, span, text)
import Html.Attributes as A
import Html.Events exposing (onClick, onInput)
import Model exposing (WeightedLocBreakdown)
import Modern.Chart as Chart
import Modern.Data as Data exposing (Pr, PrState(..))
import Modern.Format as F
import Modern.Route exposing (PrQuery, PrTab(..))
import Modern.Stats as Stats
import Modern.Ui as Ui


type Columns
    = Summary
    | LineTypes
    | Weighted


type Order
    = Latest
    | Largest
    | ByPoints
    | ByTitle


view : { a | navigate : PrQuery -> msg, inspect : Pr -> msg, columns : Columns, changeColumns : Columns -> msg, search : String, changeSearch : String -> msg, order : Order, changeOrder : Order -> msg } -> PrQuery -> List Pr -> Html msg
view ui query prs =
    let
        tabState : PrTab -> PrState
        tabState tab =
            case tab of
                MergedTab ->
                    Merged

                ClosedTab ->
                    Closed

                OpenTab ->
                    Open

        refined : List Pr
        refined =
            List.filter (\p -> Maybe.withDefault True (Maybe.map ((==) p.user) query.user) && Maybe.withDefault True (Maybe.map ((==) (Data.scopeMonth p)) query.month)) prs

        inTab : PrTab -> List Pr
        inTab tab =
            Stats.ofState (tabState tab) refined

        matches : Pr -> Bool
        matches p =
            String.contains (String.toLower ui.search) (String.toLower (String.join " " [ p.title, p.user, p.repo, "#" ++ String.fromInt p.id ]))

        rows : List Pr
        rows =
            inTab query.tab |> List.filter matches |> sort ui.order

        columns : Columns
        columns =
            if query.tab == OpenTab && ui.columns == Weighted then
                Summary

            else
                ui.columns

        tabs : List (Html msg)
        tabs =
            List.map (\t -> button [ A.attribute "aria-pressed" (bool (t == query.tab)), onClick (ui.navigate { query | tab = t }) ] [ text (Data.prStateLabel (tabState t)), span [ A.class "badge" ] [ text (F.int (List.length (inTab t))) ] ]) [ MergedTab, ClosedTab, OpenTab ]

        chip : String -> msg -> Html msg
        chip label msg =
            button [ A.class "chip active", onClick msg ] [ text (label ++ " ×") ]

        choices : List ( Columns, String )
        choices =
            if query.tab == OpenTab then
                [ ( Summary, "Summary" ), ( LineTypes, "Line types" ) ]

            else
                [ ( Summary, "Summary" ), ( LineTypes, "Line types" ), ( Weighted, "Weighted" ) ]

        labels : List String
        labels =
            case columns of
                Summary ->
                    [ "Date", "Added", "Removed", "Net" ]

                LineTypes ->
                    [ "Production +", "Test +", "New files +", "Modified files +" ]

                Weighted ->
                    [ "Added points", "Removed points", "Score status" ]

        cells : Pr -> List (Html msg)
        cells p =
            case columns of
                Summary ->
                    List.map text [ F.date (Maybe.withDefault p.created p.completed), F.int p.added, F.int p.removed, F.signed (p.added - p.removed) ]

                LineTypes ->
                    List.map (\f -> text (Maybe.map (f >> F.int) p.lines |> Maybe.withDefault "—")) [ .productionAdded, .testAdded, .newFilesAdded, .modifiedAdded ]

                Weighted ->
                    List.map text [ Maybe.map (F.decimal 1) (Stats.points p) |> Maybe.withDefault "—", p.weighted |> Maybe.andThen .pointsRemoved |> Maybe.map (F.decimal 1) |> Maybe.withDefault "—", Maybe.map .status p.weighted |> Maybe.withDefault "Not scored" ]

        row : Pr -> List (Html msg)
        row p =
            Ui.action ("#" ++ String.fromInt p.id ++ " " ++ p.title) (ui.inspect p) :: text p.repo :: text p.user :: cells p
    in
    div []
        [ Ui.heading "Pull requests" "One row per PR. Select a title to review its files and scores."
        , div [ A.class "card flush" ]
            [ div [ A.class "tabs", A.attribute "role" "group", A.attribute "aria-label" "Pull request state" ] tabs
            , div [ A.class "toolbar" ]
                [ Ui.search "Search title, ID, repo or person" ui.search ui.changeSearch
                , Maybe.map (\u -> chip u (ui.navigate { query | user = Nothing })) query.user |> Maybe.withDefault (text "")
                , Maybe.map (\m -> chip (F.monthLong m) (ui.navigate { query | month = Nothing })) query.month |> Maybe.withDefault (text "")
                , div [ A.class "seg" ] (List.map (\( k, l ) -> button [ onClick (ui.changeColumns k), A.attribute "aria-pressed" (bool (k == columns)) ] [ text l ]) choices)
                , Html.label []
                    [ text "Sort "
                    , Html.select
                        [ onInput
                            (\k ->
                                ui.changeOrder
                                    (case k of
                                        "size" ->
                                            Largest

                                        "points" ->
                                            ByPoints

                                        "title" ->
                                            ByTitle

                                        _ ->
                                            Latest
                                    )
                            )
                        ]
                        (List.map (\( key, name, order ) -> Html.option [ A.value key, A.selected (ui.order == order) ] [ text name ]) [ ( "date", "Latest first", Latest ), ( "size", "Largest change", Largest ), ( "points", "Added points", ByPoints ), ( "title", "Title", ByTitle ) ])
                    ]
                ]
            , Ui.listTable ([ "Pull request", "Repository", "Contributor" ] ++ labels) (List.map row rows)
            ]
        ]


bool : Bool -> String
bool b =
    if b then
        "true"

    else
        "false"


sort : Order -> List Pr -> List Pr
sort order =
    case order of
        Latest ->
            List.sortBy (\p -> Maybe.withDefault p.created p.completed) >> List.reverse

        Largest ->
            List.sortBy (\p -> negate (p.added + p.removed))

        ByPoints ->
            List.sortBy (Stats.points >> Maybe.withDefault -1 >> negate)

        ByTitle ->
            List.sortBy (.title >> String.toLower)


overview : Pr -> List (Html msg)
overview pr =
    [ div [ A.class "meta" ]
        [ span [ A.class ("pill " ++ Data.prStateLabel pr.state) ] [ text (Data.prStateLabel pr.state) ]
        , text (String.join " · " [ pr.repo ++ " #" ++ String.fromInt pr.id, pr.user, "Opened " ++ F.date pr.created ])
        , Maybe.map (\d -> text ("Completed " ++ F.date d)) pr.completed |> Maybe.withDefault (text "")
        , Maybe.map (\url -> Html.a [ A.href url, A.target "_blank", A.rel "noopener noreferrer" ] [ text "Open original PR ↗" ])
            (Maybe.andThen
                (\url ->
                    if String.startsWith "https://" url || String.startsWith "http://" url then
                        Just url

                    else
                        Nothing
                )
                pr.url
            )
            |> Maybe.withDefault (text "")
        ]
    , scoreCards "This PR" pr (Stats.points pr) "Novelty buckets" pr.adjustedAddedPoints
    , if Maybe.map .status pr.weighted == Just "partial" then
        div [ A.class "banner" ] [ text "Partial diff: these points may understate the change." ]

      else
        text ""
    , scoreComposition (Data.breakdownOf pr) pr.adjustedAddedPoints
    , case pr.lines of
        Just totals ->
            Ui.card 12
                "Added lines by file type"
                "Raw lines, before scoring"
                [ Chart.composition "ct"
                    [ Stats.Segment "production" "Production" (toFloat totals.productionAdded)
                    , Stats.Segment "test" "Test" (toFloat totals.testAdded)
                    ]
                ]

        Nothing ->
            text ""
    ]


fileOverview : Data.FileChange -> Maybe ( WeightedLocBreakdown, Data.AddedPoints ) -> Html msg
fileOverview file score =
    let
        recorded =
            case file.breakdown of
                Just original ->
                    Just original.addedPoints

                Nothing ->
                    file.points

        adjusted =
            Maybe.map Tuple.second score
    in
    Html.section [ A.class "file-overview", A.attribute "aria-label" "File overview" ]
        [ Html.h4 [] [ text "File overview" ]
        , scoreCards "This file" file recorded "Scanned score for this file" adjusted
        , if recorded == Nothing then
            Html.p [ A.class "muted" ] [ text "No file-level score was recorded for this file." ]

          else
            text ""
        , scoreComposition (Maybe.map Tuple.first score) adjusted
        ]


scoreCards : String -> { a | added : Int, removed : Int } -> Maybe Float -> String -> Maybe Data.AddedPoints -> Html msg
scoreCards scope counts points pointsLabel adjusted =
    Ui.kpis
        ([ Ui.metric "Lines added" (F.int counts.added) scope Nothing
         , Ui.metric "Lines removed" (F.int counts.removed) scope Nothing
         , Ui.metric "Added points" (Maybe.map (F.decimal 1) points |> Maybe.withDefault "—") pointsLabel Nothing
         ]
            ++ (case adjusted of
                    Just split ->
                        [ Ui.metric "Adjusted added points" (F.decimal 1 (Data.addedPointsTotal split)) "What-if total" Nothing ]

                    Nothing ->
                        []
               )
        )


scoreComposition : Maybe WeightedLocBreakdown -> Maybe Data.AddedPoints -> Html msg
scoreComposition breakdown adjusted =
    div []
        [ Maybe.map (\value -> Chart.composition "nv" (Stats.noveltyBreakdowns [ value ])) breakdown
            |> Maybe.withDefault (text "")
        , Maybe.map Ui.addedPointsCards adjusted |> Maybe.withDefault (text "")
        ]
