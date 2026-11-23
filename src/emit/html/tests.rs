#![allow(clippy::unwrap_used)]
use super::super::test_fixtures::sample_rows;
use super::*;
use crate::rows::{LineTotal, ModuleEffortTotals, ModuleInfo, RowLineCounts};
use crate::weighted_loc::{BucketWeights, ComplexityWeights};

/// Pulls the shared `#page-data` tag's `rows` array back out of a
/// rendered document -- every mount reads the one consolidated payload
/// (`{ "rows": [...], "weights": {...} }`, see `render_elm_page_data_script`)
/// now, not a bare JSON array of its own, so every test that used to parse
/// a per-mount payload straight into `Vec<serde_json::Value>` goes through
/// here instead.
fn page_data(text: &str) -> serde_json::Value {
    let open_tag = "<script type=\"application/json\" id=\"page-data\">";
    let start = text.find(open_tag).expect("flags script present") + open_tag.len();
    let end = text[start..].find("</script>").expect("flags script closed") + start;
    serde_json::from_str(&text[start..end]).expect("page-data payload is valid JSON")
}

fn page_data_rows(text: &str) -> Vec<serde_json::Value> {
    page_data(text)["rows"]
        .as_array()
        .expect("page-data payload has a rows array")
        .clone()
}

#[test]
fn html_renders_delivered_summary_and_report_sections_in_order() {
    // Renamed from `html_has_three_tables_with_expected_content`: neither
    // section renders a literal `<table>` anymore -- both the Delivered
    // (Merged) Summary (this phase) and the Detailed LOC Report (Phase 5)
    // are now Elm mounts, see `html_delivered_summary_table_section_has_elm_table_mount`/
    // `html_report_table_section_has_elm_table_mount` for the row
    // content/GRAND-TOTAL checks that moved client-side.
    //
    // The `<details>`/legend/TOC phase's Delivered Summary pilot folded
    // that section's *entire* `<details>`/heading/legend wrapper into
    // `DeliveredSummaryTable.elm` too -- `render_html` now emits nothing
    // for it beyond the bare mount `<div>`, so there is no server-side
    // `<h2>`, `<details>`, or `<h3>Legend</h3>` to find for it here
    // anymore (see `Legend.elm`/`DeliveredSummaryTable.elm`'s own tests,
    // folded into `MainTest.elm`, for that coverage now).
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(text.contains(">Detailed LOC Report</h2>"));
    assert!(!text.contains(">Delivered (Merged) Summary</h2>"));
    assert!(text.contains("id=\"delivered-summary-table-root\""));
    // No combined ">Legend</h2>" section -- the Report section gets one
    // combined "<h3>Legend</h3>" that also documents the Open/WIP PRs
    // table (see `html_renders_open_prs_section_after_report_when_present`).
    assert!(!text.contains(">Legend</h2>"));
    assert_eq!(text.matches("<h3>Legend</h3>").count(), 1);
    // Delivered Summary's bare mount still leads the document, ahead of
    // Report.
    let summary_idx = text.find("id=\"delivered-summary-table-root\"").unwrap();
    let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
    assert!(summary_idx < report_idx);
    // The Report section itself is now just its Elm mount (Phase 5, see
    // `html_report_table_section_has_elm_table_mount`/
    // `html_embeds_report_rows_as_json_flags_for_elm_table_mount` for the
    // row content/PR-link/GRAND-TOTAL/CSS-shading checks that moved
    // client-side) plus the combined legend trailing it.
    // Bounded by the Report `<details>`'s own closing tag, not sliced to
    // the end of the document: the compiled Elm bundle is now always
    // inlined after it (`has_elm_table_mount` -- see `html.rs:1172`), and
    // that bundle's own `DeliveredCharts.elm` chart title literally
    // contains "Avg Delivered Lines/PR" too, which would otherwise leak
    // into an unbounded slice regardless of what the Report section
    // itself renders.
    let report_details_end = report_idx + text[report_idx..].find("</details>").unwrap();
    let report_section = &text[report_idx..report_details_end];
    assert!(report_section.contains("id=\"report-table-root\""));
    assert!(report_section.contains("<h3>Legend</h3>"));
    assert!(report_section.contains("Row types"));
    assert!(report_section.contains("Comment/Source/Blank Lines Added/Removed"));
    assert!(!report_section.contains("Avg Delivered Lines/PR"));
}

#[test]
fn html_delivered_summary_table_section_has_elm_table_mount() {
    // The entire-HTML-rewrite's next post-stage-1 migration target after
    // Phase A's `Coefficients.elm`: the server only emits one empty mount
    // point plus its JSON flags, not the table rows themselves (sort/
    // filter/content, including the reactive GRAND TOTAL row, are
    // `DeliveredSummaryTable.elm`'s responsibility, not asserted against
    // here). Always rendered unconditionally, same as
    // `html_report_table_section_has_elm_table_mount` -- the Delivered
    // Summary section was never gated behind a presence check of its own.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(text.contains("id=\"delivered-summary-table-root\""));
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
    assert!(text.contains("Elm.Main.init"));
}

#[test]
fn html_embeds_delivered_summary_rows_as_json_flags_for_elm_table_mount() {
    // Same "assert on the decoded JSON payload, not an HTML string"
    // convention as `html_embeds_report_rows_as_json_flags_for_elm_table_mount`:
    // the table's own row-type filtering, cell formatting, and GRAND
    // TOTAL accumulation are `DeliveredSummaryTable.elm`'s responsibility,
    // this only guards the Rust->JSON handoff -- in particular that
    // `summary.delivered`/`summary.closed`/`counts.breakdown` survive as
    // raw numbers `DeliveredSummaryTable.elm`'s own accessors read
    // directly, not a pre-computed `avg_per_pr`/GRAND TOTAL row.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    let payload = page_data_rows(&text);

    let total_row = payload
        .iter()
        .find(|row| {
            row["identity"]["row_type"] == "total" && row["identity"]["user"] == "Krishna Addepalli"
        })
        .expect("Krishna Addepalli's Total row present");
    assert_eq!(total_row["summary"]["delivered"]["prs"], 2);
    assert_eq!(total_row["summary"]["delivered"]["lines"]["added"], 150);
    assert_eq!(total_row["summary"]["delivered"]["lines"]["removed"], 45);
    assert_eq!(total_row["summary"]["closed"]["prs"], 1);
    assert_eq!(total_row["counts"]["breakdown"]["test"]["added"], 30);
    assert_eq!(total_row["counts"]["breakdown"]["production"]["added"], 120);
}

#[test]
fn html_report_table_section_has_elm_table_mount() {
    // Phase 5 moved the Detailed LOC Report table client-side into
    // `ReportTable.elm` (`Table.elm`'s third caller), mirroring
    // `html_churn_section_has_elm_table_mount`/
    // `html_weighted_breakdown_section_has_elm_table_mount`: the server
    // only emits one empty mount point plus its JSON flags, not the
    // table rows themselves (sort/filter/content are `ReportTable.elm`'s
    // responsibility, not asserted against here). Unlike those two
    // sections, this one is never conditionally skipped -- it always
    // renders, even with zero PR rows past the header.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(text.contains("id=\"report-table-root\""));
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
    assert!(text.contains("Elm.Main.init"));
}

