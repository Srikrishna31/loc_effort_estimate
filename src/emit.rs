use crate::cli::OutputFormat;
use crate::rows::{Row, RowType};
use anyhow::Result;
use rust_xlsxwriter::{
    Chart, ChartDataLabel, ChartLegendPosition, ChartType, Color, Format, Workbook,
};
use std::fs;

pub fn emit(rows: &[Row], fmt: OutputFormat, outfile: Option<&str>, charts: bool) -> Result<()> {
    match fmt {
        OutputFormat::Xlsx => {
            let Some(path) = outfile else {
                eprintln!("ERROR: --outfile is required for --output xlsx");
                std::process::exit(1);
            };
            write_xlsx(rows, path, charts)?;
            eprintln!("Written to {path}");
        }
        OutputFormat::Json => {
            let text = serde_json::to_string_pretty(rows)?;
            write_text(&text, outfile)?;
        }
        OutputFormat::Csv => {
            let text = render_csv(rows)?;
            write_text(&text, outfile)?;
        }
        OutputFormat::Table => {
            let text = render_table(rows);
            write_text(&text, outfile)?;
        }
        OutputFormat::Markdown => {
            let text = render_markdown(rows);
            write_text(&text, outfile)?;
        }
        OutputFormat::Html => {
            let text = render_html(rows, charts);
            write_text(&text, outfile)?;
        }
    }
    Ok(())
}

/// The 23 columns of the main report table, in the same order as the XLSX
/// `LOC Report` sheet (no `Delivered (Merged)`/`Closed` columns — those
/// live in the separate Delivered summary, mirroring the XLSX design).
/// Shared by `write_xlsx`, `render_markdown`, and `render_html` so the
/// three stay in sync.
fn main_table_headers() -> [&'static str; 23] {
    [
        "User",
        "Repo",
        "PR #",
        "Title / File",
        "File Status",
        "Merged On",
        "PR State",
        "PRs",
        "Lines Added",
        "Lines Removed",
        "Lines Net",
        "Total Change",
        "Added (New Files)",
        "Removed (New Files)",
        "Added (Modified Files)",
        "Removed (Modified Files)",
        "Comment Lines Added",
        "Comment Lines Removed",
        "Source Lines Added",
        "Source Lines Removed",
        "Blank Lines Added",
        "Blank Lines Removed",
        "PR Link",
    ]
}

/// The 22 non-link cell values for one row of the main report table (as
/// display strings, matching the table/CSV conventions), plus the raw PR
/// URL (if any) so each renderer can format the final "PR Link" column in
/// its own link syntax.
fn main_row_values(r: &Row) -> (Vec<String>, Option<String>) {
    let merged = if matches!(r.row_type, RowType::Pr) {
        r.merged_on.as_deref().unwrap_or("")
    } else {
        ""
    };
    let merged = &merged[..merged.len().min(10)];
    let title_or_file = if matches!(r.row_type, RowType::File) {
        r.file_path.as_deref()
    } else {
        r.title.as_deref()
    };
    let cells = vec![
        r.user.clone(),
        r.repo.clone(),
        opt_u64(r.pr_id),
        title_or_file.unwrap_or("").to_string(),
        r.file_status.clone().unwrap_or_default(),
        merged.to_string(),
        r.pr_state.clone().unwrap_or_default(),
        opt_u64(r.prs),
        r.lines_added.to_string(),
        r.lines_removed.to_string(),
        r.lines_net.to_string(),
        r.lines_total_change.to_string(),
        opt_i64(r.lines_added_new),
        opt_i64(r.lines_removed_new),
        opt_i64(r.lines_added_modified),
        opt_i64(r.lines_removed_modified),
        opt_i64(r.comment_lines_added),
        opt_i64(r.comment_lines_removed),
        opt_i64(r.source_lines_added),
        opt_i64(r.source_lines_removed),
        opt_i64(r.blank_lines_added),
        opt_i64(r.blank_lines_removed),
    ];
    (cells, r.pr_url.clone())
}

/// CSS class for a row's styling, matching the XLSX fill colors
/// (subtotal/total/grand_total shaded blue, file rows shaded grey). `None`
/// for a plain `pr` row.
fn row_style_class(row_type: RowType) -> Option<&'static str> {
    match row_type {
        RowType::Subtotal => Some("subtotal"),
        RowType::Total => Some("total"),
        RowType::GrandTotal => Some("grand-total"),
        RowType::File => Some("file-row"),
        RowType::Pr => None,
    }
}

/// The 9 columns of the Delivered (Merged) Summary table, matching the
/// XLSX Delivered sheet.
fn delivered_summary_headers() -> [&'static str; 9] {
    [
        "User",
        "Delivered PRs",
        "Delivered Lines Added",
        "Delivered Lines Removed",
        "Delivered Lines Net",
        "Delivered Total Change",
        "Closed PRs",
        "New Lines Added",
        "Modified Lines Added",
    ]
}

/// One row per user's merged-only totals (pulled from each `Total` row,
/// same source data as the XLSX Delivered sheet), followed by a final
/// `"GRAND TOTAL"` row summing every user. Shared by `render_markdown` and
/// `render_html`.
#[allow(clippy::type_complexity)]
fn delivered_summary_rows(rows: &[Row]) -> Vec<(String, u64, i64, i64, i64, i64, u64, i64, i64)> {
    let mut result = Vec::new();
    let mut grand = (0u64, 0i64, 0i64, 0i64, 0i64, 0u64, 0i64, 0i64);
    for r in rows.iter().filter(|r| matches!(r.row_type, RowType::Total)) {
        let entry = (
            r.user.clone(),
            r.delivered_prs.unwrap_or(0),
            r.delivered_lines_added.unwrap_or(0),
            r.delivered_lines_removed.unwrap_or(0),
            r.delivered_lines_net.unwrap_or(0),
            r.delivered_lines_total_change.unwrap_or(0),
            r.closed_prs.unwrap_or(0),
            r.lines_added_new.unwrap_or(0),
            r.lines_added_modified.unwrap_or(0),
        );
        grand.0 += entry.1;
        grand.1 += entry.2;
        grand.2 += entry.3;
        grand.3 += entry.4;
        grand.4 += entry.5;
        grand.5 += entry.6;
        grand.6 += entry.7;
        grand.7 += entry.8;
        result.push(entry);
    }
    result.push((
        "GRAND TOTAL".to_string(),
        grand.0,
        grand.1,
        grand.2,
        grand.3,
        grand.4,
        grand.5,
        grand.6,
        grand.7,
    ));
    result
}

/// Escape a cell value for Markdown table syntax: backslash-escape literal
/// pipes (which would otherwise split the cell) and collapse embedded
/// newlines (PR titles/file paths are expected single-line, but this is
/// defensive).
fn md_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('|', "\\|")
        .replace('\r', "")
        .replace('\n', " ")
}

fn md_table_header(headers: &[&str]) -> String {
    let mut s = format!("| {} |\n", headers.join(" | "));
    s.push('|');
    s.push_str(&"---|".repeat(headers.len()));
    s.push('\n');
    s
}

