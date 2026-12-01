//! The `.html`/`.htm` outfile renderer: a standalone HTML document mirroring the
//! XLSX workbook's sections -- Delivered Summary, optional Module Summary,
//! optional LOC Velocity, High-Churn Files, Weighted Change Breakdown,
//! Detailed LOC Report, then optional Open/WIP PRs. Every chart gallery is
//! one of Phase 4's elm-rendered mounts (`terezka/elm-charts`, finished
//! with LOC Velocity's own migration) -- this module itself renders no SVG
//! anymore.
//!
//! The `<details>`/legend/TOC phase (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`)
//! went a step further and migrated every section to its own Elm mount
//! `<div>`: the `<details>`/`<summary>`/`<h2>` wrapper, "Column | Meaning"
//! legend, any free-text notice ("How to read this table", `--weighted-loc`
//! disclaimer), the chart gallery (when `--charts` is set), and the
//! presence gate deciding whether a section renders anything at all (e.g.
//! no `Module` rows, no open/WIP PRs) all became each section's own Elm
//! module's responsibility.
//!
//! The mount-collapsing phase (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`) then
//! collapsed those once-separate mounts into one: this function now does
//! nothing but drop a single empty root mount `<div>` (`#app-root`,
//! `render_elm_app_mount`) -- `Main.elm`'s single `Elm.Main.init()` call
//! (`elm_mount.js`) renders every section into it, in the same document
//! order this function's own markup always used, straight off the one
//! shared `#page-data` payload (`render_elm_page_data_script`) every
//! section already read. `Legend.elm`/`Notices.elm` are the shared
//! decoders each migrated section reads `#page-data`'s `legends`/`notices`
//! fields through; see `Main.elm`'s own module doc comment for how that
//! one `AppModel` threads them (and `weights`/`charts`/`theme`) to each
//! section's `view`.
//!
//! Because every section's heading only exists inside this one mount's
//! client-rendered output, the "Contents" TOC nav is `Toc.elm`'s own
//! responsibility too, rendered as part of that same single view: it asks
//! each migrated section's own `tocLabel : List Row -> Maybe String`
//! directly (reading the same shared `rows` flag every section already
//! does) rather than scanning this function's own static output for
//! `<h2>` text, which this function never emits at all anymore.
//!
//! Everything above describes the **legacy** UI (`--html-ui legacy`,
//! `render_legacy_html`). The default **modern** UI (`render_modern_html`,
//! see MODERN_HTML_UI_PLAN.md) is a separate Elm program
//! (`frontend/elm/src/ReportApp.elm`, compiled to
//! `templates/shared/report_app.js`) with its own head/stylesheet and mount
//! script, reading the very same `#page-data` payload.
use super::legend::{
    churn_legend_columns, delivered_legend_columns, loc_velocity_legend_columns,
    module_legend_columns, report_and_open_prs_legend_columns, weighted_loc_breakdown_orientation,
    weighted_loc_breakdown_legend_columns, weighted_loc_legend,
};
use crate::cli::HtmlUi;
use crate::rows::Row;
use crate::weighted_loc::EffortWeights;

pub(crate) mod evidence;

