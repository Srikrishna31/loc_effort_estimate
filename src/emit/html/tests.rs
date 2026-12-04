#![allow(clippy::unwrap_used)]
use super::super::test_fixtures::sample_rows;
use super::*;
use crate::rows::{LineTotal, ModuleEffortTotals, ModuleInfo, RowType};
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
    let end = text[start..]
        .find("</script>")
        .expect("flags script closed")
        + start;
    serde_json::from_str(&text[start..end]).expect("page-data payload is valid JSON")
}

fn page_data_rows(text: &str) -> Vec<serde_json::Value> {
    page_data(text)["rows"]
        .as_array()
        .expect("page-data payload has a rows array")
        .clone()
}

/// The server-rendered markup only, with every `<script>` tag (the
/// shared `#page-data` payload and the compiled Elm bundle) excluded. A
/// migrated section's heading/legend/notice text is still a *string literal*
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
fn html_renders_a_single_app_root_elm_mount() {
    // The mount-collapsing phase (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`)
    // replaced the eleven once-separate per-section mount points (one
    // per migrated section plus Theme toggle/KPI strip/TOC/Coefficients)
    // with this one `#app-root` div, right after `<h1>` and before the
    // shared `#page-data` payload -- `Main.elm`'s own `AppModel`/
    // `viewApp` renders every section into it client-side, in document
    // order (pinned down by `MainTest.elm`, not here). Replaces every
    // former per-section `html_*_section_has_elm_table_mount`/
    // `html_renders_*_in_order`/`html_every_*_mount_is_bare` test: with
    // only one mount left, there is nothing left to distinguish between
    // them at this layer. Exercised with a broad fixture so every
    // optional section's own data is present, to guard that none of
    // those retired per-section mount ids (nor a leftover server-
    // rendered heading/`<details>`/legend table) ever leaks back in.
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

    let text = render_legacy_html(&rows, true, &EffortWeights::default());

    let h1_idx = text.find("<h1>LOC Report</h1>").expect("h1 present");
    let mount_idx = text
        .find("<div id=\"app-root\"></div>")
        .expect("single app-root mount present");
    let data_idx = text
        .find("<script type=\"application/json\" id=\"page-data\">")
        .expect("page-data present");
    assert!(
        h1_idx < mount_idx,
        "app-root mount must render right after <h1>"
    );
    assert!(
        mount_idx < data_idx,
        "app-root mount must render before page-data"
    );
    assert_eq!(text.matches("id=\"app-root\"").count(), 1);
    let bundle = format!("<script>\n{LEGACY_APP_JS}</script>");
    let (_, after_bundle) = text.split_once(&bundle).expect("inline legacy Elm bundle");
    assert!(after_bundle.contains("Elm.Main.init"));

    // No leftover per-section server-rendered markup: every heading,
    // `<details>` wrapper, legend table, and the eleven once-separate
    // mount ids this phase retired are entirely `Main.elm`'s/each
    // section's own client-rendered responsibility now. Scoped to
    // `<body>`: `head.html`'s own static CSS carries a `<h2>`/`<table>`
    // *reference* in one of its comments (documenting dead jump-nav
    // capability this file's module doc comment already notes), which
    // would false-positive a whole-`text` substring match.
    let body = &text[text.find("<body>").unwrap()..];
    assert!(!body.contains("<h2"));
    assert!(!body.contains("<details"));
    assert!(!body.contains("<h3>Legend</h3>"));
    assert_eq!(body.matches("<table").count(), 0);
    for id in [
        "delivered-summary-table-root",
        "module-summary-table-root",
        "loc-velocity-table-root",
        "churn-table-root",
        "weighted-breakdown-table-root",
        "report-table-root",
        "open-prs-table-root",
        "coefficients-root",
        "kpi-strip-root",
        "theme-toggle-root",
        "toc-root",
    ] {
        assert!(
            !text.contains(&format!("id=\"{id}\"")),
            "stale per-section mount id leaked back in: {id}"
        );
    }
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
    let text = render_legacy_html(&sample_rows(), false, &EffortWeights::default());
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
fn html_embeds_report_rows_as_json_flags_for_elm_table_mount() {
    // Same "assert on the decoded JSON payload, not an HTML string"
    // convention as `html_embeds_churn_rows_as_json_flags_for_elm`: the
    // table's own sort/filter/rendered cells (PR link, GRAND TOTAL row,
    // subtotal/total/file-row shading) are `ReportTable.elm`'s
    // responsibility, this only guards the Rust->JSON handoff. Every
    // mount now reads the one shared `#page-data` payload (stage 1 of
    // the entire-HTML rewrite, see `render_elm_page_data_script`) rather
    // than its own per-mount copy.
    let text = render_legacy_html(&sample_rows(), false, &EffortWeights::default());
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
fn html_has_no_server_rendered_tables_or_legacy_table_controls_script() {
    use super::super::test_fixtures::sample_loc_velocity_rows;
    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());
    let text = render_legacy_html(&rows, false, &EffortWeights::default());
    // No server-rendered `<table>` of any kind left in this fixture at
    // all anymore -- every section (Delivered (Merged) Summary, Module
    // Summary, LOC Velocity, Churn, Weighted Breakdown, Detailed LOC
    // Report, Open/WIP PRs) is now an Elm mount reading the one shared
    // `#page-data` JSON payload, rendering its own `data-table`/`legend`
    // tables client-side instead (`Table.elm`/`Legend.elm`). Scoped to
    // the `<body>`: `head.html`'s own static CSS has an unrelated
    // `<table>` mention in a comment (see
    // `html_renders_a_single_app_root_elm_mount`'s own `<h2>` doc
    // comment for the same head-vs-body scoping note).
    let body = &text[text.find("<body>").unwrap()..];
    assert_eq!(body.matches("<table").count(), 0);
    // `TableControlsScript` (Phase 5's legacy vanilla-JS sort/filter/
    // sticky-column enhancer) is gone from the crate entirely now (see
    // `render_html`'s own doc comment): every `table.data-table` in this
    // document is one of `Table.elm`'s own Elm-rendered tables, and that
    // script's direct DOM mutation of a table's `<thead>` would have
    // fought Elm's virtual-DOM diffing of the exact same elements. This
    // substring check still guards that its characteristic call never
    // reappears here.
    assert_eq!(
        text.matches("querySelectorAll('table.data-table')").count(),
        0
    );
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

    let text = render_legacy_html(&rows, false, &EffortWeights::default());
    let payload = page_data_rows(&text);

    let comms = payload
        .iter()
        .find(|row| row["identity"]["row_type"] == "module" && row["module"]["module"] == "Comms")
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
    let text = render_legacy_html(&sample_rows(), false, &EffortWeights::default());
    assert!(text.contains("tr.module-no-activity"));
}

#[test]
fn html_omits_monthly_trends_chart_when_charts_disabled() {
    // Chart-only: trend rows are present, but with no chart
    // requested there is nothing to show (no heading, no chart).
    use super::super::test_fixtures::sample_monthly_trend_rows;
    let mut rows = sample_rows();
    rows.extend(sample_monthly_trend_rows());

    let text = render_legacy_html(&rows, false, &EffortWeights::default());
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

    let text = render_legacy_html(&rows, true, &EffortWeights::default());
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

    let text = render_legacy_html(&rows, true, &EffortWeights::default());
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
    let text = render_legacy_html(&sample_rows(), true, &EffortWeights::default());
    assert!(!text.contains(">Monthly Trends</h2>"));
    assert!(!text.contains("<div id=\"monthly-trends-chart-root\">"));
}

#[test]
fn html_omits_module_summary_section_when_absent() {
    // Scoped to `markup_before_scripts`: "Module Summary" is still a
    // string literal inside the compiled Elm bundle's view code
    // regardless of whether there's a `Module` row to render it for.
    let text = render_legacy_html(&sample_rows(), false, &EffortWeights::default());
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
    let text = render_legacy_html(&rows, false, &EffortWeights::default());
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
    let text = render_legacy_html(&sample_rows(), false, &EffortWeights::default());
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
    let text = render_legacy_html(&sample_rows(), true, &EffortWeights::default());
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
    let text = render_legacy_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!text.contains(">Open/WIP PRs</h2>"));
}

