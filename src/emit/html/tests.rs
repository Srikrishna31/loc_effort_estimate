#![allow(clippy::unwrap_used)]
use super::super::test_fixtures::sample_rows;
use super::*;
use crate::rows::{LineTotal, ModuleEffortTotals, ModuleInfo, RowLineCounts};
use crate::weighted_loc::{BucketWeights, ComplexityWeights};

#[test]
fn html_has_three_tables_with_expected_content() {
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(text.contains(">Detailed LOC Report</h2>"));
    assert!(text.contains(">Delivered (Merged) Summary</h2>"));
    // No combined ">Legend</h2>" section -- Delivered Summary gets its
    // own "<h3>Legend</h3>" sub-section, and the Report section gets one
    // combined "<h3>Legend</h3>" that also documents the Open/WIP PRs
    // table (see `html_renders_open_prs_section_after_report_when_present`)
    // -- not a separate one per table.
    assert!(!text.contains(">Legend</h2>"));
    assert_eq!(text.matches("<h3>Legend</h3>").count(), 2);
    assert!(text.contains("<th>User</th>"));
    assert!(text.contains("<th data-agg=\"sum\">Production Lines Added</th>"));
    assert!(text.contains("<th data-agg=\"sum\">Test Lines Added</th>"));
    // Delivered Summary leads the document, ahead of Report.
    let summary_idx = text.find(">Delivered (Merged) Summary</h2>").unwrap();
    let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
    assert!(summary_idx < report_idx);
    // Delivered Summary headers: Production/Test right after Delivered
    // PRs, no New/Modified Lines Added columns. Its own legend
    // (between it and Report) covers only Delivered columns.
    let summary_section = &text[summary_idx..report_idx];
    assert!(summary_section.contains(
        "<th>User</th><th data-agg=\"sum\">Delivered PRs</th><th data-agg=\"sum\">Production Lines Added</th><th data-agg=\"sum\">Test Lines Added</th>"
    ));
    assert!(!summary_section.contains("New Lines Added"));
    assert!(!summary_section.contains("Modified Lines Added"));
    assert!(summary_section.contains("<h3>Legend</h3>"));
    assert!(summary_section.contains("Avg Delivered Lines/PR"));
    assert!(!summary_section.contains("Row types"));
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
    assert!(text.contains("<script type=\"application/json\" id=\"report-table-data\">"));
    assert!(text.contains("Elm.Main.init"));
}

#[test]
fn html_embeds_report_rows_as_json_flags_for_elm_table_mount() {
    // Same "assert on the decoded JSON payload, not an HTML string"
    // convention as `html_embeds_churn_rows_as_json_flags_for_elm`: the
    // table's own sort/filter/rendered cells (PR link, GRAND TOTAL row,
    // subtotal/total/file-row shading) are `ReportTable.elm`'s
    // responsibility, this only guards the Rust->JSON handoff.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    let open_tag = "<script type=\"application/json\" id=\"report-table-data\">";
    let start = text.find(open_tag).expect("flags script present") + open_tag.len();
    let end = text[start..].find("</script>").expect("flags script closed") + start;
    let payload: Vec<serde_json::Value> =
        serde_json::from_str(&text[start..end]).expect("flags payload is valid JSON");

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
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    // Delivered Summary is the only `table.data-table` in the base
    // fixture now -- Detailed LOC Report moved to an Elm mount (Phase 5,
    // see `html_report_table_section_has_elm_table_mount`), and there's
    // no Module Summary/LOC Velocity/churn/weighted-loc/open rows here.
    assert_eq!(text.matches("<table class=\"data-table\">").count(), 1);
    // The legend table (sample fixture has no coefficients section)
    // never gets the class.
    assert!(text.contains("<table class=\"legend\">"));
    assert!(!text.contains("<table class=\"legend data-table\">"));
    // The controls script is present exactly once, after the last
    // table, right before the closing </body>.
    let needle = "querySelectorAll('table.data-table')";
    assert_eq!(text.matches(needle).count(), 1);
    let script_idx = text.find(needle).unwrap();
    let body_close_idx = text.rfind("</body>").unwrap();
    assert!(script_idx < body_close_idx);
    let last_table_idx = text.rfind("</table>").unwrap();
    assert!(last_table_idx < script_idx);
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
    for expected in [
        ">Delivered (Merged) Summary</h2>",
        ">Module Summary</h2>",
        ">LOC Velocity by User</h2>",
        ">High-Churn Files",
        ">Weighted Change Breakdown",
        ">Detailed LOC Report</h2>",
        ">Open/WIP PRs</h2>",
    ] {
        assert!(text.contains(expected), "missing section: {expected}");
    }
    // One `data-table` per rendered section above except High-Churn
    // Files, Weighted Change Breakdown, Detailed LOC Report, and
    // Open/WIP PRs (Phase 5 moved all four tables into Elm mounts, see
    // `html_churn_section_has_elm_table_mount`/
    // `html_weighted_breakdown_section_has_elm_table_mount`/
    // `html_report_table_section_has_elm_table_mount`/
    // `html_open_prs_table_section_has_elm_table_mount` -- no
    // server-rendered `table.data-table` for any of the four anymore).
    // Only Delivered (Merged) Summary, Module Summary, and LOC Velocity
    // remain.
    assert_eq!(text.matches("<table class=\"data-table\">").count(), 3);
}

