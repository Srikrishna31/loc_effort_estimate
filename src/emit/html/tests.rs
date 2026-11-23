#![allow(clippy::unwrap_used)]
use super::super::test_fixtures::sample_rows;
use super::*;
use crate::rows::{LineTotal, ModuleEffortTotals, ModuleInfo, RowLineCounts, RowType};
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

/// The server-rendered markup only, with every `<script>` tag (the
/// shared `#page-data` payload, and -- now that the compiled Elm bundle
/// is the real, up-to-date `templates/shared/app.js` rather than a stale
/// placeholder -- `ElmAppScript`'s own inlined JS) excluded. A migrated
/// section's heading/legend/notice text is still a *string literal*
/// inside that compiled bundle's view code regardless of whether the
/// corresponding Elm model actually has data to render it for, so a bare
/// `text.contains("some heading")` check over the *whole* document would
/// false-positive-fail a "this section renders nothing when its data is
/// absent" assertion even though the mount itself renders nothing at
/// runtime. Use this instead of `text` directly for any such absence
/// check; a presence/order check keyed on a mount `<div>`'s own `id=`
/// attribute is unaffected and doesn't need this scoping.
fn markup_before_scripts(text: &str) -> &str {
    &text[..text.find("<script").unwrap_or(text.len())]
}

#[test]
fn html_renders_delivered_summary_and_report_sections_in_order() {
    // Renamed from `html_has_three_tables_with_expected_content`: no
    // section renders a literal `<table>`, `<h2>`, `<details>`, or
    // `<h3>Legend</h3>` server-side anymore -- every section this phase's
    // migration covers (Delivered Summary, Module Summary, LOC Velocity,
    // Churn, Weighted Breakdown, Report, Open/WIP PRs) is now an Elm
    // mount that renders its own heading/legend/wrapper client-side (see
    // each section's own `html_*_section_has_elm_table_mount` test for
    // the mount-presence/JSON-payload checks that replace this), so this
    // only pins down the server-rendered document's own mount order.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    // Scoped to the `<body>` (not the whole document): `head.html`'s own
    // static CSS carries a `<h2>` *reference* in one of its comments
    // (documenting the jump-nav this file's doc comment says is now dead
    // capability) -- a literal substring match against the whole `text`
    // would false-positive on that comment, not on any actually-rendered
    // heading.
    let body = &text[text.find("<body>").unwrap()..];
    assert!(!body.contains("<h2"));
    assert!(!body.contains("<details"));
    assert!(!body.contains("<h3>Legend</h3>"));

    let summary_idx = text.find("id=\"delivered-summary-table-root\"").unwrap();
    let report_idx = text.find("id=\"report-table-root\"").unwrap();
    assert!(summary_idx < report_idx);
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
    // No server-rendered `<table>` of any kind left in this fixture at
    // all anymore -- every section (Delivered (Merged) Summary, Module
    // Summary, LOC Velocity, Churn, Weighted Breakdown, Detailed LOC
    // Report, Open/WIP PRs) is now an Elm mount reading the one shared
    // `#page-data` JSON payload, rendering its own `data-table`/`legend`
    // tables client-side instead (`Table.elm`/`Legend.elm`). Scoped to
    // the `<body>`: `head.html`'s own static CSS has an unrelated
    // `<table>` mention in a comment (see
    // `html_renders_delivered_summary_and_report_sections_in_order`'s
    // own `<h2>` doc comment for the same head-vs-body scoping note).
    let body = &text[text.find("<body>").unwrap()..];
    assert_eq!(body.matches("<table").count(), 0);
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
    // Every section's own heading/legend/wrapper now lives entirely
    // inside its Elm mount's client-rendered output -- `render_html`
    // itself just drops each section's bare mount `<div>`, unconditionally,
    // regardless of this fixture's data (see
    // `html_delivered_summary_table_section_has_elm_table_mount`/
    // `html_module_summary_table_section_has_elm_table_mount`/
    // `html_churn_section_has_elm_table_mount`/
    // `html_weighted_breakdown_section_has_elm_table_mount`/
    // `html_report_table_section_has_elm_table_mount`/
    // `html_open_prs_table_section_has_elm_table_mount`/
    // `html_loc_velocity_table_section_has_elm_table_mount` for the
    // mount-presence/JSON-payload checks that replace server-rendered
    // heading/legend/table assertions here).
    for id in [
        "delivered-summary-table-root",
        "module-summary-table-root",
        "loc-velocity-table-root",
        "churn-table-root",
        "weighted-breakdown-table-root",
        "report-table-root",
        "open-prs-table-root",
    ] {
        assert!(
            text.contains(&format!("id=\"{id}\"")),
            "missing mount: {id}"
        );
    }
    // Scoped to `<body>`: `head.html`'s own static CSS has an unrelated
    // `<table>` mention in a comment (see
    // `html_data_tables_get_sort_and_filter_controls_but_legend_tables_dont`'s
    // own note on the same scoping).
    let body = &text[text.find("<body>").unwrap()..];
    assert_eq!(body.matches("<table").count(), 0);
}