#[test]
fn html_renders_open_prs_table_mount_even_when_no_open_rows() {
    // Renamed from `html_omits_open_prs_table_mount_when_no_open_rows`:
    // the "no open/WIP PRs at all" presence gate is `OpenPrsTable.elm`'s
    // own job client-side now (reading the shared `#page-data` payload),
    // not something a separate server-rendered mount could gate on --
    // there is no such mount left to check for here (see
    // `html_renders_a_single_app_root_elm_mount`), only that the payload
    // itself carries no `open_pr` rows for `OpenPrsTable.elm` to find.
    let text = render_legacy_html(&sample_rows(), false, &EffortWeights::default());
    let payload = page_data_rows(&text);
    assert!(
        !payload
            .iter()
            .any(|row| row["identity"]["row_type"] == "open_pr")
    );
}

#[test]
fn html_embeds_open_prs_rows_as_json_flags_for_elm_table_mount() {
    // Same "assert on the decoded JSON payload, not an HTML string"
    // convention as `html_embeds_report_rows_as_json_flags_for_elm_table_mount`.
    use super::super::test_fixtures::sample_open_rows;
    let mut rows = sample_rows();
    rows.extend(sample_open_rows());

    let text = render_legacy_html(&rows, false, &EffortWeights::default());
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
    let text = render_legacy_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!markup_before_scripts(&text).contains("LOC Velocity by User"));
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
    let text = render_legacy_html(&rows, false, &EffortWeights::default());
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
    let text = render_legacy_html(&rows, true, &EffortWeights::default());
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
    // single `#app-root` mount plus its JSON flags, not the chart
    // titles/pixels themselves (those are asserted against in
    // `LocVelocityTest.elm`, not here) -- the chart gallery's own mount
    // `<div>` (`#loc-velocity-chart-root`) is rendered by
    // `LocVelocityTable.elm` itself, nested inside `#app-root`'s
    // client-rendered output, so it's never actually server-rendered --
    // not asserted against here.
    let text = render_legacy_html(&rows, true, &EffortWeights::default());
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
    let text = render_legacy_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!markup_before_scripts(&text).contains("High-Churn Files"));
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

    let text = render_legacy_html(&rows, false, &EffortWeights::default());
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
    let text = render_legacy_html(&sample_rows(), false, &EffortWeights::default());
    assert!(!markup_before_scripts(&text).contains("Weighted Change Breakdown"));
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

    let text = render_legacy_html(&rows, false, &EffortWeights::default());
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

    let text = render_legacy_html(&rows, true, &EffortWeights::default());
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
    // This gallery's own mount `<div>` (`#weighted-breakdown-chart-root`)
    // is rendered by `WeightedBreakdownTable.elm` itself, nested inside
    // the single `#app-root` mount's client-rendered output, so it is
    // never actually server-rendered regardless of `--charts` -- this
    // just guards that `render_html` itself never emits it directly.
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let text = render_legacy_html(&rows, false, &EffortWeights::default());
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

    let text = render_legacy_html(&rows, true, &EffortWeights::default());
    // "Closed PRs (1)" is rendered client-side by
    // `WeightedBreakdownTable.elm` now, not asserted against here --
    // see `html_embeds_weighted_loc_breakdown_rows_as_json_flags_for_elm_table_mount`
    // for the JSON payload this heading's row count is derived from.
    // This gallery's own mount `<div>` is never server-rendered at all
    // (see `html_weighted_loc_breakdown_charts_absent_when_charts_disabled`'s
    // own doc comment), so it is absent here regardless of this
    // fixture's lack of merged rows.
    assert!(!text.contains("<div id=\"weighted-breakdown-chart-root\">"));
}