#[test]
fn html_renders_module_summary_section_when_present() {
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
    assert!(text.contains(
        "<th>Module</th><th data-agg=\"sum\">Delivered PRs</th><th data-agg=\"sum\">Delivered Files</th>"
    ));
    assert!(!text.contains("Worked On"));
    assert!(text.contains(
        "<tr><td>Comms</td><td>2</td><td>3</td><td>40</td><td>5</td><td>35</td><td>1</td><td>7</td><td>1</td><td>6</td></tr>"
    ));
    // A single module's totals equal the GRAND TOTAL row's, styled the
    // same as the main table's grand-total row.
    assert!(text.contains(
        "<tr class=\"grand-total\"><td>GRAND TOTAL</td><td>2</td><td>3</td><td>40</td><td>5</td><td>35</td><td>1</td><td>7</td><td>1</td><td>6</td></tr>"
    ));
    // Module Summary now sits right after Delivered Summary, ahead of
    // Report -- not after it.
    let summary_idx = text.find(">Delivered (Merged) Summary</h2>").unwrap();
    let module_idx = text.find(">Module Summary</h2>").unwrap();
    let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
    assert!(summary_idx < module_idx);
    assert!(module_idx < report_idx);
    // Module rows must not leak into the Detailed LOC Report table --
    // now enforced client-side by `ReportTable.elm`'s own
    // `isReportRowType` (`GT.Module -> False`), not here: the Report
    // mount's JSON payload legitimately carries the *whole* `rows`
    // slice, same convention as every other mount (see
    // `html_embeds_report_rows_as_json_flags_for_elm_table_mount`), so
    // a bare `!report_section.contains("Comms")` would be a false
    // guarantee now.
    // The Module Summary's own legend sits between it and Report.
    let module_legend_idx = text[module_idx..report_idx]
        .find("<h3>Legend</h3>")
        .unwrap()
        + module_idx;
    assert!(module_legend_idx > module_idx);
    assert!(module_legend_idx < report_idx);
    let module_legend_section = &text[module_legend_idx..report_idx];
    assert!(module_legend_section.contains("N/A row (no activity)"));
    assert!(!module_legend_section.contains("Row types"));
}

#[test]
fn html_renders_no_activity_module_as_na_with_red_class() {
    use crate::row_builders::module_row_no_activity;
    let mut rows = sample_rows();
    rows.push(module_row_no_activity("Util"));

    let text = render_html(&rows, false, &EffortWeights::default());
    assert!(text.contains(
        "<tr class=\"module-no-activity\"><td>Util</td><td>N/A</td><td>N/A</td><td>N/A</td><td>N/A</td><td>N/A</td><td>N/A</td><td>N/A</td><td>N/A</td><td>N/A</td></tr>"
    ));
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
    assert!(!text.contains("Opened vs Merged PRs by Month"));
    // Not a bare `!text.contains("2026-08")`: the Report mount's own JSON
    // flags payload legitimately embeds the *whole* `rows` slice,
    // including these monthly-trend rows' month labels, same convention
    // as every other mount (see
    // `html_embeds_report_rows_as_json_flags_for_elm_table_mount`). What
    // must be absent is the monthly-trends chart's own mount div/data
    // tag, not the bare "2026-08" string anywhere in the document (same
    // reasoning as `html_weighted_loc_breakdown_charts_absent_when_charts_disabled`).
    assert!(!text.contains("<div id=\"monthly-trends-chart-root\">"));
    assert!(!text.contains("id=\"monthly-trends-chart-data\">"));
}

