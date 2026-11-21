//! The `.html`/`.htm` outfile renderer: a standalone HTML document mirroring the
//! XLSX workbook's sections -- Delivered Summary, optional Module Summary,
//! optional LOC Velocity, then Detailed LOC Report -- each its own
//! collapsible `<details>` section (see `render_weighted_loc_breakdown_html`'s
//! original pattern, now used everywhere), collapsed by default so a
//! reader only opens the section they actually need -- see
//! `inject_heading_anchors`'s doc comment for how a Contents nav click
//! still auto-expands the right one -- with its own legend, plus (when
//! `--charts` is set) its own inline-SVG chart gallery placed directly
//! after the table it illustrates -- e.g. the LOC Velocity charts follow
//! the LOC Velocity table -- rather than one combined "Charts" section
//! for the whole document. The Delivered Summary's gallery also carries
//! the "Opened vs Merged PRs by Month" chart (Monthly Trends has no
//! table/section of its own in HTML).
use super::charts_svg::{svg_bar_chart, svg_bar_chart_log, svg_pareto_chart};
use super::legend::{
    churn_legend_columns, delivered_legend_columns, loc_velocity_legend_columns,
    module_legend_columns, report_and_open_prs_legend_columns,
    weighted_loc_breakdown_legend_columns, weighted_loc_breakdown_orientation, weighted_loc_legend,
};
use super::shared::{
    compute_serial_numbers, delivered_summary_headers, delivered_summary_rows, has_file_rows,
    has_open_file_rows, has_weighted_loc_rows, main_col_agg, main_row_values, main_table_headers,
    module_cell_i64, module_cell_u64, module_row_style_class, module_summary_headers,
    module_summary_rows, monthly_trend_rows, pareto_sort_and_accumulate, row_style_class,
    weighted_loc_breakdown_grand_total, weighted_loc_breakdown_rows_for_state,
};
use crate::rows::{Row, RowType};
use crate::weighted_loc::EffortWeights;