#[test]
fn html_embeds_report_rows_as_json_flags_for_elm_table_mount() {
    // Same "assert on the decoded JSON payload, not an HTML string"
    // convention as `html_embeds_churn_rows_as_json_flags_for_elm`: the
    // table's own sort/filter/rendered cells (PR link, GRAND TOTAL row,
    // subtotal/total/file-row shading) are `ReportTable.elm`'s
    // responsibility, this only guards the Rust->JSON handoff. Every
    // mount now reads the one shared `#page-data` payload (stage 1 of
    // the entire-HTML rewrite, see `render_elm_page_data_script`) rather
    // than its own per-mount copy.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    let payload = page_data_rows(&text);

    // The whole `rows` slice is embedded, same convention as every other
    // mount -- `ReportTable.elm`'s own `isReportRowType` does the row-type
    // filtering client-side rather than trusting a pre-filtered input.
    let pr_row = payload
        .iter()
        .find(|row| row["identity"]["pr_id"] == 101 && row["identity"]["row_type"] == "pr")
        .expect("PR 101 row present");
    assert_eq!(
        pr_row["identity"]["title"],
        "Fix sensor fusion race condition"
    );
    assert_eq!(
        pr_row["identity"]["pr_url"],
        "https://bitbucket.org/aevainc/eve/pull-requests/101"
    );

    let file_paths: Vec<&str> = payload
        .iter()
        .filter_map(|row| row["file"].as_object())
        .filter_map(|file| file["path"].as_str())
        .collect();
    assert!(file_paths.contains(&"src/new_file.py"));

    let grand_total = payload
        .iter()
        .find(|row| row["identity"]["row_type"] == "grand_total")
        .expect("GRAND TOTAL row present");
    assert_eq!(grand_total["identity"]["user"], "GRAND TOTAL");
}

#[test]
fn html_data_tables_get_sort_and_filter_controls_but_legend_tables_dont() {
    use super::super::test_fixtures::sample_loc_velocity_rows;
    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());
    let text = render_html(&rows, false, &EffortWeights::default());
    // No server-rendered `table.data-table` left in this fixture at all
    // -- Delivered (Merged) Summary, Module Summary, Detailed LOC
    // Report, and now LOC Velocity all moved to Elm mounts (see
    // `html_delivered_summary_table_section_has_elm_table_mount`/
    // `html_module_summary_table_section_has_elm_table_mount`/
    // `html_report_table_section_has_elm_table_mount`/
    // `html_loc_velocity_table_section_has_elm_table_mount`), and
    // there's no churn/weighted-loc/open rows here.
    assert_eq!(text.matches("<table class=\"data-table\">").count(), 0);
    // The legend table (sample fixture has no coefficients section)
    // never gets the class.
    assert!(text.contains("<table class=\"legend\">"));
    assert!(!text.contains("<table class=\"legend data-table\">"));
    // The controls script is still present exactly once, before the
    // closing </body> -- unconditionally emitted regardless of whether
    // any server-rendered `table.data-table` remains, since it's a
    // static template, not gated on a presence check of its own.
    let needle = "querySelectorAll('table.data-table')";
    assert_eq!(text.matches(needle).count(), 1);
    let script_idx = text.find(needle).unwrap();
    let body_close_idx = text.rfind("</body>").unwrap();
    assert!(script_idx < body_close_idx);
}