#[test]
fn html_folds_monthly_trends_chart_into_the_one_charts_gallery() {
    // No separate "Monthly Trends" heading/section and no separate
    // legend -- the chart is just another tile in the same "Charts"
    // gallery as the Delivered charts, and its own per-series legend
    // (drawn client-side by elm-charts, see `render_elm_monthly_trends_mount`)
    // is all a reader needs.
    use super::super::test_fixtures::sample_monthly_trend_rows;
    let mut rows = sample_rows();
    rows.extend(sample_monthly_trend_rows());

    let text = render_html(&rows, true, &EffortWeights::default());
    assert!(!text.contains(">Monthly Trends</h2>"));
    assert!(text.contains("Opened vs Merged PRs by Month"));
    // Exactly one "Charts" gallery in the whole document.
    assert_eq!(text.matches("<h3>Charts</h3>").count(), 1);
    let charts_idx = text.find("<h3>Charts</h3>").unwrap();
    let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
    let charts_section = &text[charts_idx..report_idx];
    assert!(charts_section.contains("Opened vs Merged PRs by Month"));
    // Delivered charts are now `DeliveredCharts.elm`'s mount (see
    // `html_has_all_charts_when_enabled`); its title text is no longer
    // server-rendered, only the mount point is.
    assert!(charts_section.contains("id=\"delivered-charts-chart-root\""));
    // No Column/Meaning legend table for Monthly Trends anymore --
    // only the Delivered Summary and Report tables' legends exist
    // (Module Summary is absent here, same baseline as
    // `html_has_three_tables_with_expected_content`'s count of 2).
    assert_eq!(text.matches("<h3>Legend</h3>").count(), 2);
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
    let open_tag = "<script type=\"application/json\" id=\"monthly-trends-chart-data\">";
    let start = text.find(open_tag).expect("flags script present") + open_tag.len();
    let end = text[start..].find("</script>").expect("flags script closed") + start;
    let payload: Vec<serde_json::Value> =
        serde_json::from_str(&text[start..end]).expect("flags payload is valid JSON");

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
    let text = render_html(&sample_rows(), true, &EffortWeights::default());
    assert!(!text.contains("Monthly Trends"));
    assert!(!text.contains("Opened vs Merged PRs by Month"));
}

#[test]
fn html_omits_module_summary_section_when_absent() {
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!text.contains("Module Summary"));
}

