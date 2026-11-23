module MainTest exposing (suite)

{-| Phase 3 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): replaces the Phase 0
toolchain-proof smoke test now that `Main.elm` has real behavior --
`init`'s `DecodeError`/`Loaded` branching on `flags.rows`, and `view`'s own
branching on top of that (`Model.view`'s `DecodeError` fallback vs. a
`Loaded` report's mounted chart gallery, told apart here via
`Test.Html.Query`'s `tag "svg"` -- `Model.view` never renders one, both
`MonthlyTrends.view` and `WeightedBreakdown.view` always do once they have
data).

Phase 4 added `flags.section`, so this suite now also pins down the
multi-mount selection logic itself: a `monthly_trends` mount renders no
chart at all when given only weighted-breakdown data (and vice versa for a
`weighted_breakdown` mount given only monthly-trend data, for a
`delivered_charts` mount given only monthly-trend data, and for a
`loc_velocity` mount given only monthly-trend data) -- proving
`viewSection` actually dispatches on `section` rather than happening to
render _something_ regardless of which gallery was asked for.

`update`/`TrendMsg`/`WeightedBreakdownMsg` plumbing itself is a one-line
pass-through to each section's own `update`, with nothing `Main`-specific to
assert beyond what compiling it already proves, so it isn't separately
tested here.

Phase A of the entire-HTML-rewrite's post-stage-1 work added a ninth,
stateless mount, `coefficients` (`Coefficients.elm`) -- told apart here via
`tag "table"` instead of `tag "svg"`, and exercised against malformed
`flags.weights` the same way the very first two tests above exercise
malformed `flags.rows`.

-}

import Expect
import Main exposing (init, view)
import Model exposing (Model(..))
import Test exposing (Test, describe, test)
import Test.Html.Query as Query
import Test.Html.Selector exposing (class, tag, text)


monthlyTrendRowJson : String
monthlyTrendRowJson =
    """
    {
        "identity": {
            "row_type": "monthly_trend",
            "user": "",
            "repo": "",
            "pr_id": null,
            "title": null,
            "created_on": null,
            "merged_on": null,
            "pr_state": null,
            "pr_url": null,
            "prs": null
        },
        "counts": {
            "total": { "added": 0, "removed": 0, "net": 0, "total_change": 0 },
            "breakdown": null,
            "line_stats": null
        },
        "summary": null,
        "file": null,
        "module": null,
        "monthly_trend": { "month": "2026-08", "opened_prs": 3, "merged_prs": 2 },
        "loc_velocity": null,
        "churn": null,
        "weighted_loc": null
    }
    """


{-| A merged `Pr` row carrying a full `weighted_loc.breakdown` -- every
`WeightedLocBreakdown` field must be present (`weightedLocBreakdownDecoder`
has no per-field fallback), so every `raw_grid`-flattened field below is
just `0` (unused by `WeightedBreakdown.elm`, which never reads
`rawScoringGrid`); the rollup/novelty/artifact/moved-copied-lines fields
carry distinct nonzero values so a decode-shape mistake (wrong field
mapped to wrong chart) would show up as a wrong total, not just a missing
one.
-}
mergedBreakdownRowJson : String
mergedBreakdownRowJson =
    """
    {
        "identity": {
            "row_type": "pr",
            "user": "Alice",
            "repo": "eve",
            "pr_id": 101,
            "title": "Sample PR",
            "created_on": null,
            "merged_on": "2026-08-01",
            "pr_state": "merged",
            "pr_url": null,
            "prs": null
        },
        "counts": {
            "total": { "added": 50, "removed": 10, "net": 40, "total_change": 60 },
            "breakdown": null,
            "line_stats": null
        },
        "summary": null,
        "file": null,
        "module": null,
        "monthly_trend": null,
        "loc_velocity": null,
        "churn": null,
        "weighted_loc": {
            "status": "ok",
            "points_added": 10.0,
            "points_removed": 2.0,
            "breakdown": {
                "added_points": 10.0,
                "removed_points": 2.0,
                "formatting_points": 1.0,
                "low_points": 2.0,
                "medium_low_points": 3.0,
                "medium_high_points": 4.0,
                "high_points": 5.0,
                "move_points": 6.0,
                "copy_points": 0.0,
                "new_points": 7.0,
                "production_points": 8.0,
                "test_points": 1.0,
                "comment_points": 0.5,
                "doc_points": 0.3,
                "traceability_points": 0.2,
                "formatting_production": 0,
                "formatting_test": 0,
                "formatting_comment": 0,
                "formatting_doc": 0,
                "low_production": 0,
                "low_test": 0,
                "low_comment": 0,
                "low_doc": 0,
                "medium_low_production": 0,
                "medium_low_test": 0,
                "medium_low_comment": 0,
                "medium_low_doc": 0,
                "medium_high_production": 0,
                "medium_high_test": 0,
                "medium_high_comment": 0,
                "medium_high_doc": 0,
                "high_production": 0,
                "high_test": 0,
                "high_comment": 0,
                "high_doc": 0,
                "move_production": 0,
                "move_test": 0,
                "move_comment": 0,
                "move_doc": 0,
                "copy_production": 0,
                "copy_test": 0,
                "copy_comment": 0,
                "copy_doc": 0,
                "new_production": 0,
                "new_test": 0,
                "new_comment": 0,
                "new_doc": 0,
                "moved_lines": 10,
                "moved_lines_cross_pr": 4,
                "copied_lines": 0,
                "pr_touched_lines": 50
            }
        }
    }
    """


