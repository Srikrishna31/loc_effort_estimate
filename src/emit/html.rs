//! The `.html`/`.htm` outfile renderer: a standalone HTML document mirroring the
//! XLSX workbook's sections -- Delivered Summary, optional Module Summary,
//! optional LOC Velocity, High-Churn Files, Weighted Change Breakdown,
//! Detailed LOC Report, then optional Open/WIP PRs. Every chart gallery is
//! one of Phase 4's elm-rendered mounts (`terezka/elm-charts`, finished
//! with LOC Velocity's own migration) -- this module itself renders no SVG
//! anymore.
//!
//! The `<details>`/legend/TOC phase (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`)
//! has since gone a step further and finished migrating every section:
//! this function now does nothing but drop each section's one empty mount
//! `<div>` in document order -- Delivered Summary, Module Summary, LOC
//! Velocity by User, High-Churn Files, Weighted Change Breakdown, Detailed
//! LOC Report, Open/WIP PRs -- plus the shared `#page-data` payload and the
//! Elm bundle scripts. Every mount is unconditional from this function's
//! own point of view: the `<details>`/`<summary>`/`<h2>` wrapper, "Column |
//! Meaning" legend, any free-text notice ("How to read this table",
//! `--weighted-loc` disclaimer), the chart gallery (when `--charts` is
//! set), and the presence gate deciding whether a section renders anything
//! at all (e.g. no `Module` rows, no open/WIP PRs) are now each mount's own
//! Elm module's responsibility -- see each `render_elm_*_mount` function's
//! own doc comment for which component owns it and `Legend.elm`/
//! `Notices.elm` for the shared decoders every migrated section reads
//! `#page-data`'s `legends`/`notices` fields through.
//!
//! Because every section's heading now only exists inside a mount's
//! client-rendered output, the "Contents" TOC nav is now `Toc.elm`'s own
//! mount (`#toc-root`, `render_elm_toc_mount`) too: it asks each
//! migrated section's own `tocLabel : List Row -> Maybe String` directly
//! (reading the same shared `rows` flag every mount already does)
//! rather than scanning this function's own static output for `<h2>`
//! text, which (now that every section has migrated) never contains any
//! to find.
use super::legend::{
    churn_legend_columns, delivered_legend_columns, loc_velocity_legend_columns,
    module_legend_columns, report_and_open_prs_legend_columns, weighted_loc_breakdown_orientation,
    weighted_loc_breakdown_legend_columns, weighted_loc_legend,
};
use super::shared::delivered_summary_rows;
use crate::rows::Row;
use crate::weighted_loc::EffortWeights;

/// Empty mount point for `Toc.elm`, which renders the "Contents" jump nav
/// (plus its own "Back to Contents" control) entirely client-side now --
/// replacing this module's former `inject_heading_anchors`/
/// `render_toc_html` pair, which scanned this function's own
/// server-rendered output for `<h2>` text and could no longer find any
/// once every section migrated to a bare Elm mount `<div>` (see this
/// module's own doc comment). `Toc.elm` instead asks each migrated
/// section's own `tocLabel : List Row -> Maybe String` directly off the
/// shared `rows` flag, and renders nothing itself when fewer than two
/// sections have something to show -- same ">=2 sections" gate
/// `render_toc_html` used to apply server-side.
///
/// Each jump target itself (`<a id="...">`) is each section's own Elm
/// `view`'s responsibility now, placed as the first element of its
/// `<details>`'s *content* (immediately after `</summary>`) -- same
/// "ancestor revealing algorithm" placement rule described in `Toc.elm`'s
/// own doc comment, carried over unchanged from this function's former
/// server-side version.
fn render_elm_toc_mount() -> String {
    "<div id=\"toc-root\"></div>\n".to_string()
}