#[test]
fn html_escapes_special_characters() {
    // Delivered Summary's own `<td>{user}</td>` cell is the one place
    // sample row content still becomes Rust-rendered HTML body text --
    // Detailed LOC Report/Open-WIP PRs row content (where `title` used
    // to render) moved into a client-side JSON payload inside a
    // `<script type="application/json">` block, which the browser never
    // parses as HTML to begin with (only its own `</script>` sequence is
    // neutralized, not HTML-escaped -- see
    // `html_embeds_report_rows_as_json_flags_for_elm_table_mount`'s doc
    // comment), so mutating `title` there wouldn't exercise `html_escape`
    // at all anymore.
    let mut rows = sample_rows();
    let total_row = rows
        .iter_mut()
        .find(|r| matches!(r.identity.row_type, RowType::Total))
        .expect("sample_rows has a Total row");
    total_row.identity.user = "Fix <script>alert('x')</script> & \"quote\"".to_string();
    let text = render_html(&rows, false, &EffortWeights::default());
    // Delivered Summary's own cell is properly HTML-escaped.
    assert!(text.contains("&lt;script&gt;"));
    assert!(text.contains("&amp;"));
    assert!(text.contains("&quot;quote&quot;"));
    // Not `!text.contains("<script>alert")`: the Report mount's JSON
    // flags payload always embeds the *whole* `rows` slice (this same
    // Total row included), and JSON string escaping only neutralizes
    // `"`/`\`/control chars, not `<`/`>` -- so the raw value legitimately
    // also appears there, inert, inside a `<script type="application/
    // json">` block the browser never parses as HTML. What must hold is
    // that the value can't prematurely close *that* container: its own
    // `</script>` sequence is neutralized to `<\/script>`.
    assert!(!text.contains("<script>alert('x')</script>"));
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
    // into `DeliveredCharts.elm`, mirroring
    // `html_weighted_loc_breakdown_has_elm_chart_mount_when_enabled`: the
    // server only emits one empty mount point plus its JSON flags, not
    // the chart titles/pixels themselves (those are asserted against in
    // `DeliveredChartsTest.elm`, not here).
    let text = render_html(&sample_rows(), true, &EffortWeights::default());
    assert!(text.contains("<h3>Charts</h3>"));
    assert!(text.contains("id=\"delivered-charts-chart-root\""));
    assert!(
        text.contains("<script type=\"application/json\" id=\"delivered-charts-chart-data\">")
    );
    // Charts come right after the Delivered Summary and before Report/
    // Legend, same ordering as the XLSX Delivered sheet.
    let summary_idx = text.find(">Delivered (Merged) Summary</h2>").unwrap();
    let charts_idx = text.find("<h3>Charts</h3>").unwrap();
    let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
    assert!(summary_idx < charts_idx);
    assert!(charts_idx < report_idx);
    // The Delivered Summary's own legend sits between the table and the
    // charts, since it immediately follows the table it belongs to. The
    // JSON flags payload carries every row's user name regardless of
    // GRAND TOTAL filtering (that's now `DeliveredCharts.elm`'s own
    // `userEntries` responsibility, client-side), so both real users'
    // names still appear somewhere in this section.
    let charts_section = &text[charts_idx..report_idx];
    assert!(charts_section.contains("Krishna Addepalli"));
    assert!(charts_section.contains("Bhargav Nammi"));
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
    // One legend for Delivered Summary, plus one COMBINED legend
    // covering both the Report and Open/WIP PRs tables (item 8) --
    // not three separate ones.
    assert_eq!(text.matches("<h3>Legend</h3>").count(), 2);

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
    assert!(text.contains("<script type=\"application/json\" id=\"open-prs-table-data\">"));
    assert!(text.contains("Elm.Main.init"));
}

#[test]
fn html_omits_open_prs_table_mount_when_no_open_rows() {
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!text.contains("<div id=\"open-prs-table-root\">"));
    assert!(!text.contains("id=\"open-prs-table-data\">"));
}