{-| One `RowType.Total` row carrying `summary`/`counts.breakdown`, the
shape `DeliveredCharts.elm`'s `toEntry` reads (mirrors
`shared::delivered_summary_rows`'s own per-user aggregation source) --
`user` is non-empty so `userEntries` keeps it (unlike a synthetic "GRAND
TOTAL", which never exists as a real row to begin with, this is a row
`toEntry` must accept).
-}
totalRowJson : String
totalRowJson =
    """
    {
        "identity": {
            "row_type": "total",
            "user": "Alice",
            "repo": "",
            "pr_id": null,
            "title": null,
            "created_on": null,
            "merged_on": null,
            "pr_state": null,
            "pr_url": null,
            "prs": null
        },
        "counts": {
            "total": { "added": 0, "removed": 0, "net": 0, "total_change": 0 },
            "breakdown": {
                "new": { "added": 30, "removed": 5 },
                "modified": { "added": 20, "removed": 5 },
                "test": { "added": 10, "removed": 2 },
                "production": { "added": 40, "removed": 8 }
            },
            "line_stats": null
        },
        "summary": {
            "delivered": { "prs": 5, "lines": { "added": 50, "removed": 10, "net": 40, "total_change": 60 } },
            "closed": { "prs": 1, "lines": { "added": 5, "removed": 1, "net": 4, "total_change": 6 } }
        },
        "file": null,
        "module": null,
        "monthly_trend": null,
        "loc_velocity": null,
        "churn": null,
        "weighted_loc": null
    }
    """


{-| A `RowType.Module` row with real activity (`no_activity: false`) --
the `module_summary_table` mount's analogue to `totalRowJson` above. Every
existing row fixture in this file leaves `"module": null`; this is the
first one that populates it, giving `ModuleSummaryTable.moduleRows`'s
`GT.Module` filter something real to match.
-}
moduleRowJson : String
moduleRowJson =
    """
    {
        "identity": {
            "row_type": "module",
            "user": "",
            "repo": "",
            "pr_id": null,
            "title": null,
            "created_on": null,
            "merged_on": null,
            "pr_state": null,
            "pr_url": null,
            "prs": null
        },
        "counts": {
            "total": { "added": 0, "removed": 0, "net": 0, "total_change": 0 },
            "breakdown": null,
            "line_stats": null
        },
        "summary": null,
        "file": null,
        "module": {
            "module": "Comms",
            "prs": 3,
            "file_count": 4,
            "delivered": { "prs": 2, "file_count": 3, "lines": { "added": 40, "removed": 5, "net": 35, "total_change": 45 } },
            "closed": { "prs": 1, "file_count": 0, "lines": { "added": 7, "removed": 1, "net": 6, "total_change": 8 } },
            "no_activity": false
        },
        "monthly_trend": null,
        "loc_velocity": null,
        "churn": null,
        "weighted_loc": null
    }
    """