#[test]
fn html_no_longer_renders_the_static_theme_toggle_button_or_its_script() {
    // The static `webtemplates::ThemeToggleButton`/`ThemeToggleScript`
    // pair is still used by the dashboard (`src/dashboard/server.rs`,
    // out of scope for this rewrite) but no longer by the CLI report --
    // `getElementById('theme-toggle')` is unique to the old script
    // (`elm_mount.js`'s port subscriber never looks the button up by id,
    // since `ThemeToggle.elm` owns it directly).
    let text = render_legacy_html(&sample_rows(), false, &EffortWeights::default());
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

    let text = render_legacy_html(&rows, false, &EffortWeights::default());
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
    let text = render_legacy_html(&rows, false, &overridden);

    let open_tag = "<script type=\"application/json\" id=\"page-data\">";
    let start = text.find(open_tag).unwrap() + open_tag.len();
    let end = start + text[start..].find("</script>").unwrap();
    let payload: serde_json::Value = serde_json::from_str(&text[start..end]).unwrap();

    assert_eq!(payload["weights"]["complexity"]["complexity_branch"], 2.5);
    assert_eq!(payload["weights"]["buckets"]["bucket_low"], 0.42);
    assert_ne!(payload["weights"]["complexity"]["complexity_branch"], 1.3);
}

