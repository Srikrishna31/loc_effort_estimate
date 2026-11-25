//! Build the "Monthly Trends" rows (`RowType::MonthlyTrend`): one row per
//! calendar month in the `--since`/`--until` window, counting PRs opened
//! (by `created_on`) and merged (by `merged_on`, state == merged) that
//! month, across every tracked user/repo. Pure post-processing over the
//! already-fetched `PrDetail`s built during the scan (the same merged+
//! closed map `module_stats::build_module_rows` walks) -- no new API
//! calls, no `scan.rs` changes. Months with zero PRs either way are still
//! emitted (zero-filled) rather than skipped, so a chart's X-axis never
//! has a gap (see `DASHBOARD_DESIGN.md` §10 phase 9).
use crate::dateutil::parse_bb_ts;
use crate::pr_state::PrState;
use crate::row_builders::monthly_trend_row;
use crate::rows::Row;
use crate::stats::PrDetail;
use chrono::{DateTime, Datelike, Utc};
use std::collections::{HashMap, HashSet};

/// "YYYY-MM" for a parsed timestamp.
fn month_key(dt: &DateTime<Utc>) -> String {
    format!("{:04}-{:02}", dt.year(), dt.month())
}

/// The month immediately after `(year, month)` (1-based month).
fn next_month(year: i32, month: u32) -> (i32, u32) {
    if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    }
}

/// Every "YYYY-MM" key from `start` to `end` inclusive (both already
/// truncated to month granularity, `start <= end`).
fn month_range(start: (i32, u32), end: (i32, u32)) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = start;
    loop {
        out.push(format!("{:04}-{:02}", cur.0, cur.1));
        if cur == end {
            break;
        }
        cur = next_month(cur.0, cur.1);
    }
    out
}