{-| Two `RowType.LocVelocity` rows, same user, two distinct buckets --
`LocVelocity.view`'s own "needs at least two buckets" gate (mirrors
`render_velocity_charts_html`'s early return) requires at least this
much to render anything.
-}
locVelocityRowsJson : String
locVelocityRowsJson =
    """
    {
        "identity": {
            "row_type": "loc_velocity",
            "user": "Alice",
            "repo": "",
            "pr_id": null,
            "title": null,
            "created_on": null,
            "merged_on": null,
            "pr_state": null,
            "pr_url": null,
            "prs": null
        },
        "counts": {
            "total": { "added": 0, "removed": 0, "net": 0, "total_change": 0 },
            "breakdown": null,
            "line_stats": null
        },
        "summary": null,
        "file": null,
        "module": null,
        "monthly_trend": null,
        "loc_velocity": { "bucket": "2026-08", "lines_added": 120, "lines_removed": 10, "prs_opened": 3, "prs_merged": 2 },
        "churn": null,
        "weighted_loc": null
    },
    {
        "identity": {
            "row_type": "loc_velocity",
            "user": "Alice",
            "repo": "",
            "pr_id": null,
            "title": null,
            "created_on": null,
            "merged_on": null,
            "pr_state": null,
            "pr_url": null,
            "prs": null
        },
        "counts": {
            "total": { "added": 0, "removed": 0, "net": 0, "total_change": 0 },
            "breakdown": null,
            "line_stats": null
        },
        "summary": null,
        "file": null,
        "module": null,
        "monthly_trend": null,
        "loc_velocity": { "bucket": "2026-09", "lines_added": 75, "lines_removed": 8, "prs_opened": 2, "prs_merged": 2 },
        "churn": null,
        "weighted_loc": null
    }
    """