// ---------------------------------------------------------------------
// Modern UI (`--html-ui modern`, the default) -- see MODERN_HTML_UI_PLAN.md.
// ---------------------------------------------------------------------

fn broad_rows() -> Vec<Row> {
    use super::super::test_fixtures::{
        sample_churn_file_rows, sample_loc_velocity_rows, sample_open_rows,
        sample_weighted_loc_breakdown_rows,
    };
    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());
    rows.extend(sample_churn_file_rows());
    rows.extend(sample_weighted_loc_breakdown_rows());
    rows.extend(sample_open_rows());
    rows
}

#[test]
fn modern_html_mounts_report_app_only() {
    let text = render_html(
        &broad_rows(),
        false,
        HtmlUi::Modern,
        &EffortWeights::default(),
        None,
    );
    assert!(text.starts_with("<!DOCTYPE html>"));
    let mount_idx = text.find("<div id=\"report-root\"></div>").unwrap();
    let data_idx = text
        .find("<script type=\"application/json\" id=\"page-data\">")
        .unwrap();
    let bundle = format!("<script>\n{REPORT_APP_JS}</script>");
    let (before_bundle, after_bundle) = text.split_once(&bundle).expect("inline modern Elm bundle");
    assert!(mount_idx < data_idx && data_idx < before_bundle.len());
    assert!(after_bundle.contains("Elm.ReportApp.init"));
    assert_eq!(text.matches("id=\"report-root\"").count(), 1);
    // None of the legacy UI's head script, mount point, or bundle boot.
    // (Not a bare `Elm.Main.init` check: the Elm runtime itself mentions
    // that call in one of its error messages, in every bundle.)
    assert!(!text.contains("id=\"app-root\""));
    assert!(!text.contains("getElementById('app-root')"));
    assert!(!text.contains("<h1>LOC Report</h1>"));
    // Nothing server-rendered in the body besides the mount point.
    assert!(!markup_before_scripts(&text[text.find("<body>").unwrap()..]).contains("<table"));
}

#[test]
fn legacy_html_is_unchanged_by_the_dispatch() {
    let rows = broad_rows();
    let weights = EffortWeights::default();
    for charts in [false, true] {
        assert_eq!(
            render_html(&rows, charts, HtmlUi::Legacy, &weights, Some(&[])),
            render_legacy_html(&rows, charts, &weights)
        );
    }
    let text = render_html(&rows, false, HtmlUi::Legacy, &weights, None);
    assert!(text.contains("id=\"app-root\""));
    assert!(!text.contains("id=\"report-root\""));
    assert!(!text.contains("Elm.ReportApp.init"));
}

#[test]
fn modern_html_embeds_the_same_payload_with_charts_always_on() {
    let rows = broad_rows();
    let weights = EffortWeights::default();
    let modern = page_data(&render_html(&rows, false, HtmlUi::Modern, &weights, None));
    let legacy = page_data(&render_legacy_html(&rows, true, &weights));
    assert_eq!(modern, legacy);
    assert_eq!(modern["charts"], true);
}