#[test]
fn html_every_declared_data_table_opening_tag_is_well_formed() {
    // Every section that should be sortable/filterable (per the
    // user's "similar to xlsx file" ask) actually carries the class
    // -- exercised with a fixture broad enough to render every
    // optional section at once.
    use super::super::test_fixtures::{
        sample_churn_file_rows, sample_loc_velocity_rows, sample_open_rows,
        sample_weighted_loc_breakdown_rows,
    };
    use crate::row_builders::module_row_no_activity;
    let mut rows = sample_rows();
    rows.push(module_row_no_activity("Util"));
    rows.extend(sample_loc_velocity_rows());
    rows.extend(sample_churn_file_rows());
    rows.extend(sample_weighted_loc_breakdown_rows());
    rows.extend(sample_open_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    // Delivered (Merged) Summary no longer gets a server-rendered `<h2>`
    // at all (see `html_renders_delivered_summary_and_report_sections_in_order`'s
    // doc comment) -- just its bare mount `<div>`.
    assert!(text.contains("id=\"delivered-summary-table-root\""));
    for expected in [
        ">Module Summary</h2>",
        ">LOC Velocity by User</h2>",
        ">High-Churn Files",
        ">Weighted Change Breakdown",
        ">Detailed LOC Report</h2>",
        ">Open/WIP PRs</h2>",
    ] {
        assert!(text.contains(expected), "missing section: {expected}");
    }
    // No server-rendered `data-table` for any section at all anymore --
    // Delivered (Merged) Summary, Module Summary, High-Churn Files,
    // Weighted Change Breakdown, Detailed LOC Report, Open/WIP PRs, and
    // now LOC Velocity all moved into Elm mounts (see
    // `html_delivered_summary_table_section_has_elm_table_mount`/
    // `html_module_summary_table_section_has_elm_table_mount`/
    // `html_churn_section_has_elm_table_mount`/
    // `html_weighted_breakdown_section_has_elm_table_mount`/
    // `html_report_table_section_has_elm_table_mount`/
    // `html_open_prs_table_section_has_elm_table_mount`/
    // `html_loc_velocity_table_section_has_elm_table_mount`).
    assert_eq!(text.matches("<table class=\"data-table\">").count(), 0);
}

#[test]
fn html_renders_module_summary_and_legend_sections_in_order() {
    // Renamed from `html_renders_module_summary_section_when_present`:
    // neither the table's cell content nor its GRAND TOTAL row render
    // server-side anymore -- see
    // `html_module_summary_table_section_has_elm_table_mount`/
    // `html_embeds_module_rows_as_json_flags_for_elm_table_mount` for
    // the checks that moved client-side (`ModuleSummaryTable.elm`'s
    // responsibility now). This only pins down the server-rendered
    // wrapper: the section exists, sits between Delivered Summary and
    // Report, and its own legend trails it.
    use super::super::test_fixtures::base_row;
    let mut rows = sample_rows();
    let m = Row {
        module: Some(ModuleInfo {
            module: "Comms".to_string(),
            prs: 3,
            file_count: 4,
            delivered: ModuleEffortTotals {
                prs: 2,
                file_count: 3,
                lines: LineTotal::new(40, 5),
            },
            closed: ModuleEffortTotals {
                prs: 1,
                file_count: 0,
                lines: LineTotal::new(7, 1),
            },
            no_activity: false,
        }),
        counts: RowLineCounts {
            total: LineTotal::new(47, 6),
            ..RowLineCounts::default()
        },
        ..base_row(RowType::Module, "")
    };
    rows.push(m);

    let text = render_html(&rows, false, &EffortWeights::default());
    assert!(text.contains(">Module Summary</h2>"));
    // Module Summary sits right after Delivered Summary, ahead of
    // Report -- not after it.
    let summary_idx = text.find("id=\"delivered-summary-table-root\"").unwrap();
    let module_idx = text.find(">Module Summary</h2>").unwrap();
    let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
    assert!(summary_idx < module_idx);
    assert!(module_idx < report_idx);
    // The Module Summary section is now just its Elm mount plus its own
    // legend trailing it (column order/no-activity styling/GRAND-TOTAL
    // math are `ModuleSummaryTable.elm`'s responsibility, not asserted
    // here).
    let module_details_end = module_idx + text[module_idx..].find("</details>").unwrap();
    let module_section = &text[module_idx..module_details_end];
    assert!(module_section.contains("id=\"module-summary-table-root\""));
    assert!(module_section.contains("<h3>Legend</h3>"));
    assert!(module_section.contains("N/A row (no activity)"));
    assert!(!module_section.contains("Row types"));
}

#[test]
fn html_module_summary_table_section_has_elm_table_mount() {
    // Mirrors `html_delivered_summary_table_section_has_elm_table_mount`:
    // the server only emits one empty mount point plus its JSON flags,
    // not the table rows themselves (sort/filter/content, including the
    // reactive GRAND TOTAL row and no-activity "N/A"/red-row styling,
    // are `ModuleSummaryTable.elm`'s responsibility, not asserted
    // against here). Unlike Delivered Summary, this section is gated
    // behind `!module_rows.is_empty()` (see `render_html`), so it needs
    // at least one `Module` row present -- `module_row_no_activity` is
    // enough.
    use crate::row_builders::module_row_no_activity;
    let mut rows = sample_rows();
    rows.push(module_row_no_activity("Util"));
    let text = render_html(&rows, false, &EffortWeights::default());
    assert!(text.contains("id=\"module-summary-table-root\""));
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
    assert!(text.contains("Elm.Main.init"));
}

#[test]
fn html_embeds_module_rows_as_json_flags_for_elm_table_mount() {
    // Same "assert on the decoded JSON payload, not an HTML string"
    // convention as
    // `html_embeds_delivered_summary_rows_as_json_flags_for_elm_table_mount`:
    // the table's own cell formatting, GRAND TOTAL accumulation, and
    // no-activity "N/A"/red-row styling are `ModuleSummaryTable.elm`'s
    // responsibility, this only guards the Rust->JSON handoff --
    // including `no_activity` itself, which `ModuleSummaryTable.elm`
    // reads directly rather than trusting pre-computed "N/A" text.
    use super::super::test_fixtures::base_row;
    use crate::row_builders::module_row_no_activity;
    let mut rows = sample_rows();
    rows.push(Row {
        module: Some(ModuleInfo {
            module: "Comms".to_string(),
            prs: 3,
            file_count: 4,
            delivered: ModuleEffortTotals {
                prs: 2,
                file_count: 3,
                lines: LineTotal::new(40, 5),
            },
            closed: ModuleEffortTotals {
                prs: 1,
                file_count: 0,
                lines: LineTotal::new(7, 1),
            },
            no_activity: false,
        }),
        ..base_row(RowType::Module, "")
    });
    rows.push(module_row_no_activity("Util"));

    let text = render_html(&rows, false, &EffortWeights::default());
    let payload = page_data_rows(&text);

    let comms = payload
        .iter()
        .find(|row| {
            row["identity"]["row_type"] == "module" && row["module"]["module"] == "Comms"
        })
        .expect("Comms module row present");
    assert_eq!(comms["module"]["delivered"]["prs"], 2);
    assert_eq!(comms["module"]["delivered"]["lines"]["added"], 40);
    assert_eq!(comms["module"]["closed"]["prs"], 1);
    assert_eq!(comms["module"]["no_activity"], false);

    let util = payload
        .iter()
        .find(|row| row["identity"]["row_type"] == "module" && row["module"]["module"] == "Util")
        .expect("Util no-activity module row present");
    assert_eq!(util["module"]["no_activity"], true);
}

#[test]
fn html_defines_module_no_activity_css_rule() {
    // Renamed from `html_renders_no_activity_module_as_na_with_red_class`:
    // the no-activity row's own "N/A" cells/`module-no-activity` class
    // are now `ModuleSummaryTable.elm`'s responsibility (see
    // `html_embeds_module_rows_as_json_flags_for_elm_table_mount`'s own
    // `no_activity` payload check) -- only the CSS rule itself
    // (`templates/shared/head.html`, static, unaffected by this
    // migration) is still a server/template concern worth pinning down
    // here.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(text.contains("tr.module-no-activity"));
}

#[test]
fn html_omits_monthly_trends_chart_when_charts_disabled() {
    // Chart-only: trend rows are present, but with no chart
    // requested there is nothing to show (no heading, no chart).
    use super::super::test_fixtures::sample_monthly_trend_rows;
    let mut rows = sample_rows();
    rows.extend(sample_monthly_trend_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    assert!(!text.contains("Monthly Trends"));
    // Not `!text.contains("Opened vs Merged PRs by Month")`: that chart
    // title string now lives inside `DeliveredSummaryTable.elm`'s own
    // source, so it's baked into the compiled Elm bundle's JS the moment
    // *any* table mount pulls that bundle in (unconditionally, since
    // `delivered-summary-table-root` is always present) -- regardless of
    // whether this report's rows actually have monthly-trend data. What
    // must be absent is the chart's own mount point, below.
    // Not a bare `!text.contains("2026-08")`: the shared `#page-data`
    // payload legitimately embeds the *whole* `rows` slice, including
    // these monthly-trend rows' month labels, same convention as every
    // other mount (see
    // `html_embeds_report_rows_as_json_flags_for_elm_table_mount`). What
    // must be absent is the monthly-trends chart's own mount div -- its
    // own per-mount data tag no longer exists at all post-consolidation
    // (`render_elm_page_data_script`), so there's nothing left to assert
    // the absence of there.
    assert!(!text.contains("<div id=\"monthly-trends-chart-root\">"));
}

#[test]
fn html_folds_monthly_trends_chart_into_the_one_charts_gallery() {
    // No separate "Monthly Trends" heading/section -- the chart is just
    // another tile in the same "Charts" gallery as the Delivered charts.
    // Since the `<details>`/legend/TOC phase's pilot, that whole gallery
    // (heading, mount divs, and this chart's own title) is rendered
    // entirely client-side by `DeliveredSummaryTable.elm`'s `chartsSection`
    // now, reading `flags.charts` and the monthly-trend rows out of the
    // one shared `#page-data` payload -- there is nothing left in
    // server-rendered output to scan for gallery content/ordering
    // (that's `MainTest.elm`'s job now); this only guards that none of
    // the old server-side markup leaked back in.
    use super::super::test_fixtures::sample_monthly_trend_rows;
    let mut rows = sample_rows();
    rows.extend(sample_monthly_trend_rows());

    let text = render_html(&rows, true, &EffortWeights::default());
    assert!(!text.contains(">Monthly Trends</h2>"));
    assert_eq!(text.matches("<h3>Charts</h3>").count(), 0);
    assert!(!text.contains("<div id=\"delivered-charts-chart-root\">"));
    assert!(!text.contains("<div id=\"monthly-trends-chart-root\">"));
    // page-data carries flags.charts = true -- DeliveredSummaryTable.elm's
    // own job to decide what to draw from it and the monthly-trend rows
    // (see html_embeds_monthly_trend_rows_as_json_flags_for_elm).
    assert_eq!(page_data(&text)["charts"], true);
    // No Column/Meaning legend table left server-side for Monthly Trends
    // or Delivered Summary (both now client-side, `Legend.elm`) -- only
    // the Report table's own combined legend.
    assert_eq!(text.matches("<h3>Legend</h3>").count(), 1);
}

#[test]
fn html_embeds_monthly_trend_rows_as_json_flags_for_elm() {
    // Phase 3 exit criterion: assert on the *decoded JSON payload*
    // Elm actually consumes (row counts, month labels), not an HTML
    // string -- the chart's own pixels are Elm's responsibility
    // (`MonthlyTrendsTest.elm`), this only guards the Rust->JSON
    // handoff `Decode.decodeRows` relies on.
    use super::super::test_fixtures::sample_monthly_trend_rows;
    let mut rows = sample_rows();
    rows.extend(sample_monthly_trend_rows());

    let text = render_html(&rows, true, &EffortWeights::default());
    let payload = page_data_rows(&text);

    let trend_rows: Vec<&serde_json::Value> = payload
        .iter()
        .filter(|row| row["identity"]["row_type"] == "monthly_trend")
        .collect();
    assert_eq!(trend_rows.len(), 2);
    assert_eq!(trend_rows[0]["monthly_trend"]["month"], "2026-08");
    assert_eq!(trend_rows[0]["monthly_trend"]["opened_prs"], 3);
    assert_eq!(trend_rows[0]["monthly_trend"]["merged_prs"], 2);
    assert_eq!(trend_rows[1]["monthly_trend"]["month"], "2026-09");
    assert_eq!(trend_rows[1]["monthly_trend"]["opened_prs"], 0);
}

#[test]
fn html_omits_monthly_trends_chart_when_absent() {
    // Not `!text.contains("Opened vs Merged PRs by Month")`: see
    // `html_omits_monthly_trends_chart_when_charts_disabled`'s doc
    // comment -- that title string is unconditionally present in the
    // compiled Elm bundle now, regardless of row data.
    let text = render_html(&sample_rows(), true, &EffortWeights::default());
    assert!(!text.contains("Monthly Trends"));
    assert!(!text.contains("<div id=\"monthly-trends-chart-root\">"));
}

#[test]
fn html_omits_module_summary_section_when_absent() {
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!text.contains("Module Summary"));
}

#[test]
fn html_escapes_special_characters() {
    // With the LOC Velocity table's migration this phase, no sample row
    // content renders as Rust-built HTML body text anywhere left in the
    // document -- every section (Delivered (Merged) Summary, Module
    // Summary, LOC Velocity, Detailed LOC Report, Open/WIP PRs, Churn,
    // Weighted Change Breakdown) is now an Elm mount reading the one
    // shared `#page-data` JSON payload (see
    // `html_embeds_report_rows_as_json_flags_for_elm_table_mount`'s doc
    // comment). `html_escape` itself still exists and is still called
    // (legend "Column | Meaning" text, the TOC's heading labels, the KPI
    // strip's card labels -- all static/server-authored strings, never
    // row-derived user content), so this is now a direct unit test of
    // the function rather than an end-to-end render assertion.
    assert_eq!(
        html_escape("Fix <script>alert('x')</script> & \"quote\""),
        "Fix &lt;script&gt;alert('x')&lt;/script&gt; &amp; &quot;quote&quot;"
    );
}

#[test]
fn html_neutralizes_script_close_sequences_in_the_shared_json_payload() {
    // Row content (e.g. a PR title or LOC Velocity user) can't
    // prematurely close the `<script type="application/json">` tag the
    // shared `#page-data` payload is embedded in -- JSON string escaping
    // alone only neutralizes `"`/`\`/control chars, not `<`/`>`, so the
    // raw value would otherwise still contain a literal `</script>` the
    // browser's HTML parser (not its JSON parser) would act on before
    // the JSON is ever decoded. See `render_elm_page_data_script`'s own
    // doc comment.
    use super::super::test_fixtures::sample_loc_velocity_rows;
    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());
    let velocity_row = rows
        .iter_mut()
        .find(|r| matches!(r.identity.row_type, RowType::LocVelocity))
        .expect("sample_loc_velocity_rows has a LocVelocity row");
    velocity_row.identity.user = "Fix <script>alert('x')</script> & \"quote\"".to_string();
    let text = render_html(&rows, false, &EffortWeights::default());
    // The shared `#page-data` payload always embeds the *whole* `rows`
    // slice (this LocVelocity row included), and the raw value
    // legitimately appears there, inert, inside a `<script
    // type="application/json">` block the browser never parses as HTML.
    // What must hold is that its own `</script>` sequence is neutralized
    // to `<\/script>`, so it can't prematurely close that container.
    assert!(!text.contains("<script>alert('x')</script>"));
    assert!(text.contains("Fix <script>alert('x')<\\/script> & \\\"quote\\\""));
}