/// Renders an `.html` outfile in the UI `--html-ui` selected. Both UIs
/// embed the same base payload. Modern HTML can also carry range evidence.
pub(super) fn render_html(
    rows: &[Row],
    charts: bool,
    ui: HtmlUi,
    weights: &EffortWeights,
    evidence: Option<&[evidence::PrEvidence<'_>]>,
) -> String {
    match ui {
        HtmlUi::Legacy => render_legacy_html(rows, charts, weights),
        HtmlUi::Modern => render_modern_html(rows, weights, evidence),
    }
}

/// The modern multi-page report: `ModernHeadTemplate`'s head and
/// stylesheet, one empty `#report-root` mount, the shared `#page-data`
/// payload, the `ReportApp` bundle, and `report_mount.js` (which passes the
/// payload text plus the browser-saved theme/weights preferences to
/// `Elm.ReportApp.init`). Charts are always rendered client-side, so the
/// payload's `charts` field is always `true` here regardless of `--charts`.
fn render_modern_html(
    rows: &[Row],
    weights: &EffortWeights,
    evidence: Option<&[evidence::PrEvidence<'_>]>,
) -> String {
    let mut payload = page_data_payload(rows, weights, true);
    if let Some(evidence) = evidence {
        payload["file_evidence"] = serde_json::json!(evidence);
    }
    render_modern_payload(&payload)
}

pub(crate) fn render_modern_payload(payload: &serde_json::Value) -> String {
    let mut doc = String::new();
    doc.push_str(&crate::webtemplates::ModernHeadTemplate::render_static(
        "LOC Report",
    ));
    doc.push_str("<body>\n<div id=\"report-root\"></div>\n");
    doc.push_str(&embed_page_data(payload));
    doc.push_str(&crate::webtemplates::ReportAppScript::render_static());
    doc.push_str(&crate::webtemplates::ReportMountScript::render_static());
    doc.push_str("</body>\n</html>\n");
    doc
}

/// Empty mount point for the single `Elm.Main.init()` call `elm_mount.js`
/// makes into it -- `Main.elm`'s own `viewApp` renders every section
/// (Theme toggle, KPI strip, "Contents", Delivered Summary, Module
/// Summary, LOC Velocity by User, High-Churn Files, Weighted Change
/// Breakdown, Detailed LOC Report, Open/WIP PRs, each with its own
/// `<details>`/`<summary>`/`<h2>` wrapper, legend, notices, chart gallery,
/// and presence gate) into this one root, in that same document order,
/// off the one shared `#page-data` payload below. The mount-collapsing
/// phase (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`) replaced the eleven
/// once-separate mount points this function used to drop (one per
/// section plus Theme toggle/KPI strip/TOC) with this single one -- see
/// this module's own doc comment.
fn render_elm_app_mount() -> String {
    "<div id=\"app-root\"></div>\n".to_string()
}

/// Renders the same sections as the XLSX workbook (Delivered Summary,
/// optional Module Summary, optional LOC Velocity, High-Churn Files,
/// Weighted Change Breakdown, Report, optional Open/WIP PRs -- same
/// order as the XLSX sheets) as a standalone HTML document, with the same
/// shading/link colors as the XLSX output. Every section's own
/// `<details>`/heading/legend/notices, presence gate, and (with
/// `--charts`) chart gallery are entirely `Main.elm`'s responsibility now
/// (see this module's own doc comment) -- this function itself does
/// nothing but drop the single root mount `<div>`
/// (`render_elm_app_mount`), the shared `#page-data` payload, and the Elm
/// bundle scripts. The vanilla-JS sort/filter/sticky-column enhancer
/// `Table.elm` replaced (`TableControlsScript`, Phase 5) is gone entirely
/// now (deleted once Phase 6 Slices 6a/6b/6c moved the dashboard's own
/// last legacy tables onto `Table.elm` too): every `table.data-table`
/// left in either the static report or the dashboard is one of
/// `Table.elm`'s own Elm-rendered tables, and that script's direct DOM
/// mutation of a table's `<thead>` (new filter row, rewritten header
/// cells) would have fought Elm's own virtual-DOM diffing of the exact
/// same elements, as well as duplicated the sort/filter controls
/// `Table.elm` already renders natively.
///
/// Unlike the former per-section mounts, there is no
/// presence gate to re-derive here before loading the bundle: a single
/// always-present root replaces the "does the body contain a known mount
/// id" check those used to need (`has_elm_chart_mount`/
/// `has_elm_table_mount` did that job; this function no longer needs
/// either), since `Main.elm` is unconditionally responsible for the
/// entire body now, never just one section of it.
fn render_legacy_html(rows: &[Row], charts: bool, weights: &EffortWeights) -> String {
    let mut doc = String::new();
    doc.push_str(&crate::webtemplates::HeadTemplate::render_static(
        "LOC Report",
    ));
    doc.push_str("<body>\n<h1>LOC Report</h1>\n");
    doc.push_str(&render_elm_app_mount());
    doc.push_str(&render_elm_page_data_script(rows, weights, charts));
    doc.push_str(&crate::webtemplates::ElmAppScript::render_static());
    doc.push_str(&crate::webtemplates::ElmMountScript::render_static());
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
/// Only ever emitted once, right before `ElmAppScript`/`ElmMountScript` --
/// `render_html` now drops both unconditionally alongside the single root
/// mount `<div>`, so (unlike before the mount-collapsing phase) there is
/// no presence gate left to decide whether this payload is worth paying
/// for: a single Elm app is always responsible for the entire body.
fn render_elm_page_data_script(rows: &[Row], weights: &EffortWeights, charts: bool) -> String {
    embed_page_data(&page_data_payload(rows, weights, charts))
}

pub(crate) fn page_data_payload(
    rows: impl serde::Serialize,
    weights: &EffortWeights,
    charts: bool,
) -> serde_json::Value {
    let mut payload = serde_json::json!({
        "rows": rows,
        "weights": weights,
        "charts": charts,
    });
    add_report_documentation(&mut payload);
    payload
}

pub(crate) fn add_report_documentation(payload: &mut serde_json::Value) {
    if payload.get("legends").is_none() {
        payload["legends"] = serde_json::json!({
            "delivered": delivered_legend_columns(),
            "module": module_legend_columns(),
            "loc_velocity": loc_velocity_legend_columns(),
            "churn": churn_legend_columns(),
            "weighted_breakdown": weighted_loc_breakdown_legend_columns(),
            "report_and_open_prs": report_and_open_prs_legend_columns(),
        });
    }
    if payload.get("notices").is_none() {
        payload["notices"] = serde_json::json!({
            "weighted_loc": weighted_loc_legend(),
            "weighted_breakdown_orientation": &weighted_loc_breakdown_orientation()[1..],
        });
    }
}

fn embed_page_data(payload: &serde_json::Value) -> String {
    let json = serde_json::to_string(payload).unwrap_or_default();
    let json = json.replace("</", "<\\/");
    format!("<script type=\"application/json\" id=\"page-data\">{json}</script>\n")
}

#[cfg(test)]
mod tests;
