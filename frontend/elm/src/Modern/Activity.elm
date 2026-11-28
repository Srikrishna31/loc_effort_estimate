module Modern.Activity exposing (Heat(..), PeopleOrder(..), overview, people, person)

import Html exposing (Html, div, text)
import Html.Attributes as A
import Html.Events
import Modern.Chart as Chart
import Modern.Data as Data exposing (PrState(..), Report)
import Modern.Format as F
import Modern.Route as R exposing (PrTab(..), Route(..))
import Modern.Stats as Stats exposing (Filters)
import Modern.Ui as Ui
import Set


type Heat
    = Merges
    | Lines
    | Openings


type PeopleOrder
    = Added
    | Name
    | Count
    | Cycle


personList : Filters -> Report -> List Stats.PersonStats
personList filters report =
    Set.toList filters.users |> List.map (Stats.personStats filters report report.prs) |> List.sortBy (negate << .added)


flow : (Route -> msg) -> Maybe String -> Stats.Monthly -> Html msg
flow go personName series =
    Chart.monthly series.months
        [ ( "Opened", "var(--opened)", series.opened ), ( "Merged", "var(--merged)", series.merged ), ( "Closed", "var(--closed)", series.closed ) ]
        (\m -> go (PullRequests { tab = MergedTab, user = personName, month = Just m }))


overview : (Route -> msg) -> (Data.Pr -> msg) -> Filters -> Report -> Html msg
overview go inspect filters report =
    let
        scoped : List Data.Pr
        scoped =
            Stats.scoped filters report.prs

        merged : List Data.Pr
        merged =
            Stats.ofState Merged scoped

        closed : List Data.Pr
        closed =
            Stats.ofState Closed scoped

        open : List Data.Pr
        open =
            Stats.ofState Open scoped

        a : Int
        a =
            Stats.sumBy .added merged

        r : Int
        r =
            Stats.sumBy .removed merged

        team : List Stats.PersonStats
        team =
            personList filters report

        series : Stats.Monthly
        series =
            Stats.monthly (Stats.monthsIn filters report) (List.filter (\p -> Set.member p.user filters.users) report.prs)

        tile : String -> String -> String -> Route -> Html msg
        tile title value note dest =
            Ui.metric title value note (Just (go dest))

        portion : Maybe Float -> String
        portion =
            Maybe.map F.pct >> Maybe.withDefault "—"

        insight : String
        insight =
            case List.head team of
                Just first ->
                    if a > 0 then
                        first.user ++ " accounts for " ++ portion (Stats.share first.added a) ++ " of lines added by merged PRs."

                    else
                        "No delivered lines in this selection."

                Nothing ->
                    "No contributors in this selection."
    in
    div []
        [ Ui.heading "Overview" "Delivery and work in progress for the selected people and period."
        , Ui.kpis
            [ tile "Merged PRs" (F.int (List.length merged)) "Delivered in period" (R.prs MergedTab)
            , tile "Lines added" (F.int a) (F.int r ++ " removed") People
            , tile "Net change" (F.signed (a - r)) "Added minus removed" People
            , tile "Merge rate" (portion (Stats.share (List.length merged) (List.length merged + List.length closed))) "Of completed PRs" (R.prs ClosedTab)
            , tile "Median cycle" (List.filterMap Stats.cycleDays merged |> Stats.median |> Maybe.map F.days |> Maybe.withDefault "—") "Creation to merge" (R.prs MergedTab)
            , tile "Test share" (portion (Stats.testShare merged)) "Of added lines" People
            , tile "Contributors" (F.int (List.length (List.filter (not << List.isEmpty << .merged) team))) "With delivered work" People
            , tile "Open PRs" (F.int (List.length open)) "Still in progress" (R.prs OpenTab)
            ]
        , Ui.grid
            [ Ui.card 8 "PR flow by month" "Opened by creation date; merged and closed by completion date. Select a month for its merged PRs." [ flow go Nothing series ]
            , Ui.card 4
                "In this period"
                "From the selected PRs"
                [ Html.p [] [ text insight ]
                , Html.p [] [ text (F.int (List.length closed) ++ " closed without merging.") ]
                , Ui.action "Explore pull requests →" (go (R.prs MergedTab))
                ]
            , Ui.card 6 "Delivered lines by person" "Removed ← shared zero → Added" [ Chart.changes (List.map (\s -> { label = s.user, added = s.added, removed = s.removed, select = Just (go (Person s.user)) }) team) ]
            , Ui.card 6 "Effort mix" "Share of added points by kind of change, not time spent" [ Chart.composition "nv" (Stats.noveltySegments merged), Ui.action "Explore effort →" (go Effort) ]
            , Ui.card 6
                "Top modules"
                "Lines added by merged PRs · full report, independent of filters"
                [ Chart.bars "var(--added)" (report.modules |> List.filter (not << .noActivity) |> List.sortBy (negate << .added << .delivered) |> List.take 5 |> List.map (\m -> ( m.name, m.delivered.added, Just (go Modules) ))) ]
            , Ui.card 6
                "Oldest open work"
                "Age as of the latest activity in this report"
                [ Ui.listTable [ "PR", "Age" ] (open |> List.sortBy .created |> List.take 5 |> List.map (\p -> [ Ui.action ("#" ++ String.fromInt p.id ++ " " ++ p.title) (inspect p), text (Stats.ageDays report.asOf p |> Maybe.map F.days |> Maybe.withDefault "—") ])) ]
            ]
        ]