#[test]
fn html_has_no_charts_by_default() {
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!text.contains("<h3>Charts</h3>"));
    assert!(!text.contains("<svg"));
}

#[test]
fn html_has_all_charts_when_enabled() {
    // Phase 4 moved this gallery's seven charts (added-vs-removed,
    // merged-vs-closed, delivered-effort Pareto, new-vs-modified,
    // avg-per-PR, test-vs-production, total-effort Pareto) client-side
    // into `DeliveredCharts.elm`. The `<details>`/legend/TOC phase's
    // pilot went a step further and moved the gallery's own wrapper
    // (the "Charts" heading, the mount `<div>`s themselves) into
    // `DeliveredSummaryTable.elm` too -- none of it is server-rendered
    // markup anymore, just `flags.charts` in the shared `#page-data`
    // payload (see `DeliveredSummaryTable.elm`'s `chartsSection`, pinned
    // down in `MainTest.elm`, not here).
    let text = render_html(&sample_rows(), true, &EffortWeights::default());
    assert!(!text.contains("<h3>Charts</h3>"));
    assert!(!text.contains("<div id=\"delivered-charts-chart-root\">"));
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
    let payload = page_data(&text);
    assert_eq!(payload["charts"], true);
    // The shared `#page-data` payload (emitted once, at the very end of
    // the document, not scoped to this section) carries every row's
    // user name regardless of GRAND TOTAL filtering (that's now
    // `DeliveredCharts.elm`'s own `userEntries` responsibility,
    // client-side), so both real users' names still appear somewhere in
    // the document.
    assert!(text.contains("Krishna Addepalli"));
    assert!(text.contains("Bhargav Nammi"));
}

#[test]
fn html_omits_open_prs_section_when_absent() {
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!text.contains(">Open/WIP PRs</h2>"));
}

#[test]
fn html_renders_open_prs_section_after_report_when_present() {
    use super::super::test_fixtures::sample_open_rows;
    let mut rows = sample_rows();
    rows.extend(sample_open_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    assert!(text.contains(">Open/WIP PRs</h2>"));
    assert!(text.contains("refactor telemetry pipeline"));
    assert!(text.contains("src/telemetry.py"));
    // One COMBINED legend covering both the Report and Open/WIP PRs
    // tables (item 8) -- Delivered Summary's own legend is no longer
    // server-rendered at all (see
    // `html_renders_delivered_summary_and_report_sections_in_order`'s
    // doc comment), so this is the only one left.
    assert_eq!(text.matches("<h3>Legend</h3>").count(), 1);

    let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
    let open_idx = text.find(">Open/WIP PRs</h2>").unwrap();
    assert!(open_idx > report_idx);

    // Not a bare `!report_section.contains("refactor telemetry pipeline")`:
    // the Report mount's own JSON flags payload legitimately embeds the
    // *whole* `rows` slice, including these Open/WIP PRs rows, same
    // convention as every other mount (see
    // `html_embeds_report_rows_as_json_flags_for_elm_table_mount`). What
    // must be absent is the Open/WIP PRs table's own mount div, not the
    // bare row-content string anywhere in the document.
    let report_section = &text[report_idx..open_idx];
    assert!(!report_section.contains("<div id=\"open-prs-table-root\">"));
    // The combined legend lives in the Report section (ahead of
    // Open/WIP), and explicitly documents the Open/WIP PRs table too.
    assert!(report_section.contains("<h3>Legend</h3>"));
    assert!(report_section.contains("Open/WIP PRs table"));
    assert_eq!(text[open_idx..].matches("<h3>Legend</h3>").count(), 0);
}

#[test]
fn html_open_prs_table_section_has_elm_table_mount() {
    // Phase 5 moved the Open/WIP PRs table client-side into
    // `OpenPrsTable.elm` (`Table.elm`'s fourth caller), mirroring
    // `html_report_table_section_has_elm_table_mount`: the server only
    // emits one empty mount point plus its JSON flags, not the table
    // rows themselves. Only ever rendered inside `render_html`'s own
    // `if rows.iter().any(is_open_row)` gate, same as the section it
    // replaces.
    use super::super::test_fixtures::sample_open_rows;
    let mut rows = sample_rows();
    rows.extend(sample_open_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    assert!(text.contains("id=\"open-prs-table-root\""));
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
    assert!(text.contains("Elm.Main.init"));
}

#[test]
fn html_omits_open_prs_table_mount_when_no_open_rows() {
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!text.contains("<div id=\"open-prs-table-root\">"));
}

#[test]
fn html_embeds_open_prs_rows_as_json_flags_for_elm_table_mount() {
    // Same "assert on the decoded JSON payload, not an HTML string"
    // convention as `html_embeds_report_rows_as_json_flags_for_elm_table_mount`.
    use super::super::test_fixtures::sample_open_rows;
    let mut rows = sample_rows();
    rows.extend(sample_open_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    let payload = page_data_rows(&text);

    let open_pr = payload
        .iter()
        .find(|row| row["identity"]["row_type"] == "open_pr")
        .expect("OpenPr row present");
    assert_eq!(
        open_pr["identity"]["title"],
        "WIP: refactor telemetry pipeline"
    );

    let file_paths: Vec<&str> = payload
        .iter()
        .filter_map(|row| row["file"].as_object())
        .filter_map(|file| file["path"].as_str())
        .collect();
    assert!(file_paths.contains(&"src/telemetry.py"));
}

#[test]
fn html_omits_loc_velocity_section_when_absent() {
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!text.contains("LOC Velocity by User"));
}

#[test]
fn html_renders_loc_velocity_section_with_headers_and_spacing_before_report() {
    // Column headers/cell content (bucket-indexed Opened/Merged/Added/
    // Removed groups, per-user rows) are `LocVelocityTable.elm`'s
    // responsibility now -- see
    // `html_loc_velocity_table_section_has_elm_table_mount`/
    // `html_embeds_loc_velocity_rows_as_json_flags_for_elm_table_mount`
    // for the checks that moved client-side. This only pins down the
    // server-rendered wrapper: the section exists, sits ahead of
    // Report, and its own legend trails it.
    use super::super::test_fixtures::sample_loc_velocity_rows;
    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    assert!(text.contains(">LOC Velocity by User</h2>"));

    // Own section ahead of Report, with its own legend in between --
    // never leaking its mount/legend into the Report table.
    let velocity_idx = text.find(">LOC Velocity by User</h2>").unwrap();
    let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
    assert!(velocity_idx < report_idx);
    let velocity_details_end = velocity_idx + text[velocity_idx..].find("</details>").unwrap();
    let velocity_section = &text[velocity_idx..velocity_details_end];
    assert!(velocity_section.contains("id=\"loc-velocity-table-root\""));
    assert!(velocity_section.contains("<h3>Legend</h3>"));
    let report_section = &text[report_idx..];
    assert!(!report_section.contains("id=\"loc-velocity-table-root\""));
}

#[test]
fn html_loc_velocity_table_section_has_elm_table_mount() {
    // Mirrors `html_module_summary_table_section_has_elm_table_mount`:
    // the server only emits one empty mount point plus its JSON flags,
    // not the table rows themselves (the bucket/user pivot, per-cell
    // Opened/Merged/Added/Removed lookup, are `LocVelocityTable.elm`'s
    // responsibility, not asserted against here). Gated on the same
    // "at least one LocVelocity row present" check as the section it
    // replaces (`--bucket` was used).
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!text.contains("id=\"loc-velocity-table-root\""));

    use super::super::test_fixtures::sample_loc_velocity_rows;
    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());
    let text = render_html(&rows, false, &EffortWeights::default());
    assert!(text.contains("id=\"loc-velocity-table-root\""));
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
    assert!(text.contains("Elm.Main.init"));
}

