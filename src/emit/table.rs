//! The plain-text table renderer (the default, or `.txt`/`.text` outfile):
//! one indented block per user/repo/PR, ending with a grand total and the
//! legend.
use super::legend::{delivered_legend, module_legend, open_prs_legend, report_legend};
use crate::rows::{Row, RowType};

fn push_line_stats(lines: &mut Vec<String>, indent: &str, r: &Row) {
    if r.comment_lines_added.is_some() {
        lines.push(format!(
            "{indent}lines: comment +{}/-{}, source +{}/-{}, blank +{}/-{}",
            r.comment_lines_added.unwrap_or(0),
            r.comment_lines_removed.unwrap_or(0),
            r.source_lines_added.unwrap_or(0),
            r.source_lines_removed.unwrap_or(0),
            r.blank_lines_added.unwrap_or(0),
            r.blank_lines_removed.unwrap_or(0),
        ));
    }
}

fn push_test_split(lines: &mut Vec<String>, indent: &str, r: &Row) {
    if r.lines_added_test.is_some() {
        lines.push(format!(
            "{indent}test +{}/-{}, production +{}/-{}",
            r.lines_added_test.unwrap_or(0),
            r.lines_removed_test.unwrap_or(0),
            r.lines_added_production.unwrap_or(0),
            r.lines_removed_production.unwrap_or(0),
        ));
    }
}

fn push_grand_total(lines: &mut Vec<String>, r: &Row) {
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
    push_test_split(lines, "  ", r);
    push_line_stats(lines, "  ", r);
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
    lines.extend(report_legend());
    lines.push(String::new());
    lines.extend(delivered_legend());
}

fn push_pr_row(lines: &mut Vec<String>, r: &Row) {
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
    push_test_split(lines, "        ", r);
    push_line_stats(lines, "        ", r);
    if let Some(url) = r.pr_url.as_deref() {
        lines.push(format!("        {url}"));
    }
}

fn push_file_row(lines: &mut Vec<String>, r: &Row) {
    lines.push(format!(
        "        {:<10} +{:<6}-{:<6}  {}",
        r.file_status.as_deref().unwrap_or(""),
        r.lines_added,
        r.lines_removed,
        r.file_path.as_deref().unwrap_or("")
    ));
}