/// True for any row belonging to the Report table proper (see
/// `markdown::is_report_row`'s mirror in this renderer).
fn is_report_row(r: &Row) -> bool {
    !matches!(
        r.identity.row_type,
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

/// Renders one `<th>` for a `table.data-table` header row: plain
/// `<th>{label}</th>` when `agg` is empty, or `<th data-agg="{agg}">`
/// when it isn't -- `webtemplates::TableControlsScript`'s filter-apply code path
/// reads that attribute to decide whether/how to recompute the table's
/// GRAND TOTAL row from currently-visible rows (`"sum"`/`"sum2"` =
/// numeric sum, `"avg:N:D"` = sum(col N)/sum(col D), `"ratio"` = reads
/// each leaf row's own `data-num`/`data-den` cell attributes instead of
/// its visible text -- see `render_weighted_loc_breakdown_table_html`'s
/// "% PR Moved" column, whose true denominator isn't a displayed column).
/// No attribute at all (not even empty `data-agg=""`) for a non-numeric
/// column, so the recompute's `th.getAttribute('data-agg')` truthiness
/// check skips it with zero special-casing on the JS side.
///
/// "Title / File" (the Detailed LOC Report/Open-WIP-PRs tables' PR-link
/// column) also gets `class="sticky-col"` so it stays pinned to the left
/// edge on horizontal scroll -- see `.sticky-col` in `head.html` and the
/// matching `td class="sticky-col"` the Detailed Report/Open-WIP row
/// loops emit for the same column. The other three `th_tag` call sites
/// (Delivered/Module Summary) never pass this label, so they're
/// unaffected.
fn th_tag(label: &str, agg: &str) -> String {
    let class = if label == "Title / File" {
        " class=\"sticky-col\""
    } else {
        ""
    };
    if agg.is_empty() {
        format!("<th{class}>{}</th>", html_escape(label))
    } else {
        format!("<th{class} data-agg=\"{agg}\">{}</th>", html_escape(label))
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

    let cards: [(&str, String); 6] = [
        ("Contributors", contributors.to_string()),
        ("Delivered PRs", grand.prs.to_string()),
        ("Lines Added", grand.added.to_string()),
        ("Lines Removed", grand.removed.to_string()),
        ("Net Change", grand.net.to_string()),
        ("Closed PRs", grand.closed.to_string()),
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
        let categories: Vec<String> = user_rows.iter().map(|r| r.user.clone()).collect();

        out.push_str(&svg_bar_chart(
            "Delivered Lines Added vs Removed by User",
            &categories,
            &[
                (
                    "Delivered Lines Added",
                    user_rows.iter().map(|r| r.added as f64).collect(),
                ),
                (
                    "Delivered Lines Removed",
                    user_rows.iter().map(|r| r.removed as f64).collect(),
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
                    user_rows.iter().map(|r| r.prs as f64).collect(),
                ),
                (
                    "Closed PRs",
                    user_rows.iter().map(|r| r.closed as f64).collect(),
                ),
            ],
            false,
            "PR Count",
            0,
        ));

        {
            let (sorted_cats, sorted_vals, cumulative) = pareto_sort_and_accumulate(
                &categories,
                &user_rows
                    .iter()
                    .map(|r| r.total_change as f64)
                    .collect::<Vec<_>>(),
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
                    user_rows.iter().map(|r| r.chart.new_added as f64).collect(),
                ),
                (
                    "Modified Lines Added",
                    user_rows
                        .iter()
                        .map(|r| r.chart.modified_added as f64)
                        .collect(),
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
                user_rows.iter().map(|r| r.avg_per_pr).collect(),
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
                    user_rows.iter().map(|r| r.test_added as f64).collect(),
                ),
                (
                    "Production Lines Added",
                    user_rows
                        .iter()
                        .map(|r| r.production_added as f64)
                        .collect(),
                ),
            ],
            true,
            "Lines of Code",
            0,
        ));

        {
            let (sorted_cats, sorted_vals, cumulative) = pareto_sort_and_accumulate(
                &categories,
                &user_rows
                    .iter()
                    .map(|r| r.chart.total_effort_change as f64)
                    .collect::<Vec<_>>(),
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
        out.push_str(&render_elm_monthly_trends_mount(rows));
    }

    out.push_str("</div>\n");
    out
}

/// Replaces `svg_bar_chart("Opened vs Merged PRs by Month", ...)` with an
/// empty mount point plus its JSON flags payload: `Main.elm`
/// (`frontend/elm/src/MonthlyTrends.elm`) renders the actual chart client-side
/// via `terezka/elm-charts`, once `webtemplates::ElmAppScript`/`ElmMountScript`
/// (pushed once near the end of the document, see `render_html`) boot
/// `Elm.Main` into `#monthly-trends-chart-root` -- this is the Phase 3
/// vertical slice's one elm-rendered chart; every other tile in this gallery
/// is still the hand-rolled `charts_svg.rs` SVG.
///
/// The flags payload is the *whole* `rows` slice, not just the monthly trend
/// rows -- the same flat JSON array `--format json` emits and
/// `Decode.decodeRows` expects (`Main.elm`'s own doc comment) -- serialized
/// once per document even though only one chart consumes it yet, so later
/// phases adding more elm-rendered sections to the same mount don't need a
/// second flags payload.
///
/// `</script` is escaped to `<\/script` (a no-op to the JSON parser: `\/`
/// decodes to `/`) so no row's title/user/repo text can prematurely close
/// the `<script type="application/json">` tag this is embedded in.
fn render_elm_monthly_trends_mount(rows: &[Row]) -> String {
    let json = serde_json::to_string(rows).unwrap_or_default();
    let json = json.replace("</", "<\\/");
    // A plain server-rendered title, same text as the SVG chart it replaces
    // (`svg_bar_chart`'s own `<text>` title) -- elm-charts has no built-in
    // chart-title element, and duplicating that concern into `MonthlyTrends.elm`
    // isn't worth it when one `<h4>` here does the same job.
    format!(
        "<h4 class=\"chart-title\">Opened vs Merged PRs by Month</h4>\n<div id=\"monthly-trends-chart-root\"></div>\n<script type=\"application/json\" id=\"monthly-trends-chart-data\">{json}</script>\n"
    )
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
            .map(|b| {
                cell(b, user)
                    .and_then(|r| r.loc_velocity.as_ref().map(|lv| lv.prs_opened))
                    .unwrap_or(0) as f64
            })
            .collect();
        let merged: Vec<f64> = velocity_buckets
            .iter()
            .map(|b| {
                cell(b, user)
                    .and_then(|r| r.loc_velocity.as_ref().map(|lv| lv.prs_merged))
                    .unwrap_or(0) as f64
            })
            .collect();
        let added: Vec<f64> = velocity_buckets
            .iter()
            .map(|b| {
                cell(b, user)
                    .and_then(|r| r.loc_velocity.as_ref().map(|lv| lv.lines_added))
                    .unwrap_or(0) as f64
            })
            .collect();
        let removed: Vec<f64> = velocity_buckets
            .iter()
            .map(|b| {
                cell(b, user)
                    .and_then(|r| r.loc_velocity.as_ref().map(|lv| lv.lines_removed))
                    .unwrap_or(0) as f64
            })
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
    let (buckets, users, cells) = loc_velocity_pivot(rows);
    if buckets.is_empty() || users.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    out.push_str("<details>\n<summary><h2 style=\"display:inline\">LOC Velocity by User</h2></summary>\n<table class=\"data-table\">\n<thead><tr><th>User</th>");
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
                    let lv = r.loc_velocity.as_ref();
                    (
                        lv.map(|lv| lv.prs_opened).unwrap_or(0),
                        lv.map(|lv| lv.prs_merged).unwrap_or(0),
                        lv.map(|lv| lv.lines_added).unwrap_or(0),
                        lv.map(|lv| lv.lines_removed).unwrap_or(0),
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
        .filter(|r| matches!(r.identity.row_type, RowType::ChurnFile))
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
        "<table class=\"data-table\">\n<thead><tr><th class=\"sticky-col\">File</th><th>Churn %</th><th>Pre-PR Lines</th><th>Lines Added</th><th>Lines Removed</th><th>Total Change</th><th>PR #</th><th>PR State</th><th>User</th><th>Repo</th></tr></thead>\n<tbody>\n",
    );
    for r in &churn_rows {
        let churn_pct = r
            .churn
            .as_ref()
            .and_then(|c| c.churn_pct)
            .map(|p| format!("{p:.2}%"))
            .unwrap_or_else(|| "N/A".to_string());
        let pre_pr_lines = r
            .churn
            .as_ref()
            .and_then(|c| c.pre_pr_lines)
            .map(|v| v.to_string())
            .unwrap_or_else(|| "N/A".to_string());
        let file_cell = match r.identity.pr_url.as_deref() {
            Some(url) => format!(
                "<a class=\"pr-link\" href=\"{}\">{}</a>",
                html_escape(url),
                html_escape(r.file.as_ref().map(|f| f.path.as_str()).unwrap_or(""))
            ),
            None => html_escape(r.file.as_ref().map(|f| f.path.as_str()).unwrap_or("")),
        };
        out.push_str(&format!(
            "<tr><td class=\"sticky-col\">{file_cell}</td><td>{churn_pct}</td><td>{pre_pr_lines}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
            r.counts.total.added,
            r.counts.total.removed,
            r.counts.total.total_change,
            r.identity.pr_id.unwrap_or(0),
            html_escape(r.identity.pr_state.as_deref().unwrap_or("")),
            html_escape(&r.identity.user),
            html_escape(&r.identity.repo),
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
        "<table class=\"data-table\">\n<thead><tr><th class=\"sticky-col\">Title</th><th>User</th><th data-agg=\"sum2\">Production Pts</th><th data-agg=\"sum2\">Test Pts</th><th data-agg=\"sum2\">Formatting Pts</th><th data-agg=\"sum2\">Low Pts</th><th data-agg=\"sum2\">Medium-Low Pts</th><th data-agg=\"sum2\">Medium-High Pts</th><th data-agg=\"sum2\">High Pts</th><th data-agg=\"sum2\">Move Pts</th><th data-agg=\"sum2\">Copy Pts</th><th data-agg=\"sum\">Moved Lines</th><th data-agg=\"ratio\">% PR Moved</th><th data-agg=\"sum\">Cross-PR Moved Lines</th><th data-agg=\"sum\">Copied Lines</th><th data-agg=\"sum2\">New Pts</th><th data-agg=\"sum2\">Comment Pts</th><th data-agg=\"sum2\">Doc Pts</th><th data-agg=\"sum2\">Traceability Pts</th><th data-agg=\"sum2\">Added Points</th><th data-agg=\"sum2\">Removed Points</th><th>Repo</th></tr></thead>\n<tbody>\n",
    );
    for r in breakdown_rows {
        // Callers already filtered to `Some(_)` only.
        let Some(b) = r.weighted_loc.as_ref().and_then(|w| w.breakdown.as_ref()) else {
            continue;
        };
        let title = r.identity.title.as_deref().unwrap_or("");
        let title_cell = match r.identity.pr_url.as_deref() {
            Some(url) => format!(
                "<a class=\"pr-link\" href=\"{}\">{}</a>",
                html_escape(url),
                html_escape(title)
            ),
            None => html_escape(title),
        };
        out.push_str(&format!(
            "<tr><td class=\"sticky-col\">{title_cell}</td><td>{}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{}</td><td data-num=\"{}\" data-den=\"{}\">{:.2}%</td><td>{}</td><td>{}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{}</td></tr>\n",
            html_escape(&r.identity.user),
            b.artifact.production_points,
            b.artifact.test_points,
            b.novelty.formatting_points,
            b.novelty.low_points,
            b.novelty.medium_low_points,
            b.novelty.medium_high_points,
            b.novelty.high_points,
            b.novelty.move_points,
            b.novelty.copy_points,
            b.moved_lines,
            b.moved_lines,
            b.pr_touched_lines,
            b.move_pct(),
            b.moved_lines_cross_pr,
            b.copied_lines,
            b.novelty.new_points,
            b.artifact.comment_points,
            b.artifact.doc_points,
            b.artifact.traceability_points,
            b.rollup.added_points,
            b.rollup.removed_points,
            html_escape(&r.identity.repo),
        ));
    }
    let g = weighted_loc_breakdown_grand_total(breakdown_rows);
    out.push_str(&format!(
        "<tr class=\"grand-total\"><td class=\"sticky-col\">GRAND TOTAL</td><td></td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{}</td><td>{:.2}%</td><td>{}</td><td>{}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td></td></tr>\n",
        g.artifact.production_points,
        g.artifact.test_points,
        g.novelty.formatting_points,
        g.novelty.low_points,
        g.novelty.medium_low_points,
        g.novelty.medium_high_points,
        g.novelty.high_points,
        g.novelty.move_points,
        g.novelty.copy_points,
        g.moved_lines,
        g.move_pct(),
        g.moved_lines_cross_pr,
        g.copied_lines,
        g.novelty.new_points,
        g.artifact.comment_points,
        g.artifact.doc_points,
        g.artifact.traceability_points,
        g.rollup.added_points,
        g.rollup.removed_points,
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

/// Renders the "Coefficients (Weighted Change Score)" reference as one
/// small sub-table per weight category, instead of the dense
/// pipe-separated paragraph CSV/Markdown render for the same reference
/// (XLSX also now uses a tabular form, via `legend::weighted_loc_coefficients_tables`)
/// -- each table's own narrow column set (Bucket/
/// Weight/Applies When, etc.) is far faster to scan than one long run-on
/// line. Takes the actual resolved `EffortWeights` this run used (built-in
/// `Default` merged with any `effort_weights:` config override in
/// `report_settings.yaml`), not a hardcoded default, so the numbers shown
/// always match the coefficients that actually produced this report.
fn render_coefficients_html(w: &EffortWeights) -> String {
    let mut out = String::new();
    out.push_str("<h3>Coefficients (Weighted Change Score)</h3>\n");
    out.push_str(
        "<p>These are the actual coefficients used to produce this report -- the model's \
         built-in defaults merged with any <code>effort_weights:</code> override from \
         <code>report_settings.yaml</code>.</p>\n",
    );

    out.push_str(&html_coefficients_table(
        "Novelty Bucket Weights (Added Points)",
        Some("Keyed by edit_fraction, the share of a change unit's tokens that changed."),
        &["Bucket", "Weight", "Applies When"],
        &[
            vec![
                "Formatting".to_string(),
                format!("{:.2}", w.buckets.bucket_formatting),
                "Whitespace/reflow only".to_string(),
            ],
            vec![
                "Low".to_string(),
                format!("{:.2}", w.buckets.bucket_low),
                format!("edit_fraction < {:.0}%", w.buckets.threshold_low * 100.0),
            ],
            vec![
                "Medium-Low".to_string(),
                format!("{:.2}", w.buckets.bucket_medium_low),
                format!(
                    "edit_fraction < {:.0}%",
                    w.buckets.threshold_medium_low * 100.0
                ),
            ],
            vec![
                "Medium-High".to_string(),
                format!("{:.2}", w.buckets.bucket_medium_high),
                format!(
                    "edit_fraction < {:.0}%",
                    w.buckets.threshold_medium_high * 100.0
                ),
            ],
            vec![
                "High".to_string(),
                format!("{:.2}", w.buckets.bucket_high),
                format!(
                    "edit_fraction >= {:.0}%",
                    w.buckets.threshold_medium_high * 100.0
                ),
            ],
            vec![
                "Move".to_string(),
                format!("{:.2}", w.buckets.bucket_move),
                "Whole-file move/rename, reused content".to_string(),
            ],
            vec![
                "New".to_string(),
                format!("{:.2}", w.buckets.bucket_new),
                "No match anywhere".to_string(),
            ],
        ],
    ));

    out.push_str(&html_coefficients_table(
        "Complexity Multiplier",
        Some(&format!(
            "Stacks on the bucket weight above; result capped at {:.2}.",
            w.complexity.complexity_cap
        )),
        &["Complexity", "Multiplier"],
        &[
            vec![
                "Plain".to_string(),
                format!("{:.2}", w.complexity.complexity_plain),
            ],
            vec![
                "Branching".to_string(),
                format!("{:.2}", w.complexity.complexity_branch),
            ],
            vec![
                "Nested".to_string(),
                format!("{:.2}", w.complexity.complexity_nested),
            ],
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
            vec![
                "Production".to_string(),
                format!("{:.2}", w.content.factor_production),
            ],
            vec!["Test".to_string(), format!("{:.2}", w.content.factor_test)],
            vec![
                "Comment".to_string(),
                format!("{:.2}", w.content.factor_comment),
            ],
            vec!["Doc".to_string(), format!("{:.2}", w.content.factor_doc)],
            vec![
                "Blank".to_string(),
                format!("{:.2}", w.content.factor_blank),
            ],
        ],
    ));

    out.push_str(&html_coefficients_table(
        "Removed Points",
        None,
        &["Coefficient", "Weight", "Applies To"],
        &[vec![
            "removed_content_weight (flat)".to_string(),
            format!("{:.2}", w.content.removed_content_weight),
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
            format!("{:.2}", w.traceability.traceability_weight),
            "Off by default -- empty effort_weights.traceability.traceability_tag_patterns unless your \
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
            format!("{:.2}", w.complexity.tokens_per_unit),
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
/// convention as `render_churn_html`. With `charts: true` and at least
/// one Merged PR scored, also adds a chart gallery (see
/// `render_weighted_loc_breakdown_charts_html`) right after the legend/
/// coefficients, same "charts follow the table they illustrate" placement
/// as `render_loc_velocity_html`'s own gallery -- merged PRs only, same
/// "delivered effort" convention as every other chart in this report, so
/// declined/closed effort stays table-only here too. XLSX/HTML only (see
/// `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 11 "corrected scope") --
/// CSV/Markdown never get this section.
fn render_weighted_loc_breakdown_html(
    rows: &[Row],
    charts: bool,
    weights: &EffortWeights,
) -> String {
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
    out.push_str(&html_legend_section(
        &weighted_loc_breakdown_legend_columns(),
    ));
    out.push_str(&render_coefficients_html(weights));
    if charts && !merged_rows.is_empty() {
        out.push_str(&render_weighted_loc_breakdown_charts_html(&merged_rows));
    }
    out.push_str("</details>\n");
    out
}

/// The "Weighted Change Breakdown" section's own chart gallery -- one
/// chart per dimension of the weighted-LOC model, merged PRs only (see
/// `render_weighted_loc_breakdown_html`'s doc comment for the scope
/// rationale), mirroring the XLSX "Weighted Change Breakdown" sheet's own
/// gallery exactly (see `write_weighted_loc_breakdown_charts`): same
/// titles, same data, same order -- Novelty, Net Direction, Reuse Volume,
/// Move Locality, then Artifact placed last per the user's explicit
/// reconciliation request, followed by a dedicated Production-vs-Test-
/// only chart as the explicit reconciliation view. Since this is one
/// summed total rather than a per-user/per-bucket breakdown, every chart
/// has a single category ("Merged PRs") with one series per segment,
/// rather than the "one bar per user/bucket" shape every other gallery in
/// this file uses.
fn render_weighted_loc_breakdown_charts_html(merged_rows: &[&Row]) -> String {
    let g = weighted_loc_breakdown_grand_total(merged_rows);
    let cats = vec!["Merged PRs".to_string()];

    let mut out = String::new();
    out.push_str("<h3>Charts</h3>\n<div class=\"charts\">\n");

    // Grouped (not stacked) with a log-scale y-axis: these 8 segments
    // routinely span several orders of magnitude (e.g. "Low" ~970 next
    // to "New" ~110,000), where a linear or stacked chart reduces the
    // small segments to invisible sub-pixel slivers. See
    // `svg_bar_chart_log`'s own doc comment.
    out.push_str(&svg_bar_chart_log(
        "Effort by Novelty (Merged PRs)",
        &cats,
        &[
            ("Formatting", vec![g.novelty.formatting_points]),
            ("Low", vec![g.novelty.low_points]),
            ("Medium-Low", vec![g.novelty.medium_low_points]),
            ("Medium-High", vec![g.novelty.medium_high_points]),
            ("High", vec![g.novelty.high_points]),
            ("Move", vec![g.novelty.move_points]),
            ("Copy", vec![g.novelty.copy_points]),
            ("New", vec![g.novelty.new_points]),
        ],
        "Points",
        2,
    ));

    // Grouped/log-scale, same reasoning as Novelty/Move Locality/Artifact:
    // `removed_points` is routinely a small fraction of `added_points`
    // for a healthy delivery stream, so a linear or stacked chart can
    // flatten it to an invisible sliver next to Added.
    out.push_str(&svg_bar_chart_log(
        "Net Effort Direction (Merged PRs)",
        &cats,
        &[
            ("Added Points", vec![g.rollup.added_points]),
            ("Removed Points", vec![g.rollup.removed_points]),
        ],
        "Points",
        2,
    ));

    // Grouped/log-scale, same as Move Locality below: copied lines are
    // routinely a small fraction of moved lines (or vice versa), so a
    // linear or stacked chart can reduce one side to an invisible
    // sliver next to the other.
    out.push_str(&svg_bar_chart_log(
        "Reuse Volume: Moved vs Copied Lines (Merged PRs)",
        &cats,
        &[
            ("Moved Lines", vec![g.moved_lines as f64]),
            ("Copied Lines", vec![g.copied_lines as f64]),
        ],
        "Lines",
        0,
    ));

    // Grouped/log-scale, same as Novelty/Artifact above: cross-PR moves
    // are routinely a small fraction of in-PR-only moves (or vice versa),
    // so a linear or stacked chart can reduce one side to an invisible
    // sliver next to the other.
    out.push_str(&svg_bar_chart_log(
        "Move Locality (Merged PRs)",
        &cats,
        &[
            ("Cross-PR Moved Lines", vec![g.moved_lines_cross_pr as f64]),
            (
                "In-PR-only Moved Lines",
                vec![(g.moved_lines.saturating_sub(g.moved_lines_cross_pr)) as f64],
            ),
        ],
        "Lines",
        0,
    ));

    // Same grouped/log-scale treatment as Novelty above -- Traceability
    // is routinely near-zero next to Production/Test.
    out.push_str(&svg_bar_chart_log(
        "Effort by Artifact Category (Merged PRs)",
        &cats,
        &[
            ("Production", vec![g.artifact.production_points]),
            ("Test", vec![g.artifact.test_points]),
            ("Comment", vec![g.artifact.comment_points]),
            ("Doc", vec![g.artifact.doc_points]),
            ("Traceability", vec![g.artifact.traceability_points]),
        ],
        "Points",
        2,
    ));

    // Grouped/log-scale, same reasoning as Artifact above: Test points
    // are routinely a small fraction of Production points (or vice
    // versa), so a linear chart can reduce one side to an invisible
    // sliver next to the other.
    out.push_str(&svg_bar_chart_log(
        "Reconciliation: Production vs Test Effort (Merged PRs)",
        &cats,
        &[
            ("Production Points", vec![g.artifact.production_points]),
            ("Test Points", vec![g.artifact.test_points]),
        ],
        "Points",
        2,
    ));

    out.push_str("</div>\n");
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
pub(super) fn render_html(rows: &[Row], charts: bool, weights: &EffortWeights) -> String {
    // Built without the `webtemplates::HeadTemplate`/`<h1>` wrapper so `inject_heading_anchors`
    // only has to scan the section content itself; the wrapper (plus the
    // "Contents" nav built from what that scan finds) is assembled around
    // `out` once all sections are in it, below.
    let mut out = String::new();
    let include_file_status = has_file_rows(rows);
    let serials = compute_serial_numbers(rows);

    out.push_str(
        "<details>\n<summary><h2 style=\"display:inline\">Delivered (Merged) Summary</h2></summary>\n<table class=\"data-table\">\n<thead><tr>",
    );
    // "Avg Delivered Lines/PR" (index 8) recomputes as sum(col 4, "Delivered
    // Lines Added") / sum(col 1, "Delivered PRs") -- see `th_tag`'s doc
    // comment for the `avg:N:D` grammar.
    const DELIVERED_SUMMARY_AGG: [&str; 10] = [
        "", "sum", "sum", "sum", "sum", "sum", "sum", "sum", "avg:4:1", "sum",
    ];
    for (h, agg) in delivered_summary_headers()
        .iter()
        .zip(DELIVERED_SUMMARY_AGG)
    {
        out.push_str(&th_tag(h, agg));
    }
    out.push_str("</tr></thead>\n<tbody>\n");
    for entry in delivered_summary_rows(rows) {
        let class_attr = if entry.user == "GRAND TOTAL" {
            " class=\"grand-total\""
        } else {
            ""
        };
        let prs = entry.prs;
        let production_added = entry.production_added;
        let test_added = entry.test_added;
        let added = entry.added;
        let removed = entry.removed;
        let net = entry.net;
        let total_change = entry.total_change;
        let avg_per_pr = entry.avg_per_pr;
        let closed = entry.closed;
        out.push_str(&format!(
            "<tr{class_attr}><td>{}</td><td>{prs}</td><td>{production_added}</td><td>{test_added}</td><td>{added}</td><td>{removed}</td><td>{net}</td><td>{total_change}</td><td>{avg_per_pr:.2}</td><td>{closed}</td></tr>\n",
            html_escape(&entry.user)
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
            "<details>\n<summary><h2 style=\"display:inline\">Module Summary</h2></summary>\n<table class=\"data-table\">\n<thead><tr>",
        );
        const MODULE_SUMMARY_AGG: [&str; 10] = [
            "", "sum", "sum", "sum", "sum", "sum", "sum", "sum", "sum", "sum",
        ];
        for (h, agg) in module_summary_headers().iter().zip(MODULE_SUMMARY_AGG) {
            out.push_str(&th_tag(h, agg));
        }
        out.push_str("</tr></thead>\n<tbody>\n");
        for entry in &module_rows {
            let class_attr = module_row_style_class(entry)
                .map(|c| format!(" class=\"{c}\""))
                .unwrap_or_default();
            let delivered_prs = module_cell_u64(entry.delivered.prs);
            let delivered_files = module_cell_u64(entry.delivered.files);
            let delivered_added = module_cell_i64(entry.delivered.added);
            let delivered_removed = module_cell_i64(entry.delivered.removed);
            let delivered_net = module_cell_i64(entry.delivered.net);
            let closed_prs = module_cell_u64(entry.closed.prs);
            let total_added = module_cell_i64(entry.closed.added);
            let total_removed = module_cell_i64(entry.closed.removed);
            let total_net = module_cell_i64(entry.closed.net);
            out.push_str(&format!(
                "<tr{class_attr}><td>{}</td><td>{delivered_prs}</td><td>{delivered_files}</td><td>{delivered_added}</td><td>{delivered_removed}</td><td>{delivered_net}</td><td>{closed_prs}</td><td>{total_added}</td><td>{total_removed}</td><td>{total_net}</td></tr>\n",
                html_escape(&entry.meta.module)
            ));
        }
        out.push_str("</tbody>\n</table>\n");
        out.push_str(&html_legend_section(&module_legend_columns()));
        out.push_str("</details>\n");
    }

    out.push_str(&render_loc_velocity_html(rows, charts));
    out.push_str(&render_churn_html(rows));
    out.push_str(&render_weighted_loc_breakdown_html(rows, charts, weights));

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
        "<details>\n<summary><h2 style=\"display:inline\">Detailed LOC Report</h2></summary>\n<table class=\"data-table\">\n<thead><tr>",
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
        let class_attr = row_style_class(r.identity.row_type)
            .map(|c| format!(" class=\"{c}\""))
            .unwrap_or_default();
        out.push_str(&format!("<tr{class_attr}>"));
        let (cells, pr_url) =
            main_row_values(r, include_file_status, include_weighted_loc, *serial);
        for (i, c) in cells.iter().enumerate() {
            // "Title / File" is cell index 2; when a PR URL exists, make
            // the title itself the clickable link straight through to
            // Bitbucket, rather than a separate trailing link column.
            // `sticky-col` (matching this column's `th_tag`) pins it to
            // the left edge on horizontal scroll, so a reader scrolled
            // deep into the table can still see which PR a row is.
            if i == 2 {
                let cell = match &pr_url {
                    Some(url) => format!(
                        "<a class=\"pr-link\" href=\"{}\">{}</a>",
                        html_escape(url),
                        html_escape(c)
                    ),
                    None => html_escape(c),
                };
                out.push_str(&format!("<td class=\"sticky-col\">{cell}</td>"));
                continue;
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
            "<details>\n<summary><h2 style=\"display:inline\">Open/WIP PRs</h2></summary>\n<table class=\"data-table\">\n<thead><tr>",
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
            let class_attr = row_style_class(r.identity.row_type)
                .map(|c| format!(" class=\"{c}\""))
                .unwrap_or_default();
            out.push_str(&format!("<tr{class_attr}>"));
            let (cells, pr_url) = main_row_values(r, open_include_file_status, false, *serial);
            for (i, c) in cells.iter().enumerate() {
                if i == 2 {
                    let cell = match &pr_url {
                        Some(url) => format!(
                            "<a class=\"pr-link\" href=\"{}\">{}</a>",
                            html_escape(url),
                            html_escape(c)
                        ),
                        None => html_escape(c),
                    };
                    out.push_str(&format!("<td class=\"sticky-col\">{cell}</td>"));
                    continue;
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
    doc.push_str(&crate::webtemplates::HeadTemplate::render_static(
        "LOC Report",
    ));
    doc.push_str("<body>\n<h1>LOC Report</h1>\n");
    doc.push_str(&crate::webtemplates::ThemeToggleButton::render_static());
    doc.push_str(&render_kpi_stats_html(rows));
    doc.push_str(&render_toc_html(&toc));
    doc.push_str(&body_with_ids);
    doc.push_str(&crate::webtemplates::TableControlsScript::render_static());
    doc.push_str(&crate::webtemplates::ThemeToggleScript::render_static());
    // Only pulled in when there's actually a `#monthly-trends-chart-root` to
    // mount into (`render_elm_monthly_trends_mount`'s own `charts &&` gate,
    // mirrored here) -- otherwise this ~100KB compiled Elm bundle would bloat
    // every HTML report even when it has nothing to render.
    if charts && has_monthly_trend_rows(rows) {
        doc.push_str(&crate::webtemplates::ElmAppScript::render_static());
        doc.push_str(&crate::webtemplates::ElmMountScript::render_static());
    }
    doc.push_str("</body>\n</html>\n");
    doc
}

/// Whether `render_delivered_charts_html` has any month to chart at all
/// (same `m != "TOTAL"` filter as its own `month_rows`) -- `render_html`
/// uses this to decide whether the Elm app bundle is worth loading.
fn has_monthly_trend_rows(rows: &[Row]) -> bool {
    monthly_trend_rows(rows)
        .iter()
        .any(|(m, _, _)| m != "TOTAL")
}

#[cfg(test)]
mod tests;