people : (Route -> msg) -> Heat -> (Heat -> msg) -> PeopleOrder -> (PeopleOrder -> msg) -> Filters -> Report -> Html msg
people go metric setMetric order setOrder filters report =
    let
        team : List Stats.PersonStats
        team =
            personList filters report
                |> (case order of
                        Added ->
                            identity

                        Name ->
                            List.sortBy .user

                        Count ->
                            List.sortBy (negate << List.length << .merged)

                        Cycle ->
                            List.sortBy (.cycle >> Maybe.withDefault -1 >> negate)
                   )

        values : Stats.Monthly -> List Int
        values series =
            case metric of
                Merges ->
                    series.merged

                Lines ->
                    series.added

                Openings ->
                    series.opened

        metricName : String
        metricName =
            case metric of
                Merges ->
                    "Merged PRs"

                Lines ->
                    "Lines added"

                Openings ->
                    "Opened PRs"

        cell : Int -> Html msg
        cell v =
            text (F.int v)

        row : Stats.PersonStats -> List (Html msg)
        row s =
            [ Ui.action s.user (go (Person s.user)), cell (List.length s.merged), cell (List.length s.closed), cell (List.length s.open), cell s.added, cell s.removed, text (F.signed (s.added - s.removed)), text (Maybe.map F.days s.cycle |> Maybe.withDefault "—"), Chart.spark "var(--added)" s.monthly.added ]

        peak : Int
        peak =
            team |> List.concatMap (.monthly >> values) |> List.maximum |> Maybe.withDefault 1 |> max 1

        heat : Stats.PersonStats -> List (Html msg)
        heat s =
            Ui.action s.user (go (Person s.user))
                :: List.map2
                    (\month n ->
                        let
                            level : String
                            level =
                                String.fromInt (ceiling (5 * toFloat n / toFloat peak))

                            label : String
                            label =
                                s.user ++ " · " ++ F.monthLong month ++ " · " ++ F.int n ++ " " ++ metricName

                            attrs : List (Html.Attribute msg)
                            attrs =
                                [ A.class "heat-cell"
                                , A.attribute "data-level" level
                                , A.style "background" ("var(--heat-" ++ level ++ ")")
                                , A.title label
                                ]
                        in
                        if metric == Openings then
                            Html.span (A.class "static-heat" :: attrs) [ cell n ]

                        else
                            Html.button
                                (A.attribute "aria-label" label
                                    :: Html.Events.onClick (go (PullRequests { tab = MergedTab, user = Just s.user, month = Just month }))
                                    :: attrs
                                )
                                [ cell n ]
                    )
                    s.monthly.months
                    (values s.monthly)
    in
    div []
        [ Ui.heading "People" "Choose a contributor to see their activity and pull requests."
        , Ui.grid
            [ Ui.card 12
                "Team summary"
                "Monthly trend shows lines added by merged PRs"
                [ Html.label []
                    [ text "Sort by "
                    , Html.select
                        [ Html.Events.onInput
                            (\s ->
                                setOrder
                                    (case s of
                                        "Name" ->
                                            Name

                                        "Merged PRs" ->
                                            Count

                                        "Cycle" ->
                                            Cycle

                                        _ ->
                                            Added
                                    )
                            )
                        ]
                        (List.map (\( key, label ) -> Html.option [ A.value label, A.selected (key == order) ] [ text label ]) [ ( Added, "Lines added" ), ( Name, "Name" ), ( Count, "Merged PRs" ), ( Cycle, "Cycle" ) ])
                    ]
                , Ui.listTable [ "Contributor", "Merged", "Closed", "Open", "Added", "Removed", "Net", "Median cycle", "Trend" ] (List.map row team)
                ]
            , Ui.card 12
                "Activity heatmap"
                (if metric == Openings then
                    "All states, by creation month."

                 else
                    "Select a cell to inspect the merged PRs behind it."
                )
                [ div [ A.class "seg" ]
                    (List.map
                        (\( key, label ) ->
                            Html.button
                                [ Html.Events.onClick (setMetric key)
                                , A.attribute "aria-pressed"
                                    (if key == metric then
                                        "true"

                                     else
                                        "false"
                                    )
                                ]
                                [ text label ]
                        )
                        [ ( Merges, "Merged PRs" ), ( Lines, "Lines added" ), ( Openings, "Opened PRs" ) ]
                    )
                , Ui.listTable ("Contributor" :: List.map F.monthLong (Stats.monthsIn filters report)) (List.map heat team)
                ]
            ]
        ]