#[test]
fn html_embeds_loc_velocity_rows_as_json_flags_for_elm_table_mount() {
    // Same "assert on the decoded JSON payload, not an HTML string"
    // convention as `html_embeds_module_rows_as_json_flags_for_elm_table_mount`:
    // the table's own bucket/user pivot and cell lookup are
    // `LocVelocityTable.elm`'s responsibility, this only guards the
    // Rust->JSON handoff.
    use super::super::test_fixtures::sample_loc_velocity_rows;
    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());
    let text = render_html(&rows, false, &EffortWeights::default());
    let payload = page_data_rows(&text);

    let velocity_row = payload
        .iter()
        .find(|row| {
            row["identity"]["row_type"] == "loc_velocity"
                && row["identity"]["user"] == "Krishna Addepalli"
                && row["loc_velocity"]["bucket"] == "2026-08"
        })
        .expect("Krishna Addepalli's 2026-08 LocVelocity row present");
    assert_eq!(velocity_row["loc_velocity"]["prs_opened"], 3);
    assert_eq!(velocity_row["loc_velocity"]["prs_merged"], 2);
    assert_eq!(velocity_row["loc_velocity"]["lines_added"], 120);
    assert_eq!(velocity_row["loc_velocity"]["lines_removed"], 10);
}

#[test]
fn html_omits_loc_velocity_charts_when_fewer_than_two_buckets() {
    use super::super::test_fixtures::sample_loc_velocity_rows;
    let mut rows = sample_rows();
    rows.extend(
        sample_loc_velocity_rows()
            .into_iter()
            .filter(|r| r.loc_velocity.as_ref().map(|lv| lv.bucket.as_str()) == Some("2026-08")),
    );

    // Same "don't boot an Elm mount with nothing to render" gate as
    // every other gallery: `render_velocity_charts_html` still checks
    // the bucket count server-side (see its own doc comment) even
    // though the tiles themselves are now `LocVelocity.elm`'s job.
    let text = render_html(&rows, true, &EffortWeights::default());
    assert!(!text.contains("<div id=\"loc-velocity-chart-root\">"));
}

#[test]
fn html_renders_loc_velocity_charts_per_user_when_enabled() {
    use super::super::test_fixtures::sample_loc_velocity_rows;
    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());

    // Phase 4 moved this gallery's small-multiple per-user tiles
    // client-side into `LocVelocity.elm`, mirroring
    // `html_has_all_charts_when_enabled`: the server only emits one
    // empty mount point plus its JSON flags, not the chart titles/pixels
    // themselves (those are asserted against in `LocVelocityTest.elm`,
    // not here).
    let text = render_html(&rows, true, &EffortWeights::default());
    assert!(text.contains("id=\"loc-velocity-chart-root\""));
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
    // The JSON flags payload carries every user's rows regardless of
    // bucket, so both real users' names still appear somewhere in this
    // section (user-level filtering is now `LocVelocity.elm`'s own
    // `velocityUsers` responsibility, client-side).
    let charts_idx = text.find("<h3>Charts</h3>").unwrap();
    let charts_section = &text[charts_idx..];
    assert!(charts_section.contains("Krishna Addepalli"));
    assert!(charts_section.contains("Bhargav Nammi"));
}

#[test]
fn html_omits_churn_section_when_absent() {
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!text.contains("High-Churn Files"));
}

