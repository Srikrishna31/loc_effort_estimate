//! The `.md`/`.markdown` outfile renderer: GitHub/Bitbucket-flavored Markdown
//! mirroring the XLSX workbook's three sections (Report, Delivered
//! Summary, Legend). No chart support (Markdown has no inline-image-free
//! way to draw one).
use super::legend::legend_columns;
use super::shared::{
    compute_serial_numbers, delivered_summary_display_values, delivered_summary_headers,
    delivered_summary_rows, has_file_rows, main_row_values, main_table_headers, module_cell_i64,
    module_cell_u64, module_summary_headers, module_summary_rows,
};
use crate::rows::{Row, RowType};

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

/// Renders the same three sections as the XLSX workbook (Delivered
/// Summary, Report, Legend -- Delivered Summary leads, matching the XLSX
/// sheet/HTML section order) as GitHub/Bitbucket-flavored Markdown,
/// suitable for pasting into a wiki page or PR description.
pub(super) fn render_markdown(rows: &[Row]) -> String {
    let mut out = String::new();
    out.push_str("# LOC Report\n\n");
    let include_file_status = has_file_rows(rows);
    let serials = compute_serial_numbers(rows);

    out.push_str("## Delivered (Merged) Summary\n\n");
    out.push_str(&md_table_header(&delivered_summary_headers()));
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
        let user_cell = if user == "GRAND TOTAL" {
            format!("**{}**", md_escape(&user))
        } else {
            md_escape(&user)
        };
        out.push_str(&format!(
            "| {user_cell} | {prs} | {production_added} | {test_added} | {added} | {removed} | {net} | {total_change} | {avg_per_pr:.1} | {closed} |\n"
        ));
    }

    out.push_str("\n## Report\n\n");
    out.push_str(&md_table_header(&main_table_headers(include_file_status)));
    for (r, serial) in rows
        .iter()
        .zip(serials.iter())
        .filter(|(r, _)| !matches!(r.row_type, RowType::Module))
    {
        let (cells, pr_url) = main_row_values(r, include_file_status, *serial);
        let mut cell_strs: Vec<String> = cells.iter().map(|c| md_escape(c)).collect();
        // "Title / File" is cell index 2; when a PR URL exists, make the
        // title itself the clickable link straight through to Bitbucket,
        // rather than a separate trailing link column.
        if let Some(url) = pr_url {
            cell_strs[2] = format!("[{}]({url})", cell_strs[2]);
        }
        out.push_str(&format!("| {} |\n", cell_strs.join(" | ")));
    }

    let module_rows = module_summary_rows(rows);
    if !module_rows.is_empty() {
        out.push_str("\n## Module Summary\n\n");
        out.push_str(&md_table_header(&module_summary_headers()));
        for entry in &module_rows {
            // GFM tables allow raw inline HTML in a cell; there's no plain
            // Markdown syntax for color, so a pre-seeded no-activity module
            // (see `Row::module_no_activity`) gets a red `<span>` around
            // its name instead, the same "red highlight" request as every
            // other renderer.
            let module_cell = if entry.no_activity {
                format!(
                    "<span style=\"color:red\">{}</span>",
                    md_escape(&entry.module)
                )
            } else if entry.module == "GRAND TOTAL" {
                format!("**{}**", md_escape(&entry.module))
            } else {
                md_escape(&entry.module)
            };
            let delivered_prs = module_cell_u64(entry.delivered_prs);
            let delivered_files = module_cell_u64(entry.delivered_files);
            let delivered_added = module_cell_i64(entry.delivered_added);
            let delivered_removed = module_cell_i64(entry.delivered_removed);
            let delivered_net = module_cell_i64(entry.delivered_net);
            let closed_prs = module_cell_u64(entry.closed_prs);
            let closed_added = module_cell_i64(entry.closed_added);
            let closed_removed = module_cell_i64(entry.closed_removed);
            let closed_net = module_cell_i64(entry.closed_net);
            out.push_str(&format!(
                "| {module_cell} | {delivered_prs} | {delivered_files} | {delivered_added} | {delivered_removed} | {delivered_net} | {closed_prs} | {closed_added} | {closed_removed} | {closed_net} |\n"
            ));
        }
    }

    out.push_str("\n## Legend\n\n");
    out.push_str(&md_table_header(&["Column", "Meaning"]));
    for (label, desc) in legend_columns() {
        out.push_str(&format!("| {} | {} |\n", md_escape(label), md_escape(desc)));
    }

    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::super::test_fixtures::sample_rows;
    use super::*;

    #[test]
    fn markdown_has_three_tables_with_expected_content() {
        let text = render_markdown(&sample_rows());
        assert!(text.contains("## Report"));
        assert!(text.contains("## Delivered (Merged) Summary"));
        assert!(text.contains("## Legend"));
        // Main report table: header row, a PR row, a file row, no
        // Delivered/Closed columns (those are their own section), and no
        // separate "PR #"/"PR Link" columns -- the PR title cell itself
        // is the hyperlink.
        assert!(text.contains("| S.No | User | Title / File |"));
        assert!(text.contains("| Added (Test) | Removed (Test) |"));
        assert!(!text.contains("| Delivered PRs |") || text.contains("## Delivered"));
        assert!(text.contains(
            "[Fix sensor fusion race condition](https://bitbucket.org/aevainc/eve/pull-requests/101)"
        ));
        assert!(text.contains("src/new_file.py"));
        // Delivered summary: one row per user (merged-only), GRAND TOTAL
        // bolded; Production/Test right after Delivered PRs, no New/Modified
        // Lines Added columns.
        assert!(
            text.contains("| Krishna Addepalli | 2 | 120 | 30 | 150 | 45 | 105 | 195 | 75.0 | 1 |")
        );
        assert!(
            text.contains("| **GRAND TOTAL** | 2 | 120 | 30 | 150 | 45 | 105 | 195 | 75.0 | 1 |")
        );
        // Delivered Summary leads the document, ahead of Report/Legend.
        let summary_idx = text.find("## Delivered (Merged) Summary").unwrap();
        let report_idx = text.find("## Report").unwrap();
        let legend_idx = text.find("## Legend").unwrap();
        assert!(summary_idx < report_idx);
        assert!(report_idx < legend_idx);
        // Legend covers every column, same shared data as the table/XLSX legend.
        assert!(text.contains("| Row types |"));
        assert!(text.contains("| PR Link |"));
    }

    #[test]
    fn markdown_renders_module_summary_section_when_present() {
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

        let text = render_markdown(&rows);
        assert!(text.contains("## Module Summary"));
        assert!(text.contains("| Module | Delivered PRs | Delivered Files |"));
        assert!(!text.contains("Worked On"));
        assert!(text.contains("| Comms | 2 | 3 | 40 | 5 | 35 | 1 | 7 | 1 | 6 |"));
        // A single module's totals equal the GRAND TOTAL row's.
        assert!(text.contains("| **GRAND TOTAL** | 2 | 3 | 40 | 5 | 35 | 1 | 7 | 1 | 6 |"));
        // Module rows must not leak into the main Report table.
        let report_idx = text.find("## Report").unwrap();
        let module_idx = text.find("## Module Summary").unwrap();
        let legend_idx = text.find("## Legend").unwrap();
        assert!(report_idx < module_idx);
        assert!(module_idx < legend_idx);
        let report_section = &text[report_idx..module_idx];
        assert!(!report_section.contains("Comms"));
    }

    #[test]
    fn markdown_renders_no_activity_module_as_na_with_red_span() {
        use crate::row_builders::module_row_no_activity;
        let mut rows = sample_rows();
        rows.push(module_row_no_activity("Util"));

        let text = render_markdown(&rows);
        assert!(text.contains(
            "| <span style=\"color:red\">Util</span> | N/A | N/A | N/A | N/A | N/A | N/A | N/A | N/A | N/A |"
        ));
    }

    #[test]
    fn markdown_omits_module_summary_section_when_absent() {
        let text = render_markdown(&sample_rows());
        assert!(!text.contains("## Module Summary"));
    }

    #[test]
    fn markdown_escapes_pipes_in_titles() {
        let mut rows = sample_rows();
        rows[0].title = Some("Fix | pipe in title".to_string());
        let text = render_markdown(&rows);
        assert!(text.contains("Fix \\| pipe in title"));
    }

    #[test]
    fn file_status_column_omitted_without_file_details() {
        use crate::rows::RowType;
        let rows: Vec<Row> = sample_rows()
            .into_iter()
            .filter(|r| !matches!(r.row_type, RowType::File))
            .collect();
        let text = render_markdown(&rows);
        let header_line = text.lines().find(|l| l.starts_with("| S.No |")).unwrap();
        assert!(!header_line.contains("File Status"));
        assert!(header_line.starts_with("| S.No | User | Title / File | Merged On |"));
    }
}