#[test]
fn html_renders_module_summary_and_legend_sections_in_order() {
    // Renamed from `html_renders_module_summary_section_when_present`:
    // neither the table's cell content, GRAND TOTAL row, heading, nor
    // legend render server-side anymore -- see
    // `html_module_summary_table_section_has_elm_table_mount`/
    // `html_embeds_module_rows_as_json_flags_for_elm_table_mount` for
    // the checks that moved client-side (`ModuleSummaryTable.elm`'s
    // responsibility now). This only pins down the server-rendered
    // mount order: Module Summary's bare `<div>` sits between Delivered
    // Summary's and Report's.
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
    let summary_idx = text.find("id=\"delivered-summary-table-root\"").unwrap();
    let module_idx = text.find("id=\"module-summary-table-root\"").unwrap();
    let report_idx = text.find("id=\"report-table-root\"").unwrap();
    assert!(summary_idx < module_idx);
    assert!(module_idx < report_idx);
}

#[test]
fn html_module_summary_table_section_has_elm_table_mount() {
    // Mirrors `html_delivered_summary_table_section_has_elm_table_mount`:
    // the server only emits one empty mount point plus its JSON flags,
    // not the table rows themselves (sort/filter/content, including the
    // reactive GRAND TOTAL row, no-activity "N/A"/red-row styling, the
    // heading, and the "no `Module` rows at all" presence gate, are all
    // `ModuleSummaryTable.elm`'s responsibility, not asserted against
    // here) -- unconditional now, same as every other migrated section,
    // but a `Module` row is still included here to match
    // `html_embeds_module_rows_as_json_flags_for_elm_table_mount`'s own
    // fixture.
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
    // Not a bare `!text.contains("Monthly Trends")`: the shared
    // `#page-data` payload's `legends.loc_velocity` field unconditionally
    // embeds `loc_velocity_legend_columns()`'s own column descriptions
    // now (every section's legend is always embedded, regardless of
    // data -- see `render_elm_page_data_script`), one of which
    // legitimately cross-references "Monthly Trends" by name (see
    // `legend.rs`'s own "PRs Opened" column description). What must be
    // absent is the chart's own heading/mount point, not that bare
    // substring anywhere in the document.
    assert!(!text.contains(">Monthly Trends</h2>"));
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
    // No Column/Meaning legend table left server-side at all anymore --
    // every section's own (including the Report table's combined one) is
    // `Legend.elm`'s responsibility now, reading the shared `#page-data`
    // payload's `legends` field client-side.
    assert_eq!(text.matches("<h3>Legend</h3>").count(), 0);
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
    // Not a bare `!text.contains("Monthly Trends")`: see
    // `html_omits_monthly_trends_chart_when_charts_disabled`'s doc
    // comment -- the shared `#page-data` payload's `legends` field
    // unconditionally embeds a column description that legitimately
    // cross-references "Monthly Trends" by name, regardless of row data.
    // What must be absent is the chart's own heading/mount point.
    let text = render_html(&sample_rows(), true, &EffortWeights::default());
    assert!(!text.contains(">Monthly Trends</h2>"));
    assert!(!text.contains("<div id=\"monthly-trends-chart-root\">"));
}