#[test]
fn html_churn_section_has_elm_table_mount() {
    // Phase 5 moved this section's table client-side into `Churn.elm`
    // (`Table.elm`'s first caller), mirroring
    // `render_weighted_loc_breakdown_charts_html`'s "mount + JSON flags"
    // convention: the server only emits one empty mount point plus its
    // JSON flags, not the table rows themselves (sort/filter/content are
    // asserted against in `ChurnTest.elm`/`TableTest.elm`, not here).
    // Unlike the Phase 4 chart mounts, this one isn't gated behind
    // `--charts` -- sort/filter was always-on functionality for this
    // table, so `render_html` loads the Elm bundle for it regardless
    // (`charts: false` below still gets it, see `has_elm_table_mount`).
    use super::super::test_fixtures::sample_churn_file_rows;
    let mut rows = sample_rows();
    rows.extend(sample_churn_file_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    // Collapsed by default, same as every other section now -- no
    // `open` attribute on any `<details>` in the document.
    assert!(text.contains("<details>\n<summary>"));
    assert!(!text.contains("<details open>"));
    assert!(text.contains("High-Churn Files (3 files)"));
    assert!(text.contains("id=\"churn-table-root\""));
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
    assert!(text.contains("Elm.Main.init"));

    // Must come before the Report section, must not leak into it. Find
    // the actual heading's `<details><summary><h2...` markup, not the
    // "Contents" nav's link to it (same heading text, earlier in the
    // document). Anchored on the heading text itself since every
    // section's `<details>` now shares the same collapsed opening tag.
    let churn_idx = text
        .find("<details>\n<summary><h2 style=\"display:inline\">High-Churn Files")
        .unwrap();
    let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
    assert!(churn_idx < report_idx);
    let report_section = &text[report_idx..];
    // Checks for the actual mount `<div>`, not the bare id string -- the
    // latter also appears, legitimately, inside `ElmMountScript`'s own
    // `mounts` array literal (`templates/shared/elm_mount.js`), which is
    // boilerplate shared by every section and always renders after the
    // last one.
    assert!(!report_section.contains("<div id=\"churn-table-root\">"));
}

#[test]
fn html_embeds_churn_rows_as_json_flags_for_elm() {
    // Same "assert on the decoded JSON payload, not an HTML string"
    // convention as `html_embeds_weighted_loc_breakdown_rows_as_json_flags_for_elm`:
    // the table's own sort/filter/rendered cells are `ChurnTest.elm`'s
    // responsibility, this only guards the Rust->JSON handoff -- in
    // particular that `churn_pct`/`pre_pr_lines` survive as raw numbers
    // (`Churn.elm`'s own `churnPctText`/`prePrLinesText` do the
    // "{:.2}%"/"N/A" formatting client-side now, not Rust).
    use super::super::test_fixtures::sample_churn_file_rows;
    let mut rows = sample_rows();
    rows.extend(sample_churn_file_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    let payload = page_data_rows(&text);

    // The whole `rows` slice is embedded, same convention as every other
    // mount -- not just the three `ChurnFile` rows.
    let churn_files: Vec<&str> = payload
        .iter()
        .filter_map(|row| row["file"].as_object())
        .filter_map(|file| file["path"].as_str())
        .collect();
    assert!(churn_files.contains(&"src/hotspot.py"));
    assert!(churn_files.contains(&"src/existing.py"));
    assert!(churn_files.contains(&"assets/logo.png"));

    let hotspot = payload
        .iter()
        .find(|row| row["file"]["path"] == "src/hotspot.py")
        .expect("hotspot row present");
    assert_eq!(hotspot["churn"]["churn_pct"], 100.0);
    assert_eq!(hotspot["churn"]["pre_pr_lines"], 100);

    // Binary/untrackable file: churn is 0.0, never null/absent.
    let logo = payload
        .iter()
        .find(|row| row["file"]["path"] == "assets/logo.png")
        .expect("logo row present");
    assert_eq!(logo["churn"]["churn_pct"], 0.0);
}

#[test]
fn html_omits_weighted_loc_breakdown_section_when_absent() {
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!text.contains("Weighted Change Breakdown"));
}

#[test]
fn html_weighted_breakdown_section_has_elm_table_mount() {
    // Phase 5 moved this section's two state-scoped tables (Merged PRs/
    // Closed PRs) client-side into `WeightedBreakdownTable.elm`, mirroring
    // `html_churn_section_has_elm_table_mount`: the server only emits one
    // empty mount point plus its JSON flags, not the table rows/GRAND
    // TOTAL rows themselves (sort/filter/content are asserted against in
    // `WeightedBreakdownTableTest.elm`/`TableTest.elm`, not here). Not
    // gated behind `--charts` -- sort/filter was always-on functionality
    // for this table too, same as Churn's own mount (`charts: false`
    // below still gets it, see `has_elm_table_mount`).
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    // Collapsed by default -- no `open` attribute on `<details>`.
    // One scored merged PR (201) plus one scored closed PR (203).
    assert!(text.contains("Weighted Change Breakdown (2 PRs)"));
    assert!(text.contains("id=\"weighted-breakdown-table-root\""));
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
    assert!(text.contains("Elm.Main.init"));

    // Must come before the Report section, must not leak into it. Find
    // the actual heading's `<details><summary><h2...` markup, not the
    // "Contents" nav's link to it (same heading text, earlier in the
    // document). Anchored on the heading text itself since every
    // section's `<details>` now shares the same collapsed opening tag.
    let breakdown_idx = text
        .find("<details>\n<summary><h2 style=\"display:inline\">Weighted Change Breakdown")
        .unwrap();
    let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
    assert!(breakdown_idx < report_idx);

    let breakdown_section = &text[breakdown_idx..report_idx];
    // Orientation blurb is its own bulleted sub-section, before the mount.
    let orientation_idx = breakdown_section
        .find("<h4>How to read this table</h4>")
        .unwrap();
    let mount_idx = breakdown_section
        .find("id=\"weighted-breakdown-table-root\"")
        .unwrap();
    assert!(orientation_idx < mount_idx);

    let report_section = &text[report_idx..];
    // Checks for the actual mount `<div>`, not the bare id string -- the
    // latter also appears, legitimately, inside `ElmMountScript`'s own
    // `mounts` array literal (`templates/shared/elm_mount.js`).
    assert!(!report_section.contains("<div id=\"weighted-breakdown-table-root\">"));
}

#[test]
fn html_embeds_weighted_loc_breakdown_rows_as_json_flags_for_elm_table_mount() {
    // Same "assert on the decoded JSON payload, not an HTML string"
    // convention as `html_embeds_churn_rows_as_json_flags_for_elm`: the
    // table's own sort/filter/rendered cells (including both states'
    // GRAND TOTAL rows) are `WeightedBreakdownTableTest.elm`'s
    // responsibility, this only guards the Rust->JSON handoff.
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    let payload = page_data_rows(&text);

    // The whole `rows` slice is embedded, same convention as every other
    // mount -- not just the scored breakdown rows.
    let titles: Vec<&str> = payload
        .iter()
        .filter_map(|row| row["identity"]["title"].as_str())
        .collect();
    assert!(titles.contains(&"Refactor move-detection scoring"));
    assert!(titles.contains(&"Attempt async retry rework (declined)"));
    // PR 202 scored "unavailable" (no breakdown) is still embedded --
    // `WeightedBreakdownTable.elm` itself is responsible for skipping it
    // client-side (no `breakdown` field to score on), not Rust.
    assert!(titles.contains(&"Bump dependency pin"));
}

#[test]
fn html_weighted_loc_breakdown_has_elm_chart_mount_when_enabled() {
    // Phase 4 moved this gallery's six charts (Novelty, Net Direction,
    // Reuse Volume, Move Locality, Artifact, Production-vs-Test) client-
    // side into `WeightedBreakdown.elm`, mirroring `render_elm_monthly_trends_mount`:
    // the server only emits one empty mount point plus its JSON flags,
    // not the chart titles/pixels themselves (those are asserted against
    // in `WeightedBreakdownTest.elm`, not here).
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let text = render_html(&rows, true, &EffortWeights::default());
    let breakdown_idx = text
        .find("<details>\n<summary><h2 style=\"display:inline\">Weighted Change Breakdown")
        .unwrap();
    let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
    let breakdown_section = &text[breakdown_idx..report_idx];

    assert!(breakdown_section.contains("<h3>Charts</h3>"));
    assert!(breakdown_section.contains("id=\"weighted-breakdown-chart-root\""));
    // The payload itself lives in the one shared `#page-data` tag
    // (`render_elm_page_data_script`), emitted once at the very end of the
    // document alongside the Elm bundle -- not scoped to this section's
    // own `<details>` block the way each mount's own data tag used to be,
    // so this checks the whole document, not `breakdown_section`.
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
}

#[test]
fn html_embeds_weighted_loc_breakdown_rows_as_json_flags_for_elm() {
    // Same "assert on the decoded JSON payload, not an HTML string"
    // convention as `html_embeds_monthly_trend_rows_as_json_flags_for_elm`:
    // the chart's own pixels/tooltips are `WeightedBreakdownTest.elm`'s
    // responsibility, this only guards the Rust->JSON handoff. Reads the
    // one shared `#page-data` tag, same as every other mount -- this
    // gallery's own per-mount data tag no longer exists at all
    // post-consolidation (`render_elm_page_data_script`).
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let text = render_html(&rows, true, &EffortWeights::default());
    let payload = page_data_rows(&text);

    // The whole `rows` slice is embedded, same convention as the monthly-
    // trends mount -- not just the merged/closed breakdown rows -- so the
    // scored PR titles below sit alongside every other row this document
    // carries.
    let titles: Vec<&str> = payload
        .iter()
        .filter_map(|row| row["identity"]["title"].as_str())
        .collect();
    assert!(titles.contains(&"Refactor move-detection scoring"));
    assert!(titles.contains(&"Attempt async retry rework (declined)"));
}

#[test]
fn html_weighted_loc_breakdown_charts_absent_when_charts_disabled() {
    // Not a bare `!text.contains("weighted-breakdown-chart-root")`: the
    // section's table mount is never gated on `--charts` (see
    // `html_weighted_breakdown_section_has_elm_table_mount`), so
    // `ElmMountScript` is always pulled in here regardless -- and its own
    // JS source (`templates/shared/elm_mount.js`) mentions every known
    // mount id, including this chart's, regardless of whether that
    // mount's div is actually on the page. What must be absent is the
    // mount div/data tag themselves, not the bare id string anywhere in
    // the document (same reasoning as
    // `html_weighted_loc_breakdown_charts_absent_when_no_merged_rows`).
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    assert!(text.contains("Weighted Change Breakdown"));
    assert!(!text.contains("<div id=\"weighted-breakdown-chart-root\">"));
}

#[test]
fn html_weighted_loc_breakdown_charts_absent_when_no_merged_rows() {
    // Charts are merged-PRs-only: with only closed/declined rows scored,
    // the section still renders (table-only) but gets no chart mount
    // even with `--charts` on.
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    let mut rows = sample_rows();
    // Skip index 0 (the merged, scored PR 201); keep the "unavailable"
    // PR 202 and the closed, scored PR 203.
    rows.extend(sample_weighted_loc_breakdown_rows().into_iter().skip(1));

    let text = render_html(&rows, true, &EffortWeights::default());
    assert!(text.contains("Weighted Change Breakdown"));
    // "Closed PRs (1)" is rendered client-side by
    // `WeightedBreakdownTable.elm` now, not asserted against here --
    // see `html_embeds_weighted_loc_breakdown_rows_as_json_flags_for_elm_table_mount`
    // for the JSON payload this heading's row count is derived from.
    // Not a bare `!text.contains("weighted-breakdown-chart-root")`: with
    // `sample_rows()` also providing delivered users, `ElmMountScript` is
    // still pulled in for that *other* mount -- and its own JS source
    // (`templates/shared/elm_mount.js`) mentions every known mount id,
    // including this one, regardless of whether that mount's div is
    // actually on the page. What must be absent is the mount div/data
    // tag themselves, not the bare id string anywhere in the document.
    assert!(!text.contains("<div id=\"weighted-breakdown-chart-root\">"));
}

#[test]
fn html_renders_contents_nav_linking_every_h2_section_in_order_with_working_anchors() {
    use super::super::test_fixtures::{
        sample_churn_file_rows, sample_loc_velocity_rows, sample_weighted_loc_breakdown_rows,
    };
    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());
    rows.extend(sample_churn_file_rows());
    rows.extend(sample_weighted_loc_breakdown_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    let nav_start = text.find("<nav class=\"toc\" id=\"contents\">").unwrap();
    let nav_end = text.find("</nav>").unwrap() + "</nav>".len();
    let nav = &text[nav_start..nav_end];

    // One link per section, each pointing at a real `id="..."` that
    // exists exactly once later in the document -- on an empty `<a>`
    // right after that section's `</summary>` (not on the `<h2>` itself;
    // see `inject_heading_anchors`'s doc comment for why), in the same
    // order the sections themselves appear. Delivered (Merged) Summary
    // is deliberately absent: its `<h2>` moved entirely into
    // `DeliveredSummaryTable.elm` (the `<details>`/legend/TOC phase's
    // pilot), so `inject_heading_anchors`'s static `<h2>` scan no longer
    // sees it at all -- it drops out of this Contents nav until the TOC
    // itself is redesigned to read section titles from Elm too.
    let expected_titles = [
        "LOC Velocity by User",
        "High-Churn Files (3 files)",
        "Weighted Change Breakdown (2 PRs)",
        "Detailed LOC Report",
    ];
    let mut last_nav_pos = 0;
    let mut last_heading_pos = nav_end;
    for title in expected_titles {
        let link_text = format!(">{title}</a>");
        let nav_pos = nav
            .find(&link_text)
            .unwrap_or_else(|| panic!("nav missing link text {link_text:?} in {nav:?}"));
        assert!(
            nav_pos >= last_nav_pos,
            "nav link {title:?} out of document order"
        );
        last_nav_pos = nav_pos;

        let href_marker = {
            let before_link = &nav[..nav_pos];
            let href_start = before_link.rfind("href=\"#").unwrap() + "href=\"#".len();
            let href_end = before_link[href_start..].find('"').unwrap() + href_start;
            before_link[href_start..href_end].to_string()
        };
        let id_marker = format!("{title}</h2></summary><a id=\"{href_marker}\"></a>");
        let heading_pos = text.find(&id_marker).unwrap_or_else(|| {
            panic!("no section has {id_marker:?} matching nav link for {title:?}")
        });
        assert!(
            heading_pos > last_heading_pos,
            "heading {title:?} not in document order after previous section"
        );
        last_heading_pos = heading_pos;
    }
}

#[test]
fn html_toc_anchor_for_a_collapsed_section_sits_in_details_content_not_in_summary() {
    // Regression test for "clicking a Contents link on a collapsed
    // section (e.g. High-Churn Files) scrolled to the heading but left
    // the table hidden": the browser's native fragment-navigation
    // auto-open behavior for `<details>` only fires when the target is
    // in the content *after* `</summary>`, never for a target inside
    // `<summary>` itself (which is always visible regardless of `open`).
    // So the anchor must land after `</summary>`, not on the `<h2>`.
    use super::super::test_fixtures::sample_churn_file_rows;
    let mut rows = sample_rows();
    rows.extend(sample_churn_file_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    assert!(
        text.contains(
            "High-Churn Files (3 files)</h2></summary><a id=\"high-churn-files-3-files\"></a>"
        ),
        "collapsed section's anchor must sit right after </summary>, not inside it: {text}"
    );
    // The `<h2>` itself carries no id now -- the <a> right after
    // </summary> is the sole, authoritative anchor target.
    assert!(!text.contains("<h2 style=\"display:inline\" id="));
}

#[test]
fn html_every_section_is_collapsed_by_default() {
    // User's explicit ask: "render all the sections as folded, so that
    // the user can only goto the necessary section" -- every top-level
    // section (not just High-Churn Files/Weighted Change Breakdown,
    // which were already collapsed) must render as a closed `<details>`
    // with no `open` attribute, leaving a Contents nav click (which
    // auto-expands the target, see the anchor-placement test above) as
    // the only way to reveal any one section's content.
    use super::super::test_fixtures::{
        sample_churn_file_rows, sample_loc_velocity_rows, sample_open_rows,
        sample_weighted_loc_breakdown_rows,
    };
    let mut rows = sample_rows();
    rows.push(Row {
        module: Some(ModuleInfo {
            module: "Comms".to_string(),
            prs: 3,
            file_count: 4,
            delivered: ModuleEffortTotals {
                prs: 2,
                file_count: 3,
                lines: LineTotal::new(40, 5),
            },
            closed: ModuleEffortTotals {
                prs: 1,
                file_count: 1,
                lines: LineTotal::new(10, 2),
            },
            no_activity: false,
        }),
        ..super::super::test_fixtures::base_row(RowType::Module, "")
    });
    rows.extend(sample_loc_velocity_rows());
    rows.extend(sample_churn_file_rows());
    rows.extend(sample_weighted_loc_breakdown_rows());
    rows.extend(sample_open_rows());

    let text = render_html(&rows, true, &EffortWeights::default());
    assert!(
        !text.contains("<details open>"),
        "every section must be collapsed by default: {text}"
    );
    // Sanity: every section this fixture is set up to produce is
    // actually present, as a closed `<details>`, so the assertion above
    // isn't vacuously true over a document missing most sections.
    // Delivered (Merged) Summary is deliberately absent from this list:
    // it no longer gets a server-rendered `<details>` at all -- its own
    // disclosure widget is `DeliveredSummaryTable.elm`'s `Html.details []`
    // now (collapsed by construction, no `open` attribute ever added;
    // see that module's own tests, folded into `MainTest.elm`).
    for heading in [
        "Module Summary",
        "LOC Velocity by User",
        "Detailed LOC Report",
        "Open/WIP PRs",
        "High-Churn Files",
        "Weighted Change Breakdown",
    ] {
        assert!(
            text.contains(&format!(
                "<details>\n<summary><h2 style=\"display:inline\">{heading}"
            )),
            "expected a collapsed <details> section for {heading:?}"
        );
    }
}

#[test]
fn html_omits_contents_nav_when_fewer_than_two_sections() {
    // Delivered (Merged) Summary's `<h2>` moved entirely into
    // `DeliveredSummaryTable.elm` (the `<details>`/legend/TOC phase's
    // pilot), so it's no longer one of `inject_heading_anchors`'s own
    // `<h2>` scan hits -- with no charts/module/velocity/churn/
    // breakdown/open-PR rows, "Detailed LOC Report" is now the *only*
    // section left for the base fixture, so `render_toc_html`'s own
    // `toc.len() < 2` guard (exercised directly below) means no nav at
    // all renders for it anymore. Adding one Module row back brings the
    // count to two and exercises the >=2 branch.
    assert_eq!(render_toc_html(&[]), "");
    assert_eq!(
        render_toc_html(&[("only".to_string(), "Only Section".to_string())]),
        ""
    );

    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!text.contains("<nav class=\"toc\" id=\"contents\">"));
    assert!(!text.contains("a class=\"back-to-contents\""));

    use crate::row_builders::module_row_no_activity;
    let mut rows = sample_rows();
    rows.push(module_row_no_activity("Util"));
    let text = render_html(&rows, false, &EffortWeights::default());
    assert!(text.contains("<nav class=\"toc\" id=\"contents\">"));
    assert_eq!(text.matches("<li>").count(), 2);
    // Back to Contents control appears too, gated on the same >=2 guard.
    assert!(text.contains("a class=\"back-to-contents\""));
}

#[test]
fn html_renders_kpi_strip_mount_before_the_contents_nav() {
    // Renamed from `html_renders_kpi_stat_card_strip_before_the_contents_nav`:
    // the card strip itself (six cards, GRAND-TOTAL-equivalent figures) is
    // now `KpiStrip.elm`'s responsibility, not asserted here -- see
    // `html_embeds_delivered_summary_rows_as_json_flags_for_elm_table_mount`
    // for the `Total`-row JSON content `KpiStrip.elm` reads the same
    // `summary.delivered`/`summary.closed` fields from. This only guards
    // the mount's presence/placement/bundle.
    //
    // The base fixture alone no longer clears `render_toc_html`'s own
    // `toc.len() < 2` guard (see
    // `html_omits_contents_nav_when_fewer_than_two_sections`'s doc
    // comment on why, post Delivered-Summary-pilot), so a Module row is
    // added here purely to make the Contents nav itself exist to compare
    // positions against.
    use crate::row_builders::module_row_no_activity;
    let mut rows = sample_rows();
    rows.push(module_row_no_activity("Util"));
    let text = render_html(&rows, false, &EffortWeights::default());
    let kpi_idx = text.find("id=\"kpi-strip-root\"").unwrap();
    let nav_idx = text.find("<nav class=\"toc\" id=\"contents\">").unwrap();
    assert!(
        kpi_idx < nav_idx,
        "KPI strip mount must render before the Contents nav"
    );
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
    assert!(text.contains("Elm.Main.init"));
}

#[test]
fn html_omits_kpi_strip_mount_when_no_contributors() {
    // No `Total` rows at all -- `delivered_summary_rows` returns only
    // its synthetic GRAND TOTAL entry, which alone isn't a report worth
    // headlining, same gate `KpiStrip.view`'s own "no `Total` rows"
    // early return mirrors client-side.
    let text = render_html(&[], false, &EffortWeights::default());
    assert!(!text.contains("id=\"kpi-strip-root\""));
}

#[test]
fn html_renders_theme_toggle_mount_right_after_the_h1() {
    // `ThemeToggle.elm`'s mount replaces `webtemplates::ThemeToggleButton`
    // for the CLI report only -- the actual button markup/label/click
    // behavior are that module's responsibility (see `MainTest.elm`'s own
    // `theme_toggle` coverage), this only guards the mount's
    // presence/placement, same convention as every other migrated
    // section's own "has an Elm mount" test.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    let h1_idx = text.find("<h1>LOC Report</h1>").unwrap();
    let mount_idx = text.find("id=\"theme-toggle-root\"").unwrap();
    let kpi_idx = text.find("id=\"kpi-strip-root\"").unwrap();
    assert!(
        h1_idx < mount_idx && mount_idx < kpi_idx,
        "theme toggle mount must render right after <h1>, before the KPI strip"
    );
    assert!(text.contains("Elm.Main.init"));
}

#[test]
fn html_no_longer_renders_the_static_theme_toggle_button_or_its_script() {
    // The static `webtemplates::ThemeToggleButton`/`ThemeToggleScript`
    // pair is still used by the dashboard (`src/dashboard/server.rs`,
    // out of scope for this rewrite) but no longer by the CLI report --
    // `getElementById('theme-toggle')` is unique to the old script
    // (`elm_mount.js`'s port subscriber never looks the button up by id,
    // since `ThemeToggle.elm` owns it directly).
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!text.contains("getElementById('theme-toggle')"));
    assert!(!text.contains("class=\"theme-toggle\" aria-pressed=\"false\">Dark mode</button>"));
}