/// Renders the same three sections as the XLSX workbook (main report
/// table, Delivered Summary, Legend) as GitHub/Bitbucket-flavored
/// Markdown, suitable for pasting into a wiki page or PR description.
fn render_markdown(rows: &[Row]) -> String {
    let mut out = String::new();
    out.push_str("# LOC Report\n\n");

    out.push_str("## Report\n\n");
    out.push_str(&md_table_header(&main_table_headers()));
    for r in rows {
        let (cells, pr_url) = main_row_values(r);
        let mut cell_strs: Vec<String> = cells.iter().map(|c| md_escape(c)).collect();
        cell_strs.push(match pr_url {
            Some(url) => format!("[View PR]({url})"),
            None => String::new(),
        });
        out.push_str(&format!("| {} |\n", cell_strs.join(" | ")));
    }

    out.push_str("\n## Delivered (Merged) Summary\n\n");
    out.push_str(&md_table_header(&delivered_summary_headers()));
    for (user, prs, added, removed, net, total_change, closed, new_added, mod_added) in
        delivered_summary_rows(rows)
    {
        let user_cell = if user == "GRAND TOTAL" {
            format!("**{}**", md_escape(&user))
        } else {
            md_escape(&user)
        };
        out.push_str(&format!(
            "| {user_cell} | {prs} | {added} | {removed} | {net} | {total_change} | {closed} | {new_added} | {mod_added} |\n"
        ));
    }

    out.push_str("\n## Legend\n\n");
    out.push_str(&md_table_header(&["Column", "Meaning"]));
    for (label, desc) in legend_columns() {
        out.push_str(&format!("| {} | {} |\n", md_escape(label), md_escape(desc)));
    }

    out
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const HTML_HEAD: &str = r#"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>LOC Report</title>
<style>
  body { font-family: sans-serif; }
  h1, h2 { font-family: sans-serif; }
  table { border-collapse: collapse; margin-bottom: 2em; }
  th, td { border: 1px solid #ccc; padding: 4px 8px; text-align: left; white-space: nowrap; }
  th { font-weight: bold; background-color: #f0f0f0; }
  tr.subtotal td { font-weight: bold; background-color: #DCE6F1; }
  tr.total td { font-weight: bold; background-color: #B8CCE4; }
  tr.grand-total td { font-weight: bold; background-color: #8EA9DB; }
  tr.file-row td { background-color: #F2F2F2; }
  a.pr-link { color: #0563C1; text-decoration: underline; }
  div.charts { display: flex; flex-wrap: wrap; gap: 1em; margin-bottom: 2em; }
  div.charts svg { border: 1px solid #ccc; }
</style>
</head>
"#;

/// Excel's default chart-theme accent colors (1 and 2 used for the two-
/// series bar charts, the full set cycled through for the pie slices),
/// kept in sync with what `rust_xlsxwriter`/`openpyxl` fall back to when
/// no explicit series color is set, so the HTML charts look like the
/// XLSX ones.
const CHART_COLORS: [&str; 6] = [
    "#4472C4", "#ED7D31", "#A5A5A5", "#FFC000", "#5B9BD5", "#70AD47",
];

/// A clustered (grouped) or stacked SVG bar chart: one group of bars per
/// category, one color per series. Self-contained inline SVG (no JS, no
/// external resources) so the HTML report stays a single file.
fn svg_bar_chart(
    title: &str,
    categories: &[String],
    series: &[(&str, Vec<f64>)],
    stacked: bool,
) -> String {
    let width = 640.0_f64;
    let height = 380.0_f64;
    let margin_left = 50.0_f64;
    let margin_right = 20.0_f64;
    let margin_top = 40.0_f64;
    let margin_bottom = 90.0_f64;
    let plot_w = width - margin_left - margin_right;
    let plot_h = height - margin_top - margin_bottom;

    let n = categories.len().max(1);
    let max_val = if stacked {
        (0..n)
            .map(|i| {
                series
                    .iter()
                    .map(|(_, vals)| vals.get(i).copied().unwrap_or(0.0))
                    .sum::<f64>()
            })
            .fold(0.0_f64, f64::max)
    } else {
        series
            .iter()
            .flat_map(|(_, vals)| vals.iter().copied())
            .fold(0.0_f64, f64::max)
    };
    let max_val = if max_val <= 0.0 { 1.0 } else { max_val };

    let mut s = String::new();
    s.push_str(&format!(
        "<svg viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" xmlns=\"http://www.w3.org/2000/svg\" font-family=\"sans-serif\">\n"
    ));
    s.push_str(&format!(
        "<text x=\"{cx}\" y=\"20\" text-anchor=\"middle\" font-size=\"14\" font-weight=\"bold\">{title}</text>\n",
        cx = width / 2.0,
        title = html_escape(title)
    ));
    s.push_str(&format!(
        "<line x1=\"{x}\" y1=\"{top}\" x2=\"{x}\" y2=\"{bottom}\" stroke=\"#888\"/>\n",
        x = margin_left,
        top = margin_top,
        bottom = margin_top + plot_h
    ));
    s.push_str(&format!(
        "<line x1=\"{x1}\" y1=\"{y}\" x2=\"{x2}\" y2=\"{y}\" stroke=\"#888\"/>\n",
        x1 = margin_left,
        x2 = margin_left + plot_w,
        y = margin_top + plot_h
    ));

    let group_w = plot_w / n as f64;
    let series_count = series.len().max(1);
    for (i, cat) in categories.iter().enumerate() {
        let group_x = margin_left + i as f64 * group_w;
        if stacked {
            let bar_w = group_w * 0.6;
            let bar_x = group_x + (group_w - bar_w) / 2.0;
            let mut y_cursor = margin_top + plot_h;
            for (si, (_, vals)) in series.iter().enumerate() {
                let v = vals.get(i).copied().unwrap_or(0.0);
                let bar_h = (v / max_val) * plot_h;
                let color = CHART_COLORS[si % CHART_COLORS.len()];
                s.push_str(&format!(
                    "<rect x=\"{bar_x:.1}\" y=\"{y:.1}\" width=\"{bar_w:.1}\" height=\"{bar_h:.1}\" fill=\"{color}\"/>\n",
                    y = y_cursor - bar_h
                ));
                y_cursor -= bar_h;
            }
        } else {
            let bar_w = (group_w * 0.8) / series_count as f64;
            for (si, (_, vals)) in series.iter().enumerate() {
                let v = vals.get(i).copied().unwrap_or(0.0);
                let bar_h = (v / max_val) * plot_h;
                let bar_x = group_x + group_w * 0.1 + si as f64 * bar_w;
                let color = CHART_COLORS[si % CHART_COLORS.len()];
                s.push_str(&format!(
                    "<rect x=\"{bar_x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{bar_h:.1}\" fill=\"{color}\"/>\n",
                    y = margin_top + plot_h - bar_h,
                    w = bar_w.max(1.0)
                ));
            }
        }
        let label_x = group_x + group_w / 2.0;
        let label_y = margin_top + plot_h + 14.0;
        s.push_str(&format!(
            "<text x=\"{label_x:.1}\" y=\"{label_y:.1}\" text-anchor=\"end\" font-size=\"10\" transform=\"rotate(-30 {label_x:.1},{label_y:.1})\">{cat}</text>\n",
            cat = html_escape(cat)
        ));
    }

    let legend_y = height - 25.0;
    let mut legend_x = margin_left;
    for (si, (name, _)) in series.iter().enumerate() {
        let color = CHART_COLORS[si % CHART_COLORS.len()];
        s.push_str(&format!(
            "<rect x=\"{legend_x:.1}\" y=\"{legend_y:.1}\" width=\"10\" height=\"10\" fill=\"{color}\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{tx:.1}\" y=\"{ty:.1}\" font-size=\"11\">{name}</text>\n",
            tx = legend_x + 14.0,
            ty = legend_y + 9.0,
            name = html_escape(name)
        ));
        legend_x += 20.0 + (name.len() as f64 * 6.0) + 20.0;
    }

    s.push_str("</svg>\n");
    s
}

/// A pie chart as an inline SVG, with each slice labeled by its percentage
/// share of the total (matching the XLSX pie chart's data labels).
fn svg_pie_chart(title: &str, categories: &[String], values: &[f64]) -> String {
    let width = 620.0_f64;
    let height = 340.0_f64;
    let cx = 190.0_f64;
    let cy = 180.0_f64;
    let r = 130.0_f64;

    let total: f64 = values.iter().sum();
    let total = if total <= 0.0 { 1.0 } else { total };

    let mut s = String::new();
    s.push_str(&format!(
        "<svg viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" xmlns=\"http://www.w3.org/2000/svg\" font-family=\"sans-serif\">\n"
    ));
    s.push_str(&format!(
        "<text x=\"{tx}\" y=\"20\" text-anchor=\"middle\" font-size=\"14\" font-weight=\"bold\">{title}</text>\n",
        tx = width / 2.0,
        title = html_escape(title)
    ));

    // A slice spanning (close to) the full circle degenerates under the
    // "move-to-center, arc, close" path below, since its start and end
    // points coincide -- draw it as a plain circle instead.
    let full_circle_count = values.iter().filter(|v| **v > 0.0).count();
    if full_circle_count == 1 {
        let slice_idx = values.iter().position(|v| *v > 0.0).unwrap_or(0);
        let color = CHART_COLORS[slice_idx % CHART_COLORS.len()];
        s.push_str(&format!(
            "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r:.1}\" fill=\"{color}\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{cx:.1}\" y=\"{cy:.1}\" text-anchor=\"middle\" font-size=\"11\" fill=\"#fff\">100%</text>\n"
        ));
    } else {
        let mut start_angle = -std::f64::consts::FRAC_PI_2;
        for (i, v) in values.iter().enumerate() {
            let frac = v / total;
            let sweep = frac * std::f64::consts::TAU;
            let end_angle = start_angle + sweep;
            let x1 = cx + r * start_angle.cos();
            let y1 = cy + r * start_angle.sin();
            let x2 = cx + r * end_angle.cos();
            let y2 = cy + r * end_angle.sin();
            let large_arc = if sweep > std::f64::consts::PI { 1 } else { 0 };
            let color = CHART_COLORS[i % CHART_COLORS.len()];
            if *v > 0.0 {
                s.push_str(&format!(
                    "<path d=\"M {cx:.1},{cy:.1} L {x1:.2},{y1:.2} A {r},{r} 0 {large_arc} 1 {x2:.2},{y2:.2} Z\" fill=\"{color}\"/>\n"
                ));
                let mid_angle = start_angle + sweep / 2.0;
                let label_r = r * 0.65;
                let lx = cx + label_r * mid_angle.cos();
                let ly = cy + label_r * mid_angle.sin();
                let pct = (frac * 100.0).round();
                if pct > 0.0 {
                    s.push_str(&format!(
                        "<text x=\"{lx:.1}\" y=\"{ly:.1}\" text-anchor=\"middle\" font-size=\"11\" fill=\"#fff\">{pct:.0}%</text>\n"
                    ));
                }
            }
            start_angle = end_angle;
        }
    }

    let legend_x = cx + r + 30.0;
    let mut legend_y = cy - r + 10.0;
    for (i, cat) in categories.iter().enumerate() {
        let color = CHART_COLORS[i % CHART_COLORS.len()];
        s.push_str(&format!(
            "<rect x=\"{legend_x:.1}\" y=\"{legend_y:.1}\" width=\"10\" height=\"10\" fill=\"{color}\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{tx:.1}\" y=\"{ty:.1}\" font-size=\"11\">{cat}</text>\n",
            tx = legend_x + 14.0,
            ty = legend_y + 9.0,
            cat = html_escape(cat)
        ));
        legend_y += 16.0;
    }

    s.push_str("</svg>\n");
    s
}

/// The same four charts as the XLSX Delivered sheet (see
/// `write_delivered_charts`), rendered as inline SVG instead of XLSX
/// native charts: added-vs-removed volume, merged-vs-closed PR split,
/// each user's share of total delivered effort, and a new-vs-modified
/// breakdown. All exclude the GRAND TOTAL row, same as XLSX, so per-user
/// bars/slices aren't dwarfed by the sum of everyone.
fn render_delivered_charts_html(rows: &[Row]) -> String {
    let summary = delivered_summary_rows(rows);
    if summary.len() <= 1 {
        // Only the GRAND TOTAL row exists (no users) -- nothing to chart.
        return String::new();
    }
    let user_rows = &summary[..summary.len() - 1];
    let categories: Vec<String> = user_rows.iter().map(|r| r.0.clone()).collect();

    let mut out = String::new();
    out.push_str("<h3>Charts</h3>\n<div class=\"charts\">\n");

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
    ));

    out.push_str(&svg_bar_chart(
        "Merged vs Closed PRs by User",
        &categories,
        &[
            (
                "Delivered (Merged) PRs",
                user_rows.iter().map(|r| r.1 as f64).collect(),
            ),
            ("Closed PRs", user_rows.iter().map(|r| r.6 as f64).collect()),
        ],
        false,
    ));

    out.push_str(&svg_pie_chart(
        "Share of Total Delivered Effort by User",
        &categories,
        &user_rows.iter().map(|r| r.5 as f64).collect::<Vec<_>>(),
    ));

    out.push_str(&svg_bar_chart(
        "New vs Modified Lines Added by User",
        &categories,
        &[
            (
                "New Lines Added",
                user_rows.iter().map(|r| r.7 as f64).collect(),
            ),
            (
                "Modified Lines Added",
                user_rows.iter().map(|r| r.8 as f64).collect(),
            ),
        ],
        true,
    ));

    out.push_str("</div>\n");
    out
}

/// Renders the same three sections as the XLSX workbook (main report
/// table, Delivered Summary, Legend) as a standalone HTML document, with
/// the same shading/link colors as the XLSX output. With `charts: true`,
/// also adds the same four charts as the XLSX Delivered sheet, as inline
/// SVG so the HTML stays a single self-contained file.
fn render_html(rows: &[Row], charts: bool) -> String {
    let mut out = String::new();
    out.push_str(HTML_HEAD);
    out.push_str("<body>\n<h1>LOC Report</h1>\n");

    out.push_str("<h2>Report</h2>\n<table>\n<thead><tr>");
    for h in main_table_headers() {
        out.push_str(&format!("<th>{}</th>", html_escape(h)));
    }
    out.push_str("</tr></thead>\n<tbody>\n");
    for r in rows {
        let class_attr = row_style_class(r.row_type)
            .map(|c| format!(" class=\"{c}\""))
            .unwrap_or_default();
        out.push_str(&format!("<tr{class_attr}>"));
        let (cells, pr_url) = main_row_values(r);
        for c in &cells {
            out.push_str(&format!("<td>{}</td>", html_escape(c)));
        }
        match pr_url {
            Some(url) => out.push_str(&format!(
                "<td><a class=\"pr-link\" href=\"{}\">View PR</a></td>",
                html_escape(&url)
            )),
            None => out.push_str("<td></td>"),
        }
        out.push_str("</tr>\n");
    }
    out.push_str("</tbody>\n</table>\n");

    out.push_str("<h2>Delivered (Merged) Summary</h2>\n<table>\n<thead><tr>");
    for h in delivered_summary_headers() {
        out.push_str(&format!("<th>{}</th>", html_escape(h)));
    }
    out.push_str("</tr></thead>\n<tbody>\n");
    for (user, prs, added, removed, net, total_change, closed, new_added, mod_added) in
        delivered_summary_rows(rows)
    {
        let class_attr = if user == "GRAND TOTAL" {
            " class=\"grand-total\""
        } else {
            ""
        };
        out.push_str(&format!(
            "<tr{class_attr}><td>{}</td><td>{prs}</td><td>{added}</td><td>{removed}</td><td>{net}</td><td>{total_change}</td><td>{closed}</td><td>{new_added}</td><td>{mod_added}</td></tr>\n",
            html_escape(&user)
        ));
    }
    out.push_str("</tbody>\n</table>\n");

    if charts {
        out.push_str(&render_delivered_charts_html(rows));
    }

    out.push_str(
        "<h2>Legend</h2>\n<table>\n<thead><tr><th>Column</th><th>Meaning</th></tr></thead>\n<tbody>\n",
    );
    for (label, desc) in legend_columns() {
        out.push_str(&format!(
            "<tr><td>{}</td><td>{}</td></tr>\n",
            html_escape(label),
            html_escape(desc)
        ));
    }
    out.push_str("</tbody>\n</table>\n</body>\n</html>\n");

    out
}

fn opt_i64(v: Option<i64>) -> String {
    v.map(|v| v.to_string()).unwrap_or_default()
}

fn opt_u64(v: Option<u64>) -> String {
    v.map(|v| v.to_string()).unwrap_or_default()
}

fn render_csv(rows: &[Row]) -> Result<String> {
    let mut wtr = csv::Writer::from_writer(vec![]);
    wtr.write_record([
        "row_type",
        "user",
        "repo",
        "pr_id",
        "title",
        "merged_on",
        "pr_state",
        "pr_url",
        "file_path",
        "file_status",
        "prs",
        "lines_added",
        "lines_removed",
        "lines_net",
        "lines_total_change",
        "lines_added_new",
        "lines_removed_new",
        "lines_added_modified",
        "lines_removed_modified",
        "comment_lines_added",
        "comment_lines_removed",
        "source_lines_added",
        "source_lines_removed",
        "blank_lines_added",
        "blank_lines_removed",
        "delivered_prs",
        "delivered_lines_added",
        "delivered_lines_removed",
        "delivered_lines_net",
        "delivered_lines_total_change",
        "closed_prs",
        "closed_lines_added",
        "closed_lines_removed",
        "closed_lines_net",
        "closed_lines_total_change",
    ])?;
    for r in rows {
        let row_type = match r.row_type {
            RowType::Pr => "pr",
            RowType::File => "file",
            RowType::Subtotal => "subtotal",
            RowType::Total => "total",
            RowType::GrandTotal => "grand_total",
        };
        wtr.write_record([
            row_type.to_string(),
            r.user.clone(),
            r.repo.clone(),
            r.pr_id.map(|v| v.to_string()).unwrap_or_default(),
            r.title.clone().unwrap_or_default(),
            r.merged_on.clone().unwrap_or_default(),
            r.pr_state.clone().unwrap_or_default(),
            r.pr_url.clone().unwrap_or_default(),
            r.file_path.clone().unwrap_or_default(),
            r.file_status.clone().unwrap_or_default(),
            r.prs.map(|v| v.to_string()).unwrap_or_default(),
            r.lines_added.to_string(),
            r.lines_removed.to_string(),
            r.lines_net.to_string(),
            r.lines_total_change.to_string(),
            opt_i64(r.lines_added_new),
            opt_i64(r.lines_removed_new),
            opt_i64(r.lines_added_modified),
            opt_i64(r.lines_removed_modified),
            opt_i64(r.comment_lines_added),
            opt_i64(r.comment_lines_removed),
            opt_i64(r.source_lines_added),
            opt_i64(r.source_lines_removed),
            opt_i64(r.blank_lines_added),
            opt_i64(r.blank_lines_removed),
            opt_u64(r.delivered_prs),
            opt_i64(r.delivered_lines_added),
            opt_i64(r.delivered_lines_removed),
            opt_i64(r.delivered_lines_net),
            opt_i64(r.delivered_lines_total_change),
            opt_u64(r.closed_prs),
            opt_i64(r.closed_lines_added),
            opt_i64(r.closed_lines_removed),
            opt_i64(r.closed_lines_net),
            opt_i64(r.closed_lines_total_change),
        ])?;
    }
    let bytes = wtr.into_inner()?;
    Ok(String::from_utf8(bytes)?)
}

/// (column label, description) pairs covering every column in the report,
/// in the same order they appear in the table/CSV/XLSX output. Shared by
/// the table legend (joined into "Label: description" lines) and the XLSX
/// Legend sheet (laid out as a two-column table), so the two stay in sync.
fn legend_columns() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "Row types",
            "a PR row is one matched pull request; a File row (only with --file-details) is one file changed within the PR above it; subtotal sums a user's PRs within one repo; TOTAL sums a user across all repos; GRAND TOTAL sums every user.",
        ),
        (
            "User",
            "the PR/file author, or \"GRAND TOTAL\" on the final row.",
        ),
        (
            "Repo",
            "the repository slug, or \"TOTAL\" on a user's across-repo row.",
        ),
        ("PR #", "the Bitbucket pull request ID (PR rows only)."),
        (
            "Title / File",
            "the PR title (PR rows) or the changed file's path (File rows).",
        ),
        (
            "File Status",
            "how the file changed: added, modified, removed, etc. (File rows only).",
        ),
        (
            "Merged On",
            "the date the PR merged, YYYY-MM-DD (PR rows only; blank for closed PRs, which never merged).",
        ),
        (
            "PR State",
            "\"merged\" or \"closed\" (declined) (PR/File rows only).",
        ),
        (
            "PRs",
            "pull request count; blank on PR/File rows. On subtotal/total/grand_total rows this is total effort: merged + closed combined.",
        ),
        (
            "Lines Added / Lines Removed",
            "lines added/removed by this row. On summary rows, total effort (merged + closed) combined.",
        ),
        ("Lines Net", "Lines Added minus Lines Removed."),
        (
            "Total Change",
            "Lines Added plus Lines Removed — diff volume regardless of direction.",
        ),
        (
            "Added (New Files) / Removed (New Files)",
            "the subset of Lines Added/Removed that came from brand-new files. Merged-only; blank unless computed.",
        ),
        (
            "Added (Modified Files) / Removed (Modified Files)",
            "the subset from edits to pre-existing files. New + Modified always sum back to Lines Added/Removed. Merged-only; blank unless computed.",
        ),
        (
            "Comment/Source/Blank Lines Added/Removed",
            "--line-stats line classification (independent counters, not nested under New/Modified). Merged-only; blank unless --line-stats is used.",
        ),
        (
            "Delivered (Merged) PRs/Lines Added/Removed/Net/Total Change",
            "the merged-only subset of the headline PRs/Lines columns: code that actually shipped. Only populated on subtotal/total/grand_total rows (CSV/JSON/table only — the XLSX LOC Report sheet omits these columns in favor of the separate Delivered sheet, one row per user).",
        ),
        (
            "Closed PRs/Lines Added/Removed/Net/Total Change",
            "the closed-only subset of the headline PRs/Lines columns: PRs raised but declined. Only populated on subtotal/total/grand_total rows (CSV/JSON/table only — omitted from the XLSX LOC Report sheet). Delivered + Closed always sums back to the headline.",
        ),
        ("PR Link", "Bitbucket's web URL for the PR (PR rows only)."),
    ]
}

/// A short explanation of every column, appended once after the grand
/// total. The headline figures on every subtotal/total/grand_total row are
/// merged+closed combined ("effort"), which is easy to misread as "what
/// shipped" — this spells out the full column-by-column meaning so a
/// reader doesn't have to guess.
fn legend() -> Vec<String> {
    let mut lines = vec!["Legend:".to_string()];
    for (label, desc) in legend_columns() {
        lines.push(format!("  {label}: {desc}"));
    }
    lines
}

fn render_table(rows: &[Row]) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut last_user: Option<&str> = None;
    let mut last_repo: Option<&str> = None;

    for r in rows {
        if matches!(r.row_type, RowType::GrandTotal) {
            lines.push(String::new());
            lines.push(format!(
                "GRAND TOTAL: {} PR(s) (merged + closed), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
                r.prs.unwrap_or(0),
                r.lines_added,
                r.lines_removed,
                r.lines_net,
                r.lines_total_change,
                r.lines_added_new.unwrap_or(0),
                r.lines_removed_new.unwrap_or(0),
                r.lines_added_modified.unwrap_or(0),
                r.lines_removed_modified.unwrap_or(0),
            ));
            if r.comment_lines_added.is_some() {
                lines.push(format!(
                    "  lines: comment +{}/-{}, source +{}/-{}, blank +{}/-{}",
                    r.comment_lines_added.unwrap_or(0),
                    r.comment_lines_removed.unwrap_or(0),
                    r.source_lines_added.unwrap_or(0),
                    r.source_lines_removed.unwrap_or(0),
                    r.blank_lines_added.unwrap_or(0),
                    r.blank_lines_removed.unwrap_or(0),
                ));
            }
            lines.push(format!(
                "  delivered (merged): {} PR(s), +{} -{} net {} total {}",
                r.delivered_prs.unwrap_or(0),
                r.delivered_lines_added.unwrap_or(0),
                r.delivered_lines_removed.unwrap_or(0),
                r.delivered_lines_net.unwrap_or(0),
                r.delivered_lines_total_change.unwrap_or(0),
            ));
            lines.push(format!(
                "  closed: {} PR(s), +{} -{} net {} total {}",
                r.closed_prs.unwrap_or(0),
                r.closed_lines_added.unwrap_or(0),
                r.closed_lines_removed.unwrap_or(0),
                r.closed_lines_net.unwrap_or(0),
                r.closed_lines_total_change.unwrap_or(0),
            ));
            lines.push(String::new());
            lines.extend(legend());
            continue;
        }
        if last_user != Some(r.user.as_str()) {
            lines.push(String::new());
            lines.push(r.user.clone());
            lines.push("=".repeat(r.user.len()));
            last_repo = None;
        }
        if matches!(r.row_type, RowType::Pr | RowType::Subtotal)
            && last_repo != Some(r.repo.as_str())
        {
            lines.push(format!("  [{}]", r.repo));
            lines.push(format!(
                "    {:<11} {:<12} {:<9}{:<9} {:>7}  Title",
                "PR", "Merged", "Added", "Removed", "Net"
            ));
            last_repo = Some(r.repo.as_str());
        }

        match r.row_type {
            RowType::Pr => {
                let merged = r.merged_on.as_deref().unwrap_or("");
                let merged = &merged[..merged.len().min(10)];
                let mut title = r.title.clone().unwrap_or_default();
                if title.chars().count() > 60 {
                    title = title.chars().take(57).collect::<String>() + "...";
                }
                let state_tag = match r.pr_state.as_deref() {
                    Some("closed") => "[closed] ",
                    _ => "",
                };
                lines.push(format!(
                    "    PR #{:<8} {:<12} +{:<8}-{:<8} net {:>7} total {:<7}(new +{}/-{}, mod +{}/-{})  {}{}",
                    r.pr_id.unwrap_or(0),
                    merged,
                    r.lines_added,
                    r.lines_removed,
                    r.lines_net,
                    r.lines_total_change,
                    r.lines_added_new.unwrap_or(0),
                    r.lines_removed_new.unwrap_or(0),
                    r.lines_added_modified.unwrap_or(0),
                    r.lines_removed_modified.unwrap_or(0),
                    state_tag,
                    title
                ));
                if r.comment_lines_added.is_some() {
                    lines.push(format!(
                        "        lines: comment +{}/-{}, source +{}/-{}, blank +{}/-{}",
                        r.comment_lines_added.unwrap_or(0),
                        r.comment_lines_removed.unwrap_or(0),
                        r.source_lines_added.unwrap_or(0),
                        r.source_lines_removed.unwrap_or(0),
                        r.blank_lines_added.unwrap_or(0),
                        r.blank_lines_removed.unwrap_or(0),
                    ));
                }
                if let Some(url) = r.pr_url.as_deref() {
                    lines.push(format!("        {url}"));
                }
            }
            RowType::File => {
                lines.push(format!(
                    "        {:<10} +{:<6}-{:<6}  {}",
                    r.file_status.as_deref().unwrap_or(""),
                    r.lines_added,
                    r.lines_removed,
                    r.file_path.as_deref().unwrap_or("")
                ));
            }
            RowType::Subtotal => {
                lines.push(format!(
                    "    subtotal: {} PR(s) (merged + closed), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
                    r.prs.unwrap_or(0),
                    r.lines_added,
                    r.lines_removed,
                    r.lines_net,
                    r.lines_total_change,
                    r.lines_added_new.unwrap_or(0),
                    r.lines_removed_new.unwrap_or(0),
                    r.lines_added_modified.unwrap_or(0),
                    r.lines_removed_modified.unwrap_or(0),
                ));
                if r.comment_lines_added.is_some() {
                    lines.push(format!(
                        "      lines: comment +{}/-{}, source +{}/-{}, blank +{}/-{}",
                        r.comment_lines_added.unwrap_or(0),
                        r.comment_lines_removed.unwrap_or(0),
                        r.source_lines_added.unwrap_or(0),
                        r.source_lines_removed.unwrap_or(0),
                        r.blank_lines_added.unwrap_or(0),
                        r.blank_lines_removed.unwrap_or(0),
                    ));
                }
                lines.push(format!(
                    "      delivered (merged): {} PR(s), +{} -{} net {} total {}",
                    r.delivered_prs.unwrap_or(0),
                    r.delivered_lines_added.unwrap_or(0),
                    r.delivered_lines_removed.unwrap_or(0),
                    r.delivered_lines_net.unwrap_or(0),
                    r.delivered_lines_total_change.unwrap_or(0),
                ));
                if r.closed_prs.unwrap_or(0) > 0 {
                    lines.push(format!(
                        "      closed: {} PR(s), +{} -{} net {} total {}",
                        r.closed_prs.unwrap_or(0),
                        r.closed_lines_added.unwrap_or(0),
                        r.closed_lines_removed.unwrap_or(0),
                        r.closed_lines_net.unwrap_or(0),
                        r.closed_lines_total_change.unwrap_or(0),
                    ));
                }
            }
            RowType::Total => {
                lines.push(format!(
                    "  TOTAL across repos: {} PR(s) (merged + closed), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
                    r.prs.unwrap_or(0),
                    r.lines_added,
                    r.lines_removed,
                    r.lines_net,
                    r.lines_total_change,
                    r.lines_added_new.unwrap_or(0),
                    r.lines_removed_new.unwrap_or(0),
                    r.lines_added_modified.unwrap_or(0),
                    r.lines_removed_modified.unwrap_or(0),
                ));
                if r.comment_lines_added.is_some() {
                    lines.push(format!(
                        "    lines: comment +{}/-{}, source +{}/-{}, blank +{}/-{}",
                        r.comment_lines_added.unwrap_or(0),
                        r.comment_lines_removed.unwrap_or(0),
                        r.source_lines_added.unwrap_or(0),
                        r.source_lines_removed.unwrap_or(0),
                        r.blank_lines_added.unwrap_or(0),
                        r.blank_lines_removed.unwrap_or(0),
                    ));
                }
                lines.push(format!(
                    "    delivered (merged): {} PR(s), +{} -{} net {} total {}",
                    r.delivered_prs.unwrap_or(0),
                    r.delivered_lines_added.unwrap_or(0),
                    r.delivered_lines_removed.unwrap_or(0),
                    r.delivered_lines_net.unwrap_or(0),
                    r.delivered_lines_total_change.unwrap_or(0),
                ));
                lines.push(format!(
                    "    closed: {} PR(s), +{} -{} net {} total {}",
                    r.closed_prs.unwrap_or(0),
                    r.closed_lines_added.unwrap_or(0),
                    r.closed_lines_removed.unwrap_or(0),
                    r.closed_lines_net.unwrap_or(0),
                    r.closed_lines_total_change.unwrap_or(0),
                ));
                last_repo = None;
            }
            RowType::GrandTotal => unreachable!("handled above via `continue`"),
        }
        last_user = Some(r.user.as_str());
    }

    // Python's version starts rows with "\n{user}" (one leading blank line
    // per new user, none before the very first line). Trim the artificial
    // leading blank line this loop produces before the first user header.
    if lines.first().map(String::is_empty).unwrap_or(false) {
        lines.remove(0);
    }
    lines.join("\n")
}

fn write_xlsx(rows: &[Row], outfile: &str, charts: bool) -> Result<()> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("LOC Report")?;

    let header_fmt = Format::new().set_bold();
    let subtotal_fmt = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0xDCE6F1));
    let total_fmt = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0xB8CCE4));
    let grand_total_fmt = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0x8EA9DB));
    let file_fmt = Format::new().set_background_color(Color::RGB(0xF2F2F2));
    let link_fmt = Format::new()
        .set_font_color(Color::RGB(0x0563C1))
        .set_underline(rust_xlsxwriter::FormatUnderline::Single);

    let headers = main_table_headers();
    for (col, h) in headers.iter().enumerate() {
        worksheet.write_with_format(0, col as u16, *h, &header_fmt)?;
    }

    for (idx, r) in rows.iter().enumerate() {
        let row = (idx + 1) as u32;
        let merged = if matches!(r.row_type, RowType::Pr) {
            r.merged_on.as_deref().unwrap_or("")
        } else {
            ""
        };
        let merged = &merged[..merged.len().min(10)];
        let title_or_file = if matches!(r.row_type, RowType::File) {
            r.file_path.as_deref()
        } else {
            r.title.as_deref()
        };

        let fmt = match r.row_type {
            RowType::Subtotal => Some(&subtotal_fmt),
            RowType::Total => Some(&total_fmt),
            RowType::GrandTotal => Some(&grand_total_fmt),
            RowType::File => Some(&file_fmt),
            RowType::Pr => None,
        };

        write_cell_str(worksheet, row, 0, &r.user, fmt)?;
        write_cell_str(worksheet, row, 1, &r.repo, fmt)?;
        write_cell_opt_u64(worksheet, row, 2, r.pr_id, fmt)?;
        write_cell_opt_str(worksheet, row, 3, title_or_file, fmt)?;
        write_cell_opt_str(worksheet, row, 4, r.file_status.as_deref(), fmt)?;
        write_cell_str(worksheet, row, 5, merged, fmt)?;
        write_cell_opt_str(worksheet, row, 6, r.pr_state.as_deref(), fmt)?;
        write_cell_opt_u64(worksheet, row, 7, r.prs, fmt)?;
        write_cell_i64(worksheet, row, 8, r.lines_added, fmt)?;
        write_cell_i64(worksheet, row, 9, r.lines_removed, fmt)?;
        write_cell_i64(worksheet, row, 10, r.lines_net, fmt)?;
        write_cell_i64(worksheet, row, 11, r.lines_total_change, fmt)?;
        write_cell_opt_i64(worksheet, row, 12, r.lines_added_new, fmt)?;
        write_cell_opt_i64(worksheet, row, 13, r.lines_removed_new, fmt)?;
        write_cell_opt_i64(worksheet, row, 14, r.lines_added_modified, fmt)?;
        write_cell_opt_i64(worksheet, row, 15, r.lines_removed_modified, fmt)?;
        write_cell_opt_i64(worksheet, row, 16, r.comment_lines_added, fmt)?;
        write_cell_opt_i64(worksheet, row, 17, r.comment_lines_removed, fmt)?;
        write_cell_opt_i64(worksheet, row, 18, r.source_lines_added, fmt)?;
        write_cell_opt_i64(worksheet, row, 19, r.source_lines_removed, fmt)?;
        write_cell_opt_i64(worksheet, row, 20, r.blank_lines_added, fmt)?;
        write_cell_opt_i64(worksheet, row, 21, r.blank_lines_removed, fmt)?;
        match r.pr_url.as_deref() {
            Some(url) => {
                worksheet.write_url_with_format(row, 22, url, &link_fmt)?;
            }
            None => {
                write_cell_str(worksheet, row, 22, "", fmt)?;
            }
        }
    }

    let widths: [f64; 23] = [
        20.0, 12.0, 8.0, 50.0, 10.0, 12.0, 10.0, 6.0, 12.0, 14.0, 10.0, 12.0, 10.0, 10.0, 10.0,
        10.0, 12.0, 12.0, 12.0, 12.0, 12.0, 12.0, 40.0,
    ];
    for (col, w) in widths.iter().enumerate() {
        worksheet.set_column_width(col as u16, *w)?;
    }

    write_legend_sheet(&mut workbook)?;
    write_delivered_sheet(&mut workbook, rows, &header_fmt, &grand_total_fmt, charts)?;

    workbook.save(outfile)?;
    Ok(())
}

