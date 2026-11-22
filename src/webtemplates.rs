//! Shared Askama templates for the "page chrome" (head/style, theme
//! toggle, table sort/filter controls) common to both the CLI HTML
//! report (`emit::html`) and the dashboard (`dashboard::server`).
//!
//! This module is unconditionally compiled (not gated behind the
//! `dashboard` feature) since `emit::html` always needs it; `emit`
//! itself has no dependency on `dashboard` and must stay that way, so
//! the shared chrome lives here at the crate root rather than under
//! either `emit/` or `dashboard/`.
//!
//! Each template is a static asset in `templates/shared/` with no
//! Askama control flow beyond `HeadTemplate`'s `{{ title }}`/
//! `{{ theme_script }}` substitutions; `.render()` on any of them is
//! therefore infallible in practice; callers use
//! `.expect("static template")` rather than propagating a `Result` for
//! text that can never actually fail to render.
//!
//! Script bodies live in their own `.js` files (not inlined as HTML text)
//! so they read and lint as plain JavaScript; each gets wrapped in its
//! `<script>...</script>` tags here in Rust rather than in the template
//! itself.

use askama::Template;

/// `<!DOCTYPE html>` through `</head>` (no `<body>`): full stylesheet
/// (light palette plus the `[data-theme="dark"]` override), the
/// synchronous pre-paint theme-detection script, and the page title.
/// Shared verbatim by the CLI report and every dashboard page -- the
/// dashboard pages simply don't contain the elements (KPI cards, charts,
/// TOC, legend/coefficients tables) that some of this CSS targets, so
/// the extra rules are inert there rather than conflicting.
#[derive(Template)]
#[template(path = "shared/head.html")]
pub(crate) struct HeadTemplate<'a> {
    pub title: &'a str,
    theme_script: String,
}

/// The pre-paint theme-detection script body, applied synchronously
/// before `<body>` parses/paints so a repeat visit with a saved
/// preference never flashes the wrong theme for a frame. Embedded into
/// `HeadTemplate` via `{{ theme_script|safe }}` rather than written
/// inline as HTML text.
#[derive(Template)]
#[template(path = "shared/head_theme_detect.js", escape = "none")]
struct HeadThemeDetectScript;

/// The dark/light switch button, pushed right after a page's `<h1>`.
/// Static: the CLI report and every dashboard page use the identical
/// markup, consumed entirely by `ThemeToggleScript`'s click wiring.
#[derive(Template)]
#[template(path = "shared/theme_toggle_button.html")]
pub(crate) struct ThemeToggleButton;

/// Companion script to `ThemeToggleButton`: syncs the button's label to
/// whatever theme `HeadTemplate`'s head script already applied on load,
/// then flips `data-theme` and persists the choice on click. Pushed once
/// near the end of `<body>`.
#[derive(Template)]
#[template(path = "shared/theme_toggle_script.js", escape = "none")]
pub(crate) struct ThemeToggleScript;

/// Click-to-sort column headers plus per-column value-checklist filters
/// for every `table.data-table` on the page, including the
/// `recomputeGrandTotals`/`isGrandTotalRow`/`isSummaryRow` machinery that
/// keeps a GRAND TOTAL row live under an active filter. A page with no
/// `table.data-table` (none at all) or no GRAND TOTAL row (every
/// dashboard table) simply never exercises that machinery -- safe to
/// share as-is rather than maintaining a trimmed dashboard-only variant.
#[derive(Template)]
#[template(path = "shared/table_controls_script.js", escape = "none")]
pub(crate) struct TableControlsScript;

/// The compiled `frontend/elm/src/Main.elm` output (see
/// `scripts/build-elm-assets.sh`/`build.rs`), checked in the same way
/// `templates/shared/app.js` plays as a build artifact boundary -- this
/// struct just wraps it in `<script>` tags like every other shared script
/// here. `elm make --optimize` attaches `Elm.Main` to the global scope, so
/// nothing in Rust ever calls into it directly; `ElmMountScript` (below) is
/// what actually invokes `Elm.Main.init`.
#[derive(Template)]
#[template(path = "shared/app.js", escape = "none")]
pub(crate) struct ElmAppScript;

/// Boots one independent `Elm.Main.init()` call per known mount point
/// still present in the page -- Phase 4's multi-mount design
/// (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): the Monthly Trends chart's
/// `#monthly-trends-chart-root`/`#monthly-trends-chart-data` pair, and the
/// Weighted Change Breakdown gallery's own
/// `#weighted-breakdown-chart-root`/`#weighted-breakdown-chart-data` pair
/// (see `emit::html::render_elm_monthly_trends_mount`/
/// `render_weighted_loc_breakdown_charts_html`). Phase 5 added a fifth,
/// non-chart mount the same way: the High-Churn Files table's
/// `#churn-table-root`/`#churn-table-data` pair (see
/// `render_elm_churn_mount`) -- a mount doesn't have to be a chart
/// gallery for this script to boot it. Each mount's `<script
/// type="application/json">` holds the same flat `Row` array `--format
/// json` emits; `flags.section` (not the JSON payload shape) is what tells
/// that particular `Elm.Main` instance which section to render (`Main.elm`'s
/// own `sectionFromString`). A mount whose root or data element is absent
/// (charts disabled, or that section had no data to show) is silently
/// skipped rather than throwing, same as a missing `Elm.Main` itself --
/// this script always runs, regardless of which sections `ElmAppScript`
/// actually had anything to mount for.
#[derive(Template)]
#[template(path = "shared/elm_mount.js", escape = "none")]
pub(crate) struct ElmMountScript;

