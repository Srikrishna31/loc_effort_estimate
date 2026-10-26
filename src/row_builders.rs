//! Build a single `Row` for each of the three row shapes: one PR, one file
//! within a PR (--file-details), or a subtotal/total/grand_total summary.
use crate::bitbucket::DiffstatFile;
use crate::pr_state::PrState;
use crate::rows::{Row, RowType};
use crate::stats::{PrDetail, Stats};

pub(crate) fn pr_row(name: &str, repo: &str, pr: &PrDetail) -> Row {
    let ls = pr.line_stats;
    Row {
        row_type: RowType::Pr,
        user: name.to_string(),
        repo: repo.to_string(),
        pr_id: Some(pr.id),
        title: Some(pr.title.clone()),
        merged_on: Some(pr.merged_on.clone()),
        pr_state: Some(pr.state.as_str().to_string()),
        pr_url: Some(pr.url.clone()),
        file_path: None,
        file_status: None,
        prs: None,
        lines_added: pr.added,
        lines_removed: pr.removed,
        lines_net: pr.added - pr.removed,
        lines_total_change: pr.added + pr.removed,
        lines_added_new: Some(pr.added_new),
        lines_removed_new: Some(pr.removed_new),
        lines_added_modified: Some(pr.added_modified),
        lines_removed_modified: Some(pr.removed_modified),
        lines_added_test: Some(pr.added_test),
        lines_removed_test: Some(pr.removed_test),
        lines_added_production: Some(pr.added_production),
        lines_removed_production: Some(pr.removed_production),
        comment_lines_added: ls.map(|s| s.comment_added),
        comment_lines_removed: ls.map(|s| s.comment_removed),
        source_lines_added: ls.map(|s| s.source_added),
        source_lines_removed: ls.map(|s| s.source_removed),
        blank_lines_added: ls.map(|s| s.blank_added),
        blank_lines_removed: ls.map(|s| s.blank_removed),
        delivered_prs: None,
        delivered_lines_added: None,
        delivered_lines_removed: None,
        delivered_lines_net: None,
        delivered_lines_total_change: None,
        closed_prs: None,
        closed_lines_added: None,
        closed_lines_removed: None,
        closed_lines_net: None,
        closed_lines_total_change: None,
    }
}

pub(crate) fn file_row(
    name: &str,
    repo: &str,
    pr_id: u64,
    pr_state: PrState,
    file: &DiffstatFile,
) -> Row {
    Row {
        row_type: RowType::File,
        user: name.to_string(),
        repo: repo.to_string(),
        pr_id: Some(pr_id),
        title: None,
        merged_on: None,
        pr_state: Some(pr_state.as_str().to_string()),
        pr_url: None,
        file_path: Some(file.path.clone()),
        file_status: Some(file.status.clone()),
        prs: None,
        lines_added: file.lines_added,
        lines_removed: file.lines_removed,
        lines_net: file.lines_added - file.lines_removed,
        lines_total_change: file.lines_added + file.lines_removed,
        lines_added_new: None,
        lines_removed_new: None,
        lines_added_modified: None,
        lines_removed_modified: None,
        lines_added_test: None,
        lines_removed_test: None,
        lines_added_production: None,
        lines_removed_production: None,
        comment_lines_added: None,
        comment_lines_removed: None,
        source_lines_added: None,
        source_lines_removed: None,
        blank_lines_added: None,
        blank_lines_removed: None,
        delivered_prs: None,
        delivered_lines_added: None,
        delivered_lines_removed: None,
        delivered_lines_net: None,
        delivered_lines_total_change: None,
        closed_prs: None,
        closed_lines_added: None,
        closed_lines_removed: None,
        closed_lines_net: None,
        closed_lines_total_change: None,
    }
}

/// Build a subtotal/total/grand_total row. The headline `prs`/`lines_added`/
/// `lines_removed`/`lines_net`/`lines_total_change` are **total effort**:
/// merged + closed combined, so declined work is counted in the sum a reader
/// sees first. `delivered_*` breaks out the merged-only subset (what
/// actually shipped, i.e. "Delivered (Merged)") and `closed_*` the
/// closed-only subset; `delivered_*` + `closed_*` always equals the
/// headline. The new-files/modified-files breakdown and --line-stats detail
/// stay merged-only (they describe delivered code, not declined attempts).
pub(crate) fn summary_row(
    row_type: RowType,
    name: &str,
    repo: &str,
    merged: &Stats,
    closed: &Stats,
    line_stats: bool,
) -> Row {
    let effort_prs = merged.prs + closed.prs;
    let effort_added = merged.added + closed.added;
    let effort_removed = merged.removed + closed.removed;
    Row {
        row_type,
        user: name.to_string(),
        repo: repo.to_string(),
        pr_id: None,
        title: None,
        merged_on: None,
        pr_state: None,
        pr_url: None,
        file_path: None,
        file_status: None,
        prs: Some(effort_prs),
        lines_added: effort_added,
        lines_removed: effort_removed,
        lines_net: effort_added - effort_removed,
        lines_total_change: effort_added + effort_removed,
        lines_added_new: Some(merged.added_new),
        lines_removed_new: Some(merged.removed_new),
        lines_added_modified: Some(merged.added_modified),
        lines_removed_modified: Some(merged.removed_modified),
        lines_added_test: Some(merged.added_test),
        lines_removed_test: Some(merged.removed_test),
        lines_added_production: Some(merged.added_production),
        lines_removed_production: Some(merged.removed_production),
        comment_lines_added: line_stats.then_some(merged.comment_added),
        comment_lines_removed: line_stats.then_some(merged.comment_removed),
        source_lines_added: line_stats.then_some(merged.source_added),
        source_lines_removed: line_stats.then_some(merged.source_removed),
        blank_lines_added: line_stats.then_some(merged.blank_added),
        blank_lines_removed: line_stats.then_some(merged.blank_removed),
        delivered_prs: Some(merged.prs),
        delivered_lines_added: Some(merged.added),
        delivered_lines_removed: Some(merged.removed),
        delivered_lines_net: Some(merged.added - merged.removed),
        delivered_lines_total_change: Some(merged.total_change()),
        closed_prs: Some(closed.prs),
        closed_lines_added: Some(closed.added),
        closed_lines_removed: Some(closed.removed),
        closed_lines_net: Some(closed.added - closed.removed),
        closed_lines_total_change: Some(closed.total_change()),
    }
}
