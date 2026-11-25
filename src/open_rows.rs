//! Turn the per-user/repo running totals for still-open PRs (`results`/
//! `pr_details`, scanned separately by `scan::scan_all_open_repos`) into
//! the flat `Vec<Row>` for the optional "Open/WIP PRs" table: `OpenPr`
//! rows, optional file-detail rows, per-repo subtotals, per-user totals,
//! and a grand total -- the open-PR mirror of `build_rows::build_rows`.
//! Only `RepoStats::open` is ever populated on the `RepoStats` values
//! passed in here (the open-PR scan never touches `merged`/`closed`), so
//! unlike `build_rows`, there's no merged/closed split to carry: every
//! row's headline figures are simply this user/repo's open-PR totals.
use crate::row_builders::{open_file_row, open_pr_row, open_summary_row};
use crate::rows::{Row, RowType};
use crate::stats::{PrDetail, RepoStats, Stats, accumulate};
use std::collections::{HashMap, HashSet};

pub(crate) fn build_open_rows(
    uuid_to_name: &HashMap<String, String>,
    results: &HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    file_details: bool,
) -> Vec<Row> {
    let mut rows = Vec::new();

    for (uuid, per_repo) in results {
        let name = uuid_to_name
            .get(uuid)
            .cloned()
            .unwrap_or_else(|| uuid.clone());
        let mut total_open = Stats::default();

        // Same "only show a subtotal when more than one repo" rule as
        // the main Report table's subtotals.
        let show_subtotals = per_repo.len() > 1;
        for (repo, repo_stats) in per_repo {
            push_open_pr_and_file_rows(&mut rows, uuid, repo, &name, pr_details, file_details);
            if show_subtotals {
                rows.push(open_summary_row(
                    RowType::OpenSubtotal,
                    &name,
                    repo,
                    &repo_stats.open,
                ));
            }
            total_open = accumulate(total_open, &repo_stats.open);
        }

        rows.push(open_summary_row(
            RowType::OpenTotal,
            &name,
            "TOTAL",
            &total_open,
        ));
    }

    fill_missing_users(&mut rows, uuid_to_name);
    rows.push(compute_grand_total(&rows));
    rows
}

/// Sort a user+repo's open PRs (newest-first, by `merged_on` -- actually
/// the PR's `updated_on` for an open PR, see
/// `scan::match_open_prs_in_repo`) and push one row per PR plus, when
/// requested, one row per changed file beneath it.
fn push_open_pr_and_file_rows(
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
    details.sort_by(|a, b| b.merged_on.cmp(&a.merged_on));
    for pr in details.iter() {
        rows.push(open_pr_row(name, repo, pr));
        if file_details {
            for file in &pr.files {
                rows.push(open_file_row(name, repo, pr.id, file));
            }
        }
    }
}

/// Users resolved but with zero matching open PRs still show up with a
/// TOTAL=0 row, matching the main Report table's convention.
fn fill_missing_users(rows: &mut Vec<Row>, uuid_to_name: &HashMap<String, String>) {
    let seen_users: HashSet<String> = rows
        .iter()
        .filter(|r| matches!(r.identity.row_type, RowType::OpenTotal))
        .map(|r| r.identity.user.clone())
        .collect();
    for name in uuid_to_name.values() {
        if !seen_users.contains(name.as_str()) {
            rows.push(open_summary_row(
                RowType::OpenTotal,
                name,
                "TOTAL",
                &Stats::default(),
            ));
        }
    }
}

