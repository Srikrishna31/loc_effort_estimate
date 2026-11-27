module Modern.Activity exposing (overview, people, person)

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


personList : Filters -> Report -> List Stats.PersonStats
personList filters report =
    Set.toList filters.users |> List.map (Stats.personStats filters report report.prs) |> List.sortBy (negate << .added)


flow : (Route -> msg) -> Maybe String -> Stats.Monthly -> Html msg
flow go personName series =
    Chart.monthly series.months
        [ ( "Opened", "var(--opened)", series.opened ), ( "Merged", "var(--merged)", series.merged ), ( "Closed", "var(--closed)", series.closed ) ]
        (\m -> go (PullRequests { tab = MergedTab, user = personName, month = Just m }))


overview : (Route -> msg) -> Filters -> Report -> Html msg
overview go filters report =
    let
        scoped =
            Stats.scoped filters report.prs

        merged =
            Stats.ofState Merged scoped

        closed =
            Stats.ofState Closed scoped

        open =
            Stats.ofState Open scoped

        a =
            Stats.sumBy .added merged

        r =
            Stats.sumBy .removed merged

        team =
            personList filters report

        series =
            Stats.monthly (Stats.monthsIn filters report) (List.filter (\p -> Set.member p.user filters.users) report.prs)

        tile title value note dest =
            Ui.metric title value note (Just (go dest))

        portion =
            Maybe.map F.pct >> Maybe.withDefault "—"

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
            , Ui.card 6 "Delivered lines by person" "Lines added by merged PRs" [ Chart.bars "var(--added)" (List.map (\s -> ( s.user, s.added, Just (go (Person s.user)) )) team) ]
            , Ui.card 6 "Effort mix" "Share of added points by kind of change, not time spent" [ Chart.composition "nv" (Stats.noveltySegments merged), Ui.action "Explore effort →" (go Effort) ]
            ]
        ]


people : (Route -> msg) -> Filters -> Report -> Html msg
people go filters report =
    let
        team =
            personList filters report

        cell v =
            text (F.int v)

        row s =
            [ Ui.action s.user (go (Person s.user)), cell (List.length s.merged), cell (List.length s.closed), cell (List.length s.open), cell s.added, cell s.removed, text (F.signed (s.added - s.removed)), text (Maybe.map F.days s.cycle |> Maybe.withDefault "—") ]

        peak =
            team |> List.concatMap (.monthly >> .merged) |> List.maximum |> Maybe.withDefault 1 |> max 1

        heat s =
            Ui.action s.user (go (Person s.user))
                :: List.map2
                    (\month n ->
                        Html.button
                            [ A.class "heat-cell"
                            , A.style "background" ("var(--heat-" ++ String.fromInt (ceiling (5 * toFloat n / toFloat peak)) ++ ")")
                            , A.title (s.user ++ " · " ++ F.monthLong month ++ " · " ++ F.int n ++ " merged")
                            , Html.Events.onClick (go (PullRequests { tab = MergedTab, user = Just s.user, month = Just month }))
                            ]
                            [ cell n ]
                    )
                    s.monthly.months
                    s.monthly.merged
    in
    div []
        [ Ui.heading "People" "Choose a contributor to see their activity and pull requests."
        , Ui.grid
            [ Ui.card 12
                "Team summary"
                "Ranked by lines added to merged PRs"
                [ Ui.listTable [ "Contributor", "Merged", "Closed", "Open", "Added", "Removed", "Net", "Median cycle" ] (List.map row team) ]
            , Ui.card 12
                "Activity heatmap"
                "Merged PRs per contributor and month. Select a cell to inspect its PRs."
                [ Ui.listTable ("Contributor" :: List.map F.monthLong (Stats.monthsIn filters report)) (List.map heat team) ]
            ]
        ]


person : (Route -> msg) -> (Data.Pr -> msg) -> Filters -> Report -> String -> Html msg
person go inspect filters report user =
    let
        s =
            Stats.personStats filters report report.prs user

        metric l v foot =
            Ui.metric l v foot Nothing
    in
    div []
        [ Ui.heading user "Contributor detail · merged work in the selected period"
        , Ui.kpis [ metric "Merged PRs" (F.int (List.length s.merged)) "Delivered", metric "Lines added" (F.int s.added) "Merged PRs", metric "Lines removed" (F.int s.removed) "Merged PRs", metric "Test share" (Maybe.map F.pct s.testShare |> Maybe.withDefault "—") "Of added lines" ]
        , Ui.grid
            [ Ui.card 6 "Monthly PR flow" "Choose a month to inspect merged PRs." [ flow go (Just user) s.monthly ]
            , Ui.card 6 "Monthly line changes" "Lines from merged PRs" [ Chart.monthly s.monthly.months [ ( "Added", "var(--added)", s.monthly.added ), ( "Removed", "var(--removed)", s.monthly.removed ) ] (\m -> go (PullRequests { tab = MergedTab, user = Just user, month = Just m })) ]
            , Ui.card 12 "Pull requests" "Select a PR to inspect its files." [ Ui.listTable [ "Pull request", "State", "Added", "Removed" ] (List.map (\p -> [ Ui.action ("#" ++ String.fromInt p.id ++ " " ++ p.title) (inspect p), text (Data.prStateLabel p.state), text (F.int p.added), text (F.int p.removed) ]) s.all) ]
            ]
        ]