#[test]
fn html_omits_module_summary_section_when_absent() {
    // Scoped to `markup_before_scripts`: "Module Summary" is still a
    // string literal inside the compiled Elm bundle's view code
    // regardless of whether there's a `Module` row to render it for.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!markup_before_scripts(&text).contains("Module Summary"));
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
    // The heading/legend/row-content checks this test used to make are
    // now `OpenPrsTable.elm`'s/`ReportTable.elm`'s own responsibility
    // client-side (see `html_open_prs_table_section_has_elm_table_mount`/
    // `html_embeds_open_prs_rows_as_json_flags_for_elm_table_mount`) --
    // this only pins down the server-rendered mount order: Open/WIP
    // PRs's bare `<div>` sits after Report's.
    use super::super::test_fixtures::sample_open_rows;
    let mut rows = sample_rows();
    rows.extend(sample_open_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    let report_idx = text.find("id=\"report-table-root\"").unwrap();
    let open_idx = text.find("id=\"open-prs-table-root\"").unwrap();
    assert!(open_idx > report_idx);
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
fn html_renders_open_prs_table_mount_even_when_no_open_rows() {
    // Renamed from `html_omits_open_prs_table_mount_when_no_open_rows`:
    // every mount is now unconditional from `render_html`'s own point of
    // view (see this module's own doc comment) -- the "no open/WIP PRs
    // at all" presence gate is `OpenPrsTable.elm`'s own job client-side
    // now, not something this server-rendered mount `<div>` itself can
    // still gate on.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(text.contains("<div id=\"open-prs-table-root\">"));
    let payload = page_data_rows(&text);
    assert!(!payload.iter().any(|row| row["identity"]["row_type"] == "open_pr"));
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
    // Scoped to `markup_before_scripts`: see that function's own doc
    // comment -- "LOC Velocity by User" is still a string literal inside
    // the compiled Elm bundle's view code regardless of data.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!markup_before_scripts(&text).contains("LOC Velocity by User"));
}

#[test]
fn html_renders_loc_velocity_section_with_headers_and_spacing_before_report() {
    // Column headers/cell content (bucket-indexed Opened/Merged/Added/
    // Removed groups, per-user rows), the heading, and the legend are
    // all `LocVelocityTable.elm`'s responsibility now -- see
    // `html_loc_velocity_table_section_has_elm_table_mount`/
    // `html_embeds_loc_velocity_rows_as_json_flags_for_elm_table_mount`
    // for the checks that moved client-side. This only pins down the
    // server-rendered mount order: LOC Velocity's bare `<div>` sits
    // ahead of Report's.
    use super::super::test_fixtures::sample_loc_velocity_rows;
    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    let velocity_idx = text.find("id=\"loc-velocity-table-root\"").unwrap();
    let report_idx = text.find("id=\"report-table-root\"").unwrap();
    assert!(velocity_idx < report_idx);
}

#[test]
fn html_loc_velocity_table_section_has_elm_table_mount() {
    // Mirrors `html_module_summary_table_section_has_elm_table_mount`:
    // the server only emits one empty mount point plus its JSON flags,
    // not the table rows themselves (the bucket/user pivot, per-cell
    // Opened/Merged/Added/Removed lookup, and the "no `LocVelocity` rows
    // at all" presence gate are `LocVelocityTable.elm`'s responsibility,
    // not asserted against here) -- unconditional now, same as every
    // other migrated section, but a `LocVelocity` row is still included
    // here to match
    // `html_embeds_loc_velocity_rows_as_json_flags_for_elm_table_mount`'s
    // own fixture.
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
    // `html_has_all_charts_when_enabled`: the server only emits the
    // LOC Velocity table's one empty mount point plus its JSON flags,
    // not the chart titles/pixels themselves (those are asserted against
    // in `LocVelocityTest.elm`, not here) -- the chart gallery's own
    // mount `<div>` (`#loc-velocity-chart-root`) is rendered by
    // `LocVelocityTable.elm` itself, nested inside
    // `#loc-velocity-table-root`'s client-rendered output, so it's never
    // actually server-rendered (see `has_elm_chart_mount`'s own doc
    // comment) -- not asserted against here.
    let text = render_html(&rows, true, &EffortWeights::default());
    assert!(text.contains("id=\"loc-velocity-table-root\""));
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
    // The JSON flags payload carries every user's rows regardless of
    // bucket, so both real users' names are embedded somewhere in it
    // (user-level filtering is `LocVelocity.elm`'s own `velocityUsers`
    // responsibility, client-side).
    let payload = page_data_rows(&text);
    let users: Vec<&str> = payload
        .iter()
        .filter_map(|row| row["identity"]["user"].as_str())
        .collect();
    assert!(users.contains(&"Krishna Addepalli"));
    assert!(users.contains(&"Bhargav Nammi"));
}

#[test]
fn html_omits_churn_section_when_absent() {
    // Scoped to `markup_before_scripts`: see that function's own doc
    // comment -- "High-Churn Files" is still a string literal inside the
    // compiled Elm bundle's view code regardless of data.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!markup_before_scripts(&text).contains("High-Churn Files"));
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
    // Collapsed-by-default, the heading, file count, and legend are all
    // `Churn.elm`'s own responsibility client-side now -- this only pins
    // down the mount's presence/order and bundle.
    assert!(text.contains("id=\"churn-table-root\""));
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
    assert!(text.contains("Elm.Main.init"));

    // Must come before the Report section, must not leak into it.
    let churn_idx = text.find("id=\"churn-table-root\"").unwrap();
    let report_idx = text.find("id=\"report-table-root\"").unwrap();
    assert!(churn_idx < report_idx);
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
    // Scoped to `markup_before_scripts`: see that function's own doc
    // comment -- "Weighted Change Breakdown" is still a string literal
    // inside the compiled Elm bundle's view code regardless of data.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!markup_before_scripts(&text).contains("Weighted Change Breakdown"));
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
    // Collapsed-by-default, the heading, scored-PR count, orientation
    // blurb, and legend are all `WeightedBreakdownTable.elm`'s own
    // responsibility client-side now -- this only pins down the mount's
    // presence/order and bundle.
    assert!(text.contains("id=\"weighted-breakdown-table-root\""));
    assert!(text.contains("<script type=\"application/json\" id=\"page-data\">"));
    assert!(text.contains("Elm.Main.init"));

    // Must come before the Report section, must not leak into it.
    let breakdown_idx = text.find("id=\"weighted-breakdown-table-root\"").unwrap();
    let report_idx = text.find("id=\"report-table-root\"").unwrap();
    assert!(breakdown_idx < report_idx);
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

    // The chart gallery's own mount `<div>` (`#weighted-breakdown-chart-root`)
    // is rendered by `WeightedBreakdownTable.elm` itself, nested inside
    // `#weighted-breakdown-table-root`'s client-rendered output once it
    // mounts, so it's never actually server-rendered regardless of
    // `charts` (see `has_elm_chart_mount`'s own doc comment) -- this only
    // guards the table mount/bundle that gates `WeightedBreakdownTable.elm`
    // running at all.
    let text = render_html(&rows, true, &EffortWeights::default());
    assert!(text.contains("id=\"weighted-breakdown-table-root\""));
    assert!(!text.contains("<div id=\"weighted-breakdown-chart-root\">"));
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
    assert!(text.contains("id=\"weighted-breakdown-table-root\""));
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
    assert!(text.contains("id=\"weighted-breakdown-table-root\""));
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
fn html_every_section_mount_is_bare_with_no_server_rendered_details_wrapper() {
    // Every section's own `<details>`/`<summary>`/`<h2>` disclosure
    // wrapper is now each section's own Elm module's responsibility
    // (`Html.details []`, collapsed by construction, no `open` attribute
    // ever added -- see each `render_elm_*_mount` function's own doc
    // comment, and that module's own tests folded into `MainTest.elm`).
    // This only guards that `render_html` itself drops a bare mount
    // `<div>` per section, with no leftover server-rendered `<details>`
    // anywhere in the document.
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
    let body = &text[text.find("<body>").unwrap()..];
    assert!(!body.contains("<details>"));
    assert!(!body.contains("<details open>"));

    for id in [
        "delivered-summary-table-root",
        "module-summary-table-root",
        "loc-velocity-table-root",
        "churn-table-root",
        "weighted-breakdown-table-root",
        "report-table-root",
        "open-prs-table-root",
    ] {
        assert!(
            text.contains(&format!("<div id=\"{id}\"></div>")),
            "expected a bare mount div for {id:?}"
        );
    }
}

#[test]
fn html_renders_a_toc_mount_now_that_the_contents_nav_is_toc_elms_job() {
    // The "Contents" nav itself (which sections it lists, the ">=2
    // sections" gate, the "Back to Contents" control) is now entirely
    // `Toc.elm`'s own responsibility -- derived client-side from each
    // migrated section's own `tocLabel` off the shared `#page-data`
    // `rows` -- so this only guards that `render_html` still drops the
    // bare `#toc-root` mount for it to render into, same convention as
    // every other migrated section's own "has an Elm mount" test (see
    // `html_every_section_mount_is_bare_with_no_server_rendered_details_wrapper`).
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    assert!(text.contains("<div id=\"toc-root\"></div>"));
}

#[test]
fn html_renders_kpi_strip_mount_before_the_delivered_summary_mount() {
    // Renamed from `html_renders_kpi_strip_mount_before_the_contents_nav`:
    // the Contents nav is now `Toc.elm`'s own client-rendered output
    // inside the (always-present, position-fixed) `#toc-root` mount (see
    // `html_renders_a_toc_mount_now_that_the_contents_nav_is_toc_elms_job`),
    // so it's no longer a usable position anchor -- the KPI strip's
    // own neighbor, the Delivered Summary mount right after it, still is.
    //
    // The card strip itself (six cards, GRAND-TOTAL-equivalent figures)
    // is `KpiStrip.elm`'s responsibility, not asserted here -- see
    // `html_embeds_delivered_summary_rows_as_json_flags_for_elm_table_mount`
    // for the `Total`-row JSON content `KpiStrip.elm` reads the same
    // `summary.delivered`/`summary.closed` fields from. This only guards
    // the mount's presence/placement/bundle.
    let text = render_html(&sample_rows(), false, &EffortWeights::default());
    let kpi_idx = text.find("id=\"kpi-strip-root\"").unwrap();
    let delivered_idx = text.find("id=\"delivered-summary-table-root\"").unwrap();
    assert!(
        kpi_idx < delivered_idx,
        "KPI strip mount must render before the Delivered Summary mount"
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
fn html_renders_coefficients_mount_inside_the_weighted_breakdown_mount() {
    // The "Coefficients (Weighted Change Score)" reference moved client-side
    // (`Coefficients.elm`, Phase A of the entire-HTML-rewrite's post-stage-1
    // work), nested inside `WeightedBreakdownTable.elm`'s own client-
    // rendered output now, not emitted by this module at all (see
    // `render_elm_weighted_breakdown_table_mount`'s own doc comment) --
    // `render_html` itself places no server-side `#coefficients-root` mount
    // of its own; `has_elm_table_mount`'s check for it is kept only as a
    // harmless backward-compatible fallback. This just confirms this
    // module's own output carries no leftover Rust-rendered coefficients
    // tables anywhere.
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let text = render_html(&rows, false, &EffortWeights::default());
    assert!(!text.contains("id=\"coefficients-root\""));
    assert!(!text.contains(">Coefficients (Weighted Change Score)</h3>"));
    assert!(!text.contains("<table class=\"coefficients\">"));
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