impl HeadTemplate<'_> {
    // Guaranteed Ok: the template has no fallible filters, just plain
    // `{{ title }}`/`{{ theme_script }}` substitutions of already-owned
    // values.
    #[allow(clippy::expect_used)]
    pub(crate) fn render_static(title: &str) -> String {
        let theme_script = format!(
            "<script>\n{}</script>",
            HeadThemeDetectScript.render().expect("static template")
        );
        HeadTemplate {
            title,
            theme_script,
        }
        .render()
        .expect("static template")
    }
}

impl ThemeToggleButton {
    // Guaranteed Ok: no template variables/filters at all, pure static markup.
    #[allow(clippy::expect_used)]
    pub(crate) fn render_static() -> String {
        ThemeToggleButton.render().expect("static template")
    }
}

impl ThemeToggleScript {
    // Guaranteed Ok: no template variables/filters at all, pure static JS.
    #[allow(clippy::expect_used)]
    pub(crate) fn render_static() -> String {
        format!(
            "<script>\n{}</script>\n",
            ThemeToggleScript.render().expect("static template")
        )
    }
}

impl TableControlsScript {
    // Guaranteed Ok: no template variables/filters at all, pure static JS.
    #[allow(clippy::expect_used)]
    pub(crate) fn render_static() -> String {
        format!(
            "<script>\n{}</script>\n",
            TableControlsScript.render().expect("static template")
        )
    }
}

impl ElmAppScript {
    // Guaranteed Ok: no template variables/filters at all, pure static JS.
    #[allow(clippy::expect_used)]
    pub(crate) fn render_static() -> String {
        format!(
            "<script>\n{}</script>\n",
            ElmAppScript.render().expect("static template")
        )
    }
}

impl ElmMountScript {
    // Guaranteed Ok: no template variables/filters at all, pure static JS.
    #[allow(clippy::expect_used)]
    pub(crate) fn render_static() -> String {
        format!(
            "<script>\n{}</script>\n",
            ElmMountScript.render().expect("static template")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_template_renders_title() {
        let html = HeadTemplate::render_static("LOC Report");
        assert!(html.contains("<title>LOC Report</title>"));
        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.trim_end().ends_with("</head>"));
    }

    #[test]
    fn head_template_escapes_title() {
        let html = HeadTemplate::render_static("A & B <script>");
        assert!(html.contains("<title>A &#38; B &#60;script&#62;</title>"));
    }

    #[test]
    fn head_template_includes_theme_detect_script_unescaped() {
        let html = HeadTemplate::render_static("LOC Report");
        assert!(html.contains("localStorage.getItem('bb_loc_report_theme')"));
        assert!(html.contains("<script>\n  // Applied synchronously"));
        assert!(html.contains("})();\n</script>\n</head>"));
    }

    #[test]
    fn theme_toggle_button_renders() {
        let html = ThemeToggleButton::render_static();
        assert!(html.contains(r#"id="theme-toggle""#));
        assert!(html.contains(r#"class="theme-toggle""#));
    }

    #[test]
    fn theme_toggle_script_renders() {
        let js = ThemeToggleScript::render_static();
        assert!(js.starts_with("<script>\n"));
        assert!(js.contains("getElementById('theme-toggle')"));
        assert!(js.contains("bb_loc_report_theme"));
        assert!(js.trim_end().ends_with("</script>"));
    }

    #[test]
    fn table_controls_script_renders() {
        let js = TableControlsScript::render_static();
        assert!(js.starts_with("<script>\n"));
        assert!(js.contains("querySelectorAll('table.data-table')"));
        assert!(js.contains("recomputeGrandTotals"));
        assert!(js.trim_end().ends_with("</script>"));
    }

    #[test]
    fn elm_app_script_renders() {
        let js = ElmAppScript::render_static();
        assert!(js.starts_with("<script>\n"));
        assert!(js.contains("Elm"));
        assert!(js.trim_end().ends_with("</script>"));
    }

    #[test]
    fn elm_mount_script_renders() {
        // Stage 1 of the entire-HTML rewrite (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`)
        // consolidated the eight mounts' once-separate JSON payloads into
        // one shared `#page-data` tag (`render_elm_page_data_script`):
        // every mount now reads that one tag instead of its own
        // `-chart-data`/`-table-data` sibling.
        let js = ElmMountScript::render_static();
        assert!(js.starts_with("<script>\n"));
        assert!(js.contains("page-data"));
        assert!(js.contains("monthly-trends-chart-root"));
        assert!(js.contains("weighted-breakdown-chart-root"));
        assert!(js.contains("churn-table-root"));
        assert!(js.contains("monthly_trends"));
        assert!(js.contains("weighted_breakdown"));
        assert!(js.contains("churn"));
        assert!(js.contains("Elm.Main.init"));
        assert!(js.trim_end().ends_with("</script>"));
    }
}
