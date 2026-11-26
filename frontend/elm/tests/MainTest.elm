module MainTest exposing (suite)

{-| `Main.elm` is now a single-mount entry point: one `Elm.Main.init()`
call decodes `flags.rows`/`weights`/`legends`/`notices`/`charts`/`theme`
once in `init` and `viewApp` renders every migrated section in document
order from that one `AppModel` -- there is no more `flags.section`
dispatch to a particular gallery, so this suite no longer needs to pin
that down.

What's covered here instead:

  - `init`'s own `DecodeError`/`Loaded` branching on `flags.rows`
    (`Decode.modelFromRowsJson`), same as before the mount-collapsing
    rewrite.
  - `view`'s `DecodeError` fallback (`Model.view`'s row-count/error text,
    no section content at all).
  - A `Loaded` report with one representative row per migrated section
    (Delivered/Module/LOC Velocity/Churn/Weighted Breakdown/Report/
    Open PRs) renders every section's own distinguishing heading, in
    `viewApp`'s own document order, after the Theme toggle/KPI strip/
    Contents nav that always come first.
  - Each chart-bearing section's chart gallery mounts its own `<svg>`
    inside that section's own `<details>` when `flags.charts` is `True`,
    and none of them do when it's `False` -- not the charts' own pixel/
    tooltip details, which stay in `DeliveredChartsTest.elm`/
    `LocVelocityTest.elm`/`MonthlyTrendsTest.elm`.
  - A malformed `flags.weights` still yields a `Loaded` report (weights
    decode failure is independent of the rows decode), and
    `WeightedBreakdownTable.view`'s own `Coefficients.view`/`Err` branch
    degrades to a "Failed to load coefficients" message in place of the
    Coefficients tables, rather than omitting the whole section or
    crashing.

-}

