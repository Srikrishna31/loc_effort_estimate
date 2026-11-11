//! The `.html`/`.htm` outfile renderer: a standalone HTML document mirroring the
//! XLSX workbook's sections -- Delivered Summary, optional Module Summary,
//! optional LOC Velocity, then Detailed LOC Report -- each its own
//! collapsible `<details>` section (see `render_weighted_loc_breakdown_html`'s
//! original pattern, now used everywhere) with its own legend, plus (when
//! `--charts` is set) its own inline-SVG chart gallery placed directly
//! after the table it illustrates -- e.g. the LOC Velocity charts follow
//! the LOC Velocity table -- rather than one combined "Charts" section
//! for the whole document. The Delivered Summary's gallery also carries
//! the "Opened vs Merged PRs by Month" chart (Monthly Trends has no
//! table/section of its own in HTML).
use super::charts_svg::{svg_bar_chart, svg_pareto_chart};
use super::legend::{
    churn_legend_columns, delivered_legend_columns, loc_velocity_legend_columns,
    module_legend_columns, report_and_open_prs_legend_columns,
    weighted_loc_breakdown_legend_columns, weighted_loc_breakdown_orientation, weighted_loc_legend,
};
use super::shared::{
    compute_serial_numbers, delivered_summary_display_values, delivered_summary_headers,
    delivered_summary_rows, has_file_rows, has_open_file_rows, has_weighted_loc_rows,
    main_col_agg, main_row_values, main_table_headers,
    module_cell_i64, module_cell_u64, module_row_style_class, module_summary_headers,
    module_summary_rows, monthly_trend_rows, pareto_sort_and_accumulate, row_style_class,
    weighted_loc_breakdown_grand_total, weighted_loc_breakdown_rows_for_state,
};
use crate::rows::{Row, RowType};

/// True for any row belonging to the Report table proper (see
/// `markdown::is_report_row`'s mirror in this renderer).
fn is_report_row(r: &Row) -> bool {
    !matches!(
        r.row_type,
        RowType::Module
            | RowType::MonthlyTrend
            | RowType::LocVelocity
            | RowType::ChurnFile
            | RowType::OpenPr
            | RowType::OpenFile
            | RowType::OpenSubtotal
            | RowType::OpenTotal
            | RowType::OpenGrandTotal
    )
}