/// Sums every user's "total" row into one final row, so the Open/WIP PRs
/// table always ends with a single across-all-users figure.
fn compute_grand_total(rows: &[Row]) -> Row {
    let mut grand = Stats::default();
    for r in rows
        .iter()
        .filter(|r| matches!(r.identity.row_type, RowType::OpenTotal))
    {
        let breakdown = r.counts.breakdown.as_ref();
        grand.prs += r.identity.prs.unwrap_or(0);
        grand.total.added += r.counts.total.added;
        grand.total.removed += r.counts.total.removed;
        grand.new.added += breakdown.map_or(0, |b| b.new.added);
        grand.new.removed += breakdown.map_or(0, |b| b.new.removed);
        grand.modified.added += breakdown.map_or(0, |b| b.modified.added);
        grand.modified.removed += breakdown.map_or(0, |b| b.modified.removed);
        grand.test.added += breakdown.map_or(0, |b| b.test.added);
        grand.test.removed += breakdown.map_or(0, |b| b.test.removed);
        grand.production.added += breakdown.map_or(0, |b| b.production.added);
        grand.production.removed += breakdown.map_or(0, |b| b.production.removed);
    }
    open_summary_row(RowType::OpenGrandTotal, "GRAND TOTAL", "TOTAL", &grand)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::pr_state::PrState;
    use crate::stats::LineDelta;

    fn pr_detail(id: u64, added: i64, removed: i64) -> PrDetail {
        PrDetail {
            id,
            title: "WIP: do the thing".to_string(),
            merged_on: "2026-01-01T00:00:00Z".to_string(),
            created_on: "2026-01-01T00:00:00Z".to_string(),
            state: PrState::Open,
            dest_commit_hash: String::new(),
            source_commit_hash: String::new(),
            url: "https://example.com".to_string(),
            total: LineDelta { added, removed },
            new: LineDelta { added, removed: 0 },
            modified: LineDelta { added: 0, removed },
            test: LineDelta {
                added: 0,
                removed: 0,
            },
            production: LineDelta { added, removed },
            files: vec![],
            line_stats: None,
            weighted_loc: None,
        }
    }

    #[test]
    fn builds_open_pr_rows_with_total_and_grand_total() {
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("uuid-1".to_string(), "Alice".to_string());

        let mut results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
        let mut repo_stats = RepoStats::default();
        repo_stats.open.prs = 1;
        repo_stats.open.total.added = 20;
        repo_stats.open.total.removed = 5;
        results
            .entry("uuid-1".to_string())
            .or_default()
            .insert("eve".to_string(), repo_stats);

        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details
            .entry("uuid-1".to_string())
            .or_default()
            .insert("eve".to_string(), vec![pr_detail(1, 20, 5)]);

        let rows = build_open_rows(&uuid_to_name, &results, &mut pr_details, false);
        assert!(
            rows.iter()
                .any(|r| matches!(r.identity.row_type, RowType::OpenPr))
        );
        let total = rows
            .iter()
            .find(|r| matches!(r.identity.row_type, RowType::OpenTotal))
            .unwrap();
        assert_eq!(total.identity.prs, Some(1));
        assert_eq!(total.counts.total.added, 20);
        assert_eq!(total.counts.total.removed, 5);
        let grand = rows.last().unwrap();
        assert!(matches!(grand.identity.row_type, RowType::OpenGrandTotal));
        assert_eq!(grand.identity.prs, Some(1));
        assert_eq!(grand.counts.total.added, 20);
    }

    #[test]
    fn missing_user_gets_zero_total_row() {
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("uuid-1".to_string(), "Alice".to_string());
        uuid_to_name.insert("uuid-2".to_string(), "Bob".to_string());

        let results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();

        let rows = build_open_rows(&uuid_to_name, &results, &mut pr_details, false);
        let totals: Vec<&Row> = rows
            .iter()
            .filter(|r| matches!(r.identity.row_type, RowType::OpenTotal))
            .collect();
        assert_eq!(totals.len(), 2);
        assert!(totals.iter().all(|r| r.identity.prs == Some(0)));
    }

    #[test]
    fn file_details_pushes_open_file_rows() {
        use crate::bitbucket::DiffstatFile;
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("uuid-1".to_string(), "Alice".to_string());

        let mut results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
        results
            .entry("uuid-1".to_string())
            .or_default()
            .insert("eve".to_string(), RepoStats::default());

        let mut pr = pr_detail(1, 5, 0);
        pr.files = vec![DiffstatFile {
            path: "src/wip.rs".to_string(),
            status: "added".to_string(),
            lines_added: 5,
            lines_removed: 0,
            old_path: None,
            pre_pr_lines: None,
        }];
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details
            .entry("uuid-1".to_string())
            .or_default()
            .insert("eve".to_string(), vec![pr]);

        let rows = build_open_rows(&uuid_to_name, &results, &mut pr_details, true);
        assert!(
            rows.iter()
                .any(|r| matches!(r.identity.row_type, RowType::OpenFile))
        );
    }
}