#[test]
fn html_embeds_open_prs_rows_as_json_flags_for_elm_table_mount() {
    // Same "assert on the decoded JSON payload, not an HTML string"
    // convention as `html_embeds_report_rows_as_json_flags_for_elm_table_mount`.
    use super::super::test_fixtures::sample_open_rows;
    let mut rows = sample_rows();
    rows.extend(sample_open_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    let open_tag = "<script type=\"application/json\" id=\"open-prs-table-data\">";
    let start = text.find(open_tag).expect("flags script present") + open_tag.len();
    let end = text[start..].find("</script>").expect("flags script closed") + start;
    let payload: Vec<serde_json::Value> =
        serde_json::from_str(&text[start..end]).expect("flags payload is valid JSON");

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
    use super::super::test_fixtures::sample_loc_velocity_rows;
    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    assert!(text.contains(">LOC Velocity by User</h2>"));
    assert!(text.contains(
        "<th>User</th><th>2026-08 PRs Opened</th><th>2026-08 PRs Merged</th><th>2026-08 Added</th><th>2026-08 Removed</th><th>2026-09 PRs Opened</th><th>2026-09 PRs Merged</th><th>2026-09 Added</th><th>2026-09 Removed</th>"
    ));
    assert!(text.contains(
        "<tr><td>Krishna Addepalli</td><td>3</td><td>2</td><td>120</td><td>10</td><td>0</td><td>0</td><td>0</td><td>0</td></tr>"
    ));
    assert!(text.contains(
        "<tr><td>Bhargav Nammi</td><td>1</td><td>1</td><td>40</td><td>5</td><td>2</td><td>2</td><td>75</td><td>8</td></tr>"
    ));

    // Own section ahead of Report, with its own legend in between --
    // never leaking its rows into the Report table.
    let velocity_idx = text.find(">LOC Velocity by User</h2>").unwrap();
    let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
    assert!(velocity_idx < report_idx);
    let velocity_section = &text[velocity_idx..report_idx];
    assert!(velocity_section.contains("<h3>Legend</h3>"));
    let report_section = &text[report_idx..];
    assert!(!report_section.contains("2026-08 PRs Opened"));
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
    assert!(!text.contains("id=\"loc-velocity-chart-data\">"));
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
    assert!(text.contains("<script type=\"application/json\" id=\"loc-velocity-chart-data\">"));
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
    assert!(text.contains("<script type=\"application/json\" id=\"churn-table-data\">"));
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
    let open_tag = "<script type=\"application/json\" id=\"churn-table-data\">";
    let start = text.find(open_tag).expect("flags script present") + open_tag.len();
    let end = text[start..].find("</script>").expect("flags script closed") + start;
    let payload: Vec<serde_json::Value> =
        serde_json::from_str(&text[start..end]).expect("flags payload is valid JSON");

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
    assert!(text.contains("<script type=\"application/json\" id=\"weighted-breakdown-table-data\">"));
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
    let open_tag = "<script type=\"application/json\" id=\"weighted-breakdown-table-data\">";
    let start = text.find(open_tag).expect("flags script present") + open_tag.len();
    let end = text[start..].find("</script>").expect("flags script closed") + start;
    let payload: Vec<serde_json::Value> =
        serde_json::from_str(&text[start..end]).expect("flags payload is valid JSON");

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
    assert!(breakdown_section.contains(
        "<script type=\"application/json\" id=\"weighted-breakdown-chart-data\">"
    ));
}

#[test]
fn html_embeds_weighted_loc_breakdown_rows_as_json_flags_for_elm() {
    // Same "assert on the decoded JSON payload, not an HTML string"
    // convention as `html_embeds_monthly_trend_rows_as_json_flags_for_elm`:
    // the chart's own pixels/tooltips are `WeightedBreakdownTest.elm`'s
    // responsibility, this only guards the Rust->JSON handoff. Unlike
    // the monthly-trends mount, this payload is scoped to the Weighted
    // Change Breakdown gallery's own `<details>` block (there can be more
    // than one `<script type="application/json">` tag in the document).
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let text = render_html(&rows, true, &EffortWeights::default());
    let open_tag = "<script type=\"application/json\" id=\"weighted-breakdown-chart-data\">";
    let start = text.find(open_tag).expect("flags script present") + open_tag.len();
    let end = text[start..].find("</script>").expect("flags script closed") + start;
    let payload: Vec<serde_json::Value> =
        serde_json::from_str(&text[start..end]).expect("flags payload is valid JSON");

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
    assert!(!text.contains("id=\"weighted-breakdown-chart-data\">"));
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
    assert!(!text.contains("id=\"weighted-breakdown-chart-data\">"));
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
    // order the sections themselves appear.
    let expected_titles = [
        "Delivered (Merged) Summary",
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
    for heading in [
        "Delivered (Merged) Summary",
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
    // Only "Delivered (Merged) Summary" and "Detailed LOC Report" exist,
    // but with no charts/module/velocity/churn/breakdown/open-PR rows
    // there's only the one real jump target worth noting here: a lone
    // remaining section shouldn't get a one-entry nav of its own. With
    // the base fixture both sections are always present, so assert the
    // nav still appears but with exactly those two entries, covering
    // the >=2 branch; `render_toc_html`'s own `toc.len() < 2` guard is
    // exercised directly below.
    assert_eq!(render_toc_html(&[]), "");
    assert_eq!(
        render_toc_html(&[("only".to_string(), "Only Section".to_string())]),
        ""
    );

    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(text.contains("<nav class=\"toc\" id=\"contents\">"));
    assert_eq!(text.matches("<li>").count(), 2);
    // Back to Contents control appears too, gated on the same >=2 guard.
    assert!(text.contains("a class=\"back-to-contents\""));
}

#[test]
fn html_renders_kpi_stat_card_strip_before_the_contents_nav() {
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    let kpi_idx = text.find("<div class=\"kpi-strip\">").unwrap();
    let nav_idx = text.find("<nav class=\"toc\" id=\"contents\">").unwrap();
    assert!(
        kpi_idx < nav_idx,
        "KPI strip must render before the Contents nav"
    );

    let strip = &text[kpi_idx..nav_idx];
    assert_eq!(strip.matches("<div class=\"kpi-card\">").count(), 6);
    for label in [
        "Contributors",
        "Delivered PRs",
        "Lines Added",
        "Lines Removed",
        "Net Change",
        "Closed PRs",
    ] {
        assert!(
            strip.contains(&format!("class=\"kpi-label\">{label}</div>")),
            "missing KPI card for {label:?}"
        );
    }
    // Grand-total figures line up with the Delivered (Merged) Summary
    // table's own GRAND TOTAL row for the same fixture (two
    // contributors: Krishna Addepalli, Bhargav Nammi).
    assert!(
        strip.contains(
            "<div class=\"kpi-value\">2</div><div class=\"kpi-label\">Contributors</div>"
        )
    );
}

#[test]
fn html_omits_kpi_stat_card_strip_when_no_contributors() {
    // No `Total` rows at all -- `delivered_summary_rows` returns only
    // its synthetic GRAND TOTAL entry, which alone isn't a report
    // worth headlining. (The CSS rule for `.kpi-strip` is always in
    // the shared head template regardless, so check for the actual
    // element, not just the class name appearing anywhere in the document.)
    let text = render_html(&[], false, &EffortWeights::default());
    assert!(!text.contains("<div class=\"kpi-strip\">"));
}

#[test]
fn html_renders_one_coefficients_sub_table_per_head() {
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    let coeff_idx = text
        .find(">Coefficients (Weighted Change Score)</h3>")
        .unwrap();
    // `</details>` isn't unique anymore -- every top-level section is
    // its own `<details>` now (item 3), so find the next one *after*
    // `coeff_idx`, not the document's first.
    let coeff_end = coeff_idx + text[coeff_idx..].find("</details>").unwrap();
    let coeff_section = &text[coeff_idx..coeff_end];

    // One <h4> + one <table class="coefficients"> per head, in order.
    let heads = [
        ("Novelty Bucket Weights (Added Points)", 7),
        ("Complexity Multiplier", 3),
        ("Content-Type Factors", 5),
        ("Removed Points", 1),
        ("Traceability Pts", 1),
        ("Size Unit", 1),
    ];
    assert_eq!(coeff_section.matches("<h4>").count(), heads.len());
    assert_eq!(
        coeff_section
            .matches("<table class=\"coefficients\">")
            .count(),
        heads.len()
    );

    let mut last_pos = 0;
    for (label, row_count) in heads {
        let h4 = format!("<h4>{label}</h4>");
        let h4_pos = coeff_section
            .find(&h4)
            .unwrap_or_else(|| panic!("missing coefficients sub-table head {label:?}"));
        assert!(h4_pos >= last_pos, "head {label:?} out of order");
        last_pos = h4_pos;

        // The table immediately following this head has exactly
        // `row_count` data rows (one per weight in that category).
        let table_start = coeff_section[h4_pos..]
            .find("<table class=\"coefficients\">")
            .unwrap()
            + h4_pos;
        let table_end = coeff_section[table_start..].find("</table>").unwrap() + table_start;
        let table = &coeff_section[table_start..table_end];
        // Data rows open with `<tr><td>`; the one header row opens with
        // `<tr><th>` instead, so this doesn't double-count it.
        assert_eq!(
            table.matches("<tr><td>").count(),
            row_count,
            "head {label:?} should have {row_count} data row(s)"
        );
    }

    // Spot-check a couple of actual default values render correctly.
    assert!(coeff_section.contains("<td>Low</td><td>0.15</td>"));
    assert!(coeff_section.contains("<td>Branching</td><td>1.30</td>"));
    assert!(coeff_section.contains("<td>Production</td><td>1.00</td>"));
}

#[test]
fn html_coefficients_table_reflects_overridden_weights_not_hardcoded_defaults() {
    // Guards the display gap this closes: the Coefficients reference
    // must show *this run's* actual weights (defaults merged with any
    // `effort_weights:` config override), not always
    // `EffortWeights::default()` regardless of what produced the report.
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
    let coeff_idx = text
        .find(">Coefficients (Weighted Change Score)</h3>")
        .unwrap();
    let coeff_end = coeff_idx + text[coeff_idx..].find("</details>").unwrap();
    let coeff_section = &text[coeff_idx..coeff_end];

    assert!(coeff_section.contains("<td>Branching</td><td>2.50</td>"));
    assert!(coeff_section.contains("<td>Low</td><td>0.42</td>"));
    assert!(!coeff_section.contains("<td>Branching</td><td>1.30</td>"));
}

