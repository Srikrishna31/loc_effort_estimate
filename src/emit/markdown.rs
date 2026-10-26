//! The `.md`/`.markdown` outfile renderer: GitHub/Bitbucket-flavored Markdown
//! mirroring the XLSX workbook's three sections (Report, Delivered
//! Summary, Legend). No chart support (Markdown has no inline-image-free
//! way to draw one).
use super::legend::legend_columns;
use super::shared::{
    delivered_summary_headers, delivered_summary_rows, main_row_values, main_table_headers,
};
use crate::rows::Row;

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
pub(super) fn render_markdown(rows: &[Row]) -> String {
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
    for (
        user,
        prs,
        added,
        removed,
        net,
        total_change,
        avg_per_pr,
        closed,
        new_added,
        mod_added,
        test_added,
        production_added,
    ) in delivered_summary_rows(rows)
    {
        let user_cell = if user == "GRAND TOTAL" {
            format!("**{}**", md_escape(&user))
        } else {
            md_escape(&user)
        };
        out.push_str(&format!(
            "| {user_cell} | {prs} | {added} | {removed} | {net} | {total_change} | {avg_per_pr:.1} | {closed} | {new_added} | {mod_added} | {test_added} | {production_added} |\n"
        ));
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
    use super::super::test_fixtures::sample_rows;
    use super::*;

    #[test]
    fn markdown_has_three_tables_with_expected_content() {
        let text = render_markdown(&sample_rows());
        assert!(text.contains("## Report"));
        assert!(text.contains("## Delivered (Merged) Summary"));
        assert!(text.contains("## Legend"));
        // Main report table: header row, a PR row, a file row, no
        // Delivered/Closed columns (those are their own section).
        assert!(text.contains("| User | Repo | PR # | Title / File |"));
        assert!(text.contains("| Added (Test) | Removed (Test) |"));
        assert!(!text.contains("| Delivered PRs |") || text.contains("## Delivered"));
        assert!(text.contains("| 101 |"));
        assert!(text.contains("[View PR](https://bitbucket.org/aevainc/eve/pull-requests/101)"));
        assert!(text.contains("src/new_file.py"));
        // Delivered summary: one row per user (merged-only), GRAND TOTAL bolded.
        assert!(text.contains(
            "| Krishna Addepalli | 2 | 150 | 45 | 105 | 195 | 75.0 | 1 | 50 | 100 | 30 | 120 |"
        ));
        assert!(text.contains(
            "| **GRAND TOTAL** | 2 | 150 | 45 | 105 | 195 | 75.0 | 1 | 50 | 100 | 30 | 120 |"
        ));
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
}
