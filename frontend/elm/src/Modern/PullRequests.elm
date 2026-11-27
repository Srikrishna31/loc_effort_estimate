module Modern.PullRequests exposing (Columns(..), Order(..), drawer, view)

import Html exposing (Html, button, div, span, text)
import Html.Attributes as A
import Html.Events exposing (onClick, onInput)
import Modern.Chart as Chart
import Modern.Data as Data exposing (Pr, PrState(..))
import Modern.Format as F
import Modern.Route as R exposing (PrQuery, PrTab(..))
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
        tabState tab =
            case tab of
                MergedTab ->
                    Merged

                ClosedTab ->
                    Closed

                OpenTab ->
                    Open

        refined =
            List.filter (\p -> Maybe.withDefault True (Maybe.map ((==) p.user) query.user) && Maybe.withDefault True (Maybe.map ((==) (Data.scopeMonth p)) query.month)) prs

        inTab tab =
            Stats.ofState (tabState tab) refined

        matches p =
            String.contains (String.toLower ui.search) (String.toLower (String.join " " [ p.title, p.user, p.repo, "#" ++ String.fromInt p.id ]))

        rows =
            inTab query.tab |> List.filter matches |> sort ui.order

        columns =
            if query.tab == OpenTab && ui.columns == Weighted then
                Summary

            else
                ui.columns

        tabs =
            List.map (\t -> button [ A.attribute "aria-selected" (bool (t == query.tab)), onClick (ui.navigate { query | tab = t }) ] [ text (Data.prStateLabel (tabState t)), span [ A.class "badge" ] [ text (F.int (List.length (inTab t))) ] ]) [ MergedTab, ClosedTab, OpenTab ]

        chip label msg =
            button [ A.class "chip active", onClick msg ] [ text (label ++ " ×") ]

        choices =
            if query.tab == OpenTab then
                [ ( Summary, "Summary" ), ( LineTypes, "Line types" ) ]

            else
                [ ( Summary, "Summary" ), ( LineTypes, "Line types" ), ( Weighted, "Weighted" ) ]

        labels =
            case columns of
                Summary ->
                    [ "Date", "Added", "Removed", "Net" ]

                LineTypes ->
                    [ "Production +", "Test +", "New files +", "Modified files +" ]

                Weighted ->
                    [ "Added points", "Removed points", "Score status" ]

        cells p =
            case columns of
                Summary ->
                    List.map text [ F.date (Maybe.withDefault p.created p.completed), F.int p.added, F.int p.removed, F.signed (p.added - p.removed) ]

                LineTypes ->
                    List.map (\f -> text (Maybe.map (f >> F.int) p.lines |> Maybe.withDefault "—")) [ .productionAdded, .testAdded, .newFilesAdded, .modifiedAdded ]

                Weighted ->
                    List.map text [ Maybe.map (F.decimal 1) (Stats.points p) |> Maybe.withDefault "—", p.weighted |> Maybe.andThen .pointsRemoved |> Maybe.map (F.decimal 1) |> Maybe.withDefault "—", Maybe.map .status p.weighted |> Maybe.withDefault "Not scored" ]

        row p =
            Ui.action ("#" ++ String.fromInt p.id ++ " " ++ p.title) (ui.inspect p) :: text p.repo :: text p.user :: cells p
    in
    div []
        [ Ui.heading "Pull requests" "One row per PR. Open a title for file-level evidence."
        , div [ A.class "card flush" ]
            [ div [ A.class "tabs" ] tabs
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


drawer : Pr -> String -> (String -> msg) -> List (Html msg)
drawer pr search change =
    let
        files =
            pr.files |> List.filter (\f -> String.contains (String.toLower search) (String.toLower f.path)) |> List.sortBy (\f -> negate (f.added + f.removed))
    in
    [ div [ A.class "meta" ]
        [ span [ A.class ("pill " ++ Data.prStateLabel pr.state) ] [ text (Data.prStateLabel pr.state) ]
        , text (String.join " · " [ pr.repo ++ " #" ++ String.fromInt pr.id, pr.user, "Opened " ++ F.date pr.created ])
        , Maybe.map (\url -> Html.a [ A.href url, A.target "_blank", A.rel "noopener noreferrer" ] [ text "Open original PR ↗" ]) pr.url |> Maybe.withDefault (text "")
        ]
    , Ui.kpis [ Ui.metric "Lines added" (F.int pr.added) "This PR" Nothing, Ui.metric "Lines removed" (F.int pr.removed) "This PR" Nothing, Ui.metric "Added points" (Maybe.map (F.decimal 1) (Stats.points pr) |> Maybe.withDefault "—") "Effort proxy" Nothing ]
    , if Maybe.map .status pr.weighted == Just "partial" then
        div [ A.class "banner" ] [ text "Partial diff: these points may understate the change." ]

      else
        text ""
    , if Data.breakdownOf pr /= Nothing then
        Chart.composition "nv" (Stats.noveltySegments [ pr ])

      else
        text ""
    , Html.section []
        [ Html.h3 [] [ text ("Files · " ++ String.fromInt (List.length pr.files)) ]
        , if List.isEmpty pr.files then
            text "No file rows supplied. Generate with --file-details for file-level changes."

          else
            div [] [ Ui.searchField "drawer-search" "Filter file paths" search change, Ui.listTable [ "Path", "Status", "Added", "Removed" ] (List.map (\f -> List.map text [ f.path, f.status, F.int f.added, F.int f.removed ]) files) ]
        ]
    ]
