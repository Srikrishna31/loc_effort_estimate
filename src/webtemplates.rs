//! Shared Askama templates for the "page chrome" (head/style, theme
//! toggle) common to both the CLI HTML report (`emit::html`) and the
//! dashboard (`dashboard::server`).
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

/// Boots the single `Elm.Main.init()` call into `#app-root`
/// (`emit::html::render_elm_app_mount`), passing it the one shared
/// `#page-data` JSON payload (`rows`/`weights`/`legends`/`notices`/
/// `charts`) plus the theme already applied to `<html data-theme>`. The
/// mount-collapsing phase (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`) retired
/// this script's former per-mount loop (one independent `Elm.Main.init()`
/// call per known mount point, `flags.section` telling each instance
/// which section to render via `Main.elm`'s own `sectionFromString`) --
/// `Main.elm`'s `AppModel`/`viewApp` now render every section into this
/// one root instead. This script still no-ops silently (rather than
/// throwing) when `#app-root`/`#page-data` is absent or `Elm.Main` itself
/// is missing.
#[derive(Template)]
#[template(path = "shared/elm_mount.js", escape = "none")]
pub(crate) struct ElmMountScript;

/// `<!DOCTYPE html>` through `</head>` for the modern report UI
/// (`--html-ui modern`, MODERN_HTML_UI_PLAN.md): the modern stylesheet and
/// the page title, nothing else. Unlike `HeadTemplate` there is no
/// pre-paint theme script -- the theme is resolved inside the Elm app
/// (`ReportApp.elm`) from the flags `report_mount.js` passes it, and
/// applied to the app's own root element.
#[derive(Template)]
#[template(path = "shared/modern_head.html")]
pub(crate) struct ModernHeadTemplate<'a> {
    pub title: &'a str,
}

/// The compiled `frontend/elm/src/ReportApp.elm` output (the modern report
/// UI), checked in as `templates/shared/report_app.js` -- the same
/// build-artifact boundary `ElmAppScript` is for the legacy UI's `app.js`.
#[derive(Template)]
#[template(path = "shared/report_app.js", escape = "none")]
pub(crate) struct ReportAppScript;

/// Boots `Elm.ReportApp.init()` into `#report-root`: hands it the raw
/// `#page-data` text, the browser-saved theme and weights, and the OS
/// colour-scheme preference, and serves the app's single `persist` port
/// (`localStorage` writes). The only hand-written JavaScript the modern UI
/// has -- see MODERN_HTML_UI_PLAN.md section 4.
#[derive(Template)]
#[template(path = "shared/report_mount.js", escape = "none")]
pub(crate) struct ReportMountScript;

/// The compiled `frontend/elm/src/DashboardMain.elm` output (Phase 6,
/// `ELM_FRONTEND_IMPLEMENTATION_PLAN.md`) -- the dashboard's own separate
/// Elm bundle, same build-artifact-boundary role `ElmAppScript` plays for
/// the CLI report's `app.js`, just pointed at a different compiled
/// program (`window.Elm.DashboardMain`, not `window.Elm.Main`). Only
/// `dashboard::server` ever emits this; the CLI report (`emit::html`)
/// has no use for it -- unlike `ElmAppScript`/`ElmMountScript` above,
/// this one actually is `dashboard`-feature-gated, since nothing in a
/// default build ever constructs it.
#[cfg(feature = "dashboard")]
#[derive(Template)]
#[template(path = "shared/dashboard_app.js", escape = "none")]
pub(crate) struct DashboardAppScript;

/// Boots `Elm.DashboardMain.init()` into `#dashboard-app-root`
/// (`dashboard::server::render_dashboard_shell`), passing it the
/// `data-workspace`/`data-version` attributes that same mount `<div>`
/// carries plus the theme already applied to `<html data-theme>` -- see
/// `templates/shared/dashboard_mount.js`'s own doc comment for why this
/// needs no `#page-data`-shaped JSON payload the way `ElmMountScript`
/// does. `dashboard`-feature-gated for the same reason as
/// `DashboardAppScript` above.
#[cfg(feature = "dashboard")]
#[derive(Template)]
#[template(path = "shared/dashboard_mount.js", escape = "none")]
pub(crate) struct DashboardMountScript;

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

impl ModernHeadTemplate<'_> {
    // Guaranteed Ok: one plain `{{ title }}` substitution.
    #[allow(clippy::expect_used)]
    pub(crate) fn render_static(title: &str) -> String {
        ModernHeadTemplate { title }
            .render()
            .expect("static template")
    }
}

impl ReportAppScript {
    // Guaranteed Ok: no template variables/filters at all, pure static JS.
    #[allow(clippy::expect_used)]
    pub(crate) fn render_static() -> String {
        format!(
            "<script>\n{}</script>\n",
            ReportAppScript.render().expect("static template")
        )
    }
}