#[test]
fn modern_html_source_is_opt_in_and_must_match_the_scored_diff() {
    use crate::bitbucket::{BitbucketClient, DiffstatFile};
    use crate::comments::CommentStyleTable;
    use crate::filters::ExcludeMatcher;
    use crate::stats::PrDetail;
    use crate::weighted_loc::{
        ComparisonMode, CompiledTagPatterns, ComplexityStyleTable, DiffAnalysisInput, score_pr_diff,
    };
    use std::collections::HashMap;

    let weights = EffortWeights::default();
    let matcher = ExcludeMatcher::new(&[]).unwrap();
    let diff = concat!(
        "diff --git a/a.rs b/a.rs\n",
        "--- /dev/null\n",
        "+++ b/a.rs\n",
        "@@ -0,0 +1,2 @@\n",
        "+fn example_source_marker() {}\n",
        "+const EXAMPLE: &str = \"</script>\";\n",
        "diff --git a/b.rs b/b.rs\n",
        "--- a/b.rs\n",
        "+++ /dev/null\n",
        "@@ -1,2 +0,0 @@\n",
        "-fn removed_source_marker() {}\n",
        "-const OBSOLETE: i32 = 1;\n",
    );
    let summary = score_pr_diff(
        &DiffAnalysisInput {
            diff_text: diff.to_string(),
            source_commit_hash: "source".to_string(),
            dest_commit_hash: "base".to_string(),
            comparison_mode: ComparisonMode::DirectDiff,
            original_snapshots: HashMap::new(),
            completeness: Default::default(),
        },
        &CommentStyleTable::built_in(),
        &ComplexityStyleTable::built_in(),
        &CompiledTagPatterns::new(&[]).unwrap(),
        &matcher,
        &matcher,
        &weights,
    )
    .unwrap();
    let expected = summary.result.added_points;
    let expected_removed = summary.result.removed_points;
    let pr = PrDetail {
        id: 7,
        title: "Add a module".to_string(),
        created_on: "2026-03-01".to_string(),
        merged_on: "2026-03-02".to_string(),
        state: crate::pr_state::PrState::Merged,
        source_commit_hash: "source".to_string(),
        dest_commit_hash: "base".to_string(),
        url: String::new(),
        total: Default::default(),
        new: Default::default(),
        modified: Default::default(),
        production: Default::default(),
        test: Default::default(),
        files: vec![
            DiffstatFile {
                path: "a.rs".to_string(),
                status: "added".to_string(),
                lines_added: 2,
                lines_removed: 0,
                old_path: None,
                pre_pr_lines: None,
            },
            DiffstatFile {
                path: "b.rs".to_string(),
                status: "removed".to_string(),
                lines_added: 0,
                lines_removed: 2,
                old_path: Some("b.rs".to_string()),
                pre_pr_lines: None,
            },
        ],
        line_stats: None,
        weighted_loc: Some(summary),
    };
    let details = HashMap::from([(
        "user".to_string(),
        HashMap::from([("repo".to_string(), vec![pr])]),
    )]);
    let mut evidence = evidence::collect(&details, &weights, false, "ws");
    let doc = render_html(&[], false, HtmlUi::Modern, &weights, Some(&evidence));
    assert!(!doc.contains("example_source_marker"));
    assert!(!doc.contains("removed_source_marker"));
    let payload = page_data(&doc);
    let pr = &payload["file_evidence"][0];
    assert!(pr.get("source").is_none());
    assert_eq!(pr["repo"], "repo");
    assert_eq!(pr["pr_id"], 7);
    let ranges = pr["files"]["a.rs"].as_array().unwrap();
    assert_eq!(ranges.len(), 1);
    let range = &ranges[0];
    assert_eq!(range["start"], 1);
    assert_eq!(range["end"], 2);
    assert_eq!(range["bucket"], "New");
    assert!(expected > 0.0);
    assert!((range["points"].as_f64().unwrap() - expected).abs() < 1e-9);
    let line_charge = |number| {
        let part = &pr["removals"]["b.rs"][number][0];
        part["line_tokens"].as_f64().unwrap() / part["range_tokens"].as_f64().unwrap()
            * part["range_points"].as_f64().unwrap()
    };
    let first = line_charge("1");
    let second = line_charge("2");
    assert!(first > 0.0 && second > 0.0);
    assert!((first + second - expected_removed).abs() < 1e-9);

    let mut server = mockito::Server::new();
    let endpoint = "/repositories/ws/repo/pullrequests/7/diff";
    let mock = server.mock("GET", endpoint).with_body(diff).create();
    let client = BitbucketClient::for_tests("test-token", &server.url()).unwrap();
    let pool = threadpool::ThreadPool::new(1);
    evidence::attach_source(&mut evidence, &client, "ws", &matcher, &pool);
    mock.assert();
    let doc = render_html(&[], false, HtmlUi::Modern, &weights, Some(&evidence));
    let embedded = page_data(&doc);
    let rows = &embedded["file_evidence"][0]["source"]["a.rs"]["rows"];
    assert_eq!(rows[1]["new"], 1);
    assert!(rows[1]["tokens"].as_u64().unwrap() > 0);
    assert_eq!(rows[2]["text"], "const EXAMPLE: &str = \"</script>\";");
    let deleted = &embedded["file_evidence"][0]["source"]["b.rs"]["rows"][1];
    assert_eq!(deleted["old"], 1);
    assert!(deleted["new"].is_null());
    assert_eq!(deleted["text"], "fn removed_source_marker() {}");
    assert!(!doc.contains("</script>\\\";"));
    mock.remove();

    let mock = server
        .mock("GET", endpoint)
        .with_body(diff.replace("example_source_marker", "different_source"))
        .create();
    let mut evidence = evidence::collect(&details, &weights, true, "ws");
    evidence::attach_source(&mut evidence, &client, "ws", &matcher, &pool);
    mock.assert();
    let doc = render_html(&[], false, HtmlUi::Modern, &weights, Some(&evidence));
    assert!(!doc.contains("different_source"));
    assert!(page_data(&doc)["file_evidence"][0].get("source").is_none());
}

