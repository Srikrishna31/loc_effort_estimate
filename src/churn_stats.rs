//! Build the "High-Churn Files" section (`RowType::ChurnFile`, opt-in via
//! `--file-churn`): one ranked row per changed file across every tracked
//! user/repo's merged+closed PRs (`pr_details`), with `churn_pct` =
//! `(lines_added + lines_removed) / pre_pr_lines * 100` -- the fraction of
//! the file's pre-PR size that was touched by that PR. Pure
//! post-processing over `PrDetail.files`, whose `pre_pr_lines` field is
//! filled in separately, during the scan, by
//! `fetch::fetch_churn_file_content` (only run when `--file-churn` is
//! set) -- this module never makes an API call itself, same "stats module
//! only transforms already-fetched data" convention as
//! `module_stats`/`loc_velocity_stats`.
//!
//! A file with zero real content churn (`lines_added + lines_removed ==
//! 0` -- a binary file, or a rename with no content change; Bitbucket's
//! diffstat already reports both as `lines_added`/`lines_removed: 0`, see
//! `bitbucket::prs::extract_diffstat_file`) always gets `churn_pct =
//! Some(0.0)` here, never `None`/skipped, per explicit user instruction:
//! there's no trackable change to measure, not a missing value. A
//! brand-new file (added in this PR, so there's no pre-PR version --
//! `pre_pr_lines: Some(0)` from a 404) with real churn gets `churn_pct =
//! Some(100.0)` (the whole file is new) rather than a divide-by-zero. The
//! only `None` case is a pre-PR fetch that genuinely never ran/failed
//! (`pre_pr_lines: None`) -- never happens when `--file-churn` ran to
//! completion, since `fetch_churn_file_content` either fetches or
//! short-circuits every non-zero-churn file to a real value.
//!
//! Rows are sorted descending by `churn_pct` (highest-churn file first);
//! rows with `churn_pct: None` sort last, after every real value. No
//! threshold/top-N cap is applied here -- every changed file across every
//! matched PR is included; the renderers are responsible for the
//! "collapsible, so the user isn't overwhelmed" UI around this (see
//! `emit::html`'s `<details>` wrapper).
use crate::bitbucket::DiffstatFile;
use crate::row_builders::churn_file_row;
use crate::rows::Row;
use crate::stats::PrDetail;
use std::cmp::Ordering;
use std::collections::HashMap;

/// This file's `(pre_pr_lines, churn_pct)` pair, applying the
/// zero-for-untrackable and new-file rules documented above.
fn churn_for_file(file: &DiffstatFile) -> (Option<i64>, Option<f64>) {
    let churn = file.lines_added + file.lines_removed;
    if churn == 0 {
        return (Some(0), Some(0.0));
    }
    match file.pre_pr_lines {
        Some(0) => (Some(0), Some(100.0)),
        Some(pre) => (Some(pre), Some(churn as f64 / pre as f64 * 100.0)),
        None => (None, None),
    }
}