/// Renders the headline-numbers card strip shown right under the title:
/// contributor count plus the same merged/closed PR and delivered-LOC
/// totals as the Delivered (Merged) Summary table's own GRAND TOTAL row,
/// now `KpiStrip.elm`'s responsibility client-side (recomputed from
/// `Total` rows the same way `DeliveredSummaryTable.elm`'s own
/// `grandTotalCells` does) -- same "wrapper stays, body goes client-side"
/// split as every other migrated section. `delivered_summary_rows` is
/// used only for its `.len() < 2` gate here, mirroring `KpiStrip.view`'s
/// own "no `Total` rows at all" early return so the mount div isn't left
/// in the page when there's nothing for it to render.
///
/// Unlike every other Elm mount in this file, this one is emitted
/// *outside* `render_html`'s own `body_with_ids` (see that function's
/// call site) -- same "page chrome, not section content" spot
/// `render_elm_toc_mount`/`render_elm_theme_toggle_mount` occupy -- so
/// it's deliberately left out of `has_elm_table_mount`'s own
/// `body_with_ids` scan: that check would never see this div anyway, and
/// the Elm bundle it gates is already guaranteed to load regardless,
/// since the Delivered (Merged) Summary section's own mount above is
/// unconditional.
fn render_kpi_stats_html(rows: &[Row]) -> String {
    let summary = delivered_summary_rows(rows);
    if summary.len() < 2 {
        return String::new();
    }
    render_elm_kpi_strip_mount()
}

/// Empty mount point for `ThemeToggle.elm`, the CLI-only Elm port of
/// `webtemplates::ThemeToggleButton`/`ThemeToggleScript` -- the dashboard
/// (`src/dashboard/server.rs`, out of scope for this rewrite) keeps using
/// those two unchanged. Unconditional, same spot right after `<h1>` the
/// static button used to occupy; see `render_kpi_stats_html`'s own doc
/// comment for why this being outside `body_with_ids` doesn't affect the
/// Elm bundle gate.
fn render_elm_theme_toggle_mount() -> String {
    "<div id=\"theme-toggle-root\"></div>\n".to_string()
}

/// Empty mount point for `KpiStrip.elm` -- see `render_kpi_stats_html`.
fn render_elm_kpi_strip_mount() -> String {
    "<div id=\"kpi-strip-root\"></div>\n".to_string()
}

/// Empty mount point for `LocVelocityTable.elm`, which renders the entire
/// optional "LOC Velocity by User" disclosure client-side: the
/// `<details>`/`<summary>`/`<h2>` wrapper, the table itself (one row per
/// user, a "PRs Opened / PRs Merged / Added / Removed" column group per
/// bucket -- unlike every other `Table.elm` caller, the column *list*
/// itself is data-dependent, built dynamically off the bucket axis rather
/// than written out by hand), the "Legend" sub-table, and -- when
/// `flags.charts` says so and there are at least two buckets -- its own
/// "Charts" sub-heading plus the `LocVelocity.elm` chart-gallery mount
/// `<div>` (`#loc-velocity-chart-root`) that used to be
/// `render_velocity_charts_html`'s job. The twelfth, independent mount
/// point (`#loc-velocity-table-root`).
///
/// No JSON flags payload of its own -- see `render_elm_delivered_summary_mount`'s
/// doc comment: every elm-rendered mount in this document reads the one
/// shared `#page-data` tag instead, so `LocVelocityTable.elm` does its own
/// `LocVelocity`-row filtering, bucket/user pivot, and "no `LocVelocity`
/// rows at all" presence gate client-side rather than trusting a
/// pre-pivoted/pre-gated slice -- a report with no `LocVelocity` rows at
/// all (`--bucket` never used) still gets this mount `<div>` in the DOM,
/// it just renders nothing inside it.
fn render_elm_loc_velocity_table_mount() -> String {
    "<div id=\"loc-velocity-table-root\"></div>\n".to_string()
}

/// Empty mount point for `Churn.elm`, which renders the entire optional
/// "High-Churn Files" disclosure client-side: the `<details>`/`<summary>`/
/// `<h2>` wrapper, the sortable/filterable table (`Table.elm`, replacing
/// `table_controls_script.js`'s enhancement of what used to be a
/// server-rendered `table.data-table` here), the "Legend" sub-table, and
/// the "no `ChurnFile` rows at all" presence gate (`--file-churn` never
/// used) -- a fifth, independent mount point (`#churn-table-root`).
///
/// No JSON flags payload of its own -- see `render_elm_delivered_summary_mount`'s
/// doc comment: every elm-rendered mount in this document reads the one
/// shared `#page-data` tag instead.
///
/// Unlike the chart mounts, this one isn't gated behind `--charts` (see
/// `render_html`'s own `has_elm_table_mount` check) -- sort/filter was
/// always-on functionality for this table before this migration, via
/// `table_controls_script.js`, so losing it without `--charts` would be a
/// regression, not a chart feature a reader opted out of.
fn render_elm_churn_mount() -> String {
    "<div id=\"churn-table-root\"></div>\n".to_string()
}