fn push_subtotal_row(lines: &mut Vec<String>, r: &Row) {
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
    push_test_split(lines, "      ", r);
    push_line_stats(lines, "      ", r);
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

/// Renders one numeric field for the plain-text Module Summary: the value
/// if present, or "N/A" for a pre-seeded no-activity module (see
/// `Row::module_no_activity`) -- this renderer has no color concept, so a
/// `[NO ACTIVITY]` tag on the module's own line (see below) stands in for
/// every other renderer's red highlight.
fn module_field(v: Option<i64>) -> String {
    v.map(|v| v.to_string())
        .unwrap_or_else(|| "N/A".to_string())
}

fn module_field_u(v: Option<u64>) -> String {
    v.map(|v| v.to_string())
        .unwrap_or_else(|| "N/A".to_string())
}

fn push_module_summary(lines: &mut Vec<String>, rows: &[Row]) {
    let module_rows: Vec<&Row> = rows
        .iter()
        .filter(|r| matches!(r.row_type, RowType::Module))
        .collect();
    if module_rows.is_empty() {
        return;
    }
    lines.push(String::new());
    lines.push("MODULE SUMMARY".to_string());
    lines.push("=".repeat("MODULE SUMMARY".len()));

    let mut grand_delivered_prs = 0u64;
    let mut grand_delivered_files = 0u64;
    let mut grand_delivered_added = 0i64;
    let mut grand_delivered_removed = 0i64;
    let mut grand_delivered_net = 0i64;
    let mut grand_delivered_total = 0i64;
    let mut grand_closed_prs = 0u64;
    let mut grand_closed_added = 0i64;
    let mut grand_closed_removed = 0i64;
    let mut grand_closed_net = 0i64;
    let mut grand_closed_total = 0i64;

    for r in &module_rows {
        let no_activity_tag = if r.module_no_activity {
            "  [NO ACTIVITY]"
        } else {
            ""
        };
        lines.push(format!(
            "  {:<20} delivered (merged): {} PR(s), {} file(s), +{} -{} net {} total {}{no_activity_tag}",
            r.module.as_deref().unwrap_or(""),
            module_field_u(r.module_delivered_prs),
            module_field_u(r.module_delivered_file_count),
            module_field(r.module_delivered_lines_added),
            module_field(r.module_delivered_lines_removed),
            module_field(r.module_delivered_lines_net),
            module_field(r.module_delivered_lines_total_change),
        ));
        lines.push(format!(
            "  {:<20}   closed: {} PR(s), +{} -{} net {} total {}",
            "",
            module_field_u(r.module_closed_prs),
            module_field(r.module_closed_lines_added),
            module_field(r.module_closed_lines_removed),
            module_field(r.module_closed_lines_net),
            module_field(r.module_closed_lines_total_change),
        ));
        grand_delivered_prs += r.module_delivered_prs.unwrap_or(0);
        grand_delivered_files += r.module_delivered_file_count.unwrap_or(0);
        grand_delivered_added += r.module_delivered_lines_added.unwrap_or(0);
        grand_delivered_removed += r.module_delivered_lines_removed.unwrap_or(0);
        grand_delivered_net += r.module_delivered_lines_net.unwrap_or(0);
        grand_delivered_total += r.module_delivered_lines_total_change.unwrap_or(0);
        grand_closed_prs += r.module_closed_prs.unwrap_or(0);
        grand_closed_added += r.module_closed_lines_added.unwrap_or(0);
        grand_closed_removed += r.module_closed_lines_removed.unwrap_or(0);
        grand_closed_net += r.module_closed_lines_net.unwrap_or(0);
        grand_closed_total += r.module_closed_lines_total_change.unwrap_or(0);
    }

    lines.push(format!(
        "  {:<20} delivered (merged): {} PR(s), {} file(s), +{} -{} net {} total {}",
        "GRAND TOTAL",
        grand_delivered_prs,
        grand_delivered_files,
        grand_delivered_added,
        grand_delivered_removed,
        grand_delivered_net,
        grand_delivered_total,
    ));
    lines.push(format!(
        "  {:<20}   closed: {} PR(s), +{} -{} net {} total {}",
        "",
        grand_closed_prs,
        grand_closed_added,
        grand_closed_removed,
        grand_closed_net,
        grand_closed_total,
    ));
    lines.push(String::new());
    lines.extend(module_legend());
}

// Monthly Trends is chart-only now (see the HTML/XLSX renderers'
// equivalent sections); the plain table has no chart primitive, so it
// never renders that section (its rows are simply skipped below, same
// as Module rows interleaved among the per-user blocks).

fn push_total_row(lines: &mut Vec<String>, r: &Row) {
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
    push_test_split(lines, "    ", r);
    push_line_stats(lines, "    ", r);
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
}

fn push_open_pr_row(lines: &mut Vec<String>, r: &Row) {
    let merged = r.merged_on.as_deref().unwrap_or("");
    let merged = &merged[..merged.len().min(10)];
    let mut title = r.title.clone().unwrap_or_default();
    if title.chars().count() > 60 {
        title = title.chars().take(57).collect::<String>() + "...";
    }
    lines.push(format!(
        "    PR #{:<8} {:<12} +{:<8}-{:<8} net {:>7} total {:<7}(new +{}/-{}, mod +{}/-{})  {}",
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
        title
    ));
    push_test_split(lines, "        ", r);
    push_line_stats(lines, "        ", r);
    if let Some(url) = r.pr_url.as_deref() {
        lines.push(format!("        {url}"));
    }
}

fn push_open_file_row(lines: &mut Vec<String>, r: &Row) {
    push_file_row(lines, r);
}

fn push_open_subtotal_row(lines: &mut Vec<String>, r: &Row) {
    lines.push(format!(
        "    subtotal: {} open PR(s), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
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
    push_test_split(lines, "      ", r);
    push_line_stats(lines, "      ", r);
}

fn push_open_total_row(lines: &mut Vec<String>, r: &Row) {
    lines.push(format!(
        "  TOTAL across repos: {} open PR(s), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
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
    push_test_split(lines, "    ", r);
    push_line_stats(lines, "    ", r);
}

fn push_open_grand_total(lines: &mut Vec<String>, r: &Row) {
    lines.push(String::new());
    lines.push(format!(
        "GRAND TOTAL: {} open PR(s), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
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
    push_test_split(lines, "  ", r);
    push_line_stats(lines, "  ", r);
    lines.push(String::new());
    lines.extend(open_prs_legend());
}

/// Renders the separate "Open/WIP PRs" section (on by default;
/// `--no-open-prs` disables it entirely), after the main Report
/// section's grand total/legend and the optional Module Summary. Mirrors
/// `render_table`'s main loop, but over `OpenPr`/`OpenFile`/
/// `OpenSubtotal`/`OpenTotal`/`OpenGrandTotal` rows only.
fn push_open_prs_section(lines: &mut Vec<String>, rows: &[Row]) {
    let open_rows: Vec<&Row> = rows
        .iter()
        .filter(|r| {
            matches!(
                r.row_type,
                RowType::OpenPr
                    | RowType::OpenFile
                    | RowType::OpenSubtotal
                    | RowType::OpenTotal
                    | RowType::OpenGrandTotal
            )
        })
        .collect();
    if open_rows.is_empty() {
        return;
    }

    lines.push(String::new());
    lines.push("OPEN/WIP PRS".to_string());
    lines.push("=".repeat("OPEN/WIP PRS".len()));

    let mut last_user: Option<&str> = None;
    let mut last_repo: Option<&str> = None;

    for r in open_rows {
        if matches!(r.row_type, RowType::OpenGrandTotal) {
            push_open_grand_total(lines, r);
            continue;
        }
        if last_user != Some(r.user.as_str()) {
            lines.push(String::new());
            lines.push(r.user.clone());
            lines.push("=".repeat(r.user.len()));
            last_repo = None;
        }
        if matches!(r.row_type, RowType::OpenPr | RowType::OpenSubtotal)
            && last_repo != Some(r.repo.as_str())
        {
            lines.push(format!("  [{}]", r.repo));
            lines.push(format!(
                "    {:<11} {:<12} {:<9}{:<9} {:>7}  Title",
                "PR", "Updated", "Added", "Removed", "Net"
            ));
            last_repo = Some(r.repo.as_str());
        }

        match r.row_type {
            RowType::OpenPr => push_open_pr_row(lines, r),
            RowType::OpenFile => push_open_file_row(lines, r),
            RowType::OpenSubtotal => push_open_subtotal_row(lines, r),
            RowType::OpenTotal => {
                push_open_total_row(lines, r);
                last_repo = None;
            }
            RowType::OpenGrandTotal => unreachable!("handled above via `continue`"),
            _ => unreachable!("filtered to open row types above"),
        }
        last_user = Some(r.user.as_str());
    }
}

pub(super) fn render_table(rows: &[Row]) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut last_user: Option<&str> = None;
    let mut last_repo: Option<&str> = None;

    for r in rows {
        if matches!(
            r.row_type,
            RowType::Module
                | RowType::MonthlyTrend
                | RowType::OpenPr
                | RowType::OpenFile
                | RowType::OpenSubtotal
                | RowType::OpenTotal
                | RowType::OpenGrandTotal
        ) {
            // Module/MonthlyTrend rows carry no user/repo and are
            // rendered as their own sections after the grand total/
            // legend instead of being interleaved into the per-user
            // blocks above; Open* rows belong to the separate "Open/WIP
            // PRs" section, rendered by `push_open_prs_section` after
            // that.
            continue;
        }
        if matches!(r.row_type, RowType::GrandTotal) {
            push_grand_total(&mut lines, r);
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
            RowType::Pr => push_pr_row(&mut lines, r),
            RowType::File => push_file_row(&mut lines, r),
            RowType::Subtotal => push_subtotal_row(&mut lines, r),
            RowType::Total => {
                push_total_row(&mut lines, r);
                last_repo = None;
            }
            RowType::GrandTotal | RowType::Module | RowType::MonthlyTrend => {
                unreachable!("handled above via `continue`")
            }
            RowType::OpenPr
            | RowType::OpenFile
            | RowType::OpenSubtotal
            | RowType::OpenTotal
            | RowType::OpenGrandTotal => {
                unreachable!("filtered out above via `continue`")
            }
        }
        last_user = Some(r.user.as_str());
    }

    push_module_summary(&mut lines, rows);
    push_open_prs_section(&mut lines, rows);

    // Python's version starts rows with "\n{user}" (one leading blank line
    // per new user, none before the very first line). Trim the artificial
    // leading blank line this loop produces before the first user header.
    if lines.first().map(String::is_empty).unwrap_or(false) {
        lines.remove(0);
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::super::test_fixtures::sample_rows;
    use super::*;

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
        assert!(text.contains("test +15/-1, production +45/-3"));
        assert!(text.contains("lines: comment +8/-1, source +45/-3, blank +7/-0"));
        assert!(text.contains("https://bitbucket.org/aevainc/eve/pull-requests/101"));
        assert!(text.contains("total 64"));
        assert!(text.contains("delivered (merged): 2 PR(s), +150 -45 net 105 total 195"));
        assert!(text.contains("closed: 1 PR(s), +5 -2 net 3 total 7"));
        assert!(text.contains("Legend:"));
        // The Report legend covers every Report-table column.
        assert!(text.contains("Row types:"));
        assert!(text.contains("PR Link:"));
        assert!(text.contains("Comment/Source/Blank Lines Added/Removed:"));
        // The Delivered/Closed legend is separate and trails the Report one.
        assert!(text.contains("Legend (Delivered/Closed Summary):"));
        assert!(text.contains("Avg Delivered Lines/PR:"));
        let report_legend_idx = text.find("Legend:").unwrap();
        let delivered_legend_idx = text.find("Legend (Delivered/Closed Summary):").unwrap();
        assert!(delivered_legend_idx > report_legend_idx);
    }

    #[test]
    fn table_renders_file_detail_rows_under_their_pr() {
        let text = render_table(&sample_rows());
        assert!(text.contains("added      +50    -0       src/new_file.py"));
        assert!(text.contains("modified   +10    -4       src/existing.py"));
    }

    #[test]
    fn table_renders_module_summary_section_after_legend_when_present() {
        use super::super::test_fixtures::base_row;
        use crate::rows::RowType;
        let mut rows = sample_rows();
        let mut m = base_row(RowType::Module, "");
        m.module = Some("Comms".to_string());
        m.module_prs = Some(3);
        m.module_file_count = Some(4);
        m.lines_added = 47;
        m.lines_removed = 6;
        m.lines_net = 41;
        m.lines_total_change = 53;
        m.module_delivered_prs = Some(2);
        m.module_delivered_file_count = Some(3);
        m.module_delivered_lines_added = Some(40);
        m.module_delivered_lines_removed = Some(5);
        m.module_delivered_lines_net = Some(35);
        m.module_delivered_lines_total_change = Some(45);
        m.module_closed_prs = Some(1);
        m.module_closed_file_count = Some(1);
        m.module_closed_lines_added = Some(7);
        m.module_closed_lines_removed = Some(1);
        m.module_closed_lines_net = Some(6);
        m.module_closed_lines_total_change = Some(8);
        rows.push(m);

        let text = render_table(&rows);
        assert!(text.contains("MODULE SUMMARY"));
        assert!(!text.contains("MODULE SUMMARY (merged only)"));
        assert!(text.contains("Comms"));
        assert!(text.contains("delivered (merged): 2 PR(s), 3 file(s), +40 -5 net 35 total 45"));
        assert!(text.contains("closed: 1 PR(s), +7 -1 net 6 total 8"));
        assert!(!text.contains("worked on"));
        // A single module's totals equal the trailing GRAND TOTAL line's:
        // the "delivered (merged): 2 PR(s), ..." line appears twice, once
        // for Comms and once for the GRAND TOTAL row with the same figures.
        assert!(text.contains("GRAND TOTAL"));
        assert_eq!(
            text.matches("delivered (merged): 2 PR(s), 3 file(s), +40 -5 net 35 total 45")
                .count(),
            2
        );
        let legend_idx = text.find("Legend:").unwrap();
        let module_idx = text.find("MODULE SUMMARY").unwrap();
        assert!(module_idx > legend_idx);
        // GRAND TOTAL must be the last module entry, after every real
        // module. Restrict the search to the Module Summary section
        // itself (up to its own trailing legend), since the legend text
        // also mentions "GRAND TOTAL" in a column description.
        let module_legend_idx = text.find("Legend (Module Summary):").unwrap();
        let module_section = &text[module_idx..module_legend_idx];
        let comms_idx = module_section.find("Comms").unwrap();
        let grand_idx = module_section.rfind("GRAND TOTAL").unwrap();
        assert!(grand_idx > comms_idx);
        // The Module Summary's own legend follows the section, after the
        // GRAND TOTAL row.
        assert!(text.contains("Legend (Module Summary):"));
        assert!(module_legend_idx > module_idx);
    }

    #[test]
    fn table_renders_no_activity_module_as_na_with_tag() {
        use crate::row_builders::module_row_no_activity;
        let mut rows = sample_rows();
        rows.push(module_row_no_activity("Util"));

        let text = render_table(&rows);
        assert!(text.contains(
            "Util                 delivered (merged): N/A PR(s), N/A file(s), +N/A -N/A net N/A total N/A  [NO ACTIVITY]"
        ));
        assert!(text.contains("closed: N/A PR(s), +N/A -N/A net N/A total N/A"));
    }

    #[test]
    fn table_omits_module_summary_section_when_absent() {
        let text = render_table(&sample_rows());
        assert!(!text.contains("MODULE SUMMARY"));
    }

    #[test]
    fn table_renders_grand_total_last() {
        let text = render_table(&sample_rows());
        assert!(text.contains(
            "GRAND TOTAL: 3 PR(s) (merged + closed), +155 -47 net 108 total 202  (new +50/-0, mod +100/-45)"
        ));
        assert!(text.contains("test +30/-3, production +120/-42"));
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
    fn table_never_renders_monthly_trends_section() {
        // Chart-only now (see html.rs/xlsx's equivalent sections); the
        // plain table has no chart primitive, so Monthly Trends never
        // appears here, present or not.
        use super::super::test_fixtures::sample_monthly_trend_rows;
        let mut rows = sample_rows();
        rows.extend(sample_monthly_trend_rows());

        let text = render_table(&rows);
        assert!(!text.contains("MONTHLY TRENDS"));
        assert!(!text.contains("Legend (Monthly Trends):"));
        assert!(!text.contains("2026-08"));
    }

    #[test]
    fn table_omits_monthly_trends_section_when_absent() {
        let text = render_table(&sample_rows());
        assert!(!text.contains("MONTHLY TRENDS"));
    }

    #[test]
    fn table_omits_open_prs_section_when_absent() {
        let text = render_table(&sample_rows());
        assert!(!text.contains("OPEN/WIP PRS"));
    }

    #[test]
    fn table_renders_open_prs_section_after_report_legend_when_present() {
        use super::super::test_fixtures::sample_open_rows;
        let mut rows = sample_rows();
        rows.extend(sample_open_rows());

        let text = render_table(&rows);
        assert!(text.contains("OPEN/WIP PRS"));
        assert!(text.contains("refactor telemetry pipeline"));
        assert!(text.contains("src/telemetry.py"));
        assert!(text.contains("Legend (Open/WIP PRs):"));

        let report_legend_idx = text.find("Legend:").unwrap();
        let open_idx = text.find("OPEN/WIP PRS").unwrap();
        assert!(open_idx > report_legend_idx);

        // Open PRs must not leak into the main Report section (before the
        // Report legend).
        let report_section = &text[..report_legend_idx];
        assert!(!report_section.contains("refactor telemetry pipeline"));

        let open_legend_idx = text.find("Legend (Open/WIP PRs):").unwrap();
        assert!(open_legend_idx > open_idx);
    }
}
