module Modern.Activity exposing (Heat(..), Navigation, PeopleOrder(..), overview, people, person)

import Html exposing (Html, div, text)
import Html.Attributes as A
import Html.Events
import Modern.Chart as Chart
import Modern.Data as Data exposing (PrState(..), Report)
import Modern.Format as F
import Modern.Route exposing (PrQuery, PrTab(..))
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


type alias Navigation msg =
    { people : msg
    , person : String -> msg
    , pullRequests : Maybe (PrQuery -> msg)
    , openBoard : Maybe String
    , includesOpen : Bool
    , effort : Maybe msg
    , modules : Maybe msg
    , prLink : Data.Pr -> Html msg
    }


prQuery : PrTab -> PrQuery
prQuery tab =
    { tab = tab, user = Nothing, month = Nothing }


personList : Filters -> Report -> List Stats.PersonStats
personList filters report =
    Set.toList filters.users |> List.map (Stats.personStats filters report report.prs) |> List.sortBy (negate << .added)


monthly : Maybe (PrQuery -> msg) -> Maybe String -> List String -> List ( String, String, List Int ) -> Html msg
monthly pullRequests personName months series =
    case pullRequests of
        Just go ->
            Chart.monthly months series (\m -> go { tab = MergedTab, user = personName, month = Just m })

        Nothing ->
            Chart.monthlySummary months series


flow : Maybe (PrQuery -> msg) -> Maybe String -> Stats.Monthly -> Html msg
flow pullRequests personName series =
    monthly pullRequests
        personName
        series.months
        [ ( "Opened", "var(--opened)", series.opened ), ( "Merged", "var(--merged)", series.merged ), ( "Closed", "var(--closed)", series.closed ) ]


overview : Navigation msg -> Filters -> Report -> Html msg
overview nav filters report =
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

        prTile : String -> String -> String -> PrTab -> Html msg
        prTile title value note tab =
            Ui.metric title value note (Maybe.map (\go -> go (prQuery tab)) nav.pullRequests)

        peopleTile : String -> String -> String -> Html msg
        peopleTile title value note =
            Ui.metric title value note (Just nav.people)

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
            [ prTile "Merged PRs" (F.int (List.length merged)) "Delivered in period" MergedTab
            , peopleTile "Lines added" (F.int a) (F.int r ++ " removed")
            , peopleTile "Net change" (F.signed (a - r)) "Added minus removed"
            , prTile "Merge rate" (portion (Stats.share (List.length merged) (List.length merged + List.length closed))) "Of completed PRs" ClosedTab
            , prTile "Median cycle" (List.filterMap Stats.cycleDays merged |> Stats.median |> Maybe.map F.days |> Maybe.withDefault "—") "Creation to merge" MergedTab
            , peopleTile "Test share" (portion (Stats.testShare merged)) "Of added lines"
            , peopleTile "Contributors" (F.int (List.length (List.filter (not << List.isEmpty << .merged) team))) "With delivered work"
            , case nav.openBoard of
                Just href ->
                    Ui.metricLink "Open PRs"
                        (if nav.includesOpen then
                            F.int (List.length open)

                         else
                            "Not scanned"
                        )
                        "Open the Board →"
                        href

                Nothing ->
                    prTile "Open PRs" (F.int (List.length open)) "Still in progress" OpenTab
            ]
        , Ui.grid
            ([ Ui.card 8 "PR flow by month" (drillDescription nav.pullRequests "Opened by creation date; merged and closed by completion date.") [ flow nav.pullRequests Nothing series ]
             , Ui.card 4
                "In this period"
                "From the selected PRs"
                [ Html.p [] [ text insight ]
                , Html.p [] [ text (F.int (List.length closed) ++ " closed without merging.") ]
                , Maybe.map (\go -> Ui.action "Explore pull requests →" (go (prQuery MergedTab))) nav.pullRequests |> Maybe.withDefault (text "")
                ]
             , Ui.card 6 "Delivered lines by person" "Removed ← shared zero → Added" [ Chart.changes (List.map (\s -> { label = s.user, added = s.added, removed = s.removed, select = Just (nav.person s.user) }) team) ]
             , Ui.card 6 "Effort mix" "Share of added points by kind of change, not time spent" [ Chart.composition "nv" (Stats.noveltySegments merged), Maybe.map (Ui.action "Explore effort →") nav.effort |> Maybe.withDefault (text "") ]
             ]
                ++ (case nav.modules of
                        Just modules ->
                            [ Ui.card 6
                                "Top modules"
                                "Lines added by merged PRs · full report, independent of filters"
                                [ Chart.bars "var(--added)" (report.modules |> List.filter (not << .noActivity) |> List.sortBy (negate << .added << .delivered) |> List.take 5 |> List.map (\m -> ( m.name, m.delivered.added, Just modules ))) ]
                            ]

                        Nothing ->
                            []
                   )
                ++ (if nav.includesOpen then
                        [ Ui.card 6
                            "Oldest open work"
                            "Age as of the latest activity in this report"
                            [ Ui.listTable [ "PR", "Age" ] (open |> List.sortBy .created |> List.take 5 |> List.map (\p -> [ nav.prLink p, text (Stats.ageDays report.asOf p |> Maybe.map F.days |> Maybe.withDefault "—") ])) ]
                        ]

                    else
                        []
                   )
            )
        ]