/// Empty mount point for `WeightedBreakdownTable.elm`, which renders the
/// entire optional "Weighted Change Breakdown" disclosure client-side: the
/// `<details>`/`<summary>`/`<h2>` wrapper, the "How to read this table"
/// orientation bullets (`Notices.elm`), both the "Merged PRs" and "Closed
/// PRs" tables (each its own sortable/filterable `Table.elm` instance,
/// each ending in its own GRAND TOTAL row), the "Legend" sub-table, the
/// `Coefficients.elm` reference mount `<div>` (`#coefficients-root`,
/// nested inside this mount now rather than emitted by this module), and
/// -- when `flags.charts` says so and at least one Merged PR is scored --
/// its own "Charts" sub-heading plus the `WeightedBreakdown.elm`
/// chart-gallery mount `<div>` (`#weighted-breakdown-chart-root`) that
/// used to be `render_weighted_loc_breakdown_charts_html`'s job. A sixth,
/// independent mount point (`#weighted-breakdown-table-root`).
///
/// No JSON flags payload of its own -- see `render_elm_delivered_summary_mount`'s
/// doc comment: every elm-rendered mount in this document reads the one
/// shared `#page-data` tag instead, so `WeightedBreakdownTable.elm` does
/// its own state-split, row-type/breakdown-presence filtering, and "no
/// scored PRs in either state" presence gate client-side rather than
/// trusting a pre-filtered/pre-gated slice.
///
/// Not gated behind `--charts` (see `render_html`'s own
/// `has_elm_table_mount` check) -- same "sort/filter was always-on"
/// reasoning as `render_elm_churn_mount`.
fn render_elm_weighted_breakdown_table_mount() -> String {
    "<div id=\"weighted-breakdown-table-root\"></div>\n".to_string()
}

/// Empty mount point for `ReportTable.elm` (via the shared `ReportRow.elm`
/// column/row-filter helpers it and `render_elm_open_prs_mount`'s own
/// `OpenPrsTable.elm` both use), which renders the entire "Detailed LOC
/// Report" disclosure client-side: the `<details>`/`<summary>`/`<h2>`
/// wrapper, the table itself, the "Legend" sub-table (shared with
/// `OpenPrsTable.elm`, see `report_and_open_prs_legend_columns`'s doc
/// comment for why there's no second, near-identical legend there), and --
/// when this run's rows carry a weighted-LOC breakdown -- the
/// `--weighted-loc` disclaimer (`Notices.elm`'s `weightedLoc` field) that
/// used to be `html_plain_lines(&weighted_loc_legend())`'s job. A
/// seventh, independent mount point (`#report-table-root`).
///
/// No JSON flags payload of its own -- see `render_elm_delivered_summary_mount`'s
/// doc comment: every elm-rendered mount in this document reads the one
/// shared `#page-data` tag instead, so `ReportTable.elm` does its own
/// row-type filtering, S.No computation, and File Status/Weighted Change
/// Score column-presence checks client-side rather than trusting
/// pre-filtered/pre-computed inputs.
///
/// Not gated behind `--charts` (see `render_html`'s own
/// `has_elm_table_mount` check) -- same "sort/filter was always-on"
/// reasoning as `render_elm_churn_mount`. Unlike `render_elm_churn_mount`,
/// this one is also never conditionally skipped by its caller -- the
/// Detailed LOC Report table always renders, even with zero rows past
/// the header.
fn render_elm_report_table_mount() -> String {
    "<div id=\"report-table-root\"></div>\n".to_string()
}

