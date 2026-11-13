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
    weighted_loc: bool,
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
            push_pr_and_file_rows(
                &mut rows,
                uuid,
                repo,
                &name,
                pr_details,
                file_details,
                weighted_loc,
            );
            if show_subtotals {
                rows.push(summary_row(
                    RowType::Subtotal,
                    &name,
                    repo,
                    &repo_stats.merged,
                    &repo_stats.closed,
                    line_stats,
                    weighted_loc,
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
            weighted_loc,
        ));
    }

    fill_missing_users(&mut rows, uuid_to_name, line_stats, weighted_loc);
    rows.push(compute_grand_total(&rows, line_stats, weighted_loc));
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
    weighted_loc: bool,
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
        rows.push(pr_row(name, repo, pr, weighted_loc));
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
    weighted_loc: bool,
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
                weighted_loc,
            ));
        }
    }
}

/// Sums every user's "total" row into one final row, so the report always
/// ends with a single across-all-users figure. Pulled from
/// `delivered_*`/`closed_*` (not the headline fields, which are already
/// merged+closed combined) to avoid double-counting closed work.
fn compute_grand_total(rows: &[Row], line_stats: bool, weighted_loc: bool) -> Row {
    let mut grand_merged = Stats::default();
    let mut grand_closed = Stats::default();
    for r in rows.iter().filter(|r| matches!(r.row_type, RowType::Total)) {
        grand_merged.prs += r.delivered_prs.unwrap_or(0);
        grand_merged.total.added += r.delivered_lines_added.unwrap_or(0);
        grand_merged.total.removed += r.delivered_lines_removed.unwrap_or(0);
        grand_merged.new.added += r.lines_added_new.unwrap_or(0);
        grand_merged.new.removed += r.lines_removed_new.unwrap_or(0);
        grand_merged.modified.added += r.lines_added_modified.unwrap_or(0);
        grand_merged.modified.removed += r.lines_removed_modified.unwrap_or(0);
        grand_merged.test.added += r.lines_added_test.unwrap_or(0);
        grand_merged.test.removed += r.lines_removed_test.unwrap_or(0);
        grand_merged.production.added += r.lines_added_production.unwrap_or(0);
        grand_merged.production.removed += r.lines_removed_production.unwrap_or(0);
        if line_stats {
            grand_merged.comment.added += r.comment_lines_added.unwrap_or(0);
            grand_merged.comment.removed += r.comment_lines_removed.unwrap_or(0);
            grand_merged.source.added += r.source_lines_added.unwrap_or(0);
            grand_merged.source.removed += r.source_lines_removed.unwrap_or(0);
            grand_merged.blank.added += r.blank_lines_added.unwrap_or(0);
            grand_merged.blank.removed += r.blank_lines_removed.unwrap_or(0);
        }
        grand_closed.prs += r.closed_prs.unwrap_or(0);
        grand_closed.total.added += r.closed_lines_added.unwrap_or(0);
        grand_closed.total.removed += r.closed_lines_removed.unwrap_or(0);
        if weighted_loc {
            grand_merged.weighted_points.added += r.weighted_points_added.unwrap_or(0.0);
            grand_merged.weighted_points.removed += r.weighted_points_removed.unwrap_or(0.0);
        }
    }
    summary_row(
        RowType::GrandTotal,
        "GRAND TOTAL",
        "TOTAL",
        &grand_merged,
        &grand_closed,
        line_stats,
        weighted_loc,
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::pr_state::PrState;
    use crate::stats::LineDelta;

    fn pr_detail(
        id: u64,
        added: i64,
        removed: i64,
        test_added: i64,
        test_removed: i64,
    ) -> PrDetail {
        PrDetail {
            id,
            title: "x".to_string(),
            merged_on: "2026-01-01T00:00:00Z".to_string(),
            created_on: "2026-01-01T00:00:00Z".to_string(),
            state: PrState::Merged,
            dest_commit_hash: String::new(),
            url: "https://example.com".to_string(),
            total: LineDelta { added, removed },
            new: LineDelta { added, removed: 0 },
            modified: LineDelta { added: 0, removed },
            test: LineDelta {
                added: test_added,
                removed: test_removed,
            },
            production: LineDelta {
                added: added - test_added,
                removed: removed - test_removed,
            },
            files: vec![],
            line_stats: None,
            weighted_loc: None,
        }
    }

    /// Regression test for a grand-total bug: `compute_grand_total` summed
    /// `added_new`/`removed_new`/`added_modified`/`removed_modified` from
    /// every user's TOTAL row, but forgot `added_test`/`removed_test`/
    /// `added_production`/`removed_production`, so those four columns
    /// always showed 0 on the GRAND TOTAL row regardless of the per-user
    /// totals above it.
    #[test]
    fn grand_total_sums_test_and_production_columns() {
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("uuid-1".to_string(), "Alice".to_string());
        uuid_to_name.insert("uuid-2".to_string(), "Bob".to_string());

        let mut results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();

        let mut alice_repo = RepoStats::default();
        alice_repo.merged.prs = 1;
        alice_repo.merged.total.added = 100;
        alice_repo.merged.total.removed = 10;
        alice_repo.merged.test.added = 30;
        alice_repo.merged.test.removed = 3;
        alice_repo.merged.production.added = 70;
        alice_repo.merged.production.removed = 7;
        results
            .entry("uuid-1".to_string())
            .or_default()
            .insert("eve".to_string(), alice_repo);
        pr_details
            .entry("uuid-1".to_string())
            .or_default()
            .insert("eve".to_string(), vec![pr_detail(1, 100, 10, 30, 3)]);

        let mut bob_repo = RepoStats::default();
        bob_repo.merged.prs = 1;
        bob_repo.merged.total.added = 50;
        bob_repo.merged.total.removed = 5;
        bob_repo.merged.test.added = 20;
        bob_repo.merged.test.removed = 2;
        bob_repo.merged.production.added = 30;
        bob_repo.merged.production.removed = 3;
        results
            .entry("uuid-2".to_string())
            .or_default()
            .insert("eve".to_string(), bob_repo);
        pr_details
            .entry("uuid-2".to_string())
            .or_default()
            .insert("eve".to_string(), vec![pr_detail(2, 50, 5, 20, 2)]);

        let rows = build_rows(
            &uuid_to_name,
            &results,
            &mut pr_details,
            false,
            false,
            false,
        );
        let grand = rows.last().unwrap();
        assert!(matches!(grand.row_type, RowType::GrandTotal));
        assert_eq!(grand.lines_added_test, Some(50), "30 (Alice) + 20 (Bob)");
        assert_eq!(grand.lines_removed_test, Some(5), "3 (Alice) + 2 (Bob)");
        assert_eq!(
            grand.lines_added_production,
            Some(100),
            "70 (Alice) + 30 (Bob)"
        );
        assert_eq!(
            grand.lines_removed_production,
            Some(10),
            "7 (Alice) + 3 (Bob)"
        );
        // Cross-check: test + production must equal the plain added/removed
        // total on every row, including GRAND TOTAL.
        assert_eq!(
            grand.lines_added_test.unwrap() + grand.lines_added_production.unwrap(),
            grand.lines_added
        );
        assert_eq!(
            grand.lines_removed_test.unwrap() + grand.lines_removed_production.unwrap(),
            grand.lines_removed
        );
    }
}