#[test]
fn html_renders_coefficients_mount_inside_weighted_breakdown_details() {
    // The "Coefficients (Weighted Change Score)" reference moved client-side
    // (`Coefficients.elm`, Phase A of the entire-HTML-rewrite's post-stage-1
    // work) -- `render_html` now only has to place its empty mount point,
    // right where `render_coefficients_html`'s actual tables used to sit,
    // between the legend and (when present) the chart gallery.
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    // Not a bare `.find(">Weighted Change Breakdown (")`: the "Contents"
    // nav links to this section with that same text, and comes first in
    // the document -- anchor on the `<summary><h2>` heading itself instead.
    let section_idx = text
        .find("<summary><h2 style=\"display:inline\">Weighted Change Breakdown (")
        .expect("Weighted Change Breakdown section should be present");
    let section_end = section_idx + text[section_idx..].find("</details>").unwrap();
    let section = &text[section_idx..section_end];

    assert!(section.contains("<div id=\"coefficients-root\"></div>"));
    // The Rust-rendered tables themselves are gone -- this is Elm's job now.
    assert!(!section.contains(">Coefficients (Weighted Change Score)</h3>"));
    assert!(!section.contains("<table class=\"coefficients\">"));
}

#[test]
fn page_data_weights_reflects_overridden_weights_not_hardcoded_defaults() {
    // Guards the display gap this closes: `#page-data`'s `weights` field
    // must carry *this run's* actual weights (defaults merged with any
    // `effort_weights:` config override), not always
    // `EffortWeights::default()` regardless of what produced the report --
    // `Coefficients.elm` only ever renders what it's handed.
    let overridden = EffortWeights {
        complexity: ComplexityWeights {
            complexity_branch: 2.5,
            ..ComplexityWeights::default()
        },
        buckets: BucketWeights {
            bucket_low: 0.42,
            ..BucketWeights::default()
        },
        ..EffortWeights::default()
    };
    let mut rows = sample_rows();
    rows.extend(super::super::test_fixtures::sample_weighted_loc_breakdown_rows());
    let text = render_html(&rows, false, &overridden);

    let open_tag = "<script type=\"application/json\" id=\"page-data\">";
    let start = text.find(open_tag).unwrap() + open_tag.len();
    let end = start + text[start..].find("</script>").unwrap();
    let payload: serde_json::Value = serde_json::from_str(&text[start..end]).unwrap();

    assert_eq!(payload["weights"]["complexity"]["complexity_branch"], 2.5);
    assert_eq!(payload["weights"]["buckets"]["bucket_low"], 0.42);
    assert_ne!(payload["weights"]["complexity"]["complexity_branch"], 1.3);
}