/// Empty mount point for `OpenPrsTable.elm` (same `ReportRow.elm` column/
/// row-filter helpers as `render_elm_report_table_mount`, just
/// `isOpenRowType`-filtered and never including the Weighted Change Score
/// columns), which renders the entire optional "Open/WIP PRs" disclosure
/// client-side: the `<details>`/`<summary>`/`<h2>` wrapper, the table
/// itself, and the "no open/WIP PRs at all" presence gate -- an eighth,
/// independent mount point (`#open-prs-table-root`). No separate legend
/// here -- the combined legend inside `ReportTable.elm`'s own mount
/// already covers this table's columns too (see
/// `report_and_open_prs_legend_columns`'s doc comment).
///
/// No JSON flags payload of its own -- see `render_elm_delivered_summary_mount`'s
/// doc comment: every elm-rendered mount in this document reads the one
/// shared `#page-data` tag instead, so `OpenPrsTable.elm` does its own
/// `isOpenRowType` filtering and presence gating client-side rather than
/// trusting a pre-filtered slice -- a report with no open/WIP PRs at all
/// still gets this mount `<div>` in the DOM, it just renders nothing
/// inside it.
fn render_elm_open_prs_mount() -> String {
    "<div id=\"open-prs-table-root\"></div>\n".to_string()
}

/// Empty mount point for `DeliveredSummaryTable.elm`, which renders the
/// entire "Delivered (Merged) Summary" disclosure client-side now -- not
/// just the table (ten columns, ending in its own reactive GRAND TOTAL
/// row -- `Table.Config.grandTotal`), but also its own
/// `<details>`/`<summary>`/`<h2>` wrapper, "Legend" sub-table
/// (`Legend.elm`, fed by `render_elm_page_data_script`'s `legends`
/// field), and -- when `flags.charts` says so -- its own "Charts"
/// sub-heading plus the `DeliveredCharts.elm`/`MonthlyTrends.elm` mount
/// `<div>`s that used to be `render_delivered_charts_html`'s job. This was
/// the `<details>`/legend/TOC phase's pilot section
/// (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`), now followed by every other
/// section in this file -- a tenth, independent mount point
/// (`#delivered-summary-table-root`).
///
/// No JSON flags payload of its own beyond the shared `#page-data` tag:
/// `DeliveredSummaryTable.elm` does its own `Total`-row filtering, GRAND
/// TOTAL accumulation, and chart-data presence gating client-side, rather
/// than trusting a pre-filtered/pre-summed slice.
///
/// Not gated behind `--charts` (see `render_html`'s own
/// `has_elm_table_mount` check) -- same "sort/filter was always-on"
/// reasoning as `render_elm_churn_mount`. This mount is always called
/// unconditionally from `render_html` (same as every other migrated
/// section now) -- the Delivered Summary section (unlike Churn/Open PRs)
/// was never gated behind a presence check of its own. This is also why
/// this section's own `<h2>` only ever exists inside this mount's own
/// client-rendered output, never in this function's static output --
/// which is exactly what `Toc.elm`'s `tocLabel` calls now read instead
/// (see this module's own doc comment), now true of every section.
fn render_elm_delivered_summary_mount() -> String {
    "<div id=\"delivered-summary-table-root\"></div>\n".to_string()
}

/// Empty mount point for `ModuleSummaryTable.elm`, which renders the
/// entire optional "Module Summary" disclosure client-side: the
/// `<details>`/`<summary>`/`<h2>` wrapper, the table itself (ten columns,
/// ending in its own reactive GRAND TOTAL row -- `Table.Config.grandTotal`;
/// a pre-seeded no-activity module renders "N/A" cells with the
/// `module-no-activity` row class), the "Legend" sub-table, and the "no
/// `Module` rows at all" presence gate (`modules:` never configured) --
/// an eleventh, independent mount point (`#module-summary-table-root`).
///
/// No JSON flags payload of its own -- see `render_elm_delivered_summary_mount`'s
/// doc comment: every elm-rendered mount in this document reads the one
/// shared `#page-data` tag instead, so `ModuleSummaryTable.elm` does its
/// own `Module`-row filtering, GRAND TOTAL accumulation, and presence
/// gating client-side rather than trusting a pre-filtered/pre-summed/
/// pre-gated slice -- a report with no `Module` rows at all still gets
/// this mount `<div>` in the DOM, it just renders nothing inside it.
fn render_elm_module_summary_mount() -> String {
    "<div id=\"module-summary-table-root\"></div>\n".to_string()
}