person : (Route -> msg) -> (Data.Pr -> msg) -> Filters -> Report -> String -> Html msg
person go inspect filters report user =
    let
        s : Stats.PersonStats
        s =
            Stats.personStats filters report report.prs user

        metric : String -> String -> String -> Html msg
        metric l v foot =
            Ui.metric l v foot Nothing
    in
    div []
        [ Ui.heading user "Contributor detail · merged work in the selected period"
        , Ui.kpis [ metric "Merged PRs" (F.int (List.length s.merged)) "Delivered", metric "Lines added" (F.int s.added) "Merged PRs", metric "Lines removed" (F.int s.removed) "Merged PRs", metric "Test share" (Maybe.map F.pct s.testShare |> Maybe.withDefault "—") "Of added lines" ]
        , Ui.grid
            [ Ui.card 6 "Monthly PR flow" "Choose a month to inspect merged PRs." [ flow go (Just user) s.monthly ]
            , Ui.card 6 "Monthly line changes" "Lines from merged PRs" [ Chart.monthly s.monthly.months [ ( "Added", "var(--added)", s.monthly.added ), ( "Removed", "var(--removed)", s.monthly.removed ) ] (\m -> go (PullRequests { tab = MergedTab, user = Just user, month = Just m })) ]
            , Ui.card 6
                "Delivered line mix"
                "Production vs test lines, before weighting"
                [ Chart.composition "ct" (List.map (\( key, label, f ) -> Stats.Segment key label (toFloat (Stats.sumLines f s.merged))) [ ( "production", "Production", .productionAdded ), ( "test", "Test", .testAdded ) ]) ]
            , Ui.card 6 "Weighted effort mix" "Merged PRs only" [ Chart.composition "nv" (Stats.noveltySegments s.merged) ]
            , Ui.card 12 "Pull requests" "Select a PR to inspect its files." [ Ui.listTable [ "Pull request", "State", "Added", "Removed" ] (List.map (\p -> [ Ui.action ("#" ++ String.fromInt p.id ++ " " ++ p.title) (inspect p), text (Data.prStateLabel p.state), text (F.int p.added), text (F.int p.removed) ]) s.all) ]
            ]
        ]