fn write_legend_sheet(workbook: &mut Workbook) -> Result<()> {
    let legend_sheet = workbook.add_worksheet();
    legend_sheet.set_name("Legend")?;
    legend_sheet.set_column_width(0, 42.0)?;
    legend_sheet.set_column_width(1, 110.0)?;
    let bold = Format::new().set_bold();
    legend_sheet.write_with_format(0, 0, "Column", &bold)?;
    legend_sheet.write_with_format(0, 1, "Meaning", &bold)?;
    for (idx, (label, desc)) in legend_columns().iter().enumerate() {
        let row = (idx + 1) as u32;
        legend_sheet.write_with_format(row, 0, *label, &bold)?;
        legend_sheet.write(row, 1, *desc)?;
    }
    Ok(())
}

/// A one-row-per-user table of delivered (merged-only) totals, pulled from
/// each user's existing `Total` row (which already carries `delivered_*`,
/// `closed_prs`, and the merged-only new/modified split). Lets a reader see
/// "what shipped" per person at a glance, without wading through the
/// merged+closed headline or per-repo subtotals. With `charts: true`, also
/// adds a handful of clustered/stacked/pie charts covering different
/// aspects of the same per-user data (see `write_delivered_charts`).
fn write_delivered_sheet(
    workbook: &mut Workbook,
    rows: &[Row],
    header_fmt: &Format,
    grand_total_fmt: &Format,
    charts: bool,
) -> Result<()> {
    let sheet = workbook.add_worksheet();
    sheet.set_name("Delivered")?;

    let headers = [
        "User",
        "Delivered PRs",
        "Delivered Lines Added",
        "Delivered Lines Removed",
        "Delivered Lines Net",
        "Delivered Total Change",
        "Closed PRs",
        "New Lines Added",
        "Modified Lines Added",
    ];
    for (col, h) in headers.iter().enumerate() {
        sheet.write_with_format(0, col as u16, *h, header_fmt)?;
    }

    let mut next_row = 1u32;
    let mut grand = (0u64, 0i64, 0i64, 0i64, 0i64, 0u64, 0i64, 0i64);
    for r in rows.iter().filter(|r| matches!(r.row_type, RowType::Total)) {
        write_cell_str(sheet, next_row, 0, &r.user, None)?;
        write_cell_opt_u64(sheet, next_row, 1, r.delivered_prs, None)?;
        write_cell_opt_i64(sheet, next_row, 2, r.delivered_lines_added, None)?;
        write_cell_opt_i64(sheet, next_row, 3, r.delivered_lines_removed, None)?;
        write_cell_opt_i64(sheet, next_row, 4, r.delivered_lines_net, None)?;
        write_cell_opt_i64(sheet, next_row, 5, r.delivered_lines_total_change, None)?;
        write_cell_opt_u64(sheet, next_row, 6, r.closed_prs, None)?;
        write_cell_opt_i64(sheet, next_row, 7, r.lines_added_new, None)?;
        write_cell_opt_i64(sheet, next_row, 8, r.lines_added_modified, None)?;
        grand.0 += r.delivered_prs.unwrap_or(0);
        grand.1 += r.delivered_lines_added.unwrap_or(0);
        grand.2 += r.delivered_lines_removed.unwrap_or(0);
        grand.3 += r.delivered_lines_net.unwrap_or(0);
        grand.4 += r.delivered_lines_total_change.unwrap_or(0);
        grand.5 += r.closed_prs.unwrap_or(0);
        grand.6 += r.lines_added_new.unwrap_or(0);
        grand.7 += r.lines_added_modified.unwrap_or(0);
        next_row += 1;
    }
    // Capture the per-user row range before writing GRAND TOTAL underneath,
    // so charts compare users against each other without the grand total's
    // much larger bar/slice distorting the scale.
    let last_user_row = next_row - 1;

    write_cell_str(sheet, next_row, 0, "GRAND TOTAL", Some(grand_total_fmt))?;
    write_cell_opt_u64(sheet, next_row, 1, Some(grand.0), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 2, Some(grand.1), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 3, Some(grand.2), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 4, Some(grand.3), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 5, Some(grand.4), Some(grand_total_fmt))?;
    write_cell_opt_u64(sheet, next_row, 6, Some(grand.5), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 7, Some(grand.6), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 8, Some(grand.7), Some(grand_total_fmt))?;

    let widths: [f64; 9] = [20.0, 14.0, 18.0, 18.0, 16.0, 18.0, 12.0, 16.0, 18.0];
    for (col, w) in widths.iter().enumerate() {
        sheet.set_column_width(col as u16, *w)?;
    }

    if charts && last_user_row >= 1 {
        write_delivered_charts(sheet, last_user_row)?;
    }
    Ok(())
}