import Expect
import Main exposing (Flags, Msg, init, view)
import Model exposing (Model(..))
import Test exposing (Test, describe, test)
import Test.Html.Query as Query
import Test.Html.Selector exposing (class, id, tag, text)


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
            "dest_commit_hash": null,
            "source_commit_hash": null,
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
has no per-field fallback). This is the one row `WeightedBreakdownTable`'s
"Merged PRs" table reads (`pr_state: "merged"`).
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
            "dest_commit_hash": null,
            "source_commit_hash": null,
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
                "traceability_added_removed_count": 0,
                "traceability_relocated_count": 0,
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
                "formatting_plain_production": 0,
                "formatting_plain_test": 0,
                "formatting_plain_comment": 0,
                "formatting_plain_doc": 0,
                "formatting_branch_production": 0,
                "formatting_branch_test": 0,
                "formatting_branch_comment": 0,
                "formatting_branch_doc": 0,
                "formatting_nested_production": 0,
                "formatting_nested_test": 0,
                "formatting_nested_comment": 0,
                "formatting_nested_doc": 0,
                "low_plain_production": 0,
                "low_plain_test": 0,
                "low_plain_comment": 0,
                "low_plain_doc": 0,
                "low_branch_production": 0,
                "low_branch_test": 0,
                "low_branch_comment": 0,
                "low_branch_doc": 0,
                "low_nested_production": 0,
                "low_nested_test": 0,
                "low_nested_comment": 0,
                "low_nested_doc": 0,
                "medium_low_plain_production": 0,
                "medium_low_plain_test": 0,
                "medium_low_plain_comment": 0,
                "medium_low_plain_doc": 0,
                "medium_low_branch_production": 0,
                "medium_low_branch_test": 0,
                "medium_low_branch_comment": 0,
                "medium_low_branch_doc": 0,
                "medium_low_nested_production": 0,
                "medium_low_nested_test": 0,
                "medium_low_nested_comment": 0,
                "medium_low_nested_doc": 0,
                "medium_high_plain_production": 0,
                "medium_high_plain_test": 0,
                "medium_high_plain_comment": 0,
                "medium_high_plain_doc": 0,
                "medium_high_branch_production": 0,
                "medium_high_branch_test": 0,
                "medium_high_branch_comment": 0,
                "medium_high_branch_doc": 0,
                "medium_high_nested_production": 0,
                "medium_high_nested_test": 0,
                "medium_high_nested_comment": 0,
                "medium_high_nested_doc": 0,
                "high_plain_production": 0,
                "high_plain_test": 0,
                "high_plain_comment": 0,
                "high_plain_doc": 0,
                "high_branch_production": 0,
                "high_branch_test": 0,
                "high_branch_comment": 0,
                "high_branch_doc": 0,
                "high_nested_production": 0,
                "high_nested_test": 0,
                "high_nested_comment": 0,
                "high_nested_doc": 0,
                "move_plain_production": 0,
                "move_plain_test": 0,
                "move_plain_comment": 0,
                "move_plain_doc": 0,
                "move_branch_production": 0,
                "move_branch_test": 0,
                "move_branch_comment": 0,
                "move_branch_doc": 0,
                "move_nested_production": 0,
                "move_nested_test": 0,
                "move_nested_comment": 0,
                "move_nested_doc": 0,
                "copy_plain_production": 0,
                "copy_plain_test": 0,
                "copy_plain_comment": 0,
                "copy_plain_doc": 0,
                "copy_branch_production": 0,
                "copy_branch_test": 0,
                "copy_branch_comment": 0,
                "copy_branch_doc": 0,
                "copy_nested_production": 0,
                "copy_nested_test": 0,
                "copy_nested_comment": 0,
                "copy_nested_doc": 0,
                "new_plain_production": 0,
                "new_plain_test": 0,
                "new_plain_comment": 0,
                "new_plain_doc": 0,
                "new_branch_production": 0,
                "new_branch_test": 0,
                "new_branch_comment": 0,
                "new_branch_doc": 0,
                "new_nested_production": 0,
                "new_nested_test": 0,
                "new_nested_comment": 0,
                "new_nested_doc": 0,
                "formatting_neutral_comment": 0,
                "formatting_neutral_doc": 0,
                "formatting_neutral_code": 0,
                "low_neutral_comment": 0,
                "low_neutral_doc": 0,
                "low_neutral_code": 0,
                "medium_low_neutral_comment": 0,
                "medium_low_neutral_doc": 0,
                "medium_low_neutral_code": 0,
                "medium_high_neutral_comment": 0,
                "medium_high_neutral_doc": 0,
                "medium_high_neutral_code": 0,
                "high_neutral_comment": 0,
                "high_neutral_doc": 0,
                "high_neutral_code": 0,
                "move_neutral_comment": 0,
                "move_neutral_doc": 0,
                "move_neutral_code": 0,
                "copy_neutral_comment": 0,
                "copy_neutral_doc": 0,
                "copy_neutral_code": 0,
                "new_neutral_comment": 0,
                "new_neutral_doc": 0,
                "new_neutral_code": 0,
                "moved_lines": 10,
                "moved_lines_cross_pr": 4,
                "copied_lines": 0,
                "pr_touched_lines": 50
            },
            "per_file": []
        }
    }
    """


{-| One `RowType.Total` row carrying `summary`/`counts.breakdown` --
`DeliveredSummaryTable`'s table and chart gallery, and `KpiStrip`'s own
grand-total recompute, all read this shape. `user` is non-empty so
`DeliveredCharts.userEntries` keeps it.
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
            "dest_commit_hash": null,
            "source_commit_hash": null,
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
`ModuleSummaryTable.moduleRows`'s `GT.Module` filter needs this to have
anything to show.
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
            "dest_commit_hash": null,
            "source_commit_hash": null,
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
`LocVelocityTable.view`'s own "needs at least two buckets, and at least
one user" chart gate (mirrors `render_velocity_charts_html`'s early
return) requires at least this much to render its chart gallery. Not
wrapped in `[` `]` itself, so a caller can splice it in alongside other
row fixtures with a single `String.join ","`.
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
            "dest_commit_hash": null,
            "source_commit_hash": null,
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
            "dest_commit_hash": null,
            "source_commit_hash": null,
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


{-| One `RowType.ChurnFile` row -- the shape `Churn.view`'s own
`row_type == ChurnFile` filter reads, with a non-null `churn` and `file`
so `Table.view`'s "File"/"Churn %" cells both have something real.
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
            "dest_commit_hash": null,
            "source_commit_hash": null,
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


{-| One `RowType.File` row with a real, scored `weighted_loc` of its own
(Phase C: `row_builders::file_row` now looks the file's path up in its
parent PR's `per_file` breakdown, rather than always carrying `None`) --
used to prove `ReportTable`'s Weighted Change Score columns render this
row's own figures, not just its parent `Pr` row's.
-}
scoredFileRowJson : String
scoredFileRowJson =
    """
    {
        "identity": {
            "row_type": "file",
            "user": "Alice",
            "repo": "eve",
            "pr_id": 101,
            "title": null,
            "created_on": null,
            "merged_on": null,
            "pr_state": "merged",
            "pr_url": null,
            "dest_commit_hash": null,
            "source_commit_hash": null,
            "prs": null
        },
        "counts": {
            "total": { "added": 12, "removed": 3, "net": 9, "total_change": 15 },
            "breakdown": null,
            "line_stats": null
        },
        "summary": null,
        "file": { "path": "src/scored_file.py", "status": "modified" },
        "module": null,
        "monthly_trend": null,
        "loc_velocity": null,
        "churn": null,
        "weighted_loc": { "status": "ok", "points_added": 4.25, "points_removed": 0.75, "breakdown": null, "per_file": [] }
    }
    """


{-| Same `ChurnFile` row as `churnFileRowJson`, but with a real, scored
`weighted_loc` (Phase C gave `ChurnFile` rows their own weighted-loc
score, see `Churn.hasWeightedLocRows`) -- used to prove the Weighted
Change Score column/notice actually appear when at least one `ChurnFile`
row carries a computed `points_added`, not merely a present-but-
`"unavailable"` `weighted_loc`.
-}
churnFileRowWithWeightedLocJson : String
churnFileRowWithWeightedLocJson =
    """
    {
        "identity": {
            "row_type": "churn_file",
            "user": "Alice",
            "repo": "eve",
            "pr_id": 102,
            "title": null,
            "created_on": null,
            "merged_on": null,
            "pr_state": "merged",
            "pr_url": null,
            "dest_commit_hash": null,
            "source_commit_hash": null,
            "prs": null
        },
        "counts": {
            "total": { "added": 40, "removed": 5, "net": 35, "total_change": 45 },
            "breakdown": null,
            "line_stats": null
        },
        "summary": null,
        "file": { "path": "src/scored.py", "status": "modified" },
        "module": null,
        "monthly_trend": null,
        "loc_velocity": null,
        "churn": { "pre_pr_lines": 200, "churn_pct": 22.5 },
        "weighted_loc": { "status": "ok", "points_added": 9.5, "points_removed": 1.0, "breakdown": null, "per_file": [] }
    }
    """


{-| One `RowType.OpenPr` row -- the shape `OpenPrsTable.isOpenRowType`
accepts (and `ReportTable.isReportRowType` rejects), so it exercises the
"Open/WIP PRs" section without also landing in "Detailed LOC Report".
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
            "dest_commit_hash": null,
            "source_commit_hash": null,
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
fallback" caveat as `mergedBreakdownRowJson`'s own doc comment notes for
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


{-| Every migrated section's own row, one each, spliced into a single
`flags.rows` array -- enough for `viewApp` to render all seven
`<details>` sections (plus the Theme toggle/KPI strip/Contents nav that
always come first) in one `Loaded` report.
-}
allRowsJson : String
allRowsJson =
    "["
        ++ String.join ","
            [ totalRowJson
            , moduleRowJson
            , locVelocityRowsJson
            , churnFileRowJson
            , mergedBreakdownRowJson
            , monthlyTrendRowJson
            , openPrRowJson
            ]
        ++ "]"


{-| `Main.Flags` with the "always valid, never exercised by this suite"
fields pinned to the same placeholders `Decode.decodeLegends`/
`decodeNotices` already degrade gracefully on (`Result.withDefault []`
in `viewApp`'s own `legendFor`/`noticesFor`), so every test only has to
vary `rows`/`weights`/`charts`.
-}
flagsWith : { rows : String, weights : String, charts : Bool } -> Flags
flagsWith config =
    { rows = config.rows
    , weights = config.weights
    , theme = "light"
    , legends = "{}"
    , notices = "{}"
    , charts = config.charts
    }


{-| The `N`th `<details>` section in `viewApp`'s own document order:
Delivered Summary, Module Summary, LOC Velocity by User, High-Churn
Files, Weighted Change Breakdown, Detailed LOC Report, Open/WIP PRs.
-}
detailsAt : Int -> Query.Single msg -> Query.Single msg
detailsAt n rendered =
    rendered |> Query.findAll [ tag "details" ] |> Query.index n


suite : Test
suite =
    describe "Main"
        [ describe "init"
            [ test "malformed flags.rows yields a DecodeError report" <|
                \_ ->
                    let
                        ( model, _ ) =
                            init (flagsWith { rows = "{ not valid Row JSON }", weights = "{}", charts = False })
                    in
                    case model.report of
                        DecodeError _ ->
                            Expect.pass

                        Loaded _ ->
                            Expect.fail "expected DecodeError from malformed flags.rows"
            , test "valid flags.rows yields Loaded with the right row count" <|
                \_ ->
                    let
                        ( model, _ ) =
                            init (flagsWith { rows = "[" ++ monthlyTrendRowJson ++ "]", weights = "{}", charts = False })
                    in
                    case model.report of
                        Loaded rows ->
                            Expect.equal 1 (List.length rows)

                        DecodeError message ->
                            Expect.fail ("expected Loaded, got DecodeError " ++ message)
            ]
        , test "view on a DecodeError report renders the fallback message and no section" <|
            \_ ->
                let
                    ( model, _ ) =
                        init (flagsWith { rows = "{ not valid Row JSON }", weights = "{}", charts = True })

                    rendered : Query.Single Msg
                    rendered =
                        Query.fromHtml (view model)
                in
                Expect.all
                    [ \_ -> rendered |> Query.has [ text "Failed to load report data:" ]
                    , \_ -> rendered |> Query.hasNot [ tag "details" ]
                    , \_ -> rendered |> Query.hasNot [ id "theme-toggle" ]
                    ]
                    ()
        , test "view on a Loaded report renders every section's heading in document order" <|
            \_ ->
                let
                    ( model, _ ) =
                        init (flagsWith { rows = allRowsJson, weights = effortWeightsJson, charts = False })

                    rendered : Query.Single Msg
                    rendered =
                        Query.fromHtml (view model)

                    topLevel : Query.Multiple Msg
                    topLevel =
                        Query.children [] rendered

                    headings : Query.Multiple Msg
                    headings =
                        Query.findAll [ tag "h2" ] rendered
                in
                Expect.all
                    [ \_ -> topLevel |> Query.index 0 |> Query.has [ tag "button", id "theme-toggle" ]
                    , \_ -> topLevel |> Query.index 1 |> Query.has [ class "kpi-strip" ]
                    , \_ -> topLevel |> Query.index 2 |> Query.has [ id "contents" ]
                    , \_ -> headings |> Query.index 0 |> Query.has [ text "Delivered (Merged) Summary" ]
                    , \_ -> headings |> Query.index 1 |> Query.has [ text "Module Summary" ]
                    , \_ -> headings |> Query.index 2 |> Query.has [ text "LOC Velocity by User" ]
                    , \_ -> headings |> Query.index 3 |> Query.has [ text "High-Churn Files (1 files)" ]
                    , \_ -> headings |> Query.index 4 |> Query.has [ text "Weighted Change Breakdown (1 PRs)" ]
                    , \_ -> headings |> Query.index 5 |> Query.has [ text "Detailed LOC Report" ]
                    , \_ -> headings |> Query.index 6 |> Query.has [ text "Open/WIP PRs" ]
                    ]
                    ()
        , test "view on a Loaded report renders no chart <svg> anywhere when flags.charts is False" <|
            \_ ->
                let
                    ( model, _ ) =
                        init (flagsWith { rows = allRowsJson, weights = effortWeightsJson, charts = False })
                in
                view model |> Query.fromHtml |> Query.hasNot [ tag "svg" ]
        , describe "view on a Loaded report with flags.charts = True"
            (let
                rendered : () -> Query.Single Msg
                rendered () =
                    let
                        ( model, _ ) =
                            init (flagsWith { rows = allRowsJson, weights = effortWeightsJson, charts = True })
                    in
                    Query.fromHtml (view model)
             in
             [ test "Delivered Summary's own details mounts its chart gallery" <|
                \_ -> rendered () |> detailsAt 0 |> Query.has [ tag "svg" ]
             , test "Module Summary has no chart gallery of its own" <|
                \_ -> rendered () |> detailsAt 1 |> Query.hasNot [ tag "svg" ]
             , test "LOC Velocity by User's own details mounts its chart gallery" <|
                \_ -> rendered () |> detailsAt 2 |> Query.has [ tag "svg" ]
             , test "High-Churn Files has no chart gallery of its own" <|
                \_ -> rendered () |> detailsAt 3 |> Query.hasNot [ tag "svg" ]
             , test "Weighted Change Breakdown's own details mounts its chart gallery and Coefficients" <|
                \_ ->
                    Expect.all
                        [ \details -> details |> Query.has [ tag "svg" ]
                        , \details -> details |> Query.has [ text "Coefficients (Weighted Change Score)" ]
                        ]
                        (rendered () |> detailsAt 4)
             , test "Detailed LOC Report has no chart gallery of its own" <|
                \_ -> rendered () |> detailsAt 5 |> Query.hasNot [ tag "svg" ]
             , test "Open/WIP PRs has no chart gallery of its own" <|
                \_ -> rendered () |> detailsAt 6 |> Query.hasNot [ tag "svg" ]
             ]
            )
        , test "malformed flags.weights still yields a Loaded report" <|
            \_ ->
                let
                    ( model, _ ) =
                        init (flagsWith { rows = allRowsJson, weights = "{}", charts = True })
                in
                case model.report of
                    Loaded rows ->
                        Expect.equal 8 (List.length rows)

                    DecodeError message ->
                        Expect.fail ("expected Loaded, got DecodeError " ++ message)
        , test "malformed flags.weights degrades Weighted Change Breakdown's Coefficients sub-view instead of omitting or crashing the section" <|
            \_ ->
                let
                    ( model, _ ) =
                        init (flagsWith { rows = allRowsJson, weights = "{}", charts = True })

                    weightedBreakdown : Query.Single Msg
                    weightedBreakdown =
                        Query.fromHtml (view model) |> detailsAt 4
                in
                Expect.all
                    [ \_ -> weightedBreakdown |> Query.has [ text "Weighted Change Breakdown (1 PRs)" ]
                    , \_ -> weightedBreakdown |> Query.has [ text "Merged PRs (1)" ]
                    , \_ -> weightedBreakdown |> Query.has [ text "Failed to load coefficients:" ]
                    , \_ -> weightedBreakdown |> Query.hasNot [ text "Coefficients (Weighted Change Score)" ]
                    ]
                    ()
        , test "High-Churn Files omits the Weighted Change Score column when no ChurnFile row carries a scored weighted_loc" <|
            \_ ->
                let
                    ( model, _ ) =
                        init (flagsWith { rows = "[" ++ churnFileRowJson ++ "]", weights = "{}", charts = False })
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ text "Weighted Change Score Added" ]
        , test "High-Churn Files renders the Weighted Change Score column once a ChurnFile row carries a scored weighted_loc" <|
            \_ ->
                let
                    ( model, _ ) =
                        init
                            (flagsWith
                                { rows = "[" ++ churnFileRowWithWeightedLocJson ++ "]"
                                , weights = "{}"
                                , charts = False
                                }
                            )

                    rendered : Query.Single Msg
                    rendered =
                        Query.fromHtml (view model)
                in
                Expect.all
                    [ \_ -> rendered |> Query.has [ text "Weighted Change Score Added" ]
                    , \_ -> rendered |> Query.has [ text "Weighted Change Score Removed" ]
                    , \_ -> rendered |> Query.has [ text "Weighted Change Score Status" ]
                    , \_ -> rendered |> Query.has [ text "9.50" ]
                    , \_ -> rendered |> Query.has [ text "1.00" ]
                    ]
                    ()
        , test "Detailed LOC Report renders a File row's own Weighted Change Score instead of N/A" <|
            \_ ->
                let
                    ( model, _ ) =
                        init
                            (flagsWith
                                { rows = "[" ++ scoredFileRowJson ++ "]"
                                , weights = "{}"
                                , charts = False
                                }
                            )

                    rendered : Query.Single Msg
                    rendered =
                        Query.fromHtml (view model)
                in
                Expect.all
                    [ \_ -> rendered |> Query.has [ text "4.25" ]
                    , \_ -> rendered |> Query.has [ text "0.75" ]
                    , \_ -> rendered |> Query.hasNot [ text "N/A" ]
                    ]
                    ()
        ]
