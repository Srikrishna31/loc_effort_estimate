module Modern.Reference exposing (churn, glossary, modules)

import Coefficients
import Html exposing (Html, div, text)
import Html.Attributes as A
import Legend
import Model exposing (EffortWeights)
import Modern.Chart as Chart
import Modern.Data as Data
import Modern.Format as F
import Modern.PageData exposing (PageData)
import Modern.Stats as Stats
import Modern.Ui as Ui
import Set


modules : Data.Report -> Html msg
modules report =
    let
        ranked : List Data.ModuleSummary
        ranked =
            report.modules |> List.filter (not << .noActivity) |> List.sortBy (negate << .added << .delivered)

        names : List String
        names =
            List.filter .noActivity report.modules |> List.map .name

        row : Data.ModuleSummary -> List (Html msg)
        row m =
            List.map text [ m.name, F.int m.delivered.prs, F.int m.delivered.files, F.int m.delivered.added, F.int m.delivered.removed, F.signed m.delivered.net, F.int m.closed.prs ]
    in
    div []
        [ Ui.heading "Modules" "Full-report totals. These figures are aggregated at scan time and do not change with person or period filters. One PR can touch several modules."
        , Ui.grid
            [ Ui.card 6 "Delivered lines" "Added by merged PRs" [ Chart.bars "var(--added)" (List.map (\m -> ( m.name, m.delivered.added, Nothing )) ranked) ]
            , Ui.card 6 "Changes that did not land" "Lines added on closed PRs" [ Chart.bars "var(--closed)" (List.map (\m -> ( m.name, m.closed.added, Nothing )) (List.sortBy (negate << .added << .closed) ranked)) ]
            , Ui.card 12
                "Module detail"
                (if List.isEmpty names then
                    ""

                 else
                    "No activity: " ++ String.join ", " names
                )
                [ Ui.listTable [ "Module", "Merged PRs", "Changed files", "Added", "Removed", "Net", "Closed PRs" ] (List.map row ranked) ]
            ]
        ]


churn : (Data.ChurnFile -> Html msg) -> (List Data.ChurnFile -> Html msg) -> Stats.Filters -> Data.Report -> Html msg
churn chartButton chartPanel filters report =
    let
        keys : Set.Set ( String, Int )
        keys =
            Stats.scoped filters report.prs |> List.map (\p -> ( p.repo, p.id )) |> Set.fromList

        ranked : List Data.ChurnFile
        ranked =
            report.churn |> List.filter (\c -> not (Stats.filtersActive report filters) || Maybe.withDefault False (Maybe.map (\id -> Set.member ( c.repo, id ) keys) c.prId)) |> List.sortBy (.churnPct >> Maybe.withDefault -1 >> negate)

        row : Data.ChurnFile -> List (Html msg)
        row c =
            List.map text [ c.path, c.repo, Maybe.map String.fromInt c.prId |> Maybe.withDefault "—", c.user, Maybe.map (\p -> F.decimal 1 p ++ "%") c.churnPct |> Maybe.withDefault "N/A", Maybe.map F.int c.prePrLines |> Maybe.withDefault "N/A", F.int c.added, F.int c.removed ]
                ++ (if hasScores then [ chartButton c ] else [])

        hasScores =
            List.any (\c -> c.breakdown /= Nothing) ranked
    in
    div []
        [ Ui.heading "High-churn files" "Changed lines relative to file size before the PR. N/A means no usable baseline."
        , Ui.card 12 "Files by churn" "Highest churn first"
            [ chartPanel ranked
            , Ui.listTable
                ([ "File", "Repository", "PR", "Contributor", "Churn", "Pre-PR lines", "Added", "Removed" ]
                    ++ (if hasScores then [ "Score breakdown" ] else [])
                )
                (List.map row ranked)
            ]
        ]


glossary : String -> (String -> msg) -> PageData -> Html msg
glossary query change data =
    let
        l : Legend.Legends
        l =
            data.legends

        groups : List ( String, List Legend.Column )
        groups =
            [ ( "Pull requests", l.reportAndOpenPrs ), ( "Delivered work", l.delivered ), ( "Velocity", l.locVelocity ), ( "Modules", l.module_ ), ( "Churn", l.churn ), ( "Weighted change", l.weightedBreakdown ), ( "Method notes", List.map (Tuple.pair "Scoring") (data.notices.weightedLoc ++ data.notices.weightedBreakdownOrientation) ) ]

        group : ( String, List Legend.Column ) -> Maybe (Html msg)
        group ( name, entries ) =
            let
                matches : List Legend.Column
                matches =
                    List.filter (\( label, definition ) -> String.contains (String.toLower query) (String.toLower (name ++ " " ++ label ++ " " ++ definition))) entries

                term : Legend.Column -> List (Html msg)
                term ( label, meaning ) =
                    [ Html.dt [] [ text label ], Html.dd [] [ text meaning ] ]
            in
            if List.isEmpty matches then
                Nothing

            else
                Just (Ui.card 12 name "" [ Html.dl [ A.class "gloss" ] (List.concatMap term matches) ])
    in
    div []
        [ Ui.heading "Glossary" "Definitions and scoring notes from the generated report."
        , Ui.search "Find a definition" query change
        , Ui.grid (List.filterMap group groups)
        , if query == "" then
            let
                w : EffortWeights
                w =
                    data.weights
            in
            Ui.card 12 "Report coefficients" "Original scan settings, before local adjustments." [ Coefficients.view w.buckets w.complexity w.content w.traceability.traceabilityWeight w ]

          else
            text ""
        ]