{-| One `RowType.ChurnFile` row -- the shape `Churn.elm`'s `view` reads
(`churnRows`'s own `row_type == ChurnFile` filter), with a non-null `churn`
and `file` so `Table.view`'s "File"/"Churn %" cells both have something
real to render.
-}
churnFileRowJson : String
churnFileRowJson =
    """
    {
        "identity": {
            "row_type": "churn_file",
            "user": "Alice",
            "repo": "eve",
            "pr_id": 101,
            "title": null,
            "created_on": null,
            "merged_on": null,
            "pr_state": "merged",
            "pr_url": null,
            "prs": null
        },
        "counts": {
            "total": { "added": 80, "removed": 20, "net": 60, "total_change": 100 },
            "breakdown": null,
            "line_stats": null
        },
        "summary": null,
        "file": { "path": "src/hotspot.py", "status": "modified" },
        "module": null,
        "monthly_trend": null,
        "loc_velocity": null,
        "churn": { "pre_pr_lines": 100, "churn_pct": 100.0 },
        "weighted_loc": null
    }
    """


{-| One `RowType.OpenPr` row -- the shape `OpenPrsTable.elm`'s `isOpenRowType`
filter accepts (and `ReportTable.elm`'s `isReportRowType` rejects), so it
tells the two sections' dispatch apart the same way `churnFileRowJson`
does for `Churn.elm` vs. every other mount.
-}
openPrRowJson : String
openPrRowJson =
    """
    {
        "identity": {
            "row_type": "open_pr",
            "user": "Alice",
            "repo": "eve",
            "pr_id": 301,
            "title": "WIP: refactor telemetry pipeline",
            "created_on": "2026-08-01",
            "merged_on": null,
            "pr_state": "open",
            "pr_url": null,
            "prs": null
        },
        "counts": {
            "total": { "added": 20, "removed": 2, "net": 18, "total_change": 22 },
            "breakdown": null,
            "line_stats": null
        },
        "summary": null,
        "file": null,
        "module": null,
        "monthly_trend": null,
        "loc_velocity": null,
        "churn": null,
        "weighted_loc": null
    }
    """


{-| A complete `EffortWeights` payload -- every field the generated
`effortWeightsDecoder` requires must be present (same "no per-field
fallback" caveat `mergedBreakdownRowJson`'s own doc comment notes for
`weightedLocBreakdownDecoder`).
-}
effortWeightsJson : String
effortWeightsJson =
    """
    {
        "buckets": {
            "bucket_formatting": 0.05,
            "bucket_low": 0.15,
            "bucket_medium_low": 0.35,
            "bucket_medium_high": 0.6,
            "bucket_high": 0.85,
            "bucket_move": 0.1,
            "bucket_copy": 0.2,
            "bucket_new": 1.0,
            "threshold_low": 0.1,
            "threshold_medium_low": 0.3,
            "threshold_medium_high": 0.6
        },
        "move_detect": {
            "move_match_threshold": 0.8,
            "move_min_tokens": 20,
            "move_min_distinct_tokens": 5,
            "move_candidate_budget": 500
        },
        "cross_pr_move": {
            "cross_pr_move_match_threshold": 0.8,
            "cross_pr_move_min_tokens": 20,
            "cross_pr_move_min_distinct_tokens": 5,
            "cross_pr_move_candidate_budget": 500,
            "cross_pr_move_max_days": 30
        },
        "copy_detect": {
            "copy_detect_shingle_size": 5,
            "copy_detect_minhash_count": 64,
            "copy_detect_lsh_bands": 16,
            "copy_detect_lsh_rows": 4,
            "copy_detect_min_tokens": 20,
            "copy_detect_match_threshold": 0.8,
            "copy_detect_max_tree_files": 2000
        },
        "complexity": {
            "complexity_plain": 1.0,
            "complexity_branch": 1.3,
            "complexity_nested": 1.6,
            "complexity_cap": 2.0,
            "tokens_per_unit": 1.0
        },
        "content": {
            "factor_production": 1.0,
            "factor_test": 0.5,
            "factor_comment": 0.2,
            "factor_doc": 0.3,
            "factor_blank": 0.0,
            "removed_content_weight": 0.1
        },
        "traceability": {
            "traceability_weight": 1.0,
            "traceability_tag_patterns": []
        }
    }
    """


suite : Test
suite =
    describe "Main"
        [ test "init on malformed flags yields a DecodeError report" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "monthly_trends", rows = "{ not valid Row JSON }", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                case model.report of
                    DecodeError _ ->
                        Expect.pass

                    Loaded _ ->
                        Expect.fail "expected DecodeError from malformed flags"
        , test "init on valid flags yields Loaded with the right row count" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "monthly_trends", rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                case model.report of
                    Loaded rows ->
                        Expect.equal 1 (List.length rows)

                    DecodeError message ->
                        Expect.fail ("expected Loaded, got DecodeError " ++ message)
        , test "view on DecodeError renders no SVG chart" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "monthly_trends", rows = "{ not valid Row JSON }", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "svg" ]
        , test "a monthly_trends mount with monthly-trend data renders MonthlyTrends.view's SVG chart" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "monthly_trends", rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "svg" ]
        , test "a monthly_trends mount with only weighted-breakdown data renders no chart" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "monthly_trends", rows = "[" ++ mergedBreakdownRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "svg" ]
        , test "a weighted_breakdown mount with merged-breakdown data renders WeightedBreakdown.view's SVG charts" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "weighted_breakdown", rows = "[" ++ mergedBreakdownRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "svg" ]
        , test "a weighted_breakdown mount with only monthly-trend data renders no chart" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "weighted_breakdown", rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "svg" ]
        , test "a delivered_charts mount with a total row renders DeliveredCharts.view's SVG charts" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "delivered_charts", rows = "[" ++ totalRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "svg" ]
        , test "a delivered_charts mount with only monthly-trend data renders no chart" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "delivered_charts", rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "svg" ]
        , test "a loc_velocity mount with two-bucket loc-velocity data renders LocVelocity.view's SVG charts" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "loc_velocity", rows = "[" ++ locVelocityRowsJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "svg" ]
        , test "a loc_velocity mount with only monthly-trend data renders no chart" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "loc_velocity", rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "svg" ]
        , test "a churn mount with churn-file data renders Churn.view's table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "churn", rows = "[" ++ churnFileRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "table" ]
        , test "a churn mount with only monthly-trend data renders no table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "churn", rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "table" ]
        , test "a churn mount wraps its content in a <details> disclosure" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "churn", rows = "[" ++ churnFileRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "details" ]
        , test "a churn mount with legend data renders Legend.view's legend table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init
                            { section = "churn"
                            , rows = "[" ++ churnFileRowJson ++ "]"
                            , weights = "{}"
                            , theme = "light"
                            , legends = """{ "delivered": [], "module": [], "loc_velocity": [], "churn": [ [ "Churn %", "Lines changed as a percentage of pre-PR size" ] ], "weighted_breakdown": [], "report_and_open_prs": [] }"""
                            , notices = "{}"
                            , charts = False
                            }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ text "Lines changed as a percentage of pre-PR size" ]
        , test "a weighted_breakdown_table mount with merged-breakdown data renders WeightedBreakdownTable.view's table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "weighted_breakdown_table", rows = "[" ++ mergedBreakdownRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "table" ]
        , test "a weighted_breakdown_table mount with only monthly-trend data renders no table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "weighted_breakdown_table", rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "table" ]
        , test "a weighted_breakdown_table mount wraps its content in a <details> disclosure with the coefficients-root mount div" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "weighted_breakdown_table", rows = "[" ++ mergedBreakdownRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Expect.all
                        [ Query.has [ tag "details" ]
                        , Query.has [ Test.Html.Selector.id "coefficients-root" ]
                        ]
        , test "a weighted_breakdown_table mount with orientation notices renders Notices.bulletSection's heading" <|
            \_ ->
                let
                    ( model, _ ) =
                        init
                            { section = "weighted_breakdown_table"
                            , rows = "[" ++ mergedBreakdownRowJson ++ "]"
                            , weights = "{}"
                            , theme = "light"
                            , legends = "{}"
                            , notices = """{ "weighted_loc": [], "weighted_breakdown_orientation": [ "Scores reflect weighted effort, not raw line counts." ] }"""
                            , charts = False
                            }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ text "Scores reflect weighted effort, not raw line counts." ]
        , test "a weighted_breakdown_table mount with charts disabled renders no weighted-breakdown-chart-root mount div" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "weighted_breakdown_table", rows = "[" ++ mergedBreakdownRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ Test.Html.Selector.id "weighted-breakdown-chart-root" ]
        , test "a weighted_breakdown_table mount with charts enabled and merged rows renders the weighted-breakdown-chart-root mount div" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "weighted_breakdown_table", rows = "[" ++ mergedBreakdownRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = True }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ Test.Html.Selector.id "weighted-breakdown-chart-root" ]
        , test "a report_table mount with pr data renders ReportTable.view's table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "report_table", rows = "[" ++ mergedBreakdownRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "table" ]
        , test "a report_table mount wraps its content in a <details> disclosure" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "report_table", rows = "[" ++ mergedBreakdownRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "details" ]
        , test "a report_table mount with legend data renders Legend.view's legend table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init
                            { section = "report_table"
                            , rows = "[" ++ mergedBreakdownRowJson ++ "]"
                            , weights = "{}"
                            , theme = "light"
                            , legends = """{ "delivered": [], "module": [], "loc_velocity": [], "churn": [], "weighted_breakdown": [], "report_and_open_prs": [ [ "PR #", "The pull request number" ] ] }"""
                            , notices = "{}"
                            , charts = False
                            }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ text "The pull request number" ]
        , test "a report_table mount with weighted-loc rows renders Notices.paragraphs' weighted_loc disclaimer" <|
            \_ ->
                let
                    ( model, _ ) =
                        init
                            { section = "report_table"
                            , rows = "[" ++ mergedBreakdownRowJson ++ "]"
                            , weights = "{}"
                            , theme = "light"
                            , legends = "{}"
                            , notices = """{ "weighted_loc": [ "Weighted LOC is an estimate, not a precise measure." ], "weighted_breakdown_orientation": [] }"""
                            , charts = False
                            }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ text "Weighted LOC is an estimate, not a precise measure." ]
        , test "an open_prs_table mount with open-pr data renders OpenPrsTable.view's table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "open_prs_table", rows = "[" ++ openPrRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "table" ]
        , test "an open_prs_table mount with only monthly-trend data renders no table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "open_prs_table", rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "table" ]
        , test "an open_prs_table mount with open-pr data wraps its content in a <details> disclosure" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "open_prs_table", rows = "[" ++ openPrRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "details" ]
        , test "a delivered_summary_table mount with a total row renders DeliveredSummaryTable.view's table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "delivered_summary_table", rows = "[" ++ totalRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "table" ]
        , test "a delivered_summary_table mount with only monthly-trend data renders no table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "delivered_summary_table", rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "table" ]
        , test "a delivered_summary_table mount wraps its content in a <details> disclosure" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "delivered_summary_table", rows = "[" ++ totalRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "details" ]
        , test "a delivered_summary_table mount with legend data renders Legend.view's legend table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init
                            { section = "delivered_summary_table"
                            , rows = "[" ++ totalRowJson ++ "]"
                            , weights = "{}"
                            , theme = "light"
                            , legends = """{ "delivered": [ [ "User", "The PR author" ] ], "module": [], "loc_velocity": [], "churn": [], "weighted_breakdown": [], "report_and_open_prs": [] }"""
                            , notices = "{}", charts = False
                            }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ text "The PR author" ]
        , test "a delivered_summary_table mount with charts disabled renders no chart mount divs" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "delivered_summary_table", rows = "[" ++ totalRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ Test.Html.Selector.id "delivered-charts-chart-root" ]
        , test "a delivered_summary_table mount with charts enabled and a total row renders the delivered-charts-chart-root mount div" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "delivered_summary_table", rows = "[" ++ totalRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = True }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ Test.Html.Selector.id "delivered-charts-chart-root" ]
        , test "a delivered_summary_table mount with charts enabled and monthly-trend data renders the monthly-trends-chart-root mount div" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "delivered_summary_table", rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = True }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ Test.Html.Selector.id "monthly-trends-chart-root" ]
        , test "a delivered_summary_table mount with charts enabled but no chartable data renders no Charts heading" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "delivered_summary_table", rows = "[]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = True }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "h3", text "Charts" ]
        , test "a module_summary_table mount with a module row renders ModuleSummaryTable.view's table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "module_summary_table", rows = "[" ++ moduleRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "table" ]
        , test "a module_summary_table mount with only monthly-trend data renders no table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "module_summary_table", rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "table" ]
        , test "a module_summary_table mount wraps its content in a <details> disclosure" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "module_summary_table", rows = "[" ++ moduleRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "details" ]
        , test "a module_summary_table mount with legend data renders Legend.view's legend table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init
                            { section = "module_summary_table"
                            , rows = "[" ++ moduleRowJson ++ "]"
                            , weights = "{}"
                            , theme = "light"
                            , legends = """{ "delivered": [], "module": [ [ "Module", "The configured module name" ] ], "loc_velocity": [], "churn": [], "weighted_breakdown": [], "report_and_open_prs": [] }"""
                            , notices = "{}"
                            , charts = False
                            }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ text "The configured module name" ]
        , test "a loc_velocity_table mount with two-bucket loc-velocity data renders LocVelocityTable.view's table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "loc_velocity_table", rows = "[" ++ locVelocityRowsJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "table" ]
        , test "a loc_velocity_table mount with only monthly-trend data renders no table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "loc_velocity_table", rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "table" ]
        , test "a loc_velocity_table mount with two-bucket loc-velocity data wraps its content in a <details> disclosure" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "loc_velocity_table", rows = "[" ++ locVelocityRowsJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "details" ]
        , test "a loc_velocity_table mount with legend data renders Legend.view's legend table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init
                            { section = "loc_velocity_table"
                            , rows = "[" ++ locVelocityRowsJson ++ "]"
                            , weights = "{}"
                            , theme = "light"
                            , legends = """{ "delivered": [], "module": [], "loc_velocity": [ [ "Bucket", "The time window this row's lines were added in" ] ], "churn": [], "weighted_breakdown": [], "report_and_open_prs": [] }"""
                            , notices = "{}"
                            , charts = False
                            }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ text "The time window this row's lines were added in" ]
        , test "a loc_velocity_table mount with charts disabled renders no loc-velocity-chart-root mount div" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "loc_velocity_table", rows = "[" ++ locVelocityRowsJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ Test.Html.Selector.id "loc-velocity-chart-root" ]
        , test "a loc_velocity_table mount with charts enabled and two-bucket data renders the loc-velocity-chart-root mount div" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "loc_velocity_table", rows = "[" ++ locVelocityRowsJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = True }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ Test.Html.Selector.id "loc-velocity-chart-root" ]
        , test "a coefficients mount with valid weights renders Coefficients.view's tables" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "coefficients", rows = "[]", weights = effortWeightsJson, theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "table" ]
        , test "a coefficients mount with malformed weights renders no table" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "coefficients", rows = "[]", weights = "{ not valid EffortWeights JSON }", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "table" ]
        , test "a kpi_strip mount with a total row renders KpiStrip.view's card strip" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "kpi_strip", rows = "[" ++ totalRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ class "kpi-strip" ]
        , test "a kpi_strip mount with only monthly-trend data renders no card strip" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "kpi_strip", rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ class "kpi-strip" ]
        , test "a theme_toggle mount starting from theme \"light\" renders ThemeToggle.view's button showing Dark mode" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "theme_toggle", rows = "[]", weights = "{}", theme = "light", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "button", text "\u{1F319} Dark mode" ]
        , test "a theme_toggle mount starting from theme \"dark\" renders ThemeToggle.view's button showing Light mode" <|
            \_ ->
                let
                    ( model, _ ) =
                        init { section = "theme_toggle", rows = "[]", weights = "{}", theme = "dark", legends = "{}", notices = "{}", charts = False }
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "button", text "\u{2600} Light mode" ]
        ]