/// One row per changed file across every user/repo's merged+closed PRs,
/// sorted descending by churn percentage (see module docs). Returns an
/// empty `Vec` when there's no PR data at all (mirrors
/// `loc_velocity_stats`/`module_stats`'s "no data -> no rows" rule).
pub(crate) fn build_churn_file_rows(
    pr_details: &HashMap<String, HashMap<String, Vec<PrDetail>>>,
    uuid_to_name: &HashMap<String, String>,
    weighted_loc: bool,
) -> Vec<Row> {
    let mut out = Vec::new();
    for (uuid, per_repo) in pr_details {
        let name = uuid_to_name
            .get(uuid)
            .cloned()
            .unwrap_or_else(|| uuid.clone());
        for (repo, prs) in per_repo {
            for pr in prs {
                for file in &pr.files {
                    let (pre_pr_lines, churn_pct) = churn_for_file(file);
                    out.push(churn_file_row(
                        &name,
                        repo,
                        pr.id,
                        pr.state,
                        &pr.url,
                        file,
                        pre_pr_lines,
                        churn_pct,
                        pr.weighted_loc.as_ref(),
                        weighted_loc,
                    ));
                }
            }
        }
    }

    out.sort_by(|a, b| {
        let a_pct = a.churn.as_ref().and_then(|c| c.churn_pct);
        let b_pct = b.churn.as_ref().and_then(|c| c.churn_pct);
        b_pct.partial_cmp(&a_pct).unwrap_or(Ordering::Equal)
    });
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::pr_state::PrState;
    use crate::rows::RowType;
    use crate::stats::LineDelta;

    fn file(
        path: &str,
        status: &str,
        added: i64,
        removed: i64,
        pre_pr_lines: Option<i64>,
    ) -> DiffstatFile {
        DiffstatFile {
            path: path.to_string(),
            status: status.to_string(),
            lines_added: added,
            lines_removed: removed,
            old_path: None,
            pre_pr_lines,
        }
    }

    fn pr(id: u64, state: PrState, files: Vec<DiffstatFile>) -> PrDetail {
        PrDetail {
            id,
            title: "x".to_string(),
            merged_on: "2026-01-01T00:00:00Z".to_string(),
            created_on: "2026-01-01T00:00:00Z".to_string(),
            state,
            dest_commit_hash: "abc123".to_string(),
            source_commit_hash: "src123".to_string(),
            url: format!("https://bitbucket.org/aevainc/eve/pull-requests/{id}"),
            total: LineDelta {
                added: files.iter().map(|f| f.lines_added).sum(),
                removed: files.iter().map(|f| f.lines_removed).sum(),
            },
            new: LineDelta::default(),
            modified: LineDelta::default(),
            test: LineDelta::default(),
            production: LineDelta::default(),
            files,
            line_stats: None,
            weighted_loc: None,
        }
    }

    #[test]
    fn no_prs_yields_no_rows() {
        let pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        assert!(build_churn_file_rows(&pr_details, &HashMap::new(), false).is_empty());
    }

    #[test]
    fn computes_churn_pct_and_sorts_descending() {
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("u1".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                101,
                PrState::Merged,
                vec![
                    file("src/existing.py", "modified", 10, 4, Some(700)),
                    file("src/hotspot.py", "modified", 80, 20, Some(100)),
                ],
            )],
        );
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("u1".to_string(), "Krishna Addepalli".to_string());

        let rows = build_churn_file_rows(&pr_details, &uuid_to_name, false);
        assert_eq!(rows.len(), 2);
        assert!(
            rows.iter()
                .all(|r| matches!(r.identity.row_type, RowType::ChurnFile))
        );
        // Descending by churn_pct: hotspot.py (100%) before existing.py (2%).
        assert_eq!(
            rows[0].file.as_ref().map(|f| f.path.as_str()),
            Some("src/hotspot.py")
        );
        assert_eq!(rows[0].churn.as_ref().and_then(|c| c.churn_pct), Some(100.0));
        assert_eq!(
            rows[0].churn.as_ref().and_then(|c| c.pre_pr_lines),
            Some(100)
        );
        assert_eq!(
            rows[0].identity.pr_url.as_deref(),
            Some("https://bitbucket.org/aevainc/eve/pull-requests/101")
        );
        assert_eq!(
            rows[1].file.as_ref().map(|f| f.path.as_str()),
            Some("src/existing.py")
        );
        assert_eq!(rows[1].churn.as_ref().and_then(|c| c.churn_pct), Some(2.0));
        assert_eq!(
            rows[1].churn.as_ref().and_then(|c| c.pre_pr_lines),
            Some(700)
        );
    }

    #[test]
    fn binary_or_untrackable_rename_gets_zero_churn_pct_not_none() {
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("u1".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                102,
                PrState::Merged,
                vec![file("assets/logo.png", "modified", 0, 0, None)],
            )],
        );
        let rows = build_churn_file_rows(&pr_details, &HashMap::new(), false);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].churn.as_ref().and_then(|c| c.pre_pr_lines), Some(0));
        assert_eq!(rows[0].churn.as_ref().and_then(|c| c.churn_pct), Some(0.0));
    }

    #[test]
    fn brand_new_file_with_real_churn_gets_100_pct_not_a_divide_by_zero() {
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("u1".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                103,
                PrState::Merged,
                vec![file("src/new_module.py", "added", 50, 0, Some(0))],
            )],
        );
        let rows = build_churn_file_rows(&pr_details, &HashMap::new(), false);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].churn.as_ref().and_then(|c| c.pre_pr_lines), Some(0));
        assert_eq!(rows[0].churn.as_ref().and_then(|c| c.churn_pct), Some(100.0));
    }

    #[test]
    fn unfetched_file_keeps_none_churn_pct() {
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("u1".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                104,
                PrState::Merged,
                vec![file("src/never_fetched.py", "modified", 5, 1, None)],
            )],
        );
        let rows = build_churn_file_rows(&pr_details, &HashMap::new(), false);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].churn.as_ref().and_then(|c| c.pre_pr_lines), None);
        assert_eq!(rows[0].churn.as_ref().and_then(|c| c.churn_pct), None);
    }

    #[test]
    fn none_churn_pct_rows_sort_last() {
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("u1".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                105,
                PrState::Merged,
                vec![
                    file("src/never_fetched.py", "modified", 5, 1, None),
                    file("src/hotspot.py", "modified", 80, 20, Some(100)),
                ],
            )],
        );
        let rows = build_churn_file_rows(&pr_details, &HashMap::new(), false);
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].file.as_ref().map(|f| f.path.as_str()),
            Some("src/hotspot.py")
        );
        assert_eq!(
            rows[1].file.as_ref().map(|f| f.path.as_str()),
            Some("src/never_fetched.py")
        );
        assert_eq!(rows[1].churn.as_ref().and_then(|c| c.churn_pct), None);
    }
}
