//! Build the "LOC Velocity by User" rows (`RowType::LocVelocity`): the
//! CLI `--bucket` flag's parity with the dashboard's §1.2 per-user LOC
//! velocity (`dashboard::store::loc_trends`/`render_loc_trends_section`),
//! extended with per-user PR opened/merged counts (same "opened"/
//! "merged" rules `monthly_stats` uses, just split per user instead of a
//! flat total). One row per (bucket, user) pair -- bucket-major then
//! user-major, zero-filled across the full observed bucket range and
//! every user who raised or merged at least one PR anywhere -- counting
//! PRs opened (`created_on`, any state, including still-open PRs via
//! `open_pr_details`) and merged (`merged_on`, state == merged) per
//! (bucket, user), plus merged-only lines added/removed (declined work
//! never shipped, same "Delivered" convention the XLSX Delivered sheet
//! already uses). Pure post-processing over the already-fetched
//! `PrDetail`s built during the scan -- no new API calls, no `scan.rs`
//! changes, same pattern as `monthly_stats`. Deliberately a fresh,
//! self-contained implementation rather than a reuse of
//! `dashboard::store::loc_trends` -- the dashboard never reuses CLI
//! rendering/stats code and vice versa (see `dashboard::xlsx_export`'s
//! header comment), so the bucket-key/zero-fill helpers below are a
//! small, deliberate duplicate of `store.rs`'s, adapted to walk
//! already-parsed `PrDetail`s instead of querying SQLite.
use crate::dateutil::parse_bb_ts;
use crate::pr_state::PrState;
use crate::row_builders::loc_velocity_row;
use crate::rows::Row;
use crate::stats::PrDetail;
use chrono::{DateTime, Datelike, Utc};
use std::collections::HashMap;

/// Bucket granularity for `--bucket`, mirroring
/// `dashboard::store::Bucket` exactly (same two variants, same string
/// shape per bucket -- "YYYY-MM" for `Month`, ISO 8601 "YYYY-Www" for
/// `Week`) so a report run with `--bucket week`/`--bucket month` lines up
/// with the dashboard's own `?bucket=week`/`?bucket=month` toggle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Bucket {
    Week,
    Month,
}