impl ReportMountScript {
    // Guaranteed Ok: no template variables/filters at all, pure static JS.
    #[allow(clippy::expect_used)]
    pub(crate) fn render_static() -> String {
        format!(
            "<script>\n{}</script>\n",
            ReportMountScript.render().expect("static template")
        )
    }
}

impl ThemeToggleButton {
    // Guaranteed Ok: no template variables/filters at all, pure static markup.
    #[allow(clippy::expect_used)]
    #[allow(dead_code)] // superseded by DashboardMain.elm's own theme toggle (Phase 6 Slices 6a/6b/6c moved every dashboard route off hand-rolled HTML); retained as the simplest template this module's own tests exercise directly
    pub(crate) fn render_static() -> String {
        ThemeToggleButton.render().expect("static template")
    }
}

impl ThemeToggleScript {
    // Guaranteed Ok: no template variables/filters at all, pure static JS.
    #[allow(clippy::expect_used)]
    #[allow(dead_code)] // superseded by DashboardMain.elm's own theme toggle (Phase 6 Slices 6a/6b/6c moved every dashboard route off hand-rolled HTML); retained as the simplest template this module's own tests exercise directly
    pub(crate) fn render_static() -> String {
        format!(
            "<script>\n{}</script>\n",
            ThemeToggleScript.render().expect("static template")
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

#[cfg(feature = "dashboard")]
impl DashboardAppScript {
    // Guaranteed Ok: no template variables/filters at all, pure static JS.
    #[allow(clippy::expect_used)]
    pub(crate) fn render_static() -> String {
        format!(
            "<script>\n{}</script>\n",
            DashboardAppScript.render().expect("static template")
        )
    }
}

#[cfg(feature = "dashboard")]
impl DashboardMountScript {
    // Guaranteed Ok: no template variables/filters at all, pure static JS.
    #[allow(clippy::expect_used)]
    pub(crate) fn render_static() -> String {
        format!(
            "<script>\n{}</script>\n",
            DashboardMountScript.render().expect("static template")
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
        // The checked-out script can use CRLF (core.autocrlf on Windows).
        let html = HeadTemplate::render_static("LOC Report").replace("\r\n", "\n");
        assert!(html.contains("localStorage.getItem('bb_loc_report_theme')"));
        assert!(html.contains("<script>\n  // Applied synchronously"));
        let (script, after) = html.rsplit_once("</script>").unwrap();
        assert!(script.trim_end().ends_with("})();"));
        assert_eq!(after.trim(), "</head>");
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
    fn elm_app_script_renders() {
        let js = ElmAppScript::render_static();
        assert!(js.starts_with("<script>\n"));
        assert!(js.contains("Elm"));
        assert!(js.trim_end().ends_with("</script>"));
    }

    #[test]
    fn elm_mount_script_renders() {
        // The mount-collapsing phase (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`)
        // replaced the once-separate per-section mounts (and their own
        // `-chart-data`/`-table-data` JSON payload tags) with a single
        // `#app-root` mount reading the one shared `#page-data` tag
        // (`render_elm_page_data_script`) and a single `Elm.Main.init()`
        // call -- there is no per-section mount id left for this script
        // to look up at all.
        let js = ElmMountScript::render_static();
        assert!(js.starts_with("<script>\n"));
        assert!(js.contains("app-root"));
        assert!(js.contains("page-data"));
        assert!(js.contains("Elm.Main.init"));
        assert!(js.trim_end().ends_with("</script>"));
    }

    #[test]
    fn modern_head_template_renders_title_without_scripts() {
        let html = ModernHeadTemplate::render_static("A & B");
        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.contains("<title>A &#38; B</title>"));
        assert!(html.contains("--added:"));
        assert!(!html.contains("<script"));
        assert!(html.trim_end().ends_with("</head>"));
    }

    #[test]
    fn report_app_script_renders() {
        let js = ReportAppScript::render_static();
        assert!(js.starts_with("<script>\n"));
        assert!(js.contains("ReportApp"));
        assert!(js.trim_end().ends_with("</script>"));
    }

    #[test]
    fn report_mount_script_renders() {
        let js = ReportMountScript::render_static();
        assert!(js.starts_with("<script>\n"));
        assert!(js.contains("report-root"));
        assert!(js.contains("page-data"));
        assert!(js.contains("Elm.ReportApp.init"));
        assert!(js.contains("ports.persist"));
        assert!(js.trim_end().ends_with("</script>"));
    }

    #[cfg(feature = "dashboard")]
    #[test]
    fn dashboard_app_script_renders() {
        let js = DashboardAppScript::render_static();
        assert!(js.starts_with("<script>\n"));
        assert!(js.trim_end().ends_with("</script>"));
    }

    #[cfg(feature = "dashboard")]
    #[test]
    fn dashboard_mount_script_renders() {
        let js = DashboardMountScript::render_static();
        assert!(js.starts_with("<script>\n"));
        assert!(js.contains("dashboard-app-root"));
        assert!(js.contains("Elm.DashboardMain.init"));
        assert!(js.trim_end().ends_with("</script>"));
    }
}
