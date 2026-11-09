//! The `.html`/`.htm` outfile renderer: a standalone HTML document mirroring the
//! XLSX workbook's sections -- Delivered Summary, optional Module Summary,
//! then Report -- each with its own legend, plus one combined "Charts"
//! gallery (as inline SVG) when `--charts` is set: the same seven charts
//! as the XLSX Delivered sheet, plus the "Opened vs Merged PRs by Month"
//! chart (Monthly Trends has no table/section of its own in HTML).
use super::charts_svg::{svg_bar_chart, svg_pareto_chart};
use super::legend::{
    churn_legend_columns, delivered_legend_columns, loc_velocity_legend_columns,
    module_legend_columns, open_prs_legend_columns, report_legend_columns,
    weighted_loc_breakdown_legend_columns, weighted_loc_breakdown_orientation,
    weighted_loc_coefficients_legend, weighted_loc_legend,
};
use super::shared::{
    compute_serial_numbers, delivered_summary_display_values, delivered_summary_headers,
    delivered_summary_rows, has_file_rows, has_open_file_rows, has_weighted_loc_rows,
    main_row_values, main_table_headers,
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

/// Renders one table's own "Column | Meaning" legend as its own small
/// `<h3>Legend</h3>` table immediately below it -- each of the three
/// tables (Delivered (Merged) Summary, Report, Module Summary) gets its
/// own legend covering only the columns it actually shows, instead of one
/// combined legend at the end of the document covering every column
/// across every table.
fn html_legend_section(columns: &[(&'static str, &'static str)]) -> String {
    let mut out = String::new();
    out.push_str(
        "<h3>Legend</h3>\n<table>\n<thead><tr><th>Column</th><th>Meaning</th></tr></thead>\n<tbody>\n",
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

pub(super) const HTML_HEAD: &str = r#"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>LOC Report</title>
<style>
  body { font-family: sans-serif; }
  h1, h2, h3 { font-family: sans-serif; }
  table { border-collapse: collapse; margin-bottom: 2em; }
  th, td { border: 1px solid #ccc; padding: 4px 8px; text-align: left; white-space: nowrap; }
  th { font-weight: bold; background-color: #f0f0f0; }
  tr.subtotal td { font-weight: bold; background-color: #DCE6F1; }
  tr.total td { font-weight: bold; background-color: #B8CCE4; }
  tr.grand-total td { font-weight: bold; background-color: #8EA9DB; }
  tr.file-row td { background-color: #F2F2F2; }
  tr.module-no-activity td { color: #B00000; background-color: #FDECEA; }
  a.pr-link { color: #0563C1; text-decoration: underline; }
  div.charts { display: flex; flex-wrap: wrap; gap: 1em; margin-bottom: 2em; }
  div.charts svg { border: 1px solid #ccc; }
</style>
</head>
"#;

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
/// Each half renders independently of the other being present (e.g. no
/// delivered users but trend data still draws just that one chart, and
/// vice versa), and the whole function returns empty only when neither
/// has anything to draw.
fn render_charts_html(rows: &[Row]) -> String {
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

    // Same "needs at least two buckets for a meaningful trend" gate as
    // the XLSX LOC Velocity charts (see `write_loc_velocity_charts`).
    let (velocity_buckets, velocity_users, velocity_cells) = loc_velocity_pivot(rows);
    let draw_velocity_charts = velocity_buckets.len() >= 2 && !velocity_users.is_empty();

    if user_rows.is_empty() && month_rows.is_empty() && !draw_velocity_charts {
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

    if draw_velocity_charts {
        let categories: Vec<String> = velocity_buckets.iter().map(|b| b.to_string()).collect();
        let cell = |bucket: &str, user: &str| velocity_cells.get(&(bucket, user)).copied();

        let mut pr_series: Vec<(String, Vec<f64>)> = Vec::new();
        let mut loc_series: Vec<(String, Vec<f64>)> = Vec::new();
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
            pr_series.push((format!("{user} - Opened"), opened));
            pr_series.push((format!("{user} - Merged"), merged));
            loc_series.push((format!("{user} - Added"), added));
            loc_series.push((format!("{user} - Removed"), removed));
        }

        let pr_series_ref: Vec<(&str, Vec<f64>)> =
            pr_series.iter().map(|(n, v)| (n.as_str(), v.clone())).collect();
        out.push_str(&svg_bar_chart(
            "PRs Opened & Merged by User per Bucket",
            &categories,
            &pr_series_ref,
            false,
            "PR Count",
            0,
        ));

        let loc_series_ref: Vec<(&str, Vec<f64>)> =
            loc_series.iter().map(|(n, v)| (n.as_str(), v.clone())).collect();
        out.push_str(&svg_bar_chart(
            "Lines Added vs Removed by User per Bucket",
            &categories,
            &loc_series_ref,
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
/// `<h2>`/table/legend, mirroring the XLSX workbook's dedicated "LOC
/// Velocity" sheet (same pivot shape: one row per user, a "PRs Opened /
/// PRs Merged / Added / Removed" column group per bucket) -- only added
/// when at least one `LocVelocity` row is present (i.e. `--bucket` was
/// used). Placed right after Module Summary and ahead of Report, same
/// sheet-order precedent as XLSX (`write_loc_velocity_sheet` is written
/// right after `write_module_summary_sheet` and before the "LOC Report"
/// sheet).
fn render_loc_velocity_html(rows: &[Row]) -> String {
    let (buckets, users, cells) = loc_velocity_pivot(rows);
    if buckets.is_empty() || users.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    out.push_str("<h2>LOC Velocity by User</h2>\n<table>\n<thead><tr><th>User</th>");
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
        "<table>\n<thead><tr><th>File</th><th>Churn %</th><th>Pre-PR Lines</th><th>Lines Added</th><th>Lines Removed</th><th>Total Change</th><th>PR #</th><th>PR State</th><th>User</th><th>Repo</th></tr></thead>\n<tbody>\n",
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
/// scoped to just this subset. Empty string for an empty `breakdown_rows`
/// (caller skips the state entirely rather than rendering an empty
/// table).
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
        "<table>\n<thead><tr><th>Title</th><th>User</th><th>Production Pts</th><th>Test Pts</th><th>Formatting Pts</th><th>Low Pts</th><th>Medium-Low Pts</th><th>Medium-High Pts</th><th>High Pts</th><th>Move Pts</th><th>Moved Lines</th><th>% PR Moved</th><th>New Pts</th><th>Comment Pts</th><th>Doc Pts</th><th>Traceability Pts</th><th>Added Points</th><th>Removed Points</th><th>Repo</th></tr></thead>\n<tbody>\n",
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
            "<tr><td>{title_cell}</td><td>{}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{}</td><td>{:.2}%</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{}</td></tr>\n",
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
    out.push_str(&html_plain_lines(&weighted_loc_breakdown_orientation()));
    out.push_str(&render_weighted_loc_breakdown_table_html(
        "Merged PRs",
        &merged_rows,
    ));
    out.push_str(&render_weighted_loc_breakdown_table_html(
        "Closed PRs",
        &closed_rows,
    ));
    out.push_str(&html_legend_section(&weighted_loc_breakdown_legend_columns()));
    out.push_str(&html_plain_lines(&weighted_loc_coefficients_legend()));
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
    let mut out = String::new();
    out.push_str(HTML_HEAD);
    out.push_str("<body>\n<h1>LOC Report</h1>\n");
    let include_file_status = has_file_rows(rows);
    let serials = compute_serial_numbers(rows);

    out.push_str("<h2>Delivered (Merged) Summary</h2>\n<table>\n<thead><tr>");
    for h in delivered_summary_headers() {
        out.push_str(&format!("<th>{}</th>", html_escape(h)));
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
        out.push_str(&render_charts_html(rows));
    }

    let module_rows = module_summary_rows(rows);
    if !module_rows.is_empty() {
        out.push_str("<h2>Module Summary</h2>\n<table>\n<thead><tr>");
        for h in module_summary_headers() {
            out.push_str(&format!("<th>{}</th>", html_escape(h)));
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
    }

    out.push_str(&render_loc_velocity_html(rows));
    out.push_str(&render_churn_html(rows));
    out.push_str(&render_weighted_loc_breakdown_html(rows));

    // Monthly Trends has no section of its own anymore: chart-only, and
    // its chart is folded into the one "Charts" gallery above (see
    // `render_charts_html`) rather than getting a second "<h2>"/"Charts"
    // heading pair, and it carries no separate legend -- the chart's own
    // inline per-series legend (drawn by `svg_bar_chart` itself) is
    // already everything a reader needs, since there's no data table
    // left for a Column/Meaning legend to describe.
    let include_weighted_loc = has_weighted_loc_rows(rows);
    out.push_str("<h2>Report</h2>\n<table>\n<thead><tr>");
    for h in main_table_headers(include_file_status, include_weighted_loc) {
        out.push_str(&format!("<th>{}</th>", html_escape(h)));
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
    out.push_str(&html_legend_section(&report_legend_columns()));
    if include_weighted_loc {
        out.push_str(&html_plain_lines(&weighted_loc_legend()));
    }

    if rows.iter().any(is_open_row) {
        let open_include_file_status = has_open_file_rows(rows);
        out.push_str("<h2>Open/WIP PRs</h2>\n<table>\n<thead><tr>");
        for h in main_table_headers(open_include_file_status, false) {
            out.push_str(&format!("<th>{}</th>", html_escape(h)));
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
        out.push_str(&html_legend_section(&open_prs_legend_columns()));
    }

    out.push_str("</body>\n</html>\n");

    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::super::test_fixtures::sample_rows;
    use super::*;

    #[test]
    fn html_has_three_tables_with_expected_content() {
        let text = render_html(&sample_rows(), false);
        assert!(text.contains("<h2>Report</h2>"));
        assert!(text.contains("<h2>Delivered (Merged) Summary</h2>"));
        // No combined "<h2>Legend</h2>" section anymore -- each table gets
        // its own "<h3>Legend</h3>" sub-section right below it instead.
        assert!(!text.contains("<h2>Legend</h2>"));
        assert_eq!(text.matches("<h3>Legend</h3>").count(), 2);
        assert!(text.contains("<th>User</th>"));
        assert!(text.contains("<th>Added (Test)</th>"));
        assert!(text.contains("<th>Added (Production)</th>"));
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
        let summary_idx = text.find("<h2>Delivered (Merged) Summary</h2>").unwrap();
        let report_idx = text.find("<h2>Report</h2>").unwrap();
        assert!(summary_idx < report_idx);
        // Delivered Summary headers: Production/Test right after Delivered
        // PRs, no New/Modified Lines Added columns. Its own legend
        // (between it and Report) covers only Delivered columns.
        let summary_section = &text[summary_idx..report_idx];
        assert!(summary_section.contains(
            "<th>User</th><th>Delivered PRs</th><th>Production Lines Added</th><th>Test Lines Added</th>"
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
        assert!(text.contains("<h2>Module Summary</h2>"));
        assert!(text.contains("<th>Module</th><th>Delivered PRs</th><th>Delivered Files</th>"));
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
        let summary_idx = text.find("<h2>Delivered (Merged) Summary</h2>").unwrap();
        let module_idx = text.find("<h2>Module Summary</h2>").unwrap();
        let report_idx = text.find("<h2>Report</h2>").unwrap();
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
        assert!(!text.contains("<h2>Monthly Trends</h2>"));
        assert!(text.contains("Opened vs Merged PRs by Month"));
        // Exactly one "Charts" gallery in the whole document.
        assert_eq!(text.matches("<h3>Charts</h3>").count(), 1);
        let charts_idx = text.find("<h3>Charts</h3>").unwrap();
        let report_idx = text.find("<h2>Report</h2>").unwrap();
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
        let summary_idx = text.find("<h2>Delivered (Merged) Summary</h2>").unwrap();
        let charts_idx = text.find("<h3>Charts</h3>").unwrap();
        let report_idx = text.find("<h2>Report</h2>").unwrap();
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
        assert!(!text.contains("<h2>Open/WIP PRs</h2>"));
    }

    #[test]
    fn html_renders_open_prs_section_after_report_when_present() {
        use super::super::test_fixtures::sample_open_rows;
        let mut rows = sample_rows();
        rows.extend(sample_open_rows());

        let text = render_html(&rows, false);
        assert!(text.contains("<h2>Open/WIP PRs</h2>"));
        assert!(text.contains("refactor telemetry pipeline"));
        assert!(text.contains("src/telemetry.py"));
        assert_eq!(text.matches("<h3>Legend</h3>").count(), 3);

        let report_idx = text.find("<h2>Report</h2>").unwrap();
        let open_idx = text.find("<h2>Open/WIP PRs</h2>").unwrap();
        assert!(open_idx > report_idx);

        let report_section = &text[report_idx..open_idx];
        assert!(!report_section.contains("refactor telemetry pipeline"));

        let open_legend_idx = text.rfind("<h3>Legend</h3>").unwrap();
        assert!(open_legend_idx > open_idx);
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
        assert!(text.contains("<h2>LOC Velocity by User</h2>"));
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
        let velocity_idx = text.find("<h2>LOC Velocity by User</h2>").unwrap();
        let report_idx = text.find("<h2>Report</h2>").unwrap();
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
        assert!(text.contains("PRs Opened &amp; Merged by User per Bucket"));
        assert!(text.contains("Lines Added vs Removed by User per Bucket"));
        assert!(text.contains("Krishna Addepalli - Opened"));
        assert!(text.contains("Krishna Addepalli - Merged"));
        assert!(text.contains("Bhargav Nammi - Added"));
        assert!(text.contains("Bhargav Nammi - Removed"));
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
        // Collapsed by default -- no `open` attribute on `<details>`.
        assert!(text.contains("<details>\n<summary>"));
        assert!(!text.contains("<details open>"));
        assert!(text.contains("High-Churn Files (3 files)"));
        assert!(text.contains("src/hotspot.py"));
        assert!(text.contains("100.00%"));
        assert!(text.contains("src/existing.py"));
        assert!(text.contains("2.00%"));
        // Binary/untrackable file: churn is 0.00%, never N/A.
        assert!(text.contains("assets/logo.png"));
        assert!(text.contains("0.00%"));

        // Must come before the Report section, must not leak into it.
        let churn_idx = text.find("High-Churn Files").unwrap();
        let report_idx = text.find("<h2>Report</h2>").unwrap();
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

        // Must come before the Report section, must not leak into it.
        let breakdown_idx = text.find("Weighted Change Breakdown").unwrap();
        let report_idx = text.find("<h2>Report</h2>").unwrap();
        assert!(breakdown_idx < report_idx);

        let breakdown_section = &text[breakdown_idx..report_idx];
        // Orientation blurb comes before either table.
        let orientation_idx = breakdown_section.find("How to read this table:").unwrap();
        let merged_idx = breakdown_section.find("<h3>Merged PRs (1)</h3>").unwrap();
        assert!(orientation_idx < merged_idx);
        // Two separate tables, one row each, title text leading.
        assert!(breakdown_section.contains("<h3>Merged PRs (1)</h3>"));
        assert!(breakdown_section.contains("<h3>Closed PRs (1)</h3>"));
        assert!(breakdown_section.contains("Refactor move-detection scoring"));
        assert!(breakdown_section.contains("Attempt async retry rework (declined)"));
        // PR 202 scored "unavailable" (no breakdown) -- must not appear.
        assert!(!breakdown_section.contains("Bump dependency pin"));
        // Title leads the per-category columns, Production Pts/Test Pts next.
        // No "PR State" column -- implied by which table ("Merged PRs"/
        // "Closed PRs") a row appears in. Repo moves to the end.
        assert!(breakdown_section.contains(
            "<th>Title</th><th>User</th><th>Production Pts</th><th>Test Pts</th><th>Formatting Pts</th>"
        ));
        assert!(breakdown_section.contains("<th>Removed Points</th><th>Repo</th></tr>"));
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
}
