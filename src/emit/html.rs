//! The `.html`/`.htm` outfile renderer: a standalone HTML document mirroring the
//! XLSX workbook's sections -- Delivered Summary, optional Module Summary,
//! optional LOC Velocity, then Detailed LOC Report -- each its own
//! collapsible `<details>` section (see `render_weighted_loc_breakdown_html`'s
//! original pattern, now used everywhere), collapsed by default so a
//! reader only opens the section they actually need -- see
//! `inject_heading_anchors`'s doc comment for how a Contents nav click
//! still auto-expands the right one -- with its own legend, plus (when
//! `--charts` is set) its own `terezka/elm-charts` chart gallery mount
//! placed directly after the table it illustrates -- e.g. the LOC
//! Velocity charts follow the LOC Velocity table -- rather than one
//! combined "Charts" section for the whole document. The Delivered
//! Summary's gallery also carries the "Opened vs Merged PRs by Month"
//! chart (Monthly Trends has no table/section of its own in HTML). Every
//! chart gallery is now one of these elm-rendered mounts (Phase 4,
//! `ELM_FRONTEND_IMPLEMENTATION_PLAN.md`, finished with LOC Velocity's own
//! migration) -- this module itself renders no SVG anymore, only each
//! mount's empty `<div>` plus its JSON flags `<script>` tag.
use super::legend::{
    churn_legend_columns, delivered_legend_columns, loc_velocity_legend_columns,
    module_legend_columns, report_and_open_prs_legend_columns,
    weighted_loc_breakdown_legend_columns, weighted_loc_breakdown_orientation, weighted_loc_legend,
};
use super::shared::{
    delivered_summary_rows, has_weighted_loc_rows, module_summary_rows, monthly_trend_rows,
    weighted_loc_breakdown_rows_for_state,
};
use crate::rows::{Row, RowType};
use crate::weighted_loc::EffortWeights;