drillDescription : Maybe (PrQuery -> msg) -> String -> String
drillDescription pullRequests description =
    case pullRequests of
        Just _ ->
            description ++ " Select a month for its merged PRs."

        Nothing ->
            description


people : Navigation msg -> Heat -> (Heat -> msg) -> PeopleOrder -> (PeopleOrder -> msg) -> Filters -> Report -> Html msg
people nav metric setMetric order setOrder filters report =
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
            [ Ui.action s.user (nav.person s.user), cell (List.length s.merged), cell (List.length s.closed), cell (List.length s.open), cell s.added, cell s.removed, text (F.signed (s.added - s.removed)), text (Maybe.map F.days s.cycle |> Maybe.withDefault "—"), Chart.spark "var(--added)" s.monthly.added ]

        peak : Int
        peak =
            team |> List.concatMap (.monthly >> values) |> List.maximum |> Maybe.withDefault 1 |> max 1

        heat : Stats.PersonStats -> List (Html msg)
        heat s =
            Ui.action s.user (nav.person s.user)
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

                            action : Maybe msg
                            action =
                                if metric == Openings then
                                    Nothing

                                else
                                    Maybe.map (\go -> go { tab = MergedTab, user = Just s.user, month = Just month }) nav.pullRequests
                        in
                        case action of
                            Just msg ->
                                Html.button (A.attribute "aria-label" label :: Html.Events.onClick msg :: attrs) [ cell n ]

                            Nothing ->
                                Html.span (A.class "static-heat" :: attrs) [ cell n ]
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
                    case nav.pullRequests of
                        Just _ ->
                            "Select a cell to inspect the merged PRs behind it."

                        Nothing ->
                            "Merged PRs, by completion month."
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


person : Navigation msg -> Filters -> Report -> String -> Html msg
person nav filters report user =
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
            [ Ui.card 6 "Monthly PR flow" (drillDescription nav.pullRequests "PR activity by month.") [ flow nav.pullRequests (Just user) s.monthly ]
            , Ui.card 6 "Monthly line changes" "Lines from merged PRs" [ monthly nav.pullRequests (Just user) s.monthly.months [ ( "Added", "var(--added)", s.monthly.added ), ( "Removed", "var(--removed)", s.monthly.removed ) ] ]
            , Ui.card 6
                "Delivered line mix"
                "Production vs test lines, before weighting"
                [ Chart.composition "ct" (List.map (\( key, label, f ) -> Stats.Segment key label (toFloat (Stats.sumLines f s.merged))) [ ( "production", "Production", .productionAdded ), ( "test", "Test", .testAdded ) ]) ]
            , Ui.card 6 "Weighted effort mix" "Merged PRs only" [ Chart.composition "nv" (Stats.noveltySegments s.merged) ]
            , Ui.card 12 "Pull requests" "PRs in the selected period." [ Ui.listTable [ "Pull request", "State", "Added", "Removed" ] (List.map (\p -> [ nav.prLink p, text (Data.prStateLabel p.state), text (F.int p.added), text (F.int p.removed) ]) s.all) ]
            ]
        ]