/// Renders the same sections as the XLSX workbook (Delivered Summary,
/// optional Module Summary, optional LOC Velocity, High-Churn Files,
/// Weighted Change Breakdown, Report, optional Open/WIP PRs -- same
/// order as the XLSX sheets) as a standalone HTML document, with the same
/// shading/link colors as the XLSX output. Every section's own
/// `<details>`/heading/legend/notices, presence gate, and (with
/// `--charts`) chart gallery are now entirely each section's own Elm
/// module's responsibility (see each `render_elm_*_mount` function's own
/// doc comment) -- this function itself does nothing but drop each
/// section's one empty mount `<div>` in document order, unconditionally;
/// a section with nothing to show (e.g. no `Module` rows) still gets its
/// mount `<div>` in the DOM, it just renders nothing inside it.
pub(super) fn render_html(rows: &[Row], charts: bool, weights: &EffortWeights) -> String {
    let mut body_with_ids = String::new();

    body_with_ids.push_str(&render_elm_delivered_summary_mount());
    body_with_ids.push_str(&render_elm_module_summary_mount());
    body_with_ids.push_str(&render_elm_loc_velocity_table_mount());
    body_with_ids.push_str(&render_elm_churn_mount());
    body_with_ids.push_str(&render_elm_weighted_breakdown_table_mount());
    body_with_ids.push_str(&render_elm_report_table_mount());
    body_with_ids.push_str(&render_elm_open_prs_mount());

    let mut doc = String::new();
    doc.push_str(&crate::webtemplates::HeadTemplate::render_static(
        "LOC Report",
    ));
    doc.push_str("<body>\n<h1>LOC Report</h1>\n");
    doc.push_str(&render_elm_theme_toggle_mount());
    doc.push_str(&render_kpi_stats_html(rows));
    doc.push_str(&render_elm_toc_mount());
    doc.push_str(&body_with_ids);
    doc.push_str(&crate::webtemplates::TableControlsScript::render_static());
    // Only pulled in when the body actually contains one of the known
    // elm-rendered mount points -- otherwise this ~100KB compiled Elm
    // bundle would bloat every HTML report even when it has nothing to
    // render. Checking the rendered body directly (rather than
    // re-deriving each mount's own gate here) means a future mount can't
    // silently go un-booted the way `has_monthly_trend_rows` alone did
    // for the other two.
    //
    // Every table mount in `has_elm_table_mount` below is now
    // unconditionally present in `body_with_ids` (see `render_html`'s own
    // doc comment), so that check alone already guarantees the bundle
    // loads regardless of `charts` or of any section's own data -- the
    // `charts && has_elm_chart_mount(...)` half of this condition is kept
    // only for backward compatibility (a future mount, or a test fixture,
    // that still emits one of those ids server-side); none of
    // `#monthly-trends-chart-root`/`#delivered-charts-chart-root`/
    // `#weighted-breakdown-chart-root`/`#loc-velocity-chart-root` ever
    // actually appears in `body_with_ids` anymore, since every chart
    // gallery is now its own section's Elm mount's own client-side-gated
    // `<div>` (see e.g. `render_elm_loc_velocity_table_mount`'s doc
    // comment).
    if (charts && has_elm_chart_mount(&body_with_ids)) || has_elm_table_mount(&body_with_ids) {
        doc.push_str(&render_elm_page_data_script(rows, weights, charts));
        doc.push_str(&crate::webtemplates::ElmAppScript::render_static());
        doc.push_str(&crate::webtemplates::ElmMountScript::render_static());
    }
    doc.push_str("</body>\n</html>\n");
    doc
}

