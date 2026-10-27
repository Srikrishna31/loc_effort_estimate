//! Turn the per-user/repo running totals (`results`/`pr_details`) into the
//! final flat `Vec<Row>`: PR rows, optional file-detail rows, per-repo
//! subtotals, per-user totals (including zero-PR users), and a grand total.
use crate::row_builders::{file_row, pr_row, summary_row};
use crate::rows::{Row, RowType};
use crate::stats::{PrDetail, RepoStats, Stats, accumulate};
use std::collections::{HashMap, HashSet};

pub(crate) fn build_rows(
    uuid_to_name: &HashMap<String, String>,
    results: &HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    file_details: bool,
    line_stats: bool,
) -> Vec<Row> {
    let mut rows = Vec::new();

    for (uuid, per_repo) in results {
        let name = uuid_to_name
            .get(uuid)
            .cloned()
            .unwrap_or_else(|| uuid.clone());
        let mut total_merged = Stats::default();
        let mut total_closed = Stats::default();

        // A per-repo "subtotal" row only earns its keep when a user
        // touched more than one repo -- with exactly one, "subtotal" and
        // "TOTAL across repos" would carry identical numbers, showing up
        // as a seemingly duplicated total row.
        let show_subtotals = per_repo.len() > 1;
        for (repo, repo_stats) in per_repo {
            push_pr_and_file_rows(&mut rows, uuid, repo, &name, pr_details, file_details);
            if show_subtotals {
                rows.push(summary_row(
                    RowType::Subtotal,
                    &name,
                    repo,
                    &repo_stats.merged,
                    &repo_stats.closed,
                    line_stats,
                ));
            }
            total_merged = accumulate(total_merged, &repo_stats.merged);
            total_closed = accumulate(total_closed, &repo_stats.closed);
        }

        rows.push(summary_row(
            RowType::Total,
            &name,
            "TOTAL",
            &total_merged,
            &total_closed,
            line_stats,
        ));
    }

    fill_missing_users(&mut rows, uuid_to_name, line_stats);
    rows.push(compute_grand_total(&rows, line_stats));
    rows
}

/// Sort a user+repo's PRs (merged first, then closed, newest-first within
/// each group) and push one row per PR plus, when requested, one row per
/// changed file beneath it.
fn push_pr_and_file_rows(
    rows: &mut Vec<Row>,
    uuid: &str,
    repo: &str,
    name: &str,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    file_details: bool,
) {
    let Some(details) = pr_details.get_mut(uuid).and_then(|m| m.get_mut(repo)) else {
        return;
    };
    details.sort_by(|a, b| {
        a.state
            .sort_rank()
            .cmp(&b.state.sort_rank())
            .then_with(|| b.merged_on.cmp(&a.merged_on))
    });
    for pr in details.iter() {
        rows.push(pr_row(name, repo, pr));
        if file_details {
            for file in &pr.files {
                rows.push(file_row(name, repo, pr.id, pr.state, file));
            }
        }
    }
}

/// Users resolved but with zero matching merged PRs still show up with a
/// TOTAL=0 row.
fn fill_missing_users(
    rows: &mut Vec<Row>,
    uuid_to_name: &HashMap<String, String>,
    line_stats: bool,
) {
    let seen_users: HashSet<String> = rows
        .iter()
        .filter(|r| matches!(r.row_type, RowType::Total))
        .map(|r| r.user.clone())
        .collect();
    for name in uuid_to_name.values() {
        if !seen_users.contains(name.as_str()) {
            rows.push(summary_row(
                RowType::Total,
                name,
                "TOTAL",
                &Stats::default(),
                &Stats::default(),
                line_stats,
            ));
        }
    }
}

/// Sums every user's "total" row into one final row, so the report always
/// ends with a single across-all-users figure. Pulled from
/// `delivered_*`/`closed_*` (not the headline fields, which are already
/// merged+closed combined) to avoid double-counting closed work.
fn compute_grand_total(rows: &[Row], line_stats: bool) -> Row {
    let mut grand_merged = Stats::default();
    let mut grand_closed = Stats::default();
    for r in rows.iter().filter(|r| matches!(r.row_type, RowType::Total)) {
        grand_merged.prs += r.delivered_prs.unwrap_or(0);
        grand_merged.added += r.delivered_lines_added.unwrap_or(0);
        grand_merged.removed += r.delivered_lines_removed.unwrap_or(0);
        grand_merged.added_new += r.lines_added_new.unwrap_or(0);
        grand_merged.removed_new += r.lines_removed_new.unwrap_or(0);
        grand_merged.added_modified += r.lines_added_modified.unwrap_or(0);
        grand_merged.removed_modified += r.lines_removed_modified.unwrap_or(0);
        if line_stats {
            grand_merged.comment_added += r.comment_lines_added.unwrap_or(0);
            grand_merged.comment_removed += r.comment_lines_removed.unwrap_or(0);
            grand_merged.source_added += r.source_lines_added.unwrap_or(0);
            grand_merged.source_removed += r.source_lines_removed.unwrap_or(0);
            grand_merged.blank_added += r.blank_lines_added.unwrap_or(0);
            grand_merged.blank_removed += r.blank_lines_removed.unwrap_or(0);
        }
        grand_closed.prs += r.closed_prs.unwrap_or(0);
        grand_closed.added += r.closed_lines_added.unwrap_or(0);
        grand_closed.removed += r.closed_lines_removed.unwrap_or(0);
    }
    summary_row(
        RowType::GrandTotal,
        "GRAND TOTAL",
        "TOTAL",
        &grand_merged,
        &grand_closed,
        line_stats,
    )
}