/// Four charts covering different aspects of the same per-user Delivered
/// data, stacked vertically starting at column K (past the data columns):
/// added-vs-removed volume, merged-vs-closed PR split, each user's share of
/// total delivered effort, and a new-vs-modified breakdown of what they
/// added. All exclude the GRAND TOTAL row so per-user bars/slices aren't
/// dwarfed by the sum of everyone.
fn write_delivered_charts(
    sheet: &mut rust_xlsxwriter::Worksheet,
    last_user_row: u32,
) -> Result<()> {
    let chart_col = 10u16;

    let mut added_vs_removed = Chart::new(ChartType::Column);
    added_vs_removed
        .add_series()
        .set_name("Delivered Lines Added")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 2, last_user_row, 2));
    added_vs_removed
        .add_series()
        .set_name("Delivered Lines Removed")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 3, last_user_row, 3));
    added_vs_removed
        .title()
        .set_name("Delivered Lines Added vs Removed by User");
    added_vs_removed
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    sheet.insert_chart(0, chart_col, &added_vs_removed)?;

    let mut pr_split = Chart::new(ChartType::Column);
    pr_split
        .add_series()
        .set_name("Delivered (Merged) PRs")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 1, last_user_row, 1));
    pr_split
        .add_series()
        .set_name("Closed PRs")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 6, last_user_row, 6));
    pr_split.title().set_name("Merged vs Closed PRs by User");
    pr_split.legend().set_position(ChartLegendPosition::Bottom);
    sheet.insert_chart(16, chart_col, &pr_split)?;

    let mut contribution_share = Chart::new(ChartType::Pie);
    contribution_share
        .add_series()
        .set_name("Delivered Total Change")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 5, last_user_row, 5))
        .set_data_label(ChartDataLabel::new().show_percentage());
    contribution_share
        .title()
        .set_name("Share of Total Delivered Effort by User");
    sheet.insert_chart(32, chart_col, &contribution_share)?;

    let mut new_vs_modified = Chart::new(ChartType::ColumnStacked);
    new_vs_modified
        .add_series()
        .set_name("New Lines Added")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 7, last_user_row, 7));
    new_vs_modified
        .add_series()
        .set_name("Modified Lines Added")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 8, last_user_row, 8));
    new_vs_modified
        .title()
        .set_name("New vs Modified Lines Added by User");
    new_vs_modified
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    sheet.insert_chart(48, chart_col, &new_vs_modified)?;

    Ok(())
}