/// This bucket's key for one already-parsed timestamp.
fn bucket_key(bucket: Bucket, dt: &DateTime<Utc>) -> String {
    match bucket {
        Bucket::Month => format!("{:04}-{:02}", dt.year(), dt.month()),
        Bucket::Week => {
            let iso = dt.iso_week();
            format!("{:04}-W{:02}", iso.year(), iso.week())
        }
    }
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
/// "YYYY-MM" strings, `start <= end`) -- same zero-fill-gap-walking idiom
/// as `monthly_stats::month_range`/`dashboard::store::month_range`.
fn month_range(start: &str, end: &str) -> Vec<String> {
    fn parse(key: &str) -> Option<(i32, u32)> {
        let (y, m) = key.split_once('-')?;
        Some((y.parse().ok()?, m.parse().ok()?))
    }
    let (Some(mut cur), Some(end)) = (parse(start), parse(end)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    loop {
        out.push(format!("{:04}-{:02}", cur.0, cur.1));
        if cur == end {
            break;
        }
        cur = next_month(cur.0, cur.1);
    }
    out
}

/// Every ISO week key ("YYYY-Www") from `start` to `end` inclusive,
/// walking real calendar weeks -- same approach as
/// `dashboard::store::week_range`.
fn week_range(start: &str, end: &str) -> Vec<String> {
    use chrono::{Duration, NaiveDate, Weekday};

    fn monday_of(key: &str) -> Option<NaiveDate> {
        let (y, w) = key.split_once("-W")?;
        NaiveDate::from_isoywd_opt(y.parse().ok()?, w.parse().ok()?, Weekday::Mon)
    }

    let (Some(mut date), Some(end_date)) = (monday_of(start), monday_of(end)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    while date <= end_date {
        let iso = date.iso_week();
        out.push(format!("{:04}-W{:02}", iso.year(), iso.week()));
        date += Duration::days(7);
    }
    out
}

fn bucket_range(bucket: Bucket, start: &str, end: &str) -> Vec<String> {
    match bucket {
        Bucket::Month => month_range(start, end),
        Bucket::Week => week_range(start, end),
    }
}

#[derive(Default, Clone, Copy)]
struct Cell {
    prs_opened: i64,
    prs_merged: i64,
    lines_added: i64,
    lines_removed: i64,
}

/// Walk every user/repo's merged+closed `PrDetail`s (`pr_details`) --
/// plus, when given, the separate "Open/WIP PRs" pass's `PrDetail`s
/// (`open_pr_details`, `None` when that pass didn't run, e.g.
/// `--no-open-prs`) -- and fold each PR's `created_on` (opened) and, for
/// merged PRs only, `merged_on` (merged) plus lines added/removed into
/// its (bucket, user) cell. A still-open PR counts toward its opener's
/// "opened" total the same way `monthly_stats` already folds it in, but
/// never toward "merged" or lines (it hasn't shipped). Closed/declined
/// PRs count toward "opened" but never "merged"/lines, same rule
/// `monthly_stats`/`dashboard::store::loc_trends` already document.
/// Zero-fills every (user, bucket) pair across the full observed bucket
/// range and every user who raised or merged at least one PR anywhere (a
/// user with no PR activity at all never appears). Returns an empty
/// `Vec` when there's no dated PR data at all.
pub(crate) fn build_loc_velocity_rows(
    pr_details: &HashMap<String, HashMap<String, Vec<PrDetail>>>,
    open_pr_details: Option<&HashMap<String, HashMap<String, Vec<PrDetail>>>>,
    uuid_to_name: &HashMap<String, String>,
    bucket: Bucket,
) -> Vec<Row> {
    let mut cells: HashMap<(String, String), Cell> = HashMap::new();

    let name_of = |uuid: &str| -> String {
        uuid_to_name
            .get(uuid)
            .cloned()
            .unwrap_or_else(|| uuid.to_string())
    };

    for (uuid, per_repo) in pr_details {
        let name = name_of(uuid);
        for prs in per_repo.values() {
            for pr in prs {
                if let Ok(created) = parse_bb_ts(&pr.created_on) {
                    let key = bucket_key(bucket, &created);
                    cells.entry((key, name.clone())).or_default().prs_opened += 1;
                }
                if pr.state == PrState::Merged
                    && let Ok(merged) = parse_bb_ts(&pr.merged_on)
                {
                    let key = bucket_key(bucket, &merged);
                    let entry = cells.entry((key, name.clone())).or_default();
                    entry.prs_merged += 1;
                    entry.lines_added += pr.total.added;
                    entry.lines_removed += pr.total.removed;
                }
            }
        }
    }

    for (uuid, per_repo) in open_pr_details.into_iter().flatten() {
        let name = name_of(uuid);
        for prs in per_repo.values() {
            for pr in prs {
                if let Ok(created) = parse_bb_ts(&pr.created_on) {
                    let key = bucket_key(bucket, &created);
                    cells.entry((key, name.clone())).or_default().prs_opened += 1;
                }
            }
        }
    }

    if cells.is_empty() {
        return Vec::new();
    }

    let mut buckets: Vec<&str> = cells.keys().map(|(b, _)| b.as_str()).collect();
    buckets.sort_unstable();
    buckets.dedup();
    let mut users: Vec<&str> = cells.keys().map(|(_, u)| u.as_str()).collect();
    users.sort_unstable();
    users.dedup();

    let (Some(first), Some(last)) = (buckets.first(), buckets.last()) else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for b in bucket_range(bucket, first, last) {
        for &user in &users {
            let cell = cells
                .get(&(b.clone(), user.to_string()))
                .copied()
                .unwrap_or_default();
            out.push(loc_velocity_row(
                &b,
                user,
                cell.prs_opened,
                cell.prs_merged,
                cell.lines_added,
                cell.lines_removed,
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::rows::RowType;
    use crate::stats::LineDelta;

    fn pr(
        id: u64,
        state: PrState,
        created_on: &str,
        merged_on: &str,
        added: i64,
        removed: i64,
    ) -> PrDetail {
        PrDetail {
            id,
            title: "x".to_string(),
            merged_on: merged_on.to_string(),
            created_on: created_on.to_string(),
            state,
            dest_commit_hash: String::new(),
            source_commit_hash: String::new(),
            url: "https://example.com".to_string(),
            total: LineDelta { added, removed },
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
    fn no_prs_yields_no_rows() {
        let pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        let uuid_to_name = HashMap::new();
        assert!(
            build_loc_velocity_rows(&pr_details, None, &uuid_to_name, Bucket::Month).is_empty()
        );
    }

    #[test]
    fn zero_fills_per_user_per_bucket_month_granularity() {
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("u1".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                1,
                PrState::Merged,
                "2026-01-15T00:00:00Z",
                "2026-01-15T00:00:00Z",
                100,
                10,
            )],
        );
        pr_details.entry("u2".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                2,
                PrState::Merged,
                "2026-03-10T00:00:00Z",
                "2026-03-10T00:00:00Z",
                50,
                5,
            )],
        );
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("u1".to_string(), "Alice".to_string());
        uuid_to_name.insert("u2".to_string(), "Bob".to_string());

        let rows = build_loc_velocity_rows(&pr_details, None, &uuid_to_name, Bucket::Month);
        // 3 months (Jan, Feb, Mar) x 2 users = 6 rows, bucket-major.
        assert_eq!(rows.len(), 6);
        assert!(
            rows.iter()
                .all(|r| r.identity.row_type == RowType::LocVelocity)
        );
        let feb_alice = rows
            .iter()
            .find(|r| {
                r.loc_velocity.as_ref().map(|lv| lv.bucket.as_str()) == Some("2026-02")
                    && r.identity.user == "Alice"
            })
            .unwrap();
        let feb_lv = feb_alice.loc_velocity.as_ref().unwrap();
        assert_eq!(feb_lv.prs_opened, 0);
        assert_eq!(feb_lv.prs_merged, 0);
        assert_eq!(feb_lv.lines_added, 0);
        assert_eq!(feb_lv.lines_removed, 0);
        let jan_alice = rows
            .iter()
            .find(|r| {
                r.loc_velocity.as_ref().map(|lv| lv.bucket.as_str()) == Some("2026-01")
                    && r.identity.user == "Alice"
            })
            .unwrap();
        let jan_lv = jan_alice.loc_velocity.as_ref().unwrap();
        assert_eq!(jan_lv.prs_opened, 1);
        assert_eq!(jan_lv.prs_merged, 1);
        assert_eq!(jan_lv.lines_added, 100);
        assert_eq!(jan_lv.lines_removed, 10);
    }

    #[test]
    fn closed_prs_count_as_opened_but_not_merged() {
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("u1".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                1,
                PrState::Closed,
                "2026-01-15T00:00:00Z",
                "2026-01-20T00:00:00Z",
                100,
                10,
            )],
        );
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("u1".to_string(), "Alice".to_string());

        let rows = build_loc_velocity_rows(&pr_details, None, &uuid_to_name, Bucket::Month);
        assert_eq!(rows.len(), 1);
        let lv = rows[0].loc_velocity.as_ref().unwrap();
        assert_eq!(lv.prs_opened, 1);
        assert_eq!(lv.prs_merged, 0);
        assert_eq!(lv.lines_added, 0);
        assert_eq!(lv.lines_removed, 0);
    }

    #[test]
    fn opened_and_merged_split_across_buckets() {
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("u1".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                1,
                PrState::Merged,
                "2026-01-15T00:00:00Z",
                "2026-02-01T00:00:00Z",
                30,
                3,
            )],
        );
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("u1".to_string(), "Alice".to_string());

        let rows = build_loc_velocity_rows(&pr_details, None, &uuid_to_name, Bucket::Month);
        assert_eq!(rows.len(), 2);
        let jan = rows
            .iter()
            .find(|r| r.loc_velocity.as_ref().map(|lv| lv.bucket.as_str()) == Some("2026-01"))
            .unwrap();
        let jan_lv = jan.loc_velocity.as_ref().unwrap();
        assert_eq!(jan_lv.prs_opened, 1);
        assert_eq!(jan_lv.prs_merged, 0);
        assert_eq!(jan_lv.lines_added, 0);
        let feb = rows
            .iter()
            .find(|r| r.loc_velocity.as_ref().map(|lv| lv.bucket.as_str()) == Some("2026-02"))
            .unwrap();
        let feb_lv = feb.loc_velocity.as_ref().unwrap();
        assert_eq!(feb_lv.prs_opened, 0);
        assert_eq!(feb_lv.prs_merged, 1);
        assert_eq!(feb_lv.lines_added, 30);
    }

    #[test]
    fn still_open_prs_count_toward_opened_via_open_pr_details() {
        let pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        let mut open_pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        open_pr_details.entry("u1".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                1,
                PrState::Open,
                "2026-01-15T00:00:00Z",
                "2026-01-15T00:00:00Z",
                0,
                0,
            )],
        );
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("u1".to_string(), "Alice".to_string());

        let rows = build_loc_velocity_rows(
            &pr_details,
            Some(&open_pr_details),
            &uuid_to_name,
            Bucket::Month,
        );
        assert_eq!(rows.len(), 1);
        let lv = rows[0].loc_velocity.as_ref().unwrap();
        assert_eq!(lv.bucket, "2026-01");
        assert_eq!(lv.prs_opened, 1);
        assert_eq!(lv.prs_merged, 0);
    }

    #[test]
    fn week_granularity_buckets_by_iso_week() {
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("u1".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                1,
                PrState::Merged,
                "2026-01-05T00:00:00Z", // 2026-01-05 is a Monday, ISO week 2.
                "2026-01-05T00:00:00Z",
                20,
                2,
            )],
        );
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("u1".to_string(), "Alice".to_string());

        let rows = build_loc_velocity_rows(&pr_details, None, &uuid_to_name, Bucket::Week);
        assert_eq!(rows.len(), 1);
        let lv = rows[0].loc_velocity.as_ref().unwrap();
        assert_eq!(lv.bucket, "2026-W02");
        assert_eq!(lv.prs_opened, 1);
        assert_eq!(lv.prs_merged, 1);
    }
}
