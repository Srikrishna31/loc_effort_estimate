//! The plain-text table renderer (the default, or `.txt`/`.text` outfile):
//! one indented block per user/repo/PR, ending with a grand total and the
//! legend.
use super::legend::legend;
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
    lines.extend(legend());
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

pub(super) fn render_table(rows: &[Row]) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut last_user: Option<&str> = None;
    let mut last_repo: Option<&str> = None;

    for r in rows {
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
}