/// Walk every user/repo's merged+closed `PrDetail`s (`pr_details`) and
/// fold each PR's `created_on` (opened) and, for merged PRs only,
/// `merged_on` (merged) into their calendar-month buckets. `open_pr_details`
/// (the separate "Open/WIP PRs" scan pass, see `open_rows::build_open_rows`
/// -- `None` when that pass didn't run, e.g. `--no-open-prs`) is folded
/// into the opened count too, by the same `created_on` bucketing, so a PR
/// opened in month N and still open today still counts toward month N's
/// opened total rather than only being counted once it eventually merges
/// or closes. The reporting window is `--since`/`--until` when given; when
/// either is missing, it falls back to the earliest/latest month actually
/// observed in the data (so a run with no explicit window still gets a
/// sensible, non-infinite range). Returns an empty `Vec` only when there's
/// no data at all **and** no explicit `since`/`until` to anchor a window,
/// or when the window is inverted (`since` after `until`).
pub(crate) fn build_monthly_trend_rows(
    pr_details: &HashMap<String, HashMap<String, Vec<PrDetail>>>,
    open_pr_details: Option<&HashMap<String, HashMap<String, Vec<PrDetail>>>>,
    since: Option<DateTime<Utc>>,
    until: Option<DateTime<Utc>>,
) -> Vec<Row> {
    let mut opened: HashMap<String, u64> = HashMap::new();
    let mut merged: HashMap<String, u64> = HashMap::new();
    let mut observed: HashSet<(i32, u32)> = HashSet::new();

    for per_repo in pr_details.values() {
        for prs in per_repo.values() {
            for pr in prs {
                if let Ok(created) = parse_bb_ts(&pr.created_on) {
                    *opened.entry(month_key(&created)).or_insert(0) += 1;
                    observed.insert((created.year(), created.month()));
                }
                if pr.state == PrState::Merged
                    && let Ok(merged_ts) = parse_bb_ts(&pr.merged_on)
                {
                    *merged.entry(month_key(&merged_ts)).or_insert(0) += 1;
                    observed.insert((merged_ts.year(), merged_ts.month()));
                }
            }
        }
    }

    for per_repo in open_pr_details.into_iter().flat_map(|m| m.values()) {
        for prs in per_repo.values() {
            for pr in prs {
                if let Ok(created) = parse_bb_ts(&pr.created_on) {
                    *opened.entry(month_key(&created)).or_insert(0) += 1;
                    observed.insert((created.year(), created.month()));
                }
            }
        }
    }

    let start = since
        .map(|dt| (dt.year(), dt.month()))
        .or_else(|| observed.iter().min().copied());
    let end = until
        .map(|dt| (dt.year(), dt.month()))
        .or_else(|| observed.iter().max().copied());

    let (Some(start), Some(end)) = (start, end) else {
        return Vec::new();
    };
    if start > end {
        return Vec::new();
    }

    month_range(start, end)
        .into_iter()
        .map(|month| {
            let o = opened.get(&month).copied().unwrap_or(0);
            let m = merged.get(&month).copied().unwrap_or(0);
            monthly_trend_row(&month, o, m)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::dateutil::to_utc_dt;
    use crate::stats::LineDelta;

    fn pr(id: u64, state: PrState, created_on: &str, merged_on: &str) -> PrDetail {
        PrDetail {
            id,
            title: "x".to_string(),
            merged_on: merged_on.to_string(),
            created_on: created_on.to_string(),
            state,
            dest_commit_hash: String::new(),
            source_commit_hash: String::new(),
            url: "https://example.com".to_string(),
            total: LineDelta::default(),
            new: LineDelta::default(),
            modified: LineDelta::default(),
            test: LineDelta::default(),
            production: LineDelta::default(),
            files: vec![],
            line_stats: None,
            weighted_loc: None,
        }
    }

    #[test]
    fn no_data_and_no_window_yields_no_rows() {
        let pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        assert!(build_monthly_trend_rows(&pr_details, None, None, None).is_empty());
    }

    #[test]
    fn zero_fills_months_with_no_prs_within_the_window() {
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("alice".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                1,
                PrState::Merged,
                "2026-01-15T00:00:00Z",
                "2026-01-20T00:00:00Z",
            )],
        );

        let since = to_utc_dt(Some("2026-01-01")).unwrap();
        let until = to_utc_dt(Some("2026-03-31")).unwrap();
        let rows = build_monthly_trend_rows(&pr_details, None, since, until);

        let months: Vec<&str> = rows
            .iter()
            .filter_map(|r| r.monthly_trend.as_ref().map(|m| m.month.as_str()))
            .collect();
        assert_eq!(months, vec!["2026-01", "2026-02", "2026-03"]);
        assert_eq!(rows[0].monthly_trend.as_ref().unwrap().opened_prs, 1);
        assert_eq!(rows[0].monthly_trend.as_ref().unwrap().merged_prs, 1);
        assert_eq!(rows[1].monthly_trend.as_ref().unwrap().opened_prs, 0);
        assert_eq!(rows[1].monthly_trend.as_ref().unwrap().merged_prs, 0);
        assert_eq!(rows[2].monthly_trend.as_ref().unwrap().opened_prs, 0);
        assert_eq!(rows[2].monthly_trend.as_ref().unwrap().merged_prs, 0);
    }

    #[test]
    fn opened_and_merged_counted_in_their_own_months() {
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("alice".to_string()).or_default().insert(
            "eve".to_string(),
            vec![
                // Opened in January, merged in February.
                pr(
                    1,
                    PrState::Merged,
                    "2026-01-15T00:00:00Z",
                    "2026-02-01T00:00:00Z",
                ),
                // Opened and closed (declined) in January -- counts as
                // "opened" but never "merged".
                pr(
                    2,
                    PrState::Closed,
                    "2026-01-20T00:00:00Z",
                    "2026-01-25T00:00:00Z",
                ),
            ],
        );

        let since = to_utc_dt(Some("2026-01-01")).unwrap();
        let until = to_utc_dt(Some("2026-02-28")).unwrap();
        let rows = build_monthly_trend_rows(&pr_details, None, since, until);

        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].monthly_trend.as_ref().unwrap().month, "2026-01");
        assert_eq!(rows[0].monthly_trend.as_ref().unwrap().opened_prs, 2);
        assert_eq!(rows[0].monthly_trend.as_ref().unwrap().merged_prs, 0);
        assert_eq!(rows[1].monthly_trend.as_ref().unwrap().month, "2026-02");
        assert_eq!(rows[1].monthly_trend.as_ref().unwrap().opened_prs, 0);
        assert_eq!(rows[1].monthly_trend.as_ref().unwrap().merged_prs, 1);
    }

    #[test]
    fn falls_back_to_observed_data_when_window_is_unset() {
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("alice".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                1,
                PrState::Merged,
                "2026-01-15T00:00:00Z",
                "2026-03-01T00:00:00Z",
            )],
        );

        let rows = build_monthly_trend_rows(&pr_details, None, None, None);
        let months: Vec<&str> = rows
            .iter()
            .filter_map(|r| r.monthly_trend.as_ref().map(|m| m.month.as_str()))
            .collect();
        assert_eq!(months, vec!["2026-01", "2026-02", "2026-03"]);
    }

    #[test]
    fn inverted_window_yields_no_rows() {
        let pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        let since = to_utc_dt(Some("2026-06-01")).unwrap();
        let until = to_utc_dt(Some("2026-01-01")).unwrap();
        assert!(build_monthly_trend_rows(&pr_details, None, since, until).is_empty());
    }

    #[test]
    fn still_open_prs_count_toward_opened_but_never_merged() {
        let pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        let mut open_pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        open_pr_details
            .entry("alice".to_string())
            .or_default()
            .insert(
                "eve".to_string(),
                vec![pr(
                    1,
                    PrState::Open,
                    "2026-01-15T00:00:00Z",
                    "2026-01-15T00:00:00Z",
                )],
            );

        let since = to_utc_dt(Some("2026-01-01")).unwrap();
        let until = to_utc_dt(Some("2026-01-31")).unwrap();
        let rows = build_monthly_trend_rows(&pr_details, Some(&open_pr_details), since, until);

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].monthly_trend.as_ref().unwrap().opened_prs, 1);
        assert_eq!(rows[0].monthly_trend.as_ref().unwrap().merged_prs, 0);
    }
}