fn is_open_row(r: &Row) -> bool {
    matches!(
        r.row_type,
        RowType::OpenPr
            | RowType::OpenFile
            | RowType::OpenSubtotal
            | RowType::OpenTotal
            | RowType::OpenGrandTotal
    )
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Renders one `<th>` for a `table.data-table` header row: plain
/// `<th>{label}</th>` when `agg` is empty, or `<th data-agg="{agg}">`
/// when it isn't -- `TABLE_CONTROLS_SCRIPT`'s filter-apply code path
/// reads that attribute to decide whether/how to recompute the table's
/// GRAND TOTAL row from currently-visible rows (`"sum"`/`"sum2"` =
/// numeric sum, `"avg:N:D"` = sum(col N)/sum(col D), `"ratio"` = reads
/// each leaf row's own `data-num`/`data-den` cell attributes instead of
/// its visible text -- see `render_weighted_loc_breakdown_table_html`'s
/// "% PR Moved" column, whose true denominator isn't a displayed column).
/// No attribute at all (not even empty `data-agg=""`) for a non-numeric
/// column, so the recompute's `th.getAttribute('data-agg')` truthiness
/// check skips it with zero special-casing on the JS side.
fn th_tag(label: &str, agg: &str) -> String {
    if agg.is_empty() {
        format!("<th>{}</th>", html_escape(label))
    } else {
        format!("<th data-agg=\"{agg}\">{}</th>", html_escape(label))
    }
}

/// Renders one table's own "Column | Meaning" legend as its own small
/// `<h3>Legend</h3>` table immediately below it -- each of the three
/// tables (Delivered (Merged) Summary, Report, Module Summary) gets its
/// own legend covering only the columns it actually shows, instead of one
/// combined legend at the end of the document covering every column
/// across every table.
fn html_legend_section(columns: &[(&'static str, &'static str)]) -> String {
    let mut out = String::new();
    out.push_str(
        "<h3>Legend</h3>\n<table class=\"legend\">\n<thead><tr><th>Column</th><th>Meaning</th></tr></thead>\n<tbody>\n",
    );
    for (label, desc) in columns {
        out.push_str(&format!(
            "<tr><td>{}</td><td>{}</td></tr>\n",
            html_escape(label),
            html_escape(desc)
        ));
    }
    out.push_str("</tbody>\n</table>\n");
    out
}

/// Renders a flat list of pre-formatted legend/notice lines as plain
/// `<p>` paragraphs -- used both for the `--weighted-loc` disclaimer
/// directly under the Report table's own "Legend" section (mirrors
/// `markdown::md_weighted_loc_notice`'s placement rationale) and for the
/// Weighted Change Breakdown section's own coefficients reference.
fn html_plain_lines(lines: &[String]) -> String {
    let mut out = String::new();
    for line in lines {
        out.push_str(&format!("<p>{}</p>\n", html_escape(line)));
    }
    out
}

/// Renders a flat list of lines as its own `<h4>` sub-section with one
/// `<li>` per line, instead of `html_plain_lines`'s flat `<p>` paragraphs
/// -- used for the Weighted Change Breakdown section's "How to read this
/// table" orientation (`weighted_loc_breakdown_orientation`), where each
/// line is one independent, scannable point rather than continuous prose.
fn html_bullet_section(heading: &str, lines: &[String]) -> String {
    let mut out = String::new();
    out.push_str(&format!("<h4>{}</h4>\n<ul>\n", html_escape(heading)));
    for line in lines {
        out.push_str(&format!("<li>{}</li>\n", html_escape(line)));
    }
    out.push_str("</ul>\n");
    out
}

pub(super) const HTML_HEAD: &str = r#"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>LOC Report</title>
<style>
  /* Theme palette -- every color elsewhere in this stylesheet is a
     var(--...) reference into this block so the dark override below is
     the only other place a color needs to change. Chart SVGs are the one
     deliberate exception (see `div.charts svg` below): they keep their
     original light rendering in both themes rather than being re-themed,
     since their internal text/axis colors are baked into the generated
     markup, not driven by CSS. */
  :root {
    --bg: #fff; --fg: #222; --heading: #1F4E79; --heading-sub: #44617E;
    --muted: #555; --border: #ccc; --border-soft: #D9E2EC; --link: #0563C1;
    --th-bg: #f0f0f0; --subtotal-bg: #DCE6F1; --total-bg: #B8CCE4;
    --grand-total-bg: #8EA9DB; --file-row-bg: #F2F2F2;
    --no-activity-fg: #B00000; --no-activity-bg: #FDECEA;
    --accent: #1F4E79; --accent-hover: #163A5C; --accent-fg: #fff;
    --card-bg: #fafafa; --card-hover-bg: #e8e8e8; --panel-bg: #fff;
    --panel-border: #999; --legend-border: #eee;
    /* Chart SVG palette -- kept separate from the generic --bg/--fg/
       --border/--muted above (rather than reusing them) so the light
       values here are pinned to the exact colors the un-classed SVG
       markup used to render with no CSS at all (plain black text,
       #e0e0e0 gridlines, #888 axis lines, #C00000 Pareto line) -- i.e.
       the light theme's charts are bit-for-bit unchanged. Only the dark
       row below is new. Bar/series fill colors (`CHART_COLORS` in
       charts_svg.rs) are deliberately NOT themed -- they mirror the XLSX
       charts' own colors exactly and already read fine against either
       background. */
    --chart-bg: #fff; --chart-text: #000; --chart-grid: #e0e0e0;
    --chart-axis: #888; --chart-pareto: #C00000;
  }
  /* Selected via `document.documentElement`'s `data-theme` attribute
     (set by the inline script just below, and toggled at runtime by
     `THEME_TOGGLE_SCRIPT`'s `#theme-toggle` button) rather than an
     `@media (prefers-color-scheme)` query, so a reader's explicit choice
     always wins over -- but still defaults to -- their OS preference. */
  :root[data-theme="dark"] {
    --bg: #15191e; --fg: #dcdfe3; --heading: #7EB6E8; --heading-sub: #9FC5E8;
    --muted: #aab1b8; --border: #3a4049; --border-soft: #2b313a; --link: #7FB8FF;
    --th-bg: #232933; --subtotal-bg: #243447; --total-bg: #2c4059;
    --grand-total-bg: #395670; --file-row-bg: #1d232b;
    --no-activity-fg: #ff8f8f; --no-activity-bg: #3a2222;
    --accent: #3f7cc9; --accent-hover: #5a94db; --accent-fg: #0b0e12;
    --card-bg: #1e2530; --card-hover-bg: #2a323f; --panel-bg: #1c222b;
    --panel-border: #454d58; --legend-border: #2b313a;
    --chart-bg: #1e2530; --chart-text: #e3e6ea; --chart-grid: #333c46;
    --chart-axis: #8d96a1; --chart-pareto: #ff6b6b;
  }
  /* System font stack -- looks native/modern on every platform without
     depending on a webfont (the report is a standalone offline file, so
     nothing can be fetched at view time). */
  body {
    font-family: -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
    background-color: var(--bg); color: var(--fg); line-height: 1.5;
    max-width: 1700px; margin: 0 auto; padding: 1.5em 2em 3em;
  }
  h1, h2, h3 { font-family: inherit; color: var(--heading); }
  h1 { font-size: 1.8em; margin: 0 0 0.6em; padding-bottom: 0.3em; border-bottom: 2px solid var(--heading); }
  /* Generous top margin gives each section room to breathe when the
     "Contents" nav jumps straight to it; bottom border echoes h1's so the
     whole heading hierarchy reads as one consistent style. */
  h2 { font-size: 1.3em; margin: 2em 0 0.6em; padding-bottom: 0.2em; border-bottom: 1px solid var(--border-soft); }
  h3 { font-size: 1.05em; color: var(--heading-sub); margin: 1.2em 0 0.5em; }
  /* One per coefficient "head" in the Coefficients reference -- see
     `render_coefficients_html`. Deliberately a step down from `h3` (no
     color/border of its own) since these are sub-headings within one
     collapsed section, not top-level navigation targets. */
  h4 { font-size: 0.95em; font-weight: bold; color: var(--muted); margin: 1em 0 0.3em; }
  table.coefficients { max-width: 900px; }
  table.coefficients td:nth-child(2) { text-align: right; white-space: normal; }
  table.coefficients td:last-child { white-space: normal; color: var(--muted); }
  /* Every "Column | Meaning" legend table (see `html_legend_section`): the
     Meaning column is prose, often much longer than the viewport is wide,
     so it wraps instead of forcing the whole table into the same
     horizontal-scroll treatment as the wide data tables above it. */
  table.legend { width: 100%; }
  table.legend td:last-child, table.legend th:last-child { white-space: normal; word-break: break-word; }
  /* `display: block` turns the <table> itself into the scroll container, so a
     table wider than the viewport scrolls horizontally in place instead of
     being clipped at the page edge -- no wrapper markup needed since
     thead/tbody/tr/td keep their table-* display values. Capping the height
     also lets the sticky `th` below stick within the table's own scroll box
     for tables long enough to scroll vertically too. */
  table { border-collapse: collapse; margin-bottom: 2em; display: block; overflow: auto; max-width: 100%; max-height: 70vh; border-radius: 4px; }
  th, td { border: 1px solid var(--border); padding: 4px 8px; text-align: left; white-space: nowrap; background-color: var(--bg); color: var(--fg); }
  th { font-weight: bold; background-color: var(--th-bg); position: sticky; top: 0; z-index: 1; }
  tr.subtotal td { font-weight: bold; background-color: var(--subtotal-bg); }
  tr.total td { font-weight: bold; background-color: var(--total-bg); }
  tr.grand-total td { font-weight: bold; background-color: var(--grand-total-bg); }
  tr.file-row td { background-color: var(--file-row-bg); }
  tr.module-no-activity td { color: var(--no-activity-fg); background-color: var(--no-activity-bg); }
  a.pr-link { color: var(--link); text-decoration: underline; }
  /* The optional collapsible sections' own wrapper -- a plain `<details>`
     reads as an unstyled, half-finished widget by default; this gives its
     toggle the same affordance (pointer cursor, hover feedback) as the
     rest of the document's interactive elements (nav/PR links). */
  details > summary { cursor: pointer; padding: 0.2em 0; }
  details > summary:hover { color: var(--heading); }
  details > summary::marker { color: var(--heading); }
  div.charts { display: flex; flex-wrap: wrap; gap: 1em; margin-bottom: 2em; }
  /* Charts are fluid SVGs (width="100%", height from viewBox aspect ratio --
     see charts_svg.rs). `flex: 1 1 420px` lets each one grow to share a wide
     row evenly (so a lone chart on a line fills the available width instead
     of sitting at a fixed 640px) while still shrinking below 420px on a
     narrow viewport; max-width keeps a chart from stretching illegibly huge
     when it is alone in a very wide row. The card background and every
     grid/axis/text/Pareto-line color inside the SVG are driven by the
     `--chart-*` variables above, so a chart repaints with the rest of the
     page on theme toggle; only the bar/series fill colors (`CHART_COLORS`
     in charts_svg.rs, matching the XLSX charts exactly) stay fixed in both
     themes -- see that file's own classes (`chart-grid`, `chart-axis`,
     `chart-pareto-*`, plain `text`) for how each piece maps to a
     `--chart-*` var. */
  div.charts svg { background-color: var(--chart-bg); border: 1px solid var(--border); border-radius: 4px; flex: 1 1 420px; max-width: 680px; }
  div.charts svg text { fill: var(--chart-text); }
  div.charts svg .chart-grid { stroke: var(--chart-grid); }
  div.charts svg .chart-axis { stroke: var(--chart-axis); }
  div.charts svg text.chart-bar-label { fill: #fff; }
  div.charts svg .chart-pareto-line { stroke: var(--chart-pareto); }
  div.charts svg .chart-pareto-marker { fill: var(--chart-pareto); }
  div.charts svg text.chart-pareto-label { fill: var(--chart-pareto); }
  /* Jump-to-section nav, built from the document's own `<h2>` headings --
     see `inject_heading_anchors`/`render_toc_html`. Boxed and inline-block
     so it reads as a small reference card under the title rather than a
     full-width banner. */
  nav.toc { display: inline-block; border: 1px solid var(--border); border-radius: 4px; padding: 0.6em 1.2em; margin-bottom: 1.5em; background-color: var(--card-bg); }
  nav.toc strong { display: block; margin-bottom: 0.3em; }
  nav.toc ul { margin: 0; padding-left: 1.2em; columns: 2; column-gap: 2em; }
  nav.toc a { color: var(--link); text-decoration: none; }
  nav.toc a:hover { text-decoration: underline; }
  h2[id], h1[id] { scroll-margin-top: 0.5em; }
  /* A fixed "Back to Contents" pill, always on-screen regardless of scroll
     position -- the nav above it only helps once; this is the control for
     every section after the first one. */
  a.back-to-contents {
    position: fixed; bottom: 1.2em; right: 1.2em; z-index: 5;
    background-color: var(--accent); color: var(--accent-fg); text-decoration: none;
    padding: 0.5em 1em; border-radius: 20px; font-size: 0.85em;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.3);
  }
  a.back-to-contents:hover { background-color: var(--accent-hover); }
  /* The dark/light switch -- same fixed-pill treatment as
     `a.back-to-contents` (so it reads as part of the same family of
     always-on-screen controls) but pinned to the opposite top corner,
     next to the title rather than competing with the bottom-right one.
     See `THEME_TOGGLE_SCRIPT` for its click wiring. */
  button.theme-toggle {
    position: fixed; top: 1.2em; right: 1.2em; z-index: 6;
    background-color: var(--accent); color: var(--accent-fg); border: none;
    cursor: pointer; padding: 0.5em 1em; border-radius: 20px; font-size: 0.85em;
    font-family: inherit; box-shadow: 0 1px 4px rgba(0, 0, 0, 0.3);
  }
  button.theme-toggle:hover { background-color: var(--accent-hover); }
  /* At-a-glance headline numbers, one card per metric -- see
     `render_kpi_stats_html`. Flex-wraps the same way `div.charts` does so
     the strip reflows instead of overflowing on a narrow viewport. */
  div.kpi-strip { display: flex; flex-wrap: wrap; gap: 1em; margin-bottom: 1.5em; }
  div.kpi-card { flex: 1 1 140px; border: 1px solid var(--border); border-radius: 4px; padding: 0.8em 1em; background-color: var(--card-bg); text-align: center; }
  div.kpi-card .kpi-value { font-size: 1.8em; font-weight: bold; color: var(--heading); }
  div.kpi-card .kpi-label { font-size: 0.85em; color: var(--muted); margin-top: 0.2em; }
  /* Sort/filter controls added to every `table.data-table` by
     `TABLE_CONTROLS_SCRIPT` -- see that constant for the behavior. The
     column label is clickable (sort toggle); the filter button sits in
     its own second header row so it doesn't fight the label for click
     area, mirroring the XLSX workbook's own autofiltered header row. */
  th .col-label { cursor: pointer; }
  th .col-label:hover { text-decoration: underline; }
  th .sort-arrow { font-size: 0.8em; }
  tr.filter-row th { font-weight: normal; background-color: var(--bg); padding: 2px 6px; }
  .filter-btn { cursor: pointer; border: 1px solid var(--border); background: var(--card-bg); border-radius: 3px; font-size: 0.75em; padding: 1px 6px; color: var(--muted); }
  .filter-btn:hover { background-color: var(--card-hover-bg); }
  .filter-btn.filter-active { background-color: var(--accent); color: var(--accent-fg); border-color: var(--accent); }
  /* Appended straight to `<body>` (not inside the `<th>`) and positioned
     with `position: fixed` from the button's own screen coordinates, so
     it floats free of the data table's own `overflow: auto` scroll box
     instead of being clipped by it. */
  .filter-panel { position: fixed; z-index: 10; background: var(--panel-bg); color: var(--fg); border: 1px solid var(--panel-border); border-radius: 4px; box-shadow: 0 2px 10px rgba(0, 0, 0, 0.3); padding: 0.6em; min-width: 180px; max-width: 280px; }
  .filter-panel input[type="text"] { width: 100%; box-sizing: border-box; margin-bottom: 0.4em; padding: 3px 5px; background-color: var(--bg); color: var(--fg); border: 1px solid var(--border); }
  .filter-panel .filter-controls { display: flex; justify-content: space-between; font-size: 0.8em; margin-bottom: 0.4em; }
  .filter-panel .filter-controls a { color: var(--link); text-decoration: none; cursor: pointer; }
  .filter-panel .filter-controls a:hover { text-decoration: underline; }
  .filter-panel .filter-list { max-height: 220px; overflow-y: auto; margin-bottom: 0.4em; border-top: 1px solid var(--legend-border); border-bottom: 1px solid var(--legend-border); padding: 0.3em 0; }
  .filter-panel .filter-list label { display: block; font-weight: normal; white-space: nowrap; padding: 2px 0; font-size: 0.9em; }
  .filter-panel .filter-actions { display: flex; justify-content: flex-end; gap: 0.4em; }
  .filter-panel .filter-actions button { font-size: 0.8em; padding: 3px 10px; cursor: pointer; }
  @media print {
    .filter-btn, tr.filter-row { display: none; }
    @page { size: A4 landscape; margin: 12mm; }
    table { display: table; max-height: none; overflow: visible; font-size: 8px; }
    th, td { padding: 2px 4px; position: static; }
    div.charts svg { max-width: 48%; flex: 1 1 48%; }
    /* Anchors/links are meaningless on paper; the nav just wastes a
       printed page's worth of space. */
    nav.toc { display: none; }
    a.back-to-contents { display: none; }
    button.theme-toggle { display: none; }
    div.kpi-card { padding: 0.4em 0.6em; }
    div.kpi-card .kpi-value { font-size: 1.3em; }
    body { padding: 0; max-width: none; }
    h2 { margin-top: 1em; }
    /* Printed output is always plain black-on-white regardless of the
       on-screen theme a reader happened to leave active. */
    :root[data-theme="dark"] {
      --bg: #fff; --fg: #222; --heading: #1F4E79; --heading-sub: #44617E;
      --muted: #555; --border: #ccc; --border-soft: #D9E2EC; --link: #0563C1;
      --th-bg: #f0f0f0; --subtotal-bg: #DCE6F1; --total-bg: #B8CCE4;
      --grand-total-bg: #8EA9DB; --file-row-bg: #F2F2F2;
      --no-activity-fg: #B00000; --no-activity-bg: #FDECEA;
      --card-bg: #fafafa; --panel-bg: #fff; --panel-border: #999; --legend-border: #eee;
      --chart-bg: #fff; --chart-text: #000; --chart-grid: #e0e0e0;
      --chart-axis: #888; --chart-pareto: #C00000;
    }
  }
</style>
<script>
  // Applied synchronously here (before <body> parses/paints) so a repeat
  // visit with a saved preference never flashes the wrong theme for a
  // frame -- `THEME_TOGGLE_SCRIPT`'s button only has to handle the click,
  // not this initial choice. A first-ever visit (nothing in localStorage
  // yet) falls back to the OS/browser's own light-vs-dark preference.
  (function () {
    try {
      var saved = localStorage.getItem('bb_loc_report_theme');
      var theme = saved || ((window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) ? 'dark' : 'light');
      document.documentElement.setAttribute('data-theme', theme);
    } catch (e) {}
  })();
</script>
</head>
"#;

/// Click-to-sort column headers plus per-column value-checklist filters
/// (like Excel's autofilter -- see the XLSX workbook's own autofiltered
/// sheets) for every `table.data-table` in the document -- the Delivered
/// Summary, optional Module Summary, optional LOC Velocity, High-Churn
/// Files, Weighted Change Breakdown (both state tables), Detailed LOC
/// Report, and Open/WIP PRs tables all carry that class (see each
/// `render_*_html` function's `<table class="data-table">` open tag);
/// the small reference-only `table.legend`/`table.coefficients` tables
/// deliberately don't, since sorting/filtering a two-column glossary
/// buys nothing. Pure vanilla JS, no dependencies, since the report is a
/// standalone offline file (same constraint `HTML_HEAD`'s doc comment
/// notes for fonts).
///
/// Sorting: clicking a column's label toggles ascending/descending for
/// that column and moves `<tr>` elements within `<tbody>` accordingly
/// (numeric compare when every visible cell in the column parses as a
/// number, else locale-aware text compare); clicking a different column
/// resets the indicator arrow on the previous one. Row-type styling
/// (subtotal/total/grand-total/etc.) travels with its `<tr>`, so a sort
/// can interleave a summary row among its data rows -- the same
/// limitation Excel's own per-column sort has on a sheet mixing detail
/// and subtotal rows (e.g. the Weighted Change Breakdown/LOC Report
/// sheets), not a regression specific to this HTML renderer.
///
/// Filtering: each column gets its own `.filter-btn` opening a
/// `.filter-panel` checklist of every distinct value currently in that
/// column (with a search box to narrow a long list), "Select all"/
/// "Clear" shortcuts, and Apply/Cancel -- a row is hidden the moment any
/// column's active filter excludes its value, filters across columns
/// compose with AND, same semantics as stacking multiple Excel
/// autofilter dropdowns. The panel is appended to `<body>` and
/// `position: fixed` from the button's own screen coordinates (not
/// nested inside the scrolling `<table>`) so it is never clipped by the
/// table's own `overflow: auto` scroll box.
///
/// GRAND TOTAL recompute: every time a filter is applied, each table's own
/// GRAND TOTAL row (see `recomputeGrandTotals`) is recalculated from only
/// the rows the filter currently leaves visible, so e.g. filtering
/// Delivered Summary down to one user updates that row to that user's own
/// figures rather than staying frozen at the whole-report total. The
/// GRAND TOTAL row itself is exempt from being hidden by a filter, so
/// there's always somewhere visible for that recomputed number to land.
/// Subtotal/Total rows (Detailed LOC Report/Open-WIP PRs' per-user rollups)
/// are left as originally rendered and can still be hidden like any other
/// row -- only the final GRAND TOTAL is a live, filter-aware number.
pub(super) const TABLE_CONTROLS_SCRIPT: &str = r#"<script>
(function () {
  function cellText(td) {
    return td ? (td.textContent || '').trim() : '';
  }

  function parseNumeric(s) {
    if (s === '') return NaN;
    var t = s.replace(/[,%]/g, '').trim();
    if (t === '' || t === '-') return NaN;
    return Number(t);
  }

  function closePanel(panel) {
    if (panel && panel.parentNode) panel.parentNode.removeChild(panel);
  }

  // A "summary" row (subtotal/total/grand-total/file-row) is itself an
  // already-aggregated rollup of other visible rows, so it must never be
  // counted a second time when a GRAND TOTAL recomputes from "currently
  // visible rows" -- see `row_style_class`/`module_row_style_class` for
  // where each of these classes comes from.
  function isSummaryRow(row) {
    return /(^|\s)(subtotal|total|grand-total|file-row)(\s|$)/.test(row.className || '');
  }

  function isGrandTotalRow(row) {
    return /(^|\s)grand-total(\s|$)/.test(row.className || '');
  }

  // Recomputes every GRAND TOTAL row's `data-agg`-marked cells (see
  // `th_tag`) from the data currently visible in `tbody` -- i.e. every row
  // that isn't itself a GRAND TOTAL/Total/Subtotal/file-row, and isn't
  // hidden by an active filter. A table with no GRAND TOTAL row at all is
  // a no-op. Three `data-agg` grammars: "sum"/"sum2" (plain numeric sum,
  // "sum2" formats to 2 decimals), an "avg:N:D" column (= sum(col N) /
  // sum(col D), its own two source columns), and "ratio" (= sum(data-num)
  // / sum(data-den) * 100 read off each leaf row's own cell attributes,
  // for a derived percentage whose true denominator isn't itself a
  // displayed column).
  function recomputeGrandTotals(table) {
    var thead = table.tHead;
    var tbody = table.tBodies[0];
    if (!thead || !tbody || !thead.rows.length) return;
    var headerRow = thead.rows[0];
    var allRows = Array.prototype.slice.call(tbody.rows);
    var grandRows = allRows.filter(isGrandTotalRow);
    if (!grandRows.length) return;
    var leafRows = allRows.filter(function (r) {
      return !isSummaryRow(r) && r.style.display !== 'none';
    });

    Array.prototype.forEach.call(headerRow.cells, function (th, col) {
      var agg = th.getAttribute('data-agg');
      if (!agg) return;
      var result;
      if (agg === 'sum' || agg === 'sum2') {
        var total = 0;
        leafRows.forEach(function (r) {
          var n = parseNumeric(cellText(r.cells[col]));
          if (!isNaN(n)) total += n;
        });
        result = agg === 'sum2' ? total.toFixed(2) : String(total);
      } else if (agg === 'ratio') {
        var num = 0, den = 0;
        leafRows.forEach(function (r) {
          var cell = r.cells[col];
          if (!cell) return;
          var n = parseFloat(cell.getAttribute('data-num'));
          var d = parseFloat(cell.getAttribute('data-den'));
          if (!isNaN(n)) num += n;
          if (!isNaN(d)) den += d;
        });
        result = (den > 0 ? num / den * 100 : 0).toFixed(2) + '%';
      } else if (agg.indexOf('avg:') === 0) {
        var parts = agg.split(':');
        var numCol = parseInt(parts[1], 10);
        var denCol = parseInt(parts[2], 10);
        var numTotal = 0, denTotal = 0;
        leafRows.forEach(function (r) {
          var n = parseNumeric(cellText(r.cells[numCol]));
          var d = parseNumeric(cellText(r.cells[denCol]));
          if (!isNaN(n)) numTotal += n;
          if (!isNaN(d)) denTotal += d;
        });
        result = (denTotal > 0 ? numTotal / denTotal : 0).toFixed(2);
      } else {
        return;
      }
      grandRows.forEach(function (gr) {
        if (gr.cells[col]) gr.cells[col].textContent = result;
      });
    });
  }

  function enhanceTable(table) {
    var thead = table.tHead;
    var tbody = table.tBodies[0];
    if (!thead || !tbody || !thead.rows.length) return;
    var headerRow = thead.rows[0];
    var ncols = headerRow.cells.length;
    var filters = new Array(ncols).fill(null); // null = no active filter (all values pass)
    var sortState = { col: -1, ascending: true };
    var activePanel = null;
    var activeBtn = null;

    function bodyRows() {
      return Array.prototype.slice.call(tbody.rows);
    }

    function applyFilters() {
      bodyRows().forEach(function (row) {
        // A GRAND TOTAL row is always shown, even when its own cells
        // wouldn't otherwise pass the active filters (e.g. its blank "PR
        // State" cell against a filter that excludes blanks) -- it's the
        // one row whose whole point is to reflect "the rows the filter
        // selected", so recomputeGrandTotals needs somewhere visible to
        // write that number.
        if (isGrandTotalRow(row)) {
          row.style.display = '';
          return;
        }
        var visible = true;
        for (var c = 0; c < ncols; c++) {
          if (filters[c] !== null && !filters[c].has(cellText(row.cells[c]))) {
            visible = false;
            break;
          }
        }
        row.style.display = visible ? '' : 'none';
      });
      recomputeGrandTotals(table);
    }

    function sortByColumn(col, ascending) {
      var rows = bodyRows();
      var numeric = rows.every(function (r) {
        var t = cellText(r.cells[col]);
        return t === '' || !isNaN(parseNumeric(t));
      });
      rows.sort(function (a, b) {
        var ta = cellText(a.cells[col]);
        var tb = cellText(b.cells[col]);
        var cmp;
        if (numeric) {
          var na = parseNumeric(ta);
          var nb = parseNumeric(tb);
          if (isNaN(na)) na = -Infinity;
          if (isNaN(nb)) nb = -Infinity;
          cmp = na - nb;
        } else {
          cmp = ta.localeCompare(tb, undefined, { numeric: true, sensitivity: 'base' });
        }
        return ascending ? cmp : -cmp;
      });
      rows.forEach(function (r) {
        tbody.appendChild(r);
      });
    }

    function closeActivePanel() {
      if (activePanel) {
        closePanel(activePanel);
        activePanel = null;
      }
      if (activeBtn) {
        activeBtn.setAttribute('aria-expanded', 'false');
        activeBtn = null;
      }
    }

    function openFilterPanel(col, btn) {
      if (activeBtn === btn) {
        closeActivePanel();
        return;
      }
      closeActivePanel();

      var values = {};
      bodyRows().forEach(function (row) {
        values[cellText(row.cells[col])] = true;
      });
      var uniq = Object.keys(values).sort(function (a, b) {
        return a.localeCompare(b, undefined, { numeric: true, sensitivity: 'base' });
      });
      var current = filters[col];

      var panel = document.createElement('div');
      panel.className = 'filter-panel';

      var search = document.createElement('input');
      search.type = 'text';
      search.placeholder = 'Search values...';
      panel.appendChild(search);

      var controls = document.createElement('div');
      controls.className = 'filter-controls';
      var selectAll = document.createElement('a');
      selectAll.textContent = 'Select all';
      var clearAll = document.createElement('a');
      clearAll.textContent = 'Clear';
      controls.appendChild(selectAll);
      controls.appendChild(clearAll);
      panel.appendChild(controls);

      var list = document.createElement('div');
      list.className = 'filter-list';
      panel.appendChild(list);

      var entries = uniq.map(function (v) {
        var label = document.createElement('label');
        var cb = document.createElement('input');
        cb.type = 'checkbox';
        cb.checked = current === null || current.has(v);
        label.appendChild(cb);
        label.appendChild(document.createTextNode(' ' + (v === '' ? '(blank)' : v)));
        list.appendChild(label);
        return { cb: cb, value: v, label: label };
      });

      search.addEventListener('input', function () {
        var q = search.value.toLowerCase();
        entries.forEach(function (e) {
          e.label.style.display = e.value.toLowerCase().indexOf(q) === -1 ? 'none' : '';
        });
      });
      selectAll.addEventListener('click', function (ev) {
        ev.preventDefault();
        entries.forEach(function (e) {
          if (e.label.style.display !== 'none') e.cb.checked = true;
        });
      });
      clearAll.addEventListener('click', function (ev) {
        ev.preventDefault();
        entries.forEach(function (e) {
          if (e.label.style.display !== 'none') e.cb.checked = false;
        });
      });

      var actions = document.createElement('div');
      actions.className = 'filter-actions';
      var apply = document.createElement('button');
      apply.type = 'button';
      apply.textContent = 'Apply';
      var cancel = document.createElement('button');
      cancel.type = 'button';
      cancel.textContent = 'Cancel';
      actions.appendChild(cancel);
      actions.appendChild(apply);
      panel.appendChild(actions);

      apply.addEventListener('click', function () {
        var checked = entries.filter(function (e) { return e.cb.checked; }).map(function (e) { return e.value; });
        filters[col] = checked.length === uniq.length ? null : new Set(checked);
        btn.classList.toggle('filter-active', filters[col] !== null);
        applyFilters();
        closeActivePanel();
      });
      cancel.addEventListener('click', function () {
        closeActivePanel();
      });

      document.body.appendChild(panel);
      var btnRect = btn.getBoundingClientRect();
      var panelRect = panel.getBoundingClientRect();
      var left = btnRect.left;
      if (left + panelRect.width > window.innerWidth - 8) {
        left = Math.max(8, window.innerWidth - panelRect.width - 8);
      }
      var top = btnRect.bottom + 4;
      if (top + panelRect.height > window.innerHeight - 8) {
        top = Math.max(8, btnRect.top - panelRect.height - 4);
      }
      panel.style.left = left + 'px';
      panel.style.top = top + 'px';
      btn.setAttribute('aria-expanded', 'true');
      activePanel = panel;
      activeBtn = btn;
    }

    var filterRow = document.createElement('tr');
    filterRow.className = 'filter-row';

    Array.prototype.forEach.call(headerRow.cells, function (th, col) {
      var label = document.createElement('span');
      label.className = 'col-label';
      label.textContent = th.textContent;
      var arrow = document.createElement('span');
      arrow.className = 'sort-arrow';
      th.textContent = '';
      th.appendChild(label);
      th.appendChild(arrow);
      label.addEventListener('click', function () {
        var ascending = sortState.col === col ? !sortState.ascending : true;
        sortState = { col: col, ascending: ascending };
        sortByColumn(col, ascending);
        Array.prototype.forEach.call(headerRow.cells, function (c) {
          var a = c.querySelector('.sort-arrow');
          if (a) a.textContent = '';
        });
        arrow.textContent = ascending ? ' \u25B2' : ' \u25BC';
      });

      var filterCell = document.createElement('th');
      var btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'filter-btn';
      btn.textContent = '\u25BC Filter';
      btn.setAttribute('aria-expanded', 'false');
      btn.addEventListener('click', function (ev) {
        ev.stopPropagation();
        openFilterPanel(col, btn);
      });
      filterCell.appendChild(btn);
      filterRow.appendChild(filterCell);
    });

    thead.appendChild(filterRow);

    document.addEventListener('click', function (ev) {
      if (activePanel && !activePanel.contains(ev.target)) {
        closeActivePanel();
      }
    });
    window.addEventListener('scroll', function () {
      if (activePanel) closeActivePanel();
    }, true);
  }

  Array.prototype.forEach.call(document.querySelectorAll('table.data-table'), enhanceTable);
})();
</script>
"#;

/// Dark/light theme switch. The button itself (`#theme-toggle`) is
/// static markup emitted by `render_html` right after `<h1>`; the actual
/// `data-theme` attribute on `<html>` -- the thing every `var(--...)` in
/// `HTML_HEAD`'s stylesheet reads -- is already set by a separate,
/// synchronous script inside `<head>` (see `HTML_HEAD`'s own trailing
/// `<script>`) before this one ever runs, specifically so a repeat visit
/// with a saved preference never flashes the wrong theme first. This
/// script only has to: (1) sync the button's own label/icon to whatever
/// theme is already active on load, and (2) flip both the attribute and
/// the button on click, persisting the choice to `localStorage` under
/// the same key the head script reads.
pub(super) const THEME_TOGGLE_SCRIPT: &str = r#"<script>
(function () {
  var KEY = 'bb_loc_report_theme';
  var btn = document.getElementById('theme-toggle');
  if (!btn) return;

  function label(theme) {
    return theme === 'dark' ? '\u2600 Light mode' : '\u{1F319} Dark mode';
  }

  function apply(theme) {
    document.documentElement.setAttribute('data-theme', theme);
    btn.textContent = label(theme);
    btn.setAttribute('aria-pressed', theme === 'dark' ? 'true' : 'false');
  }

  apply(document.documentElement.getAttribute('data-theme') || 'light');

  btn.addEventListener('click', function () {
    var next = document.documentElement.getAttribute('data-theme') === 'dark' ? 'light' : 'dark';
    try { localStorage.setItem(KEY, next); } catch (e) {}
    apply(next);
  });
})();
</script>
"#;

/// Turns a heading's text into a URL-fragment-safe anchor id: lowercase
/// alphanumerics with runs of anything else collapsed to a single `-`
/// (e.g. "Delivered (Merged) Summary" -> "delivered-merged-summary").
fn slugify(text: &str) -> String {
    let mut slug = String::with_capacity(text.len());
    let mut prev_dash = false;
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    slug
}

/// Gives every `<h2>` heading in `body` a unique `id` (covering both the
/// plain `<h2>Text</h2>` sections and the `<h2 style="display:inline">`
/// ones nested in a collapsible High-Churn Files/Weighted Change
/// Breakdown `<details><summary>`) and returns `(body_with_ids,
/// toc_entries)`, where `toc_entries` is `(id, heading_text)` in document
/// order -- the raw material for `render_toc_html`. Section headings are
/// all static strings generated by this module, so id collisions aren't
/// expected in practice, but a numeric suffix disambiguates a duplicate
/// anyway rather than silently producing two identical anchors.
fn inject_heading_anchors(body: &str) -> (String, Vec<(String, String)>) {
    let mut out = String::with_capacity(body.len() + 256);
    let mut toc = Vec::new();
    let mut used_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut pos = 0usize;
    while let Some(start_rel) = body[pos..].find("<h2") {
        let tag_start = pos + start_rel;
        let after_marker = tag_start + "<h2".len();
        let is_heading_tag = matches!(body.as_bytes().get(after_marker), Some(b' ' | b'>'));
        if !is_heading_tag {
            // Not actually an `<h2...>` boundary (can't happen with our own
            // markup today, but don't infinite-loop or panic if it ever did).
            out.push_str(&body[pos..after_marker]);
            pos = after_marker;
            continue;
        }
        let Some(gt_rel) = body[tag_start..].find('>') else {
            break;
        };
        let open_tag_end = tag_start + gt_rel + 1;
        let Some(close_rel) = body[open_tag_end..].find("</h2>") else {
            break;
        };
        let close_start = open_tag_end + close_rel;
        let text = &body[open_tag_end..close_start];

        let base_id = {
            let s = slugify(text);
            if s.is_empty() { "section".to_string() } else { s }
        };
        let mut unique_id = base_id.clone();
        let mut n = 2;
        while used_ids.contains(&unique_id) {
            unique_id = format!("{base_id}-{n}");
            n += 1;
        }
        used_ids.insert(unique_id.clone());

        out.push_str(&body[pos..open_tag_end - 1]);
        out.push_str(&format!(" id=\"{unique_id}\">"));
        toc.push((unique_id, text.to_string()));
        pos = open_tag_end;
    }
    out.push_str(&body[pos..]);
    (out, toc)
}

/// Renders the "Contents" jump nav from the `(id, heading_text)` pairs
/// `inject_heading_anchors` collected. A report with zero or one section
/// has nothing worth jumping between, so it renders nothing.
fn render_toc_html(toc: &[(String, String)]) -> String {
    if toc.len() < 2 {
        return String::new();
    }
    let mut out = String::new();
    out.push_str("<nav class=\"toc\" id=\"contents\"><strong>Contents</strong><ul>\n");
    for (id, text) in toc {
        out.push_str(&format!(
            "<li><a href=\"#{id}\">{}</a></li>\n",
            html_escape(text)
        ));
    }
    out.push_str("</ul></nav>\n");
    // A fixed-position control so a reader scrolled deep into any section
    // can jump back to "Contents" without scrolling all the way up by
    // hand -- see `a.back-to-contents` in `HTML_HEAD`. Gated on the same
    // ">=2 sections" condition as the nav itself: with nothing to jump
    // between, there's nothing for this control to jump back to either.
    out.push_str("<a class=\"back-to-contents\" href=\"#contents\">&#8593; Back to Contents</a>\n");
    out
}

/// Renders the headline-numbers card strip shown right under the title:
/// contributor count plus the same merged/closed PR and delivered-LOC
/// totals as the Delivered (Merged) Summary table's own GRAND TOTAL row
/// (see `delivered_summary_rows`), so a reader gets the whole report's
/// shape before scrolling to any one section. Renders nothing when there
/// are no contributors (only the GRAND TOTAL entry, or no rows at all) --
/// same "nothing meaningful to show" gate as `render_delivered_charts_html`.
fn render_kpi_stats_html(rows: &[Row]) -> String {
    let summary = delivered_summary_rows(rows);
    if summary.len() < 2 {
        return String::new();
    }
    let grand = &summary[summary.len() - 1];
    let contributors = summary.len() - 1;
    let (_, prs, added, removed, net, _total_change, _avg_per_pr, closed, ..) = grand;

    let cards: [(&str, String); 6] = [
        ("Contributors", contributors.to_string()),
        ("Delivered PRs", prs.to_string()),
        ("Lines Added", added.to_string()),
        ("Lines Removed", removed.to_string()),
        ("Net Change", net.to_string()),
        ("Closed PRs", closed.to_string()),
    ];

    let mut out = String::new();
    out.push_str("<div class=\"kpi-strip\">\n");
    for (label, value) in cards {
        out.push_str(&format!(
            "<div class=\"kpi-card\"><div class=\"kpi-value\">{}</div><div class=\"kpi-label\">{}</div></div>\n",
            html_escape(&value),
            html_escape(label)
        ));
    }
    out.push_str("</div>\n");
    out
}

/// The same seven charts as the XLSX Delivered sheet (see
/// `write_delivered_charts`), rendered as inline SVG instead of XLSX
/// native charts: added-vs-removed volume, merged-vs-closed PR split,
/// each user's share of total delivered effort (as a Pareto chart: bars
/// sorted descending by share + a cumulative-% line closing at 100%), a
/// new-vs-modified breakdown, and each user's share of total effort
/// (merged + closed combined, also a Pareto chart). All exclude the
/// GRAND TOTAL row, same as XLSX, so per-user bars aren't dwarfed by the
/// sum of everyone. Also folds in the "Opened vs Merged PRs by Month"
/// chart (see `monthly_trend_rows`) as an eighth tile in the same
/// `<div class="charts">`, rather than a separate "Monthly Trends"
/// section with its own "Charts" heading -- one chart gallery, not two.
/// Rendered right after the Delivered (Merged) Summary table/legend, in
/// its own collapsible section (see `render_html`); the LOC Velocity
/// charts are a separate gallery following the LOC Velocity table instead
/// (see `render_velocity_charts_html`), not folded in here. Each half
/// (delivered users vs. monthly trend) renders independently of the
/// other being present, and the whole function returns empty only when
/// neither has anything to draw.
fn render_delivered_charts_html(rows: &[Row]) -> String {
    let summary = delivered_summary_rows(rows);
    // Only the GRAND TOTAL row exists (no users) -- nothing to chart.
    let user_rows: &[_] = if summary.len() > 1 {
        &summary[..summary.len() - 1]
    } else {
        &[]
    };
    let trend_rows = monthly_trend_rows(rows);
    let month_rows: Vec<&(String, u64, u64)> =
        trend_rows.iter().filter(|(m, _, _)| m != "TOTAL").collect();

    if user_rows.is_empty() && month_rows.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    out.push_str("<h3>Charts</h3>\n<div class=\"charts\">\n");

    if !user_rows.is_empty() {
        let categories: Vec<String> = user_rows.iter().map(|r| r.0.clone()).collect();

        out.push_str(&svg_bar_chart(
            "Delivered Lines Added vs Removed by User",
            &categories,
            &[
                (
                    "Delivered Lines Added",
                    user_rows.iter().map(|r| r.2 as f64).collect(),
                ),
                (
                    "Delivered Lines Removed",
                    user_rows.iter().map(|r| r.3 as f64).collect(),
                ),
            ],
            false,
            "Lines of Code",
            0,
        ));

        out.push_str(&svg_bar_chart(
            "Merged vs Closed PRs by User",
            &categories,
            &[
                (
                    "Delivered (Merged) PRs",
                    user_rows.iter().map(|r| r.1 as f64).collect(),
                ),
                ("Closed PRs", user_rows.iter().map(|r| r.7 as f64).collect()),
            ],
            false,
            "PR Count",
            0,
        ));

        {
            let (sorted_cats, sorted_vals, cumulative) = pareto_sort_and_accumulate(
                &categories,
                &user_rows.iter().map(|r| r.5 as f64).collect::<Vec<_>>(),
            );
            out.push_str(&svg_pareto_chart(
                "Share of Total Delivered Effort by User",
                &sorted_cats,
                &sorted_vals,
                &cumulative,
                "Lines of Code",
                0,
            ));
        }

        out.push_str(&svg_bar_chart(
            "New vs Modified Lines Added by User",
            &categories,
            &[
                (
                    "New Lines Added",
                    user_rows.iter().map(|r| r.8 as f64).collect(),
                ),
                (
                    "Modified Lines Added",
                    user_rows.iter().map(|r| r.9 as f64).collect(),
                ),
            ],
            true,
            "Lines of Code",
            0,
        ));

        out.push_str(&svg_bar_chart(
            "Average Delivered Lines per PR by User",
            &categories,
            &[(
                "Avg Delivered Lines/PR",
                user_rows.iter().map(|r| r.6).collect(),
            )],
            false,
            "Lines per PR",
            1,
        ));

        out.push_str(&svg_bar_chart(
            "Test vs Production Lines Added by User",
            &categories,
            &[
                (
                    "Test Lines Added",
                    user_rows.iter().map(|r| r.10 as f64).collect(),
                ),
                (
                    "Production Lines Added",
                    user_rows.iter().map(|r| r.11 as f64).collect(),
                ),
            ],
            true,
            "Lines of Code",
            0,
        ));

        {
            let (sorted_cats, sorted_vals, cumulative) = pareto_sort_and_accumulate(
                &categories,
                &user_rows.iter().map(|r| r.12 as f64).collect::<Vec<_>>(),
            );
            out.push_str(&svg_pareto_chart(
                "Share of Total Effort (Merged + Closed) by User",
                &sorted_cats,
                &sorted_vals,
                &cumulative,
                "Lines of Code",
                0,
            ));
        }
    }

    if !month_rows.is_empty() {
        let categories: Vec<String> = month_rows.iter().map(|(m, _, _)| m.clone()).collect();
        out.push_str(&svg_bar_chart(
            "Opened vs Merged PRs by Month",
            &categories,
            &[
                (
                    "Opened PRs",
                    month_rows.iter().map(|(_, o, _)| *o as f64).collect(),
                ),
                (
                    "Merged PRs",
                    month_rows.iter().map(|(_, _, m)| *m as f64).collect(),
                ),
            ],
            false,
            "PR Count",
            0,
        ));
    }

    out.push_str("</div>\n");
    out
}

/// The LOC Velocity section's own chart gallery (see `render_loc_velocity_html`,
/// CLI `--bucket`): one small pair of charts per user, instead of one
/// combined chart carrying 2 series per user (Opened+Merged, or
/// Added+Removed) all at once -- with more than a couple of users that
/// put 2*N series in a single legend and 2*N bars in every bucket's
/// group, which became unreadable well before N reached the 6 users a
/// typical report covers. Each small-multiple chart always has exactly
/// two series, so it stays legible regardless of team size; the
/// responsive `div.charts` flex layout (see the HTML head's CSS) packs
/// several per row on a wide screen and stacks them on a narrow one.
/// Same "needs at least two buckets for a meaningful trend" gate as the
/// XLSX LOC Velocity charts (see `write_loc_velocity_charts`); empty when
/// that gate fails, same as every other chart gallery here.
fn render_velocity_charts_html(rows: &[Row]) -> String {
    let (velocity_buckets, velocity_users, velocity_cells) = loc_velocity_pivot(rows);
    if velocity_buckets.len() < 2 || velocity_users.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    out.push_str("<h3>Charts</h3>\n<div class=\"charts\">\n");

    let categories: Vec<String> = velocity_buckets.iter().map(|b| b.to_string()).collect();
    let cell = |bucket: &str, user: &str| velocity_cells.get(&(bucket, user)).copied();

    for user in &velocity_users {
        let opened: Vec<f64> = velocity_buckets
            .iter()
            .map(|b| cell(b, user).and_then(|r| r.bucket_prs_opened).unwrap_or(0) as f64)
            .collect();
        let merged: Vec<f64> = velocity_buckets
            .iter()
            .map(|b| cell(b, user).and_then(|r| r.bucket_prs_merged).unwrap_or(0) as f64)
            .collect();
        let added: Vec<f64> = velocity_buckets
            .iter()
            .map(|b| cell(b, user).and_then(|r| r.bucket_lines_added).unwrap_or(0) as f64)
            .collect();
        let removed: Vec<f64> = velocity_buckets
            .iter()
            .map(|b| cell(b, user).and_then(|r| r.bucket_lines_removed).unwrap_or(0) as f64)
            .collect();

        out.push_str(&svg_bar_chart(
            &format!("PRs Opened & Merged by User per Bucket - {user}"),
            &categories,
            &[("Opened", opened), ("Merged", merged)],
            false,
            "PR Count",
            0,
        ));
        out.push_str(&svg_bar_chart(
            &format!("Lines Added vs Removed by User per Bucket - {user}"),
            &categories,
            &[("Added", added), ("Removed", removed)],
            false,
            "Lines of Code",
            0,
        ));
    }

    out.push_str("</div>\n");
    out
}

/// Recovers the bucket/user pivot axes from `LocVelocity` rows -- same
/// technique as `table.rs`'s `push_loc_velocity_section` and
/// `xlsx/mod.rs`'s `write_loc_velocity_sheet`: rows are bucket-major then
/// user-major (see `loc_velocity_stats::build_loc_velocity_rows`), so a
/// consecutive dedup recovers the chronological bucket axis and the
/// first bucket's slice recovers the user axis, without re-sorting
/// either.
fn loc_velocity_pivot(rows: &[Row]) -> (Vec<&str>, Vec<&str>, std::collections::HashMap<(&str, &str), &Row>) {
    let velocity_rows: Vec<&Row> = rows
        .iter()
        .filter(|r| matches!(r.row_type, RowType::LocVelocity))
        .collect();

    let mut buckets: Vec<&str> = Vec::new();
    for r in &velocity_rows {
        if buckets.last().copied() != r.bucket.as_deref() {
            if let Some(b) = r.bucket.as_deref() {
                buckets.push(b);
            }
        }
    }
    let users: Vec<&str> = match velocity_rows.first() {
        Some(first) => velocity_rows
            .iter()
            .take_while(|r| r.bucket == first.bucket)
            .map(|r| r.user.as_str())
            .collect(),
        None => Vec::new(),
    };
    let cells: std::collections::HashMap<(&str, &str), &Row> = velocity_rows
        .iter()
        .filter_map(|r| r.bucket.as_deref().map(|b| ((b, r.user.as_str()), *r)))
        .collect();

    (buckets, users, cells)
}

/// Renders the optional "LOC Velocity by User" section as its own
/// collapsible `<details>`/table/legend (open by default, same as every
/// other primary section -- see `render_html`), mirroring the XLSX
/// workbook's dedicated "LOC Velocity" sheet (same pivot shape: one row
/// per user, a "PRs Opened / PRs Merged / Added / Removed" column group
/// per bucket) -- only added when at least one `LocVelocity` row is
/// present (i.e. `--bucket` was used). Placed right after Module Summary
/// and ahead of Detailed LOC Report, same sheet-order precedent as XLSX
/// (`write_loc_velocity_sheet` is written right after
/// `write_module_summary_sheet` and before the "LOC Report" sheet). With
/// `charts: true`, its own chart gallery (see `render_velocity_charts_html`)
/// follows the legend, directly under the table it illustrates.
fn render_loc_velocity_html(rows: &[Row], charts: bool) -> String {
    let (buckets, users, cells) = loc_velocity_pivot(rows);
    if buckets.is_empty() || users.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    out.push_str("<details open>\n<summary><h2 style=\"display:inline\">LOC Velocity by User</h2></summary>\n<table class=\"data-table\">\n<thead><tr><th>User</th>");
    for b in &buckets {
        out.push_str(&format!(
            "<th>{b} PRs Opened</th><th>{b} PRs Merged</th><th>{b} Added</th><th>{b} Removed</th>",
            b = html_escape(b)
        ));
    }
    out.push_str("</tr></thead>\n<tbody>\n");
    for user in &users {
        out.push_str(&format!("<tr><td>{}</td>", html_escape(user)));
        for b in &buckets {
            let (opened, merged, added, removed) = cells
                .get(&(*b, *user))
                .map(|r| {
                    (
                        r.bucket_prs_opened.unwrap_or(0),
                        r.bucket_prs_merged.unwrap_or(0),
                        r.bucket_lines_added.unwrap_or(0),
                        r.bucket_lines_removed.unwrap_or(0),
                    )
                })
                .unwrap_or((0, 0, 0, 0));
            out.push_str(&format!(
                "<td>{opened}</td><td>{merged}</td><td>{added}</td><td>{removed}</td>"
            ));
        }
        out.push_str("</tr>\n");
    }
    out.push_str("</tbody>\n</table>\n");
    out.push_str(&html_legend_section(&loc_velocity_legend_columns()));
    if charts {
        out.push_str(&render_velocity_charts_html(rows));
    }
    out.push_str("</details>\n");
    out
}

/// Renders the optional "High-Churn Files" section (`--file-churn`, see
/// `churn_stats::build_churn_file_rows`): one ranked row per changed file
/// across every matched merged+closed PR, sorted descending by churn
/// percentage, with no threshold/top-N cap. Wrapped in a `<details>`
/// element that's collapsed by default (no `open` attribute) -- per the
/// user's explicit ask for "collapsible controls so the user won't be
/// overwhelmed" -- so the file list stays out of the way until expanded.
fn render_churn_html(rows: &[Row]) -> String {
    let churn_rows: Vec<&Row> = rows
        .iter()
        .filter(|r| matches!(r.row_type, RowType::ChurnFile))
        .collect();
    if churn_rows.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    out.push_str(&format!(
        "<details>\n<summary><h2 style=\"display:inline\">High-Churn Files ({} files)</h2></summary>\n",
        churn_rows.len()
    ));
    out.push_str(
        "<table class=\"data-table\">\n<thead><tr><th>File</th><th>Churn %</th><th>Pre-PR Lines</th><th>Lines Added</th><th>Lines Removed</th><th>Total Change</th><th>PR #</th><th>PR State</th><th>User</th><th>Repo</th></tr></thead>\n<tbody>\n",
    );
    for r in &churn_rows {
        let churn_pct = r
            .churn_pct
            .map(|p| format!("{p:.2}%"))
            .unwrap_or_else(|| "N/A".to_string());
        let pre_pr_lines = r
            .pre_pr_lines
            .map(|v| v.to_string())
            .unwrap_or_else(|| "N/A".to_string());
        let file_cell = match r.pr_url.as_deref() {
            Some(url) => format!(
                "<a class=\"pr-link\" href=\"{}\">{}</a>",
                html_escape(url),
                html_escape(r.file_path.as_deref().unwrap_or(""))
            ),
            None => html_escape(r.file_path.as_deref().unwrap_or("")),
        };
        out.push_str(&format!(
            "<tr><td>{file_cell}</td><td>{churn_pct}</td><td>{pre_pr_lines}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
            r.lines_added,
            r.lines_removed,
            r.lines_total_change,
            r.pr_id.unwrap_or(0),
            html_escape(r.pr_state.as_deref().unwrap_or("")),
            html_escape(&r.user),
            html_escape(&r.repo),
        ));
    }
    out.push_str("</tbody>\n</table>\n");
    out.push_str(&html_legend_section(&churn_legend_columns()));
    out.push_str("</details>\n");
    out
}

/// Renders one state-scoped table ("Merged PRs"/"Closed PRs") of the
/// "Weighted Change Breakdown" section: a `<h3>{label} (N)</h3>` heading,
/// then a table with `"Title"` leading (the PR's title text as a
/// clickable link, same `main_row_values`-style "cell text is the link"
/// convention the main Report table's "Title / File" column uses,
/// replacing this section's old bare "PR #" column), one row per entry in
/// `breakdown_rows`, and a trailing `grand-total`-styled GRAND TOTAL row
/// scoped to just this subset. No "PR State" column -- the two separate
/// tables (`label`, "Merged PRs"/"Closed PRs") already say each row's
/// state, so repeating it per-row would be redundant; `Repo` trails the
/// row instead of following `User`, matching the Report table's own
/// "Repo at the end" convention. Empty string for an empty
/// `breakdown_rows` (caller skips the state entirely rather than
/// rendering an empty table).
fn render_weighted_loc_breakdown_table_html(label: &str, breakdown_rows: &[&Row]) -> String {
    if breakdown_rows.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    out.push_str(&format!(
        "<h3>{} ({})</h3>\n",
        html_escape(label),
        breakdown_rows.len()
    ));
    out.push_str(
        "<table class=\"data-table\">\n<thead><tr><th>Title</th><th>User</th><th data-agg=\"sum2\">Production Pts</th><th data-agg=\"sum2\">Test Pts</th><th data-agg=\"sum2\">Formatting Pts</th><th data-agg=\"sum2\">Low Pts</th><th data-agg=\"sum2\">Medium-Low Pts</th><th data-agg=\"sum2\">Medium-High Pts</th><th data-agg=\"sum2\">High Pts</th><th data-agg=\"sum2\">Move Pts</th><th data-agg=\"sum\">Moved Lines</th><th data-agg=\"ratio\">% PR Moved</th><th data-agg=\"sum2\">New Pts</th><th data-agg=\"sum2\">Comment Pts</th><th data-agg=\"sum2\">Doc Pts</th><th data-agg=\"sum2\">Traceability Pts</th><th data-agg=\"sum2\">Added Points</th><th data-agg=\"sum2\">Removed Points</th><th>Repo</th></tr></thead>\n<tbody>\n",
    );
    for r in breakdown_rows {
        // Callers already filtered to `Some(_)` only.
        let Some(b) = r.weighted_loc_breakdown else {
            continue;
        };
        let title = r.title.as_deref().unwrap_or("");
        let title_cell = match r.pr_url.as_deref() {
            Some(url) => format!(
                "<a class=\"pr-link\" href=\"{}\">{}</a>",
                html_escape(url),
                html_escape(title)
            ),
            None => html_escape(title),
        };
        out.push_str(&format!(
            "<tr><td>{title_cell}</td><td>{}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{}</td><td data-num=\"{}\" data-den=\"{}\">{:.2}%</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{}</td></tr>\n",
            html_escape(&r.user),
            b.production_points,
            b.test_points,
            b.formatting_points,
            b.low_points,
            b.medium_low_points,
            b.medium_high_points,
            b.high_points,
            b.move_points,
            b.moved_lines,
            b.moved_lines,
            b.pr_touched_lines,
            b.move_pct(),
            b.new_points,
            b.comment_points,
            b.doc_points,
            b.traceability_points,
            b.added_points,
            b.removed_points,
            html_escape(&r.repo),
        ));
    }
    let g = weighted_loc_breakdown_grand_total(breakdown_rows);
    out.push_str(&format!(
        "<tr class=\"grand-total\"><td>GRAND TOTAL</td><td></td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{}</td><td>{:.2}%</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td></td></tr>\n",
        g.production_points,
        g.test_points,
        g.formatting_points,
        g.low_points,
        g.medium_low_points,
        g.medium_high_points,
        g.high_points,
        g.move_points,
        g.moved_lines,
        g.move_pct(),
        g.new_points,
        g.comment_points,
        g.doc_points,
        g.traceability_points,
        g.added_points,
        g.removed_points,
    ));
    out.push_str("</tbody>\n</table>\n");
    out
}

/// Renders one coefficients sub-table: a `<h4>` label, an optional lead-in
/// `<p>`, then a `<table class="coefficients">` with `headers` and one row
/// per `rows` entry. Every cell is pre-formatted text (not escaped twice),
/// so callers pass already-`html_escape`d strings.
fn html_coefficients_table(
    label: &str,
    lead_in: Option<&str>,
    headers: &[&str],
    rows: &[Vec<String>],
) -> String {
    let mut out = String::new();
    out.push_str(&format!("<h4>{}</h4>\n", html_escape(label)));
    if let Some(p) = lead_in {
        out.push_str(&format!("<p>{}</p>\n", html_escape(p)));
    }
    out.push_str("<table class=\"coefficients\">\n<thead><tr>");
    for h in headers {
        out.push_str(&format!("<th>{}</th>", html_escape(h)));
    }
    out.push_str("</tr></thead>\n<tbody>\n");
    for row in rows {
        out.push_str("<tr>");
        for cell in row {
            out.push_str(&format!("<td>{}</td>", html_escape(cell)));
        }
        out.push_str("</tr>\n");
    }
    out.push_str("</tbody>\n</table>\n");
    out
}

/// Renders the "Coefficients (Weighted Change Score defaults)" reference
/// as one small sub-table per weight category, instead of the dense
/// pipe-separated paragraph CSV/Markdown render for the same reference
/// (XLSX also now uses a tabular form, via `legend::weighted_loc_coefficients_tables`)
/// -- each table's own narrow column set (Bucket/
/// Weight/Applies When, etc.) is far faster to scan than one long run-on
/// line. Reads `EffortWeights::default()` directly rather than reusing
/// `legend::weighted_loc_coefficients_tables`'s data, so the
/// numbers must be kept in sync by hand if that struct's defaults change
/// -- both ultimately read off the same `Default` impl, just via two
/// different presentations for two different output formats. These are
/// the built-in defaults; a project's `effort_weights:` config can
/// override any of them, so this may not match the coefficients that
/// actually produced a given report (see the Model/version line in
/// `weighted_loc_legend` for this run's provenance).
fn render_coefficients_html() -> String {
    let w = crate::weighted_loc::EffortWeights::default();
    let mut out = String::new();
    out.push_str("<h3>Coefficients (Weighted Change Score defaults)</h3>\n");
    out.push_str(
        "<p>These are the model's built-in default values -- override any of them via \
         <code>effort_weights:</code> in config; a report produced with an overridden config \
         will not match these numbers.</p>\n",
    );

    out.push_str(&html_coefficients_table(
        "Novelty Bucket Weights (Added Points)",
        Some("Keyed by edit_fraction, the share of a change unit's tokens that changed."),
        &["Bucket", "Weight", "Applies When"],
        &[
            vec![
                "Formatting".to_string(),
                format!("{:.2}", w.bucket_formatting),
                "Whitespace/reflow only".to_string(),
            ],
            vec![
                "Low".to_string(),
                format!("{:.2}", w.bucket_low),
                format!("edit_fraction < {:.0}%", w.threshold_low * 100.0),
            ],
            vec![
                "Medium-Low".to_string(),
                format!("{:.2}", w.bucket_medium_low),
                format!("edit_fraction < {:.0}%", w.threshold_medium_low * 100.0),
            ],
            vec![
                "Medium-High".to_string(),
                format!("{:.2}", w.bucket_medium_high),
                format!("edit_fraction < {:.0}%", w.threshold_medium_high * 100.0),
            ],
            vec![
                "High".to_string(),
                format!("{:.2}", w.bucket_high),
                format!("edit_fraction >= {:.0}%", w.threshold_medium_high * 100.0),
            ],
            vec![
                "Move".to_string(),
                format!("{:.2}", w.bucket_move),
                "Whole-file move/rename, reused content".to_string(),
            ],
            vec![
                "New".to_string(),
                format!("{:.2}", w.bucket_new),
                "No match anywhere".to_string(),
            ],
        ],
    ));

    out.push_str(&html_coefficients_table(
        "Complexity Multiplier",
        Some(&format!(
            "Stacks on the bucket weight above; result capped at {:.2}.",
            w.complexity_cap
        )),
        &["Complexity", "Multiplier"],
        &[
            vec!["Plain".to_string(), format!("{:.2}", w.complexity_plain)],
            vec!["Branching".to_string(), format!("{:.2}", w.complexity_branch)],
            vec!["Nested".to_string(), format!("{:.2}", w.complexity_nested)],
        ],
    ));

    out.push_str(&html_coefficients_table(
        "Content-Type Factors",
        Some(
            "Stacks alongside the bucket weight and complexity multiplier (Production/Test/\
             Comment/Doc/Traceability Pts).",
        ),
        &["Factor", "Weight"],
        &[
            vec!["Production".to_string(), format!("{:.2}", w.factor_production)],
            vec!["Test".to_string(), format!("{:.2}", w.factor_test)],
            vec!["Comment".to_string(), format!("{:.2}", w.factor_comment)],
            vec!["Doc".to_string(), format!("{:.2}", w.factor_doc)],
            vec!["Blank".to_string(), format!("{:.2}", w.factor_blank)],
        ],
    ));

    out.push_str(&html_coefficients_table(
        "Removed Points",
        None,
        &["Coefficient", "Weight", "Applies To"],
        &[vec![
            "removed_content_weight (flat)".to_string(),
            format!("{:.2}", w.removed_content_weight),
            "Content deleted with nothing reused/moved elsewhere -- never split by bucket or \
             content-type."
                .to_string(),
        ]],
    ));

    out.push_str(&html_coefficients_table(
        "Traceability Pts",
        None,
        &["Coefficient", "Weight", "Applies To"],
        &[vec![
            "traceability_weight (per tagged occurrence)".to_string(),
            format!("{:.2}", w.traceability_weight),
            "Off by default -- empty effort_weights.traceability_tag_patterns unless your \
             config sets it."
                .to_string(),
        ]],
    ));

    out.push_str(&html_coefficients_table(
        "Size Unit",
        None,
        &["Coefficient", "Value", "Meaning"],
        &[vec![
            "tokens_per_unit".to_string(),
            format!("{:.2}", w.tokens_per_unit),
            "Substantive tokens (code with whitespace/most punctuation stripped) = 1.00 size \
             unit, the quantity every weight/factor above multiplies."
                .to_string(),
        ]],
    ));

    out
}

/// Renders the optional "Weighted Change Breakdown" section (`--weighted-
/// loc`, see `Row::weighted_loc_breakdown`): two separate tables, "Merged
/// PRs" then "Closed PRs" (see `render_weighted_loc_breakdown_table_html`),
/// each broken out by novelty bucket and by artifact category -- the
/// detail behind the Report table's rollup Weighted Change Score Added/
/// Removed columns. Per the user's request, delivered and declined effort
/// are never mixed in one table here, mirroring the `delivered_*`/
/// `closed_*` split used everywhere else in this report; a state with
/// zero scored PRs gets no table at all. Collapsed by default
/// (`<details>`, no `open` attribute), same "don't overwhelm the reader"
/// convention as `render_churn_html`. XLSX/HTML only (see
/// `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 11 "corrected scope") --
/// CSV/Markdown never get this section.
fn render_weighted_loc_breakdown_html(rows: &[Row]) -> String {
    let merged_rows = weighted_loc_breakdown_rows_for_state(rows, "merged");
    let closed_rows = weighted_loc_breakdown_rows_for_state(rows, "closed");
    if merged_rows.is_empty() && closed_rows.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    out.push_str(&format!(
        "<details>\n<summary><h2 style=\"display:inline\">Weighted Change Breakdown ({} PRs)</h2></summary>\n",
        merged_rows.len() + closed_rows.len()
    ));
    // Skip the shared vec's own leading "How to read this table:" label
    // (it's XLSX's first plain-text line, see `weighted_loc_breakdown_orientation`'s
    // doc comment) -- HTML supplies its own `<h4>` heading instead.
    out.push_str(&html_bullet_section(
        "How to read this table",
        &weighted_loc_breakdown_orientation()[1..],
    ));
    out.push_str(&render_weighted_loc_breakdown_table_html(
        "Merged PRs",
        &merged_rows,
    ));
    out.push_str(&render_weighted_loc_breakdown_table_html(
        "Closed PRs",
        &closed_rows,
    ));
    out.push_str(&html_legend_section(&weighted_loc_breakdown_legend_columns()));
    out.push_str(&render_coefficients_html());
    out.push_str("</details>\n");
    out
}

/// Renders the same sections as the XLSX workbook (Delivered Summary,
/// optional Module Summary, Report -- Delivered Summary leads and Module
/// Summary (when present) follows it directly, ahead of Report, matching
/// the XLSX sheet order) as a standalone HTML document, with the same
/// shading/link colors as the XLSX output. With `charts: true`, also adds
/// one combined chart gallery (right after the Delivered Summary table,
/// still ahead of Module Summary/Report), as inline SVG so the HTML stays
/// a single self-contained file: the same seven charts as the XLSX
/// Delivered sheet plus, when monthly trend data is present, "Opened vs
/// Merged PRs by Month" (see `render_charts_html`) -- Monthly Trends has
/// no table/heading of its own in HTML, chart-only and folded in here.
pub(super) fn render_html(rows: &[Row], charts: bool) -> String {
    // Built without the `HTML_HEAD`/`<h1>` wrapper so `inject_heading_anchors`
    // only has to scan the section content itself; the wrapper (plus the
    // "Contents" nav built from what that scan finds) is assembled around
    // `out` once all sections are in it, below.
    let mut out = String::new();
    let include_file_status = has_file_rows(rows);
    let serials = compute_serial_numbers(rows);

    out.push_str(
        "<details open>\n<summary><h2 style=\"display:inline\">Delivered (Merged) Summary</h2></summary>\n<table class=\"data-table\">\n<thead><tr>",
    );
    // "Avg Delivered Lines/PR" (index 8) recomputes as sum(col 4, "Delivered
    // Lines Added") / sum(col 1, "Delivered PRs") -- see `th_tag`'s doc
    // comment for the `avg:N:D` grammar.
    const DELIVERED_SUMMARY_AGG: [&str; 10] =
        ["", "sum", "sum", "sum", "sum", "sum", "sum", "sum", "avg:4:1", "sum"];
    for (h, agg) in delivered_summary_headers().iter().zip(DELIVERED_SUMMARY_AGG) {
        out.push_str(&th_tag(h, agg));
    }
    out.push_str("</tr></thead>\n<tbody>\n");
    for entry in delivered_summary_rows(rows) {
        let (
            user,
            prs,
            production_added,
            test_added,
            added,
            removed,
            net,
            total_change,
            avg_per_pr,
            closed,
        ) = delivered_summary_display_values(&entry);
        let class_attr = if user == "GRAND TOTAL" {
            " class=\"grand-total\""
        } else {
            ""
        };
        out.push_str(&format!(
            "<tr{class_attr}><td>{}</td><td>{prs}</td><td>{production_added}</td><td>{test_added}</td><td>{added}</td><td>{removed}</td><td>{net}</td><td>{total_change}</td><td>{avg_per_pr:.2}</td><td>{closed}</td></tr>\n",
            html_escape(&user)
        ));
    }
    out.push_str("</tbody>\n</table>\n");
    out.push_str(&html_legend_section(&delivered_legend_columns()));

    if charts {
        out.push_str(&render_delivered_charts_html(rows));
    }
    out.push_str("</details>\n");

    let module_rows = module_summary_rows(rows);
    if !module_rows.is_empty() {
        out.push_str(
            "<details open>\n<summary><h2 style=\"display:inline\">Module Summary</h2></summary>\n<table class=\"data-table\">\n<thead><tr>",
        );
        const MODULE_SUMMARY_AGG: [&str; 10] =
            ["", "sum", "sum", "sum", "sum", "sum", "sum", "sum", "sum", "sum"];
        for (h, agg) in module_summary_headers().iter().zip(MODULE_SUMMARY_AGG) {
            out.push_str(&th_tag(h, agg));
        }
        out.push_str("</tr></thead>\n<tbody>\n");
        for entry in &module_rows {
            let class_attr = module_row_style_class(entry)
                .map(|c| format!(" class=\"{c}\""))
                .unwrap_or_default();
            let delivered_prs = module_cell_u64(entry.delivered_prs);
            let delivered_files = module_cell_u64(entry.delivered_files);
            let delivered_added = module_cell_i64(entry.delivered_added);
            let delivered_removed = module_cell_i64(entry.delivered_removed);
            let delivered_net = module_cell_i64(entry.delivered_net);
            let closed_prs = module_cell_u64(entry.closed_prs);
            let total_added = module_cell_i64(entry.closed_added);
            let total_removed = module_cell_i64(entry.closed_removed);
            let total_net = module_cell_i64(entry.closed_net);
            out.push_str(&format!(
                "<tr{class_attr}><td>{}</td><td>{delivered_prs}</td><td>{delivered_files}</td><td>{delivered_added}</td><td>{delivered_removed}</td><td>{delivered_net}</td><td>{closed_prs}</td><td>{total_added}</td><td>{total_removed}</td><td>{total_net}</td></tr>\n",
                html_escape(&entry.module)
            ));
        }
        out.push_str("</tbody>\n</table>\n");
        out.push_str(&html_legend_section(&module_legend_columns()));
        out.push_str("</details>\n");
    }

    out.push_str(&render_loc_velocity_html(rows, charts));
    out.push_str(&render_churn_html(rows));
    out.push_str(&render_weighted_loc_breakdown_html(rows));

    // Monthly Trends has no section of its own anymore: chart-only, and
    // its chart is folded into the Delivered Summary's own gallery (see
    // `render_delivered_charts_html`) rather than getting a second
    // "<h2>"/"Charts" heading pair, and it carries no separate legend --
    // the chart's own inline per-series legend (drawn by `svg_bar_chart`
    // itself) is already everything a reader needs, since there's no data
    // table left for a Column/Meaning legend to describe.
    // (See `render_velocity_charts_html` for its own chart redesign note.)
    let include_weighted_loc = has_weighted_loc_rows(rows);
    out.push_str(
        "<details open>\n<summary><h2 style=\"display:inline\">Detailed LOC Report</h2></summary>\n<table class=\"data-table\">\n<thead><tr>",
    );
    for h in main_table_headers(include_file_status, include_weighted_loc) {
        out.push_str(&th_tag(h, main_col_agg(h)));
    }
    out.push_str("</tr></thead>\n<tbody>\n");
    for (r, serial) in rows
        .iter()
        .zip(serials.iter())
        .filter(|(r, _)| is_report_row(r))
    {
        let class_attr = row_style_class(r.row_type)
            .map(|c| format!(" class=\"{c}\""))
            .unwrap_or_default();
        out.push_str(&format!("<tr{class_attr}>"));
        let (cells, pr_url) = main_row_values(r, include_file_status, include_weighted_loc, *serial);
        for (i, c) in cells.iter().enumerate() {
            // "Title / File" is cell index 2; when a PR URL exists, make
            // the title itself the clickable link straight through to
            // Bitbucket, rather than a separate trailing link column.
            if i == 2 {
                if let Some(url) = &pr_url {
                    out.push_str(&format!(
                        "<td><a class=\"pr-link\" href=\"{}\">{}</a></td>",
                        html_escape(url),
                        html_escape(c)
                    ));
                    continue;
                }
            }
            out.push_str(&format!("<td>{}</td>", html_escape(c)));
        }
        out.push_str("</tr>\n");
    }
    out.push_str("</tbody>\n</table>\n");
    // One combined legend covers both this table and the Open/WIP PRs
    // table below (when present) -- they share almost every column, so a
    // second near-identical "Column | Meaning" table right after this one
    // would just be the same rows twice (see `report_and_open_prs_legend_columns`).
    out.push_str(&html_legend_section(&report_and_open_prs_legend_columns()));
    if include_weighted_loc {
        out.push_str(&html_plain_lines(&weighted_loc_legend()));
    }
    out.push_str("</details>\n");

    if rows.iter().any(is_open_row) {
        let open_include_file_status = has_open_file_rows(rows);
        out.push_str(
            "<details open>\n<summary><h2 style=\"display:inline\">Open/WIP PRs</h2></summary>\n<table class=\"data-table\">\n<thead><tr>",
        );
        for h in main_table_headers(open_include_file_status, false) {
            out.push_str(&th_tag(h, main_col_agg(h)));
        }
        out.push_str("</tr></thead>\n<tbody>\n");
        for (r, serial) in rows
            .iter()
            .zip(serials.iter())
            .filter(|(r, _)| is_open_row(r))
        {
            let class_attr = row_style_class(r.row_type)
                .map(|c| format!(" class=\"{c}\""))
                .unwrap_or_default();
            out.push_str(&format!("<tr{class_attr}>"));
            let (cells, pr_url) = main_row_values(r, open_include_file_status, false, *serial);
            for (i, c) in cells.iter().enumerate() {
                if i == 2 {
                    if let Some(url) = &pr_url {
                        out.push_str(&format!(
                            "<td><a class=\"pr-link\" href=\"{}\">{}</a></td>",
                            html_escape(url),
                            html_escape(c)
                        ));
                        continue;
                    }
                }
                out.push_str(&format!("<td>{}</td>", html_escape(c)));
            }
            out.push_str("</tr>\n");
        }
        out.push_str("</tbody>\n</table>\n");
        // No separate legend here -- the combined legend above the Report
        // table already covers this table's columns too (see item 8's
        // rationale at that call site).
        out.push_str("</details>\n");
    }

    let (body_with_ids, toc) = inject_heading_anchors(&out);

    let mut doc = String::new();
    doc.push_str(HTML_HEAD);
    doc.push_str("<body>\n<h1>LOC Report</h1>\n");
    doc.push_str(
        "<button type=\"button\" id=\"theme-toggle\" class=\"theme-toggle\" aria-pressed=\"false\">Dark mode</button>\n",
    );
    doc.push_str(&render_kpi_stats_html(rows));
    doc.push_str(&render_toc_html(&toc));
    doc.push_str(&body_with_ids);
    doc.push_str(TABLE_CONTROLS_SCRIPT);
    doc.push_str(THEME_TOGGLE_SCRIPT);
    doc.push_str("</body>\n</html>\n");
    doc
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::super::test_fixtures::sample_rows;
    use super::*;

    #[test]
    fn html_has_three_tables_with_expected_content() {
        let text = render_html(&sample_rows(), false);
        assert!(text.contains(">Detailed LOC Report</h2>"));
        assert!(text.contains(">Delivered (Merged) Summary</h2>"));
        // No combined ">Legend</h2>" section anymore -- each table gets
        // its own "<h3>Legend</h3>" sub-section right below it instead.
        assert!(!text.contains(">Legend</h2>"));
        assert_eq!(text.matches("<h3>Legend</h3>").count(), 2);
        assert!(text.contains("<th>User</th>"));
        assert!(text.contains("<th data-agg=\"sum\">Added (Test)</th>"));
        assert!(text.contains("<th data-agg=\"sum\">Added (Production)</th>"));
        // No separate "PR #"/"PR Link" columns -- the PR title cell
        // itself is the hyperlink straight through to Bitbucket.
        assert!(!text.contains("<th>PR #</th>"));
        assert!(!text.contains("<th>PR Link</th>"));
        assert!(
            text.contains(
                "<a class=\"pr-link\" href=\"https://bitbucket.org/aevainc/eve/pull-requests/101\">Fix sensor fusion race condition</a>"
            )
        );
        assert!(text.contains("src/new_file.py"));
        // Row-type CSS classes match the XLSX fill-color scheme.
        assert!(text.contains("class=\"subtotal\""));
        assert!(text.contains("class=\"total\""));
        assert!(text.contains("class=\"grand-total\""));
        assert!(text.contains("class=\"file-row\""));
        assert!(text.contains("<td>GRAND TOTAL</td>"));
        assert!(text.contains("Comment/Source/Blank Lines Added/Removed"));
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
        // The Report table's own legend trails it (no Module Summary here)
        // and covers only Report columns.
        let report_legend_idx = text.rfind("<h3>Legend</h3>").unwrap();
        assert!(report_legend_idx > report_idx);
        let report_legend_section = &text[report_legend_idx..];
        assert!(report_legend_section.contains("Row types"));
        assert!(!report_legend_section.contains("Avg Delivered Lines/PR"));
    }

    #[test]
    fn html_data_tables_get_sort_and_filter_controls_but_legend_tables_dont() {
        let text = render_html(&sample_rows(), false);
        // Delivered Summary and Detailed LOC Report are the only two
        // `table.data-table`s in the base fixture (no Module Summary/LOC
        // Velocity/churn/weighted-loc/open rows here).
        assert_eq!(text.matches("<table class=\"data-table\">").count(), 2);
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

        let text = render_html(&rows, false);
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
        // One `data-table` per rendered section above except Weighted
        // Change Breakdown, which renders two (Merged PRs + Closed PRs).
        assert_eq!(text.matches("<table class=\"data-table\">").count(), 8);
    }

    #[test]
    fn file_status_column_omitted_without_file_details() {
        use crate::rows::RowType;
        let rows: Vec<Row> = sample_rows()
            .into_iter()
            .filter(|r| !matches!(r.row_type, RowType::File))
            .collect();
        let text = render_html(&rows, false);
        assert!(!text.contains("<th>File Status</th>"));
        assert!(text.contains("<th>S.No</th><th>User</th><th>Title / File</th><th>Merged On</th>"));
    }

    #[test]
    fn html_renders_module_summary_section_when_present() {
        use super::super::test_fixtures::base_row;
        let mut rows = sample_rows();
        let mut m = base_row(RowType::Module, "");
        m.module = Some("Comms".to_string());
        m.module_prs = Some(3);
        m.module_file_count = Some(4);
        m.lines_added = 47;
        m.lines_removed = 6;
        m.lines_net = 41;
        m.module_delivered_prs = Some(2);
        m.module_delivered_file_count = Some(3);
        m.module_delivered_lines_added = Some(40);
        m.module_delivered_lines_removed = Some(5);
        m.module_delivered_lines_net = Some(35);
        m.module_closed_prs = Some(1);
        m.module_closed_lines_added = Some(7);
        m.module_closed_lines_removed = Some(1);
        m.module_closed_lines_net = Some(6);
        rows.push(m);

        let text = render_html(&rows, false);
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
        // Module rows must not leak into the main Report table.
        let report_section = &text[report_idx..];
        assert!(!report_section.contains("Comms"));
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

        let text = render_html(&rows, false);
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

        let text = render_html(&rows, false);
        assert!(!text.contains("Monthly Trends"));
        assert!(!text.contains("Opened vs Merged PRs by Month"));
        assert!(!text.contains("2026-08"));
    }

    #[test]
    fn html_folds_monthly_trends_chart_into_the_one_charts_gallery() {
        // No separate "Monthly Trends" heading/section and no separate
        // legend -- the chart is just another tile in the same "Charts"
        // gallery as the Delivered charts, and its own inline per-series
        // legend (drawn by svg_bar_chart) is all a reader needs.
        use super::super::test_fixtures::sample_monthly_trend_rows;
        let mut rows = sample_rows();
        rows.extend(sample_monthly_trend_rows());

        let text = render_html(&rows, true);
        assert!(!text.contains(">Monthly Trends</h2>"));
        assert!(text.contains("Opened vs Merged PRs by Month"));
        // Exactly one "Charts" gallery in the whole document.
        assert_eq!(text.matches("<h3>Charts</h3>").count(), 1);
        let charts_idx = text.find("<h3>Charts</h3>").unwrap();
        let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
        let charts_section = &text[charts_idx..report_idx];
        assert!(charts_section.contains("Opened vs Merged PRs by Month"));
        assert!(charts_section.contains("Delivered Lines Added vs Removed by User"));
        // No Column/Meaning legend table for Monthly Trends anymore --
        // only the Delivered Summary and Report tables' legends exist
        // (Module Summary is absent here, same baseline as
        // `html_has_three_tables_with_expected_content`'s count of 2).
        assert_eq!(text.matches("<h3>Legend</h3>").count(), 2);
    }

    #[test]
    fn html_omits_monthly_trends_chart_when_absent() {
        let text = render_html(&sample_rows(), true);
        assert!(!text.contains("Monthly Trends"));
        assert!(!text.contains("Opened vs Merged PRs by Month"));
    }

    #[test]
    fn html_omits_module_summary_section_when_absent() {
        let text = render_html(&sample_rows(), false);
        assert!(!text.contains("Module Summary"));
    }

    #[test]
    fn html_escapes_special_characters() {
        let mut rows = sample_rows();
        rows[0].title = Some("Fix <script>alert('x')</script> & \"quote\"".to_string());
        let text = render_html(&rows, false);
        assert!(!text.contains("<script>alert"));
        assert!(text.contains("&lt;script&gt;"));
        assert!(text.contains("&amp;"));
        assert!(text.contains("&quot;quote&quot;"));
    }

    #[test]
    fn html_has_no_charts_by_default() {
        let text = render_html(&sample_rows(), false);
        assert!(!text.contains("<h3>Charts</h3>"));
        assert!(!text.contains("<svg"));
    }

    #[test]
    fn html_has_all_charts_when_enabled() {
        let text = render_html(&sample_rows(), true);
        assert!(text.contains("<h3>Charts</h3>"));
        assert!(text.contains("Delivered Lines Added vs Removed by User"));
        assert!(text.contains("Merged vs Closed PRs by User"));
        assert!(text.contains("Share of Total Delivered Effort by User"));
        assert!(text.contains("New vs Modified Lines Added by User"));
        assert!(text.contains("Average Delivered Lines per PR by User"));
        assert!(text.contains("Test vs Production Lines Added by User"));
        assert!(text.contains("Share of Total Effort (Merged + Closed) by User"));
        // Charts come right after the Delivered Summary and before Report/
        // Legend, same ordering as the XLSX Delivered sheet.
        let summary_idx = text.find(">Delivered (Merged) Summary</h2>").unwrap();
        let charts_idx = text.find("<h3>Charts</h3>").unwrap();
        let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
        assert!(summary_idx < charts_idx);
        assert!(charts_idx < report_idx);
        // The Delivered Summary's own legend sits between the table and the
        // charts, since it immediately follows the table it belongs to.
        // GRAND TOTAL row is excluded from the charts, same as XLSX, so
        // only the two real users' names appear as SVG legend/axis labels.
        // (The Report table's own GRAND TOTAL row lives after the charts
        // section, so bounding at `report_idx` keeps it out of scope here.)
        let charts_section = &text[charts_idx..report_idx];
        assert!(charts_section.contains("Krishna Addepalli"));
        assert!(charts_section.contains("Bhargav Nammi"));
        assert!(!charts_section.contains("GRAND TOTAL"));
    }

    #[test]
    fn html_omits_open_prs_section_when_absent() {
        let text = render_html(&sample_rows(), false);
        assert!(!text.contains(">Open/WIP PRs</h2>"));
    }

    #[test]
    fn html_renders_open_prs_section_after_report_when_present() {
        use super::super::test_fixtures::sample_open_rows;
        let mut rows = sample_rows();
        rows.extend(sample_open_rows());

        let text = render_html(&rows, false);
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

        let report_section = &text[report_idx..open_idx];
        assert!(!report_section.contains("refactor telemetry pipeline"));
        // The combined legend lives in the Report section (ahead of
        // Open/WIP), and explicitly documents the Open/WIP PRs table too.
        assert!(report_section.contains("<h3>Legend</h3>"));
        assert!(report_section.contains("Open/WIP PRs table"));
        assert_eq!(text[open_idx..].matches("<h3>Legend</h3>").count(), 0);
    }

    #[test]
    fn html_omits_loc_velocity_section_when_absent() {
        let text = render_html(&sample_rows(), false);
        assert!(!text.contains("LOC Velocity by User"));
    }

    #[test]
    fn html_renders_loc_velocity_section_with_headers_and_spacing_before_report() {
        use super::super::test_fixtures::sample_loc_velocity_rows;
        let mut rows = sample_rows();
        rows.extend(sample_loc_velocity_rows());

        let text = render_html(&rows, false);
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
                .filter(|r| r.bucket.as_deref() == Some("2026-08")),
        );

        let text = render_html(&rows, true);
        assert!(!text.contains("PRs Opened &amp; Merged by User per Bucket"));
        assert!(!text.contains("Lines Added vs Removed by User per Bucket"));
    }

    #[test]
    fn html_renders_loc_velocity_charts_per_user_when_enabled() {
        use super::super::test_fixtures::sample_loc_velocity_rows;
        let mut rows = sample_rows();
        rows.extend(sample_loc_velocity_rows());

        let text = render_html(&rows, true);
        // Small multiples: one chart pair per user, titled with that
        // user's name, rather than one combined chart with a 2*N-series
        // legend (see the redesign comment in render_velocity_charts_html).
        assert!(text.contains("PRs Opened &amp; Merged by User per Bucket - Krishna Addepalli"));
        assert!(text.contains("Lines Added vs Removed by User per Bucket - Krishna Addepalli"));
        assert!(text.contains("PRs Opened &amp; Merged by User per Bucket - Bhargav Nammi"));
        assert!(text.contains("Lines Added vs Removed by User per Bucket - Bhargav Nammi"));
    }

    #[test]
    fn html_omits_churn_section_when_absent() {
        let text = render_html(&sample_rows(), false);
        assert!(!text.contains("High-Churn Files"));
    }

    #[test]
    fn html_renders_churn_section_collapsed_with_zero_for_binary_file() {
        use super::super::test_fixtures::sample_churn_file_rows;
        let mut rows = sample_rows();
        rows.extend(sample_churn_file_rows());

        let text = render_html(&rows, false);
        // Collapsed by default -- no `open` attribute on its own `<details>`
        // (other sections like Delivered Summary and Report are `<details
        // open>` by default -- see `html_renders_churn_section...`'s own
        // scoped check below -- so this can't assert `!text.contains(...)`
        // globally anymore).
        assert!(text.contains("<details>\n<summary>"));
        assert!(text.contains("High-Churn Files (3 files)"));
        assert!(text.contains("src/hotspot.py"));
        assert!(text.contains("100.00%"));
        assert!(text.contains("src/existing.py"));
        assert!(text.contains("2.00%"));
        // Binary/untrackable file: churn is 0.00%, never N/A.
        assert!(text.contains("assets/logo.png"));
        assert!(text.contains("0.00%"));

        // Must come before the Report section, must not leak into it. Find
        // the actual heading's `<details><summary><h2...` markup, not the
        // "Contents" nav's link to it (same heading text, earlier in the
        // document).
        let churn_idx = text.find("<details>\n<summary><h2").unwrap();
        let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
        assert!(churn_idx < report_idx);
        let report_section = &text[report_idx..];
        assert!(!report_section.contains("hotspot.py"));
    }

    #[test]
    fn html_omits_weighted_loc_breakdown_section_when_absent() {
        let text = render_html(&sample_rows(), false);
        assert!(!text.contains("Weighted Change Breakdown"));
    }

    #[test]
    fn html_renders_weighted_loc_breakdown_section_collapsed_skipping_unavailable_prs() {
        use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
        let mut rows = sample_rows();
        rows.extend(sample_weighted_loc_breakdown_rows());

        let text = render_html(&rows, false);
        // Collapsed by default -- no `open` attribute on `<details>`.
        // One scored merged PR (201) plus one scored closed PR (203).
        assert!(text.contains("Weighted Change Breakdown (2 PRs)"));

        // Must come before the Report section, must not leak into it. Find
        // the actual heading's `<details><summary><h2...` markup, not the
        // "Contents" nav's link to it (same heading text, earlier in the
        // document).
        let breakdown_idx = text.find("<details>\n<summary><h2").unwrap();
        let report_idx = text.find(">Detailed LOC Report</h2>").unwrap();
        assert!(breakdown_idx < report_idx);

        let breakdown_section = &text[breakdown_idx..report_idx];
        // Orientation blurb is its own bulleted sub-section, before either table.
        let orientation_idx = breakdown_section.find("<h4>How to read this table</h4>").unwrap();
        let merged_idx = breakdown_section.find("<h3>Merged PRs (1)</h3>").unwrap();
        assert!(orientation_idx < merged_idx);
        // Two separate tables, one row each, title text leading.
        assert!(breakdown_section.contains("<h3>Merged PRs (1)</h3>"));
        assert!(breakdown_section.contains("<h3>Closed PRs (1)</h3>"));
        assert!(breakdown_section.contains("Refactor move-detection scoring"));
        assert!(breakdown_section.contains("Attempt async retry rework (declined)"));
        // PR 202 scored "unavailable" (no breakdown) -- must not appear.
        assert!(!breakdown_section.contains("Bump dependency pin"));
        // Title leads, then User, then the per-category columns (Production
        // Pts/Test Pts next) -- no "PR State" column (the table's own
        // "Merged PRs"/"Closed PRs" heading already says the state).
        assert!(breakdown_section.contains(
            "<th>Title</th><th>User</th><th data-agg=\"sum2\">Production Pts</th><th data-agg=\"sum2\">Test Pts</th><th data-agg=\"sum2\">Formatting Pts</th>"
        ));
        assert!(!breakdown_section.contains("<th>PR State</th>"));
        // Repo trails the row, after Removed Points, not right after User.
        assert!(breakdown_section.contains("<th data-agg=\"sum2\">Removed Points</th><th>Repo</th></tr>"));
        // Both tables end in their own GRAND TOTAL row, styled like the
        // main table's own, scoped to just that table's one scored PR.
        assert_eq!(
            breakdown_section.matches("<tr class=\"grand-total\"><td>GRAND TOTAL</td>").count(),
            2
        );
        // These match the GRAND TOTAL row (blank Repo), not the PR's own
        // row, since the single-scored-PR GRAND TOTAL mirrors its values.
        assert!(breakdown_section.contains("<td>12.50</td><td>2.50</td><td></td></tr>\n</tbody>"));
        assert!(breakdown_section.contains("<td>6.00</td><td>1.00</td><td></td></tr>\n</tbody>"));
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

        let text = render_html(&rows, false);
        let nav_start = text.find("<nav class=\"toc\" id=\"contents\">").unwrap();
        let nav_end = text.find("</nav>").unwrap() + "</nav>".len();
        let nav = &text[nav_start..nav_end];

        // One link per section, each pointing at a real `id="..."` that
        // exists exactly once later in the document (on that section's own
        // `<h2>`), and in the same order the sections themselves appear.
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
            let nav_pos = nav.find(&link_text).unwrap_or_else(|| {
                panic!("nav missing link text {link_text:?} in {nav:?}")
            });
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
            let id_marker = format!("id=\"{href_marker}\">{title}</h2>");
            let heading_pos = text.find(&id_marker).unwrap_or_else(|| {
                panic!("no heading has {id_marker:?} matching nav link for {title:?}")
            });
            assert!(
                heading_pos > last_heading_pos,
                "heading {title:?} not in document order after previous section"
            );
            last_heading_pos = heading_pos;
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
        assert_eq!(render_toc_html(&[("only".to_string(), "Only Section".to_string())]), "");

        let text = render_html(&sample_rows(), false);
        assert!(text.contains("<nav class=\"toc\" id=\"contents\">"));
        assert_eq!(text.matches("<li>").count(), 2);
        // Back to Contents control appears too, gated on the same >=2 guard.
        assert!(text.contains("a class=\"back-to-contents\""));
    }

    #[test]
    fn html_renders_kpi_stat_card_strip_before_the_contents_nav() {
        let text = render_html(&sample_rows(), false);
        let kpi_idx = text.find("<div class=\"kpi-strip\">").unwrap();
        let nav_idx = text.find("<nav class=\"toc\" id=\"contents\">").unwrap();
        assert!(kpi_idx < nav_idx, "KPI strip must render before the Contents nav");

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
        assert!(strip.contains("<div class=\"kpi-value\">2</div><div class=\"kpi-label\">Contributors</div>"));
    }

    #[test]
    fn html_omits_kpi_stat_card_strip_when_no_contributors() {
        // No `Total` rows at all -- `delivered_summary_rows` returns only
        // its synthetic GRAND TOTAL entry, which alone isn't a report
        // worth headlining. (The CSS rule for `.kpi-strip` is always in
        // `HTML_HEAD` regardless, so check for the actual element, not
        // just the class name appearing anywhere in the document.)
        let text = render_html(&[], false);
        assert!(!text.contains("<div class=\"kpi-strip\">"));
    }

    #[test]
    fn html_renders_one_coefficients_sub_table_per_head() {
        use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
        let mut rows = sample_rows();
        rows.extend(sample_weighted_loc_breakdown_rows());

        let text = render_html(&rows, false);
        let coeff_idx = text.find(">Coefficients (Weighted Change Score defaults)</h3>").unwrap();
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
            coeff_section.matches("<table class=\"coefficients\">").count(),
            heads.len()
        );

        let mut last_pos = 0;
        for (label, row_count) in heads {
            let h4 = format!("<h4>{label}</h4>");
            let h4_pos = coeff_section.find(&h4).unwrap_or_else(|| {
                panic!("missing coefficients sub-table head {label:?}")
            });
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
}