fn write_cell_str(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: &str,
    fmt: Option<&Format>,
) -> Result<()> {
    match fmt {
        Some(f) => worksheet.write_with_format(row, col, value, f)?,
        None => worksheet.write(row, col, value)?,
    };
    Ok(())
}

fn write_cell_opt_str(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: Option<&str>,
    fmt: Option<&Format>,
) -> Result<()> {
    write_cell_str(worksheet, row, col, value.unwrap_or(""), fmt)
}

fn write_cell_opt_u64(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: Option<u64>,
    fmt: Option<&Format>,
) -> Result<()> {
    match value {
        Some(v) => match fmt {
            Some(f) => worksheet.write_with_format(row, col, v as f64, f)?,
            None => worksheet.write(row, col, v as f64)?,
        },
        None => match fmt {
            Some(f) => worksheet.write_with_format(row, col, "", f)?,
            None => worksheet.write(row, col, "")?,
        },
    };
    Ok(())
}

fn write_cell_opt_i64(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: Option<i64>,
    fmt: Option<&Format>,
) -> Result<()> {
    match value {
        Some(v) => write_cell_i64(worksheet, row, col, v, fmt),
        None => match fmt {
            Some(f) => {
                worksheet.write_with_format(row, col, "", f)?;
                Ok(())
            }
            None => {
                worksheet.write(row, col, "")?;
                Ok(())
            }
        },
    }
}