/// The single consolidated JSON payload every elm-rendered mount in this
/// document reads (`elm_mount.js`'s `document.getElementById('page-data')`):
/// `rows` (the flat `Row` array every mount filters/pivots client-side its
/// own way), `weights` (the resolved `EffortWeights` this run actually
/// used -- see `Coefficients.elm`), `charts` (this run's `--charts` flag,
/// a plain `Bool` rather than a JSON string since there's nothing to
/// decode), `legends` (one key per migrated section's own "Column |
/// Meaning" pairs, see `Legend.elm` -- `legend.rs`'s own functions already
/// return `Vec<(&'static str, &'static str)>`, which serde encodes as a
/// flat `[[label, description], ...]` array, exactly the shape
/// `Legend.elm`'s `columnDecoder` expects, so no extra wire type is needed
/// here), and `notices` (the two free-text notice blocks `Notices.elm`
/// renders -- `weighted_loc`, the Report table's "N/A"/assessment-caveat
/// disclaimer, and `weighted_breakdown_orientation`, the Weighted Change
/// Breakdown section's "How to read this table" bullets, with the shared
/// vec's own leading "How to read this table:" label stripped via `[1..]`
/// since `Notices.bulletSection` supplies its own `<h4>` heading instead,
/// same slice the HTML original applied). `</script` is escaped (a row's
/// title/user/repo text must never be able to prematurely close the
/// `<script type="application/json">` tag this is embedded in).
///
/// Only ever emitted once, right before `ElmAppScript`/`ElmMountScript`,
/// inside the same `has_elm_chart_mount`/`has_elm_table_mount` gate that
/// decides whether the Elm bundle itself is worth paying for -- a report
/// with no elm-rendered mount at all gets neither (in practice this gate
/// is always true now, see `render_html`'s own doc comment on that call
/// site).
fn render_elm_page_data_script(rows: &[Row], weights: &EffortWeights, charts: bool) -> String {
    let payload = serde_json::json!({
        "rows": rows,
        "weights": weights,
        "charts": charts,
        "legends": {
            "delivered": delivered_legend_columns(),
            "module": module_legend_columns(),
            "loc_velocity": loc_velocity_legend_columns(),
            "churn": churn_legend_columns(),
            "weighted_breakdown": weighted_loc_breakdown_legend_columns(),
            "report_and_open_prs": report_and_open_prs_legend_columns(),
        },
        "notices": {
            "weighted_loc": weighted_loc_legend(),
            "weighted_breakdown_orientation": &weighted_loc_breakdown_orientation()[1..],
        },
    });
    let json = serde_json::to_string(&payload).unwrap_or_default();
    let json = json.replace("</", "<\\/");
    format!("<script type=\"application/json\" id=\"page-data\">{json}</script>\n")
}

/// Whether the already-rendered body contains any of the `--charts`-gated
/// elm-rendered mount points -- see `render_html`'s own call site for why
/// this check is now backward-compatibility-only: none of these ids are
/// ever actually server-rendered anymore. `#monthly-trends-chart-root`/
/// `#delivered-charts-chart-root` are `DeliveredSummaryTable.elm`'s own
/// client-side-gated `<div>`s; `#weighted-breakdown-chart-root`/
/// `#loc-velocity-chart-root` are now likewise
/// `WeightedBreakdownTable.elm`'s/`LocVelocityTable.elm`'s own (see those
/// mounts' own doc comments) -- `has_elm_table_mount` already guarantees
/// every section's bundle loads regardless.
fn has_elm_chart_mount(body: &str) -> bool {
    body.contains("id=\"monthly-trends-chart-root\"")
        || body.contains("id=\"delivered-charts-chart-root\"")
        || body.contains("id=\"weighted-breakdown-chart-root\"")
        || body.contains("id=\"loc-velocity-chart-root\"")
}

/// Whether the already-rendered body contains one of this document's
/// always-on elm-rendered table/reference mounts (every section mount
/// except the four chart-gallery-only ids `has_elm_chart_mount` checks) --
/// kept separate from `has_elm_chart_mount` since none of these Elm
/// bundles are gated on `--charts` (see `render_html`'s own call site).
/// Every one of these ids is now unconditionally present in `body`
/// (`render_html` drops each section's mount `<div>` regardless of that
/// section's own data), except `#coefficients-root`: that reference mount
/// moved inside `#weighted-breakdown-table-root`'s own client-rendered
/// output (see `WeightedBreakdownTable.elm`), so it's checked here for
/// backward compatibility only and never actually appears in `body`
/// anymore -- harmless, since the other seven ids already guarantee this
/// gate is true.
fn has_elm_table_mount(body: &str) -> bool {
    body.contains("id=\"churn-table-root\"")
        || body.contains("id=\"weighted-breakdown-table-root\"")
        || body.contains("id=\"report-table-root\"")
        || body.contains("id=\"open-prs-table-root\"")
        || body.contains("id=\"coefficients-root\"")
        || body.contains("id=\"delivered-summary-table-root\"")
        || body.contains("id=\"module-summary-table-root\"")
        || body.contains("id=\"loc-velocity-table-root\"")
}

#[cfg(test)]
mod tests;