fn is_open_row(r: &Row) -> bool {
    matches!(
        r.identity.row_type,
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

/// Gives every `<h2>` heading in `body` a unique TOC anchor (covering
/// both the plain `<h2>Text</h2>` sections and the `<h2
/// style="display:inline">` ones nested in a collapsible
/// `<details><summary>`) and returns `(body_with_anchors, toc_entries)`,
/// where `toc_entries` is `(id, heading_text)` in document order -- the
/// raw material for `render_toc_html`. Section headings are all static
/// strings generated by this module, so id collisions aren't expected in
/// practice, but a numeric suffix disambiguates a duplicate anyway rather
/// than silently producing two identical anchors.
///
/// Every section in this renderer is `<summary><h2>Text</h2></summary>`
/// immediately followed by that section's (possibly collapsed) content --
/// see this module's own doc comment. When that shape is found, the
/// anchor `id` is placed on an empty `<a>` inserted right after
/// `</summary>` -- i.e. as the first element of the `<details>`'s
/// *content*, not inside the summary -- rather than on the `<h2>` itself.
/// This matters because of the HTML Standard's "ancestor revealing
/// algorithm", which a browser runs when navigating to a fragment: it
/// force-opens a closed `<details>` only when the navigation target is
/// slotted into its *second* slot (the content after `<summary>`); a
/// target inside `<summary>` itself never counts, since `<summary>` is
/// always visible regardless of `open`. Anchoring the `<h2>` directly (an
/// earlier revision did this) therefore scrolled to the heading but left
/// a collapsed section's table hidden -- confusing for a reader who
/// clicked that section from "Contents". A heading not immediately
/// followed by `</summary>` (shouldn't happen with this module's own
/// markup, but isn't assumed) falls back to anchoring the `<h2>` itself.
fn inject_heading_anchors(body: &str) -> (String, Vec<(String, String)>) {
    const SUMMARY_CLOSE: &str = "</summary>";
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
        let h2_close_end = close_start + "</h2>".len();
        let text = &body[open_tag_end..close_start];

        let base_id = {
            let s = slugify(text);
            if s.is_empty() {
                "section".to_string()
            } else {
                s
            }
        };
        let mut unique_id = base_id.clone();
        let mut n = 2;
        while used_ids.contains(&unique_id) {
            unique_id = format!("{base_id}-{n}");
            n += 1;
        }
        used_ids.insert(unique_id.clone());
        toc.push((unique_id.clone(), text.to_string()));

        if body[h2_close_end..].starts_with(SUMMARY_CLOSE) {
            let summary_close_end = h2_close_end + SUMMARY_CLOSE.len();
            out.push_str(&body[pos..summary_close_end]);
            out.push_str(&format!("<a id=\"{unique_id}\"></a>"));
            pos = summary_close_end;
        } else {
            out.push_str(&body[pos..open_tag_end - 1]);
            out.push_str(&format!(" id=\"{unique_id}\">"));
            pos = open_tag_end;
        }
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
    // hand -- see `a.back-to-contents` in `webtemplates::HeadTemplate`. Gated on the same
    // ">=2 sections" condition as the nav itself: with nothing to jump
    // between, there's nothing for this control to jump back to either.
    out.push_str("<a class=\"back-to-contents\" href=\"#contents\">&#8593; Back to Contents</a>\n");
    out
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
/// *outside* `render_html`'s own `out`/`body_with_ids` (see that
/// function's call site) -- same "page chrome, not section content" spot
/// `render_toc_html`/`render_elm_theme_toggle_mount` occupy -- so it's
/// deliberately left out of `has_elm_table_mount`'s own `body_with_ids`
/// scan: that check would never see this div anyway, and the Elm bundle
/// it gates is already guaranteed to load regardless, since the
/// Delivered (Merged) Summary section's own mount above is unconditional.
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

/// The same seven charts as the XLSX Delivered sheet (see
/// `write_delivered_charts`): added-vs-removed volume, merged-vs-closed PR
/// split, each user's share of total delivered effort (as a Pareto chart:
/// bars sorted descending by share + a cumulative-% line closing at
/// 100%), a new-vs-modified breakdown, and each user's share of total
/// effort (merged + closed combined, also a Pareto chart). All exclude
/// the GRAND TOTAL row, same as XLSX, so per-user bars aren't dwarfed by
/// the sum of everyone. Phase 4's second `terezka/elm-charts` migration
/// target (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): these seven are now
/// rendered client-side by `DeliveredCharts.elm` (see
/// `render_elm_delivered_charts_mount`), not `charts_svg.rs` inline SVG.
/// Also folds in the "Opened vs Merged PRs by Month" chart (see
/// `monthly_trend_rows`) as an eighth tile in the same
/// `<div class="charts">`, rather than a separate "Monthly Trends"
/// section with its own "Charts" heading -- one chart gallery, not two;
/// that eighth tile is `MonthlyTrends.elm`'s own, separate mount (Phase
/// 3's original elm-rendered chart), not folded into
/// `DeliveredCharts.elm`'s mount -- see `render_elm_delivered_charts_mount`'s
/// doc comment for why these seven live at a second, independent mount
/// point instead. Rendered right after the Delivered (Merged) Summary
/// table/legend, in its own collapsible section (see `render_html`); the
/// LOC Velocity charts are a separate gallery following the LOC Velocity
/// table instead (see `render_velocity_charts_html`), not folded in here.
/// Each half (delivered users vs. monthly trend) renders independently of
/// the other being present, and the whole function returns empty only
/// when neither has anything to draw.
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
        out.push_str(&render_elm_delivered_charts_mount());
    }

    if !month_rows.is_empty() {
        out.push_str(&render_elm_monthly_trends_mount());
    }

    out.push_str("</div>\n");
    out
}

/// Empty mount point for `Main.elm` (`frontend/elm/src/MonthlyTrends.elm`):
/// once `webtemplates::ElmAppScript`/`ElmMountScript` (pushed once near the
/// end of the document, see `render_html`) boot `Elm.Main` into
/// `#monthly-trends-chart-root`, it renders the chart client-side via
/// `terezka/elm-charts` -- this was the Phase 3 vertical slice's one
/// elm-rendered chart; the other seven tiles in this gallery are now
/// `DeliveredCharts.elm`'s own, separate mount (see
/// `render_elm_delivered_charts_mount`), Phase 4's second migration target,
/// so `charts_svg.rs` no longer renders anything in this gallery at all.
///
/// No JSON flags payload of its own: every elm-rendered mount in this
/// document now shares one `<script type="application/json" id="page-data">`
/// tag (`render_page_data_script`, pushed once near the end of `render_html`)
/// instead of each mount embedding its own copy of the same `rows` array --
/// `elm_mount.js` reads that one shared tag and hands each `Elm.Main.init()`
/// call the flags that section's `Main.elm` dispatch expects.
fn render_elm_monthly_trends_mount() -> String {
    // A plain server-rendered title, same text as the SVG chart it replaces
    // (`svg_bar_chart`'s own `<text>` title) -- elm-charts has no built-in
    // chart-title element, and duplicating that concern into `MonthlyTrends.elm`
    // isn't worth it when one `<h4>` here does the same job.
    "<h4 class=\"chart-title\">Opened vs Merged PRs by Month</h4>\n<div id=\"monthly-trends-chart-root\"></div>\n".to_string()
}

/// Replaces the seven `svg_bar_chart`/`svg_pareto_chart` calls
/// `render_delivered_charts_html`'s own doc comment enumerates with an
/// empty mount point plus its JSON flags payload: `Main.elm`
/// (`frontend/elm/src/DeliveredCharts.elm`) renders all seven client-side
/// via `terezka/elm-charts`, same "mount + JSON flags" pattern as
/// `render_elm_monthly_trends_mount`/`render_weighted_loc_breakdown_charts_html`,
/// just at a third, independent mount point
/// (`#delivered-charts-chart-root`/`#delivered-charts-chart-data`).
///
/// A separate mount from `render_elm_monthly_trends_mount`'s, rather than
/// one `Main.elm` section carrying all eight tiles, for the same reason
/// `WeightedBreakdown.elm` got its own mount in Phase 4's first
/// migration: each mount's `State`/`Msg`/`view` stays scoped to the
/// handful of charts it actually owns, and `Main.sectionFromString`'s
/// one-`Section`-per-mount dispatch means a bug in one gallery's hover
/// state can't reach into another's.
///
/// No `<h4>` title here, unlike `render_elm_monthly_trends_mount` --
/// `DeliveredCharts.elm`'s own `viewBarChart`/`viewParetoChart` render
/// each of the seven tiles' title/subtitle/legend itself (same
/// "chart owns its own chrome" convention `WeightedBreakdown.elm`
/// established), so there's nothing left for the server-rendered side to
/// supply.
///
/// No JSON flags payload of its own -- see `render_elm_monthly_trends_mount`'s
/// doc comment: every elm-rendered mount in this document now reads the one
/// shared `#page-data` tag instead. `DeliveredCharts.elm` does its own
/// `RowType::Total` filtering client-side (`userEntries`) rather than
/// trusting a pre-filtered slice shaped specifically for the Rust-side SVG
/// renderer this replaces.
fn render_elm_delivered_charts_mount() -> String {
    "<div id=\"delivered-charts-chart-root\"></div>\n".to_string()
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
///
/// Phase 4's fourth and final `terezka/elm-charts` migration target
/// (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): the gate above is still
/// computed here (so a report with fewer than two buckets gets no mount
/// at all, matching every other gallery's "don't boot Elm for nothing"
/// convention), but the actual per-user tiles are `LocVelocity.elm`'s own
/// responsibility now -- see `render_elm_loc_velocity_mount`.
fn render_velocity_charts_html(rows: &[Row]) -> String {
    let (velocity_buckets, velocity_users, _velocity_cells) = loc_velocity_pivot(rows);
    if velocity_buckets.len() < 2 || velocity_users.is_empty() {
        return String::new();
    }
    render_elm_loc_velocity_mount()
}

/// Replaces the per-user `svg_bar_chart` pairs `render_velocity_charts_html`'s
/// own doc comment enumerates with an empty mount point plus its JSON
/// flags payload: `LocVelocity.elm` renders every user's small-multiple
/// pair client-side via `terezka/elm-charts`, same "mount + JSON flags"
/// pattern as the other three galleries, at a fourth, independent mount
/// point (`#loc-velocity-chart-root`/`#loc-velocity-chart-data`). Unlike
/// those three, this gallery's tile *count* is dynamic (one pair per
/// user), so `LocVelocity.elm` recovers the bucket/user axes itself from
/// the flags payload rather than being told them -- see
/// `LocVelocity.velocityBuckets`/`velocityUsers`, direct ports of this
/// module's own `loc_velocity_pivot`.
///
/// No JSON flags payload of its own -- see `render_elm_monthly_trends_mount`'s
/// doc comment: every elm-rendered mount in this document now reads the one
/// shared `#page-data` tag instead, so `LocVelocity.elm` does its own
/// row-type filtering client-side rather than trusting a pre-filtered slice
/// shaped specifically for the Rust-side SVG renderer this replaces.
fn render_elm_loc_velocity_mount() -> String {
    "<h3>Charts</h3>\n<div class=\"charts\">\n<div id=\"loc-velocity-chart-root\"></div>\n</div>\n".to_string()
}

/// Recovers the bucket/user pivot axes from `LocVelocity` rows -- same
/// technique as `table.rs`'s `push_loc_velocity_section` and
/// `xlsx/mod.rs`'s `write_loc_velocity_sheet`: rows are bucket-major then
/// user-major (see `loc_velocity_stats::build_loc_velocity_rows`), so a
/// consecutive dedup recovers the chronological bucket axis and the
/// first bucket's slice recovers the user axis, without re-sorting
/// either.
fn loc_velocity_pivot(
    rows: &[Row],
) -> (
    Vec<&str>,
    Vec<&str>,
    std::collections::HashMap<(&str, &str), &Row>,
) {
    let velocity_rows: Vec<&Row> = rows
        .iter()
        .filter(|r| matches!(r.identity.row_type, RowType::LocVelocity))
        .collect();

    let mut buckets: Vec<&str> = Vec::new();
    for r in &velocity_rows {
        let bucket = r.loc_velocity.as_ref().map(|lv| lv.bucket.as_str());
        if buckets.last().copied() != bucket {
            if let Some(b) = bucket {
                buckets.push(b);
            }
        }
    }
    let users: Vec<&str> = match velocity_rows.first() {
        Some(first) => velocity_rows
            .iter()
            .take_while(|r| {
                r.loc_velocity.as_ref().map(|lv| &lv.bucket)
                    == first.loc_velocity.as_ref().map(|lv| &lv.bucket)
            })
            .map(|r| r.identity.user.as_str())
            .collect(),
        None => Vec::new(),
    };
    let cells: std::collections::HashMap<(&str, &str), &Row> = velocity_rows
        .iter()
        .filter_map(|r| {
            r.loc_velocity
                .as_ref()
                .map(|lv| ((lv.bucket.as_str(), r.identity.user.as_str()), *r))
        })
        .collect();

    (buckets, users, cells)
}

/// Renders the optional "LOC Velocity by User" section as its own
/// collapsible `<details>`/table/legend (collapsed by default, same as
/// every other section -- see `render_html`), mirroring the XLSX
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
    // `loc_velocity_pivot` is used only for its emptiness gate here -- the
    // pivot itself (bucket/user axis recovery, per-(bucket, user) cell
    // lookup, "N/A"-free zero-fallback) is `LocVelocityTable.elm`'s
    // responsibility now, same "wrapper stays, table body goes
    // client-side" split as the Module Summary section above. It isn't
    // re-derived a second time client-side either: `LocVelocity.elm`
    // (this section's own chart gallery) already ported this same
    // pivot-recovery technique to Elm for its small-multiple tiles
    // (`velocityBuckets`/`velocityUsers`/`velocityCells`), and
    // `LocVelocityTable.elm` reuses those directly.
    let (buckets, users, _cells) = loc_velocity_pivot(rows);
    if buckets.is_empty() || users.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    out.push_str(
        "<details>\n<summary><h2 style=\"display:inline\">LOC Velocity by User</h2></summary>\n",
    );
    out.push_str(&render_elm_loc_velocity_table_mount());
    out.push_str(&html_legend_section(&loc_velocity_legend_columns()));
    if charts {
        out.push_str(&render_velocity_charts_html(rows));
    }
    out.push_str("</details>\n");
    out
}

/// Empty mount point for `LocVelocityTable.elm`, which renders the
/// optional "LOC Velocity by User" table (one row per user, a "PRs
/// Opened / PRs Merged / Added / Removed" column group per bucket --
/// unlike every other `Table.elm` caller, the column *list* itself is
/// data-dependent, built dynamically off the bucket axis rather than
/// written out by hand) -- the twelfth, independent mount point
/// (`#loc-velocity-table-root`), same "mount + JSON flags" pattern as
/// `render_elm_module_summary_mount`.
///
/// No JSON flags payload of its own -- see `render_elm_monthly_trends_mount`'s
/// doc comment: every elm-rendered mount in this document now reads the one
/// shared `#page-data` tag instead, so `LocVelocityTable.elm` does its own
/// `LocVelocity`-row filtering and bucket/user pivot client-side rather
/// than trusting a pre-pivoted slice.
///
/// Only ever called from inside `render_loc_velocity_html`'s own
/// `if buckets.is_empty() || users.is_empty()` gate, same as the
/// server-rendered table it replaces -- a report with no `LocVelocity`
/// rows at all (`--bucket` never used) never renders this mount, or the
/// `<details>` wrapper around it, at all.
fn render_elm_loc_velocity_table_mount() -> String {
    "<div id=\"loc-velocity-table-root\"></div>\n".to_string()
}

/// Renders the optional "High-Churn Files" section (`--file-churn`, see
/// `churn_stats::build_churn_file_rows`): one ranked row per changed file
/// across every matched merged+closed PR, sorted descending by churn
/// percentage, with no threshold/top-N cap. Wrapped in a `<details>`
/// element that's collapsed by default (no `open` attribute) -- per the
/// user's explicit ask for "collapsible controls so the user won't be
/// overwhelmed" -- so the file list stays out of the way until expanded.
///
/// Phase 5's first `Table.elm` migration target
/// (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): the table body itself is now
/// `render_elm_churn_mount`'s empty mount point plus JSON flags --
/// `Churn.elm` (`Table.elm`'s first caller) owns sort/filter/sticky-col
/// client-side, replacing `table_controls_script.js`'s enhancement of
/// what used to be a server-rendered `table.data-table` here. The
/// `<details>`/heading/legend wrapper is unchanged.
fn render_churn_html(rows: &[Row]) -> String {
    let churn_count = rows
        .iter()
        .filter(|r| matches!(r.identity.row_type, RowType::ChurnFile))
        .count();
    if churn_count == 0 {
        return String::new();
    }

    let mut out = String::new();
    out.push_str(&format!(
        "<details>\n<summary><h2 style=\"display:inline\">High-Churn Files ({churn_count} files)</h2></summary>\n",
    ));
    out.push_str(&render_elm_churn_mount());
    out.push_str(&html_legend_section(&churn_legend_columns()));
    out.push_str("</details>\n");
    out
}

/// Empty mount point for `Churn.elm`, which renders the sortable/filterable
/// table client-side via `Table.elm` -- just a table instead of a chart, at
/// a fifth, independent mount point (`#churn-table-root`).
///
/// No JSON flags payload of its own -- see `render_elm_monthly_trends_mount`'s
/// doc comment: every elm-rendered mount in this document now reads the one
/// shared `#page-data` tag instead, so `Churn.elm` does its own row-type
/// filtering client-side rather than trusting a pre-filtered slice.
///
/// Unlike the four chart mounts, this one isn't gated behind `--charts`
/// (see `render_html`'s own `has_elm_table_mount` check) -- sort/filter
/// was always-on functionality for this table before this migration, via
/// `table_controls_script.js`, so losing it without `--charts` would be a
/// regression, not a chart feature a reader opted out of.
fn render_elm_churn_mount() -> String {
    "<div id=\"churn-table-root\"></div>\n".to_string()
}

/// Empty mount point for `WeightedBreakdownTable.elm`, which renders both the
/// "Merged PRs" and "Closed PRs" tables (each its own sortable/filterable
/// `Table.elm` instance, each ending in its own GRAND TOTAL row) client-side
/// -- a sixth, independent mount point (`#weighted-breakdown-table-root`).
///
/// No JSON flags payload of its own -- see `render_elm_monthly_trends_mount`'s
/// doc comment: every elm-rendered mount in this document now reads the one
/// shared `#page-data` tag instead, so `WeightedBreakdownTable.elm` does its
/// own state-split and row-type/breakdown-presence filtering client-side
/// rather than trusting a pre-filtered slice.
///
/// Not gated behind `--charts` (see `render_html`'s own
/// `has_elm_table_mount` check) -- same "sort/filter was always-on"
/// reasoning as `render_elm_churn_mount`.
fn render_elm_weighted_breakdown_table_mount() -> String {
    "<div id=\"weighted-breakdown-table-root\"></div>\n".to_string()
}

/// Empty mount point for `ReportTable.elm` (via the shared `ReportRow.elm`
/// column/row-filter helpers it and `render_elm_open_prs_mount`'s own
/// `OpenPrsTable.elm` both use), which renders the Detailed LOC Report
/// client-side -- a seventh, independent mount point (`#report-table-root`).
///
/// No JSON flags payload of its own -- see `render_elm_monthly_trends_mount`'s
/// doc comment: every elm-rendered mount in this document now reads the one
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
/// `is_open_row`-filtered and never including the Weighted Change Score
/// columns), which renders the Open/WIP PRs table client-side -- an
/// eighth, independent mount point (`#open-prs-table-root`).
///
/// No JSON flags payload of its own -- see `render_elm_monthly_trends_mount`'s
/// doc comment: every elm-rendered mount in this document now reads the one
/// shared `#page-data` tag instead.
///
/// Only ever called from inside `render_html`'s own
/// `if rows.iter().any(is_open_row)` gate, same as the server-rendered
/// section it replaces -- a report with no open/WIP PRs at all never
/// renders this mount at all, matching every other table/chart mount's own
/// "don't render an empty shell" convention.
fn render_elm_open_prs_mount() -> String {
    "<div id=\"open-prs-table-root\"></div>\n".to_string()
}

/// Empty mount point for `Coefficients.elm`, which renders the
/// "Coefficients (Weighted Change Score)" reference (one small sub-table
/// per weight category: Novelty Bucket Weights, Complexity Multiplier,
/// Content-Type Factors, Removed Points, Traceability Pts, Size Unit)
/// client-side -- a ninth, independent mount point (`#coefficients-root`),
/// Phase A of the entire-HTML-rewrite's post-stage-1 work
/// (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): the first mount needing
/// anything beyond the flat `Row` array, so `#page-data` now also carries
/// `weights` (see `render_elm_page_data_script`) alongside `rows`.
///
/// Not gated behind `--charts` -- this reference was always unconditional
/// static content whenever the Weighted Change Breakdown section exists
/// at all (`render_weighted_loc_breakdown_html` calls this regardless of
/// `charts`), same "always-on" bucket as `has_elm_table_mount`'s mounts;
/// see that function's own doc comment for why `coefficients-root` lives
/// there despite not being a sortable table either.
fn render_elm_coefficients_mount() -> String {
    "<div id=\"coefficients-root\"></div>\n".to_string()
}

/// Empty mount point for `DeliveredSummaryTable.elm`, which renders the
/// Delivered (Merged) Summary table (ten columns, ending in its own
/// reactive GRAND TOTAL row -- `Table.Config.grandTotal`) client-side --
/// the entire-HTML-rewrite's next post-stage-1 migration target after
/// Phase A's `Coefficients.elm`, a tenth, independent mount point
/// (`#delivered-summary-table-root`).
///
/// No JSON flags payload of its own -- see `render_elm_monthly_trends_mount`'s
/// doc comment: every elm-rendered mount in this document now reads the one
/// shared `#page-data` tag instead, so `DeliveredSummaryTable.elm` does its
/// own `Total`-row filtering and GRAND TOTAL accumulation client-side
/// rather than trusting a pre-filtered/pre-summed slice.
///
/// Not gated behind `--charts` (see `render_html`'s own
/// `has_elm_table_mount` check) -- same "sort/filter was always-on"
/// reasoning as `render_elm_churn_mount`. Unlike the four Phase 5 table
/// mounts, this one is always called unconditionally from `render_html`
/// (same as `render_elm_report_table_mount`) -- the Delivered Summary
/// section (unlike Churn/Open PRs) was never gated behind a presence
/// check of its own.
fn render_elm_delivered_summary_mount() -> String {
    "<div id=\"delivered-summary-table-root\"></div>\n".to_string()
}

/// Empty mount point for `ModuleSummaryTable.elm`, which renders the
/// optional Module Summary table (ten columns, ending in its own reactive
/// GRAND TOTAL row -- `Table.Config.grandTotal`; a pre-seeded no-activity
/// module renders "N/A" cells with the `module-no-activity` row class)
/// client-side -- the entire-HTML-rewrite's next post-stage-1 migration
/// target after `DeliveredSummaryTable.elm`, an eleventh, independent
/// mount point (`#module-summary-table-root`).
///
/// No JSON flags payload of its own -- see `render_elm_monthly_trends_mount`'s
/// doc comment: every elm-rendered mount in this document now reads the one
/// shared `#page-data` tag instead, so `ModuleSummaryTable.elm` does its own
/// `Module`-row filtering and GRAND TOTAL accumulation client-side rather
/// than trusting a pre-filtered/pre-summed slice.
///
/// Only ever called from inside `render_html`'s own
/// `if !module_rows.is_empty()` gate, same as the server-rendered section
/// it replaces -- a report with no `Module` rows at all (`modules:` never
/// configured) never renders this mount, or the `<details>` wrapper
/// around it, at all.
fn render_elm_module_summary_mount() -> String {
    "<div id=\"module-summary-table-root\"></div>\n".to_string()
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
/// convention as `render_churn_html`. With `charts: true` and at least
/// one Merged PR scored, also adds a chart gallery (see
/// `render_weighted_loc_breakdown_charts_html`) right after the legend/
/// coefficients, same "charts follow the table they illustrate" placement
/// as `render_loc_velocity_html`'s own gallery -- merged PRs only, same
/// "delivered effort" convention as every other chart in this report, so
/// declined/closed effort stays table-only here too. XLSX/HTML only (see
/// `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 11 "corrected scope") --
/// CSV/Markdown never get this section.
fn render_weighted_loc_breakdown_html(rows: &[Row], charts: bool) -> String {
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
    out.push_str(&render_elm_weighted_breakdown_table_mount());
    out.push_str(&html_legend_section(
        &weighted_loc_breakdown_legend_columns(),
    ));
    out.push_str(&render_elm_coefficients_mount());
    if charts && !merged_rows.is_empty() {
        out.push_str(&render_weighted_loc_breakdown_charts_html());
    }
    out.push_str("</details>\n");
    out
}

/// The "Weighted Change Breakdown" section's own chart gallery -- an empty
/// mount point, same "replace the SVG with an elm mount" pattern as
/// `render_elm_monthly_trends_mount`, just at a second, independent mount
/// point (`#weighted-breakdown-chart-root`) -- see `WeightedBreakdown.elm`
/// for the six charts themselves (one per dimension of the weighted-LOC
/// model -- Novelty, Net Direction, Reuse Volume, Move Locality, then
/// Artifact placed last per the user's explicit reconciliation request,
/// followed by a dedicated Production-vs-Test-only chart as the explicit
/// reconciliation view -- mirroring the XLSX "Weighted Change Breakdown"
/// sheet's own gallery exactly: same titles, same data, same order, see
/// `write_weighted_loc_breakdown_charts`) and the aggregation/log-scale
/// rules they apply (`WeightedBreakdown.elm`'s own doc comment).
///
/// No JSON flags payload of its own -- see `render_elm_monthly_trends_mount`'s
/// doc comment: every elm-rendered mount in this document now reads the one
/// shared `#page-data` tag instead, so `WeightedBreakdown.elm` does its own
/// merged-PR filtering client-side rather than trusting a pre-filtered slice
/// shaped specifically for the Rust-side SVG renderer this replaces.
fn render_weighted_loc_breakdown_charts_html() -> String {
    "<h3>Charts</h3>\n<div class=\"charts\">\n<div id=\"weighted-breakdown-chart-root\"></div>\n</div>\n".to_string()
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
pub(super) fn render_html(rows: &[Row], charts: bool, weights: &EffortWeights) -> String {
    // Built without the `webtemplates::HeadTemplate`/`<h1>` wrapper so `inject_heading_anchors`
    // only has to scan the section content itself; the wrapper (plus the
    // "Contents" nav built from what that scan finds) is assembled around
    // `out` once all sections are in it, below.
    let mut out = String::new();

    out.push_str(
        "<details>\n<summary><h2 style=\"display:inline\">Delivered (Merged) Summary</h2></summary>\n",
    );
    out.push_str(&render_elm_delivered_summary_mount());
    out.push_str(&html_legend_section(&delivered_legend_columns()));

    if charts {
        out.push_str(&render_delivered_charts_html(rows));
    }
    out.push_str("</details>\n");

    // `module_summary_rows` is used only for its `is_empty` gate here --
    // the entries themselves (cell formatting, GRAND TOTAL accumulation,
    // no-activity "N/A"/red-row styling) are `ModuleSummaryTable.elm`'s
    // responsibility now, same "wrapper stays, table body goes
    // client-side" split as the Delivered Summary section above.
    let module_rows = module_summary_rows(rows);
    if !module_rows.is_empty() {
        out.push_str(
            "<details>\n<summary><h2 style=\"display:inline\">Module Summary</h2></summary>\n",
        );
        out.push_str(&render_elm_module_summary_mount());
        out.push_str(&html_legend_section(&module_legend_columns()));
        out.push_str("</details>\n");
    }

    out.push_str(&render_loc_velocity_html(rows, charts));
    out.push_str(&render_churn_html(rows));
    out.push_str(&render_weighted_loc_breakdown_html(rows, charts));

    // Monthly Trends has no section of its own anymore: chart-only, and
    // its chart is folded into the Delivered Summary's own gallery (see
    // `render_delivered_charts_html`) rather than getting a second
    // "<h2>"/"Charts" heading pair, and it carries no separate legend --
    // the chart's own inline per-series legend (drawn by `MonthlyTrends.elm`
    // itself) is already everything a reader needs, since there's no data
    // table left for a Column/Meaning legend to describe.
    // (See `render_velocity_charts_html`'s own doc comment for why its
    // small-multiple gallery is one pair of charts per user instead.)
    let include_weighted_loc = has_weighted_loc_rows(rows);
    out.push_str("<details>\n<summary><h2 style=\"display:inline\">Detailed LOC Report</h2></summary>\n");
    out.push_str(&render_elm_report_table_mount());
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
        out.push_str("<details>\n<summary><h2 style=\"display:inline\">Open/WIP PRs</h2></summary>\n");
        out.push_str(&render_elm_open_prs_mount());
        // No separate legend here -- the combined legend above the Report
        // table already covers this table's columns too (see item 8's
        // rationale at that call site).
        out.push_str("</details>\n");
    }

    let (body_with_ids, toc) = inject_heading_anchors(&out);

    let mut doc = String::new();
    doc.push_str(&crate::webtemplates::HeadTemplate::render_static(
        "LOC Report",
    ));
    doc.push_str("<body>\n<h1>LOC Report</h1>\n");
    doc.push_str(&render_elm_theme_toggle_mount());
    doc.push_str(&render_kpi_stats_html(rows));
    doc.push_str(&render_toc_html(&toc));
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
    // The four chart mounts (`#monthly-trends-chart-root`,
    // `#delivered-charts-chart-root`, `#weighted-breakdown-chart-root`,
    // `#loc-velocity-chart-root`) still gate on `charts` -- a reader who
    // didn't pass `--charts` shouldn't pay for the Elm bundle just to get
    // charts they didn't ask for. `#churn-table-root` (Phase 5's first
    // `Table.elm` mount) doesn't: sort/filter was always-on functionality
    // for that table via `table_controls_script.js` before this
    // migration, so it must still boot the bundle with `charts: false`,
    // or a reader who never asked for `--charts` would silently lose
    // sort/filter they always had.
    if (charts && has_elm_chart_mount(&body_with_ids)) || has_elm_table_mount(&body_with_ids) {
        doc.push_str(&render_elm_page_data_script(rows, weights));
        doc.push_str(&crate::webtemplates::ElmAppScript::render_static());
        doc.push_str(&crate::webtemplates::ElmMountScript::render_static());
    }
    doc.push_str("</body>\n</html>\n");
    doc
}

/// The single consolidated JSON payload every elm-rendered mount in this
/// document now reads (`elm_mount.js`'s `document.getElementById('page-data')`),
/// replacing the eight separate per-mount `<script type="application/json"
/// id="...-data">` tags Phase 4/5 used to emit -- one identical copy of
/// `rows` per mount, now a single shared copy instead. `</script` is
/// escaped the same way those used to (a row's title/user/repo text must
/// never be able to prematurely close the
/// `<script type="application/json">` tag this is embedded in).
///
/// Also carries `weights` (the resolved `EffortWeights` this run actually
/// used -- see `render_coefficients_html`'s own doc comment on why that's
/// the merged-with-config value, never a hardcoded default) alongside
/// `rows`, as of `Coefficients.elm`'s migration -- the first mount to need
/// anything beyond the flat `Row` array. `elm_mount.js` re-stringifies
/// each field separately into its own `flags.rows`/`flags.weights` string
/// for every `Elm.Main.init()` call, same "every mount gets the same
/// flags regardless of whether it reads them" convention `rows` already
/// established.
///
/// Only ever emitted once, right before `ElmAppScript`/`ElmMountScript`,
/// inside the same `has_elm_chart_mount`/`has_elm_table_mount` gate that
/// decides whether the Elm bundle itself is worth paying for -- a report
/// with no elm-rendered mount at all gets neither.
fn render_elm_page_data_script(rows: &[Row], weights: &EffortWeights) -> String {
    let payload = serde_json::json!({ "rows": rows, "weights": weights });
    let json = serde_json::to_string(&payload).unwrap_or_default();
    let json = json.replace("</", "<\\/");
    format!("<script type=\"application/json\" id=\"page-data\">{json}</script>\n")
}

/// Whether the already-rendered body contains any of the four
/// elm-rendered mount points -- see `render_html`'s own call site for why
/// this replaced a per-mount (and previously incomplete) boolean check.
fn has_elm_chart_mount(body: &str) -> bool {
    body.contains("id=\"monthly-trends-chart-root\"")
        || body.contains("id=\"delivered-charts-chart-root\"")
        || body.contains("id=\"weighted-breakdown-chart-root\"")
        || body.contains("id=\"loc-velocity-chart-root\"")
}

/// Whether the already-rendered body contains a Phase 5 table mount
/// (`#churn-table-root`, `#weighted-breakdown-table-root`,
/// `#report-table-root`, `#open-prs-table-root`), the Phase A
/// `#coefficients-root` reference mount, or the
/// `#delivered-summary-table-root` table mount -- kept separate from
/// `has_elm_chart_mount` since none of these Elm bundles are gated on
/// `--charts` (see `render_html`'s own call site).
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