fn write_cell_i64(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: i64,
    fmt: Option<&Format>,
) -> Result<()> {
    match fmt {
        Some(f) => worksheet.write_with_format(row, col, value as f64, f)?,
        None => worksheet.write(row, col, value as f64)?,
    };
    Ok(())
}

fn write_text(text: &str, outfile: Option<&str>) -> Result<()> {
    match outfile {
        Some(path) => {
            fs::write(path, format!("{text}\n"))?;
            eprintln!("Written to {path}");
        }
        None => println!("{text}"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    fn base_row(row_type: RowType, user: &str) -> Row {
        Row {
            row_type,
            user: user.to_string(),
            repo: "eve".to_string(),
            pr_id: None,
            title: None,
            merged_on: None,
            pr_state: None,
            pr_url: None,
            file_path: None,
            file_status: None,
            prs: None,
            lines_added: 0,
            lines_removed: 0,
            lines_net: 0,
            lines_total_change: 0,
            lines_added_new: None,
            lines_removed_new: None,
            lines_added_modified: None,
            lines_removed_modified: None,
            comment_lines_added: None,
            comment_lines_removed: None,
            source_lines_added: None,
            source_lines_removed: None,
            blank_lines_added: None,
            blank_lines_removed: None,
            closed_prs: None,
            closed_lines_added: None,
            closed_lines_removed: None,
            closed_lines_net: None,
            closed_lines_total_change: None,
            delivered_prs: None,
            delivered_lines_added: None,
            delivered_lines_removed: None,
            delivered_lines_net: None,
            delivered_lines_total_change: None,
        }
    }

    fn sample_rows() -> Vec<Row> {
        vec![
            Row {
                pr_id: Some(101),
                title: Some("Fix sensor fusion race condition".to_string()),
                merged_on: Some("2026-09-10T12:00:00Z".to_string()),
                pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/101".to_string()),
                pr_state: Some("merged".to_string()),
                lines_added: 60,
                lines_removed: 4,
                lines_net: 56,
                lines_total_change: 64,
                lines_added_new: Some(50),
                lines_removed_new: Some(0),
                lines_added_modified: Some(10),
                lines_removed_modified: Some(4),
                comment_lines_added: Some(8),
                comment_lines_removed: Some(1),
                source_lines_added: Some(45),
                source_lines_removed: Some(3),
                blank_lines_added: Some(7),
                blank_lines_removed: Some(0),
                ..base_row(RowType::Pr, "Krishna Addepalli")
            },
            Row {
                pr_id: Some(101),
                file_path: Some("src/new_file.py".to_string()),
                file_status: Some("added".to_string()),
                pr_state: Some("merged".to_string()),
                lines_added: 50,
                lines_removed: 0,
                lines_net: 50,
                lines_total_change: 50,
                ..base_row(RowType::File, "Krishna Addepalli")
            },
            Row {
                pr_id: Some(101),
                file_path: Some("src/existing.py".to_string()),
                file_status: Some("modified".to_string()),
                pr_state: Some("merged".to_string()),
                lines_added: 10,
                lines_removed: 4,
                lines_net: 6,
                lines_total_change: 14,
                ..base_row(RowType::File, "Krishna Addepalli")
            },
            Row {
                // Headline is total effort (merged + closed): 2 merged + 1
                // closed = 3 PRs, 150+5=155 added, 45+2=47 removed.
                prs: Some(3),
                lines_added: 155,
                lines_removed: 47,
                lines_net: 108,
                lines_total_change: 202,
                lines_added_new: Some(50),
                lines_removed_new: Some(0),
                lines_added_modified: Some(100),
                lines_removed_modified: Some(45),
                delivered_prs: Some(2),
                delivered_lines_added: Some(150),
                delivered_lines_removed: Some(45),
                delivered_lines_net: Some(105),
                delivered_lines_total_change: Some(195),
                closed_prs: Some(1),
                closed_lines_added: Some(5),
                closed_lines_removed: Some(2),
                closed_lines_net: Some(3),
                closed_lines_total_change: Some(7),
                ..base_row(RowType::Subtotal, "Krishna Addepalli")
            },
            Row {
                repo: "TOTAL".to_string(),
                prs: Some(3),
                lines_added: 155,
                lines_removed: 47,
                lines_net: 108,
                lines_total_change: 202,
                lines_added_new: Some(50),
                lines_removed_new: Some(0),
                lines_added_modified: Some(100),
                lines_removed_modified: Some(45),
                delivered_prs: Some(2),
                delivered_lines_added: Some(150),
                delivered_lines_removed: Some(45),
                delivered_lines_net: Some(105),
                delivered_lines_total_change: Some(195),
                closed_prs: Some(1),
                closed_lines_added: Some(5),
                closed_lines_removed: Some(2),
                closed_lines_net: Some(3),
                closed_lines_total_change: Some(7),
                ..base_row(RowType::Total, "Krishna Addepalli")
            },
            Row {
                repo: "TOTAL".to_string(),
                prs: Some(0),
                lines_added_new: Some(0),
                lines_removed_new: Some(0),
                lines_added_modified: Some(0),
                lines_removed_modified: Some(0),
                delivered_prs: Some(0),
                delivered_lines_added: Some(0),
                delivered_lines_removed: Some(0),
                delivered_lines_net: Some(0),
                delivered_lines_total_change: Some(0),
                closed_prs: Some(0),
                closed_lines_added: Some(0),
                closed_lines_removed: Some(0),
                closed_lines_net: Some(0),
                closed_lines_total_change: Some(0),
                ..base_row(RowType::Total, "Bhargav Nammi")
            },
            Row {
                repo: "TOTAL".to_string(),
                prs: Some(3),
                lines_added: 155,
                lines_removed: 47,
                lines_net: 108,
                lines_total_change: 202,
                lines_added_new: Some(50),
                lines_removed_new: Some(0),
                lines_added_modified: Some(100),
                lines_removed_modified: Some(45),
                comment_lines_added: Some(8),
                comment_lines_removed: Some(1),
                source_lines_added: Some(130),
                source_lines_removed: Some(40),
                blank_lines_added: Some(12),
                blank_lines_removed: Some(4),
                delivered_prs: Some(2),
                delivered_lines_added: Some(150),
                delivered_lines_removed: Some(45),
                delivered_lines_net: Some(105),
                delivered_lines_total_change: Some(195),
                closed_prs: Some(1),
                closed_lines_added: Some(5),
                closed_lines_removed: Some(2),
                closed_lines_net: Some(3),
                closed_lines_total_change: Some(7),
                ..base_row(RowType::GrandTotal, "GRAND TOTAL")
            },
        ]
    }

    #[test]
    fn table_renders_both_users_with_headers() {
        let text = render_table(&sample_rows());
        assert!(text.contains("Krishna Addepalli"));
        assert!(text.contains("Bhargav Nammi"));
        assert!(text.contains("PR #101"));
        assert!(text.contains("subtotal: 3 PR(s) (merged + closed)"));
        assert!(text.contains("TOTAL across repos: 3 PR(s) (merged + closed)"));
        assert!(text.contains("TOTAL across repos: 0 PR(s) (merged + closed)"));
        assert!(text.contains("PR          Merged"));
        assert!(text.contains("(new +50/-0, mod +10/-4)"));
        assert!(text.contains("lines: comment +8/-1, source +45/-3, blank +7/-0"));
        assert!(text.contains("https://bitbucket.org/aevainc/eve/pull-requests/101"));
        assert!(text.contains("total 64"));
        assert!(text.contains("delivered (merged): 2 PR(s), +150 -45 net 105 total 195"));
        assert!(text.contains("closed: 1 PR(s), +5 -2 net 3 total 7"));
        assert!(text.contains("Legend:"));
        // Legend must cover every column, not just the delivered/closed split.
        assert!(text.contains("Row types:"));
        assert!(text.contains("PR Link:"));
        assert!(text.contains("Comment/Source/Blank Lines Added/Removed:"));
    }

    #[test]
    fn table_renders_file_detail_rows_under_their_pr() {
        let text = render_table(&sample_rows());
        assert!(text.contains("added      +50    -0       src/new_file.py"));
        assert!(text.contains("modified   +10    -4       src/existing.py"));
    }

    #[test]
    fn table_renders_grand_total_last() {
        let text = render_table(&sample_rows());
        assert!(text.contains(
            "GRAND TOTAL: 3 PR(s) (merged + closed), +155 -47 net 108 total 202  (new +50/-0, mod +100/-45)"
        ));
        assert!(text.contains("lines: comment +8/-1, source +130/-40, blank +12/-4"));
        assert!(text.contains("delivered (merged): 2 PR(s), +150 -45 net 105 total 195"));
        assert!(text.contains("closed: 1 PR(s), +5 -2 net 3 total 7"));
        let grand_idx = text.find("GRAND TOTAL:").unwrap();
        let bhargav_idx = text.find("Bhargav Nammi").unwrap();
        assert!(
            grand_idx > bhargav_idx,
            "grand total must come after every user section"
        );
    }

    #[test]
    fn csv_has_header_and_rows() {
        let text = render_csv(&sample_rows()).unwrap();
        let mut lines = text.lines();
        assert_eq!(
            lines.next().unwrap(),
            "row_type,user,repo,pr_id,title,merged_on,pr_state,pr_url,file_path,file_status,prs,lines_added,lines_removed,lines_net,lines_total_change,lines_added_new,lines_removed_new,lines_added_modified,lines_removed_modified,comment_lines_added,comment_lines_removed,source_lines_added,source_lines_removed,blank_lines_added,blank_lines_removed,delivered_prs,delivered_lines_added,delivered_lines_removed,delivered_lines_net,delivered_lines_total_change,closed_prs,closed_lines_added,closed_lines_removed,closed_lines_net,closed_lines_total_change"
        );
        assert_eq!(lines.clone().count(), 7);
        assert!(lines.clone().any(|l| l.starts_with("file,")));
        assert!(
            lines
                .clone()
                .any(|l| l.starts_with("grand_total,GRAND TOTAL,TOTAL,"))
        );
        assert!(lines.any(|l| l.contains("https://bitbucket.org/aevainc/eve/pull-requests/101")));
    }

    #[test]
    fn markdown_has_three_tables_with_expected_content() {
        let text = render_markdown(&sample_rows());
        assert!(text.contains("## Report"));
        assert!(text.contains("## Delivered (Merged) Summary"));
        assert!(text.contains("## Legend"));
        // Main report table: header row, a PR row, a file row, no
        // Delivered/Closed columns (those are their own section).
        assert!(text.contains("| User | Repo | PR # | Title / File |"));
        assert!(!text.contains("| Delivered PRs |") || text.contains("## Delivered"));
        assert!(text.contains("| 101 |"));
        assert!(text.contains("[View PR](https://bitbucket.org/aevainc/eve/pull-requests/101)"));
        assert!(text.contains("src/new_file.py"));
        // Delivered summary: one row per user (merged-only), GRAND TOTAL bolded.
        assert!(text.contains("| Krishna Addepalli | 2 | 150 | 45 | 105 | 195 | 1 | 50 | 100 |"));
        assert!(text.contains("| **GRAND TOTAL** | 2 | 150 | 45 | 105 | 195 | 1 | 50 | 100 |"));
        // Legend covers every column, same shared data as the table/XLSX legend.
        assert!(text.contains("| Row types |"));
        assert!(text.contains("| PR Link |"));
    }

    #[test]
    fn markdown_escapes_pipes_in_titles() {
        let mut rows = sample_rows();
        rows[0].title = Some("Fix | pipe in title".to_string());
        let text = render_markdown(&rows);
        assert!(text.contains("Fix \\| pipe in title"));
    }

    #[test]
    fn html_has_three_tables_with_expected_content() {
        let text = render_html(&sample_rows(), false);
        assert!(text.contains("<h2>Report</h2>"));
        assert!(text.contains("<h2>Delivered (Merged) Summary</h2>"));
        assert!(text.contains("<h2>Legend</h2>"));
        assert!(text.contains("<th>User</th>"));
        assert!(text.contains("<td>101</td>"));
        assert!(
            text.contains(
                "<a class=\"pr-link\" href=\"https://bitbucket.org/aevainc/eve/pull-requests/101\">View PR</a>"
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
        // Charts come before the Legend and after the Delivered Summary,
        // same ordering as the XLSX Delivered sheet relative to Legend.
        let summary_idx = text.find("<h2>Delivered (Merged) Summary</h2>").unwrap();
        let charts_idx = text.find("<h3>Charts</h3>").unwrap();
        let legend_idx = text.find("<h2>Legend</h2>").unwrap();
        assert!(summary_idx < charts_idx);
        assert!(charts_idx < legend_idx);
        // GRAND TOTAL row is excluded from the charts, same as XLSX, so
        // only the two real users' names appear as SVG legend/axis labels.
        let charts_section = &text[charts_idx..legend_idx];
        assert!(charts_section.contains("Krishna Addepalli"));
        assert!(charts_section.contains("Bhargav Nammi"));
        assert!(!charts_section.contains("GRAND TOTAL"));
    }

    #[test]
    fn json_round_trips_row_count() {
        let rows = sample_rows();
        let text = serde_json::to_string(&rows).unwrap();
        let parsed: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed.len(), rows.len());
    }

    #[test]
    fn xlsx_writes_valid_file() {
        let path = std::env::temp_dir().join("bb_loc_report_test.xlsx");
        let path_str = path.to_str().unwrap();
        write_xlsx(&sample_rows(), path_str, false).unwrap();
        assert!(path.exists());
        let bytes = std::fs::read(&path).unwrap();
        // xlsx is a zip; a valid file starts with the local file header magic.
        assert_eq!(&bytes[0..2], b"PK");
        let _ = std::fs::remove_file(&path);
    }

    /// Opens an xlsx produced by `write_xlsx` and returns its sheet names in
    /// workbook order, for structural assertions without a Python/openpyxl
    /// dependency.
    fn open_xlsx(path: &std::path::Path) -> calamine::Xlsx<std::io::BufReader<std::fs::File>> {
        calamine::open_workbook(path).expect("xlsx must open with calamine")
    }

    fn header_row(
        workbook: &mut calamine::Xlsx<std::io::BufReader<std::fs::File>>,
        sheet: &str,
    ) -> Vec<String> {
        use calamine::Reader;
        let range = workbook
            .worksheet_range(sheet)
            .unwrap_or_else(|e| panic!("sheet {sheet} must exist: {e}"));
        range
            .rows()
            .next()
            .expect("sheet must have a header row")
            .iter()
            .map(|c| c.to_string())
            .collect()
    }

    #[test]
    fn xlsx_has_expected_sheets_in_order() {
        use calamine::Reader;
        let path = std::env::temp_dir().join("bb_loc_report_test_sheets.xlsx");
        write_xlsx(&sample_rows(), path.to_str().unwrap(), false).unwrap();
        let workbook = open_xlsx(&path);
        assert_eq!(
            workbook.sheet_names(),
            ["LOC Report", "Legend", "Delivered"]
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn xlsx_loc_report_sheet_has_no_delivered_or_closed_columns() {
        let path = std::env::temp_dir().join("bb_loc_report_test_loc_report.xlsx");
        write_xlsx(&sample_rows(), path.to_str().unwrap(), false).unwrap();
        let mut workbook = open_xlsx(&path);
        let headers = header_row(&mut workbook, "LOC Report");
        assert_eq!(
            headers,
            vec![
                "User",
                "Repo",
                "PR #",
                "Title / File",
                "File Status",
                "Merged On",
                "PR State",
                "PRs",
                "Lines Added",
                "Lines Removed",
                "Lines Net",
                "Total Change",
                "Added (New Files)",
                "Removed (New Files)",
                "Added (Modified Files)",
                "Removed (Modified Files)",
                "Comment Lines Added",
                "Comment Lines Removed",
                "Source Lines Added",
                "Source Lines Removed",
                "Blank Lines Added",
                "Blank Lines Removed",
                "PR Link",
            ]
        );
        assert!(
            headers
                .iter()
                .all(|h| !h.contains("Delivered") && !h.contains("Closed")),
            "LOC Report sheet must not carry Delivered/Closed columns: {headers:?}"
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn xlsx_delivered_sheet_has_merged_only_totals_and_grand_total() {
        use calamine::{Data, DataType, Reader};
        let path = std::env::temp_dir().join("bb_loc_report_test_delivered.xlsx");
        write_xlsx(&sample_rows(), path.to_str().unwrap(), false).unwrap();
        let mut workbook = open_xlsx(&path);
        let headers = header_row(&mut workbook, "Delivered");
        assert_eq!(
            headers,
            vec![
                "User",
                "Delivered PRs",
                "Delivered Lines Added",
                "Delivered Lines Removed",
                "Delivered Lines Net",
                "Delivered Total Change",
                "Closed PRs",
                "New Lines Added",
                "Modified Lines Added",
            ]
        );

        let range = workbook.worksheet_range("Delivered").unwrap();
        let rows: Vec<Vec<Data>> = range.rows().skip(1).map(|r| r.to_vec()).collect();
        // sample_rows() has two users' Total rows (Krishna, Bhargav) plus a GRAND TOTAL row.
        assert_eq!(rows.len(), 3);

        let krishna = &rows[0];
        assert_eq!(krishna[0].to_string(), "Krishna Addepalli");
        assert_eq!(krishna[1].as_i64(), Some(2));
        assert_eq!(krishna[2].as_i64(), Some(150));
        assert_eq!(krishna[3].as_i64(), Some(45));
        assert_eq!(krishna[4].as_i64(), Some(105));
        assert_eq!(krishna[5].as_i64(), Some(195));
        assert_eq!(krishna[6].as_i64(), Some(1));
        assert_eq!(krishna[7].as_i64(), Some(50));
        assert_eq!(krishna[8].as_i64(), Some(100));

        let grand = &rows[2];
        assert_eq!(grand[0].to_string(), "GRAND TOTAL");
        assert_eq!(grand[1].as_i64(), Some(2));
        assert_eq!(grand[2].as_i64(), Some(150));
        assert_eq!(grand[3].as_i64(), Some(45));
        assert_eq!(grand[4].as_i64(), Some(105));
        assert_eq!(grand[5].as_i64(), Some(195));
        assert_eq!(grand[6].as_i64(), Some(1));
        assert_eq!(grand[7].as_i64(), Some(50));
        assert_eq!(grand[8].as_i64(), Some(100));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn xlsx_legend_sheet_covers_every_column() {
        let path = std::env::temp_dir().join("bb_loc_report_test_legend.xlsx");
        write_xlsx(&sample_rows(), path.to_str().unwrap(), false).unwrap();
        let mut workbook = open_xlsx(&path);
        let headers = header_row(&mut workbook, "Legend");
        assert_eq!(headers, vec!["Column", "Meaning"]);

        use calamine::Reader;
        let range = workbook.worksheet_range("Legend").unwrap();
        let labels: Vec<String> = range.rows().skip(1).map(|r| r[0].to_string()).collect();
        assert!(labels.iter().any(|l| l.starts_with("PR Link")));
        assert!(labels.iter().any(|l| l.contains("Delivered (Merged)")));
        assert!(labels.iter().any(|l| l.contains("Closed")));
        let _ = std::fs::remove_file(&path);
    }

    /// calamine doesn't expose a chart-reading API, so this opens the xlsx
    /// as a raw zip archive (which is all an xlsx is) and returns the
    /// concatenated text of every `xl/charts/chart*.xml` part. This is the
    /// Rust-native equivalent of inspecting the chart XML by hand in a zip
    /// browser.
    fn all_chart_xml(path: &std::path::Path) -> String {
        let file = std::fs::File::open(path).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let chart_names: Vec<String> = (0..archive.len())
            .map(|i| {
                archive
                    .by_index(i)
                    .unwrap()
                    .name()
                    .unwrap_or_default()
                    .to_string()
            })
            .filter(|name| name.starts_with("xl/charts/chart") && name.ends_with(".xml"))
            .collect();
        let mut combined = String::new();
        for name in chart_names {
            std::io::Read::read_to_string(&mut archive.by_name(&name).unwrap(), &mut combined)
                .unwrap();
        }
        combined
    }

    #[test]
    fn xlsx_has_no_charts_by_default() {
        let path = std::env::temp_dir().join("bb_loc_report_test_no_charts.xlsx");
        write_xlsx(&sample_rows(), path.to_str().unwrap(), false).unwrap();
        assert!(all_chart_xml(&path).is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn xlsx_delivered_sheet_has_all_charts_when_enabled() {
        let path = std::env::temp_dir().join("bb_loc_report_test_chart.xlsx");
        write_xlsx(&sample_rows(), path.to_str().unwrap(), true).unwrap();
        let chart_xml = all_chart_xml(&path);

        assert!(chart_xml.contains("Delivered Lines Added"));
        assert!(chart_xml.contains("Delivered Lines Removed"));
        assert!(chart_xml.contains("Delivered Lines Added vs Removed by User"));
        assert!(chart_xml.contains("Merged vs Closed PRs by User"));
        assert!(chart_xml.contains("Share of Total Delivered Effort by User"));
        assert!(chart_xml.contains("New vs Modified Lines Added by User"));

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn svg_pie_chart_single_nonzero_slice_draws_a_full_circle() {
        // A single user with 100% of the total is the degenerate case for
        // the "move-to-center, arc, close" path construction (start and end
        // points of the arc coincide) -- must fall back to a plain <circle>
        // instead of silently rendering nothing.
        let svg = svg_pie_chart(
            "Share",
            &["Only User".to_string(), "Zero User".to_string()],
            &[100.0, 0.0],
        );
        assert!(svg.contains("<circle"));
        assert!(!svg.contains("<path"));
        assert!(svg.contains("100%"));
    }

    #[test]
    fn svg_pie_chart_multiple_slices_draws_paths() {
        let svg = svg_pie_chart("Share", &["A".to_string(), "B".to_string()], &[75.0, 25.0]);
        assert!(svg.contains("<path"));
        assert!(!svg.contains("<circle"));
        assert!(svg.contains("75%"));
        assert!(svg.contains("25%"));
    }
}