#[test]
fn modern_html_escapes_script_close_in_payload() {
    let mut rows = sample_rows();
    rows[0].identity.user = "Fix </script><script>alert(1)</script>".to_string();
    let text = render_html(
        &rows,
        false,
        HtmlUi::Modern,
        &EffortWeights::default(),
        None,
    );
    assert!(!text.contains("</script><script>alert(1)"));
    assert_eq!(
        page_data_rows(&text)[0]["identity"]["user"],
        "Fix </script><script>alert(1)</script>"
    );
}

/// Regression guard for a schema-drift bug a real end-to-end run caught
/// that no prior test did: `src/elm_codegen.rs`'s hand-maintained
/// `PerFileBreakdown` mirror still listed `RawScoringGridByShape`'s old
/// two-way `shape_simple`/`shape_complex` field names (e.g.
/// `formatting_shape_simple_production`) well after the real
/// `rows::RawScoringGridByShape` struct (and the *sibling*
/// `WeightedLocBreakdown` mirror right above it in that same file) moved
/// to the current three-way `plain`/`branch`/`nested` split -- every
/// existing test fixture (Rust and Elm) always set
/// `weighted_loc.per_file` to an empty `Vec`, so nothing ever serialized
/// a `PerFileBreakdown` for real and nothing ever caught the two mirrors
/// disagreeing. The practical symptom: any real `--weighted-loc` run's
/// HTML report showed the raw page-data JSON error text in the browser
/// instead of the report, the moment a PR had `--file-details`' per-file
/// breakdown data to decode. This test can't exercise the Elm decoder
/// directly, so it instead pins down the *Rust* serialization's actual
/// field names for a non-empty `per_file` entry -- if `rows.rs`'s own
/// shape fields ever get renamed again, this fails loudly and is the
/// reminder to update `elm_codegen.rs`'s mirror (and re-run
/// `gen-elm-types`) in the same change, rather than silently drifting
/// apart a second time.
#[test]
fn per_file_breakdown_serializes_current_shape_field_names() {
    use crate::rows::PerFileBreakdown;
    let mut rows = super::super::test_fixtures::sample_weighted_loc_breakdown_rows();
    let breakdown = rows[0]
        .weighted_loc
        .as_ref()
        .unwrap()
        .breakdown
        .clone()
        .unwrap();
    rows[0].weighted_loc.as_mut().unwrap().per_file = vec![PerFileBreakdown {
        path: "src/foo.py".to_string(),
        breakdown,
    }];
    let text = render_html(
        &rows,
        false,
        crate::cli::HtmlUi::Legacy,
        &crate::weighted_loc::EffortWeights::default(),
        None,
    );
    let data = page_data(&text);
    let per_file = &data["rows"][0]["weighted_loc"]["per_file"][0];

    for key in [
        "formatting_plain_production",
        "formatting_branch_production",
        "formatting_nested_production",
        "copy_plain_doc",
        "copy_branch_doc",
        "copy_nested_doc",
    ] {
        assert!(
            per_file.get(key).is_some(),
            "expected per_file entry to carry {key:?} (current RawScoringGridByShape \
             naming); got keys: {:?}",
            per_file.as_object().map(|m| m.keys().collect::<Vec<_>>())
        );
    }
    for stale_key in [
        "formatting_shape_simple_production",
        "formatting_shape_complex_production",
    ] {
        assert!(
            per_file.get(stale_key).is_none(),
            "per_file entry still carries stale two-way shape naming {stale_key:?}"
        );
    }
}
