//! The dashboard's persistence layer: schema migrations, an upsert for
//! freshly scanned PR data (`replace_prs`), an upsert for user-entered
//! overrides (`upsert_override`), and the merge-on-read join query
//! (`list_prs`). See `DASHBOARD_DESIGN.md` §4 for the schema/design
//! rationale -- in particular, why `pr_overrides` is a separate table from
//! `prs` (overrides must survive a PR's state changing, and must never be
//! touched by a refresh) and why both tables use natural composite keys
//! (`workspace, repo, pr_id`) instead of a surrogate autoincrement id
//! (portability to Postgres with no `AUTOINCREMENT`/`SERIAL` reconciliation
//! needed).
//!
//! Nothing here talks to Bitbucket or HTTP -- this module is exercised
//! standalone, against a real (temp-file or in-memory) SQLite database, by
//! its own tests. Wiring real scan output into `replace_prs` is phase 2
//! (`DASHBOARD_DESIGN.md` §10).
use anyhow::{Context, Result};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use std::str::FromStr;

/// One scanned PR, ready to be (re)written into the `prs` table. Field
/// names/shape mirror `stats::PrDetail` + the `Row` fields a dashboard
/// table needs (`DASHBOARD_DESIGN.md` §2) rather than introducing a new
/// data model; `replace_prs` is the only place this gets constructed from
/// real scan data (not yet wired -- see module docs).
#[derive(Debug, Clone)]
pub struct PrRecord {
    pub repo: String,
    pub pr_id: i64,
    pub user_name: String,
    pub title: String,
    /// The PR's true creation timestamp (`Row::created_on`), ISO 8601.
    /// Added for monthly opened/merged trend reporting (phase 9, see
    /// `monthly_trends` below) -- empty string when the scan that wrote
    /// this record predates `Row` carrying `created_on` at all.
    pub created_on: String,
    /// "open" | "merged" | "closed" -- matches `pr_state::PrState::as_str()`.
    pub pr_state: String,
    pub updated_on: String,
    pub pr_url: String,
    pub lines_added: i64,
    pub lines_removed: i64,
    pub scanned_at: String,
}

/// A partial update to one PR's override row (`PATCH /api/prs/{...}`,
/// `DASHBOARD_DESIGN.md` §6): `None` on any field means "leave this field
/// unchanged", not "clear it" -- a true partial update, matching the
/// documented API payload semantics exactly.
#[derive(Debug, Clone, Default)]
pub struct OverridePatch {
    pub status_text: Option<String>,
    pub status_color: Option<String>,
    pub remarks: Option<String>,
    /// SSO hook (§8): the identity to record as having made this edit, or
    /// `None` to leave the existing value (e.g. "unknown") untouched.
    pub updated_by: Option<String>,
    pub updated_at: String,
}

/// One row of `prs LEFT JOIN pr_overrides` -- the shape `GET /api/prs`
/// returns (§6). `status_*`/`remarks`/`override_updated_by` are `None`
/// when no override has ever been recorded for this PR.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, sqlx::FromRow)]
pub struct DashboardPrRow {
    pub workspace: String,
    pub repo: String,
    pub pr_id: i64,
    pub user_name: String,
    pub title: String,
    pub created_on: String,
    pub pr_state: String,
    pub updated_on: String,
    pub pr_url: String,
    pub lines_added: i64,
    pub lines_removed: i64,
    pub scanned_at: String,
    pub status_text: Option<String>,
    pub status_color: Option<String>,
    pub remarks: Option<String>,
    pub override_updated_by: Option<String>,
    pub override_updated_at: Option<String>,
}

/// Opens (creating the file/schema if absent) a connection pool for
/// `database_url`, e.g. `"sqlite://dashboard.sqlite?mode=rwc"` or
/// `"sqlite::memory:"`. Does not run migrations -- call `migrate` once per
/// process startup after this.
pub async fn connect(database_url: &str) -> Result<SqlitePool> {
    let opts = SqliteConnectOptions::from_str(database_url)
        .with_context(|| format!("parsing dashboard database URL '{database_url}'"))?
        .create_if_missing(true);
    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(opts)
        .await
        .context("connecting to dashboard database")
}

/// Applies every not-yet-applied migration in `migrations/` (tracked via
/// sqlx's own `_sqlx_migrations` bookkeeping table) -- safe to call on
/// every startup.
pub async fn migrate(pool: &SqlitePool) -> Result<()> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .context("running dashboard schema migrations")
}

/// Replaces every `prs` row for `workspace` with `records` in one
/// transaction -- the "always safe to truncate+reinsert" refresh model
/// from §4 (scanned data has no history to preserve; `pr_overrides` is a
/// separate table and is never touched here).
pub async fn replace_prs(pool: &SqlitePool, workspace: &str, records: &[PrRecord]) -> Result<()> {
    let mut tx = pool
        .begin()
        .await
        .context("starting replace_prs transaction")?;

    sqlx::query("DELETE FROM prs WHERE workspace = ?")
        .bind(workspace)
        .execute(&mut *tx)
        .await
        .context("clearing existing prs rows")?;

    for r in records {
        sqlx::query(
            "INSERT INTO prs (workspace, repo, pr_id, user_name, title, created_on, pr_state, \
             updated_on, pr_url, lines_added, lines_removed, scanned_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(workspace)
        .bind(&r.repo)
        .bind(r.pr_id)
        .bind(&r.user_name)
        .bind(&r.title)
        .bind(&r.created_on)
        .bind(&r.pr_state)
        .bind(&r.updated_on)
        .bind(&r.pr_url)
        .bind(r.lines_added)
        .bind(r.lines_removed)
        .bind(&r.scanned_at)
        .execute(&mut *tx)
        .await
        .with_context(|| format!("inserting pr {workspace}/{}/{}", r.repo, r.pr_id))?;
    }

    tx.commit()
        .await
        .context("committing replace_prs transaction")
}

/// Upserts `patch` onto the override row for one PR. A field left `None`
/// in `patch` keeps its previously stored value (or stays `NULL` if never
/// set) -- implemented via `ON CONFLICT ... DO UPDATE SET col =
/// COALESCE(excluded.col, pr_overrides.col)`, which is portable SQL (no
/// SQLite-only upsert syntax) and works identically against Postgres.
pub async fn upsert_override(
    pool: &SqlitePool,
    workspace: &str,
    repo: &str,
    pr_id: i64,
    patch: &OverridePatch,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO pr_overrides \
         (workspace, repo, pr_id, status_text, status_color, remarks, updated_by, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
         ON CONFLICT (workspace, repo, pr_id) DO UPDATE SET \
           status_text = COALESCE(excluded.status_text, pr_overrides.status_text), \
           status_color = COALESCE(excluded.status_color, pr_overrides.status_color), \
           remarks = COALESCE(excluded.remarks, pr_overrides.remarks), \
           updated_by = COALESCE(excluded.updated_by, pr_overrides.updated_by), \
           updated_at = excluded.updated_at",
    )
    .bind(workspace)
    .bind(repo)
    .bind(pr_id)
    .bind(&patch.status_text)
    .bind(&patch.status_color)
    .bind(&patch.remarks)
    .bind(&patch.updated_by)
    .bind(&patch.updated_at)
    .execute(pool)
    .await
    .with_context(|| format!("upserting override for {workspace}/{repo}/{pr_id}"))?;
    Ok(())
}

/// The joined read (§4/§6): every `prs` row for `workspace`, left-joined
/// with its override if one exists, optionally restricted to one
/// `pr_state` (`"open"`/`"merged"`/`"closed"`). Newest-updated first.
pub async fn list_prs(
    pool: &SqlitePool,
    workspace: &str,
    state_filter: Option<&str>,
) -> Result<Vec<DashboardPrRow>> {
    let rows = sqlx::query_as::<_, DashboardPrRow>(
        "SELECT p.workspace, p.repo, p.pr_id, p.user_name, p.title, p.created_on, p.pr_state, \
                p.updated_on, p.pr_url, p.lines_added, p.lines_removed, p.scanned_at, \
                o.status_text, o.status_color, o.remarks, \
                o.updated_by AS override_updated_by, o.updated_at AS override_updated_at \
         FROM prs p \
         LEFT JOIN pr_overrides o USING (workspace, repo, pr_id) \
         WHERE p.workspace = ? AND (? IS NULL OR p.pr_state = ?) \
         ORDER BY p.updated_on DESC",
    )
    .bind(workspace)
    .bind(state_filter)
    .bind(state_filter)
    .fetch_all(pool)
    .await
    .context("listing dashboard prs")?;
    Ok(rows)
}

/// The paginated variant `GET /api/prs` uses (`DASHBOARD_DESIGN.md` §9):
/// identical rows/ordering/filtering to `list_prs`, sliced by
/// `LIMIT`/`OFFSET`, plus the total matching row count (computed over the
/// *unsliced* result) so a paging BI client -- Grafana's JSON API/Infinity
/// datasource plugin, or anything else consuming this feed -- can tell how
/// many pages remain without a second, separate request. `list_prs` itself
/// is untouched (still used by `GET /` and by every existing caller/test)
/// since the HTML view has no pagination UI and doesn't need one yet.
pub async fn list_prs_page(
    pool: &SqlitePool,
    workspace: &str,
    state_filter: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<DashboardPrRow>, i64)> {
    let rows = sqlx::query_as::<_, DashboardPrRow>(
        "SELECT p.workspace, p.repo, p.pr_id, p.user_name, p.title, p.created_on, p.pr_state, \
                p.updated_on, p.pr_url, p.lines_added, p.lines_removed, p.scanned_at, \
                o.status_text, o.status_color, o.remarks, \
                o.updated_by AS override_updated_by, o.updated_at AS override_updated_at \
         FROM prs p \
         LEFT JOIN pr_overrides o USING (workspace, repo, pr_id) \
         WHERE p.workspace = ? AND (? IS NULL OR p.pr_state = ?) \
         ORDER BY p.updated_on DESC \
         LIMIT ? OFFSET ?",
    )
    .bind(workspace)
    .bind(state_filter)
    .bind(state_filter)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
    .context("listing a page of dashboard prs")?;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM prs p WHERE p.workspace = ? AND (? IS NULL OR p.pr_state = ?)",
    )
    .bind(workspace)
    .bind(state_filter)
    .bind(state_filter)
    .fetch_one(pool)
    .await
    .context("counting dashboard prs")?;

    Ok((rows, total))
}

/// The same joined read as `list_prs`, narrowed to one PR -- `None` if
/// `workspace/repo/pr_id` isn't in `prs` (e.g. never scanned, or scanned
/// under a different repo/id). Used by `PATCH /api/prs/{...}` (server.rs)
/// both to reject edits against a PR that was never scanned -- an
/// override row with no matching `prs` row would be silently invisible
/// forever, since every read joins FROM `prs` -- and to return the
/// merged row the edit produced.
pub async fn get_pr(
    pool: &SqlitePool,
    workspace: &str,
    repo: &str,
    pr_id: i64,
) -> Result<Option<DashboardPrRow>> {
    let row = sqlx::query_as::<_, DashboardPrRow>(
        "SELECT p.workspace, p.repo, p.pr_id, p.user_name, p.title, p.created_on, p.pr_state, \
                p.updated_on, p.pr_url, p.lines_added, p.lines_removed, p.scanned_at, \
                o.status_text, o.status_color, o.remarks, \
                o.updated_by AS override_updated_by, o.updated_at AS override_updated_at \
         FROM prs p \
         LEFT JOIN pr_overrides o USING (workspace, repo, pr_id) \
         WHERE p.workspace = ? AND p.repo = ? AND p.pr_id = ?",
    )
    .bind(workspace)
    .bind(repo)
    .bind(pr_id)
    .fetch_optional(pool)
    .await
    .with_context(|| format!("fetching pr {workspace}/{repo}/{pr_id}"))?;
    Ok(row)
}

/// Every "YYYY-MM" key from `start` to `end` inclusive (zero-padded
/// "YYYY-MM" strings sort and compare lexicographically the same as
/// numerically, so `start <= end` is assumed, never enforced). A small,
/// store-local duplicate of `monthly_stats::month_range`'s month walk --
/// deliberately not shared, since the dashboard store has no dependency
/// on the CLI's `Row`-based renderer pipeline (see `sync.rs`'s module
/// doc comment on why nothing here reuses `emit::*`/`monthly_stats`
/// code). Returns an empty `Vec` if either key fails to parse.
fn month_range(start: &str, end: &str) -> Vec<String> {
    fn parse(s: &str) -> Option<(i32, u32)> {
        let (y, m) = s.split_once('-')?;
        Some((y.parse().ok()?, m.parse().ok()?))
    }
    let (Some((mut y, mut m)), Some((end_y, end_m))) = (parse(start), parse(end)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    loop {
        out.push(format!("{y:04}-{m:02}"));
        if y == end_y && m == end_m {
            break;
        }
        if m == 12 {
            y += 1;
            m = 1;
        } else {
            m += 1;
        }
    }
    out
}

/// One calendar month's opened/merged PR counts for `workspace` (phase 9,
/// `DASHBOARD_DESIGN.md` §10): the dashboard-side counterpart to the
/// CLI's `RowType::MonthlyTrend`/`monthly_stats::build_monthly_trend_rows`,
/// reading from the store instead of from freshly-scanned `PrDetail`s.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MonthlyTrendRow {
    pub month: String,
    pub opened_prs: i64,
    pub merged_prs: i64,
}

/// `opened_prs` buckets every stored PR (any state) by `created_on`'s
/// month; `merged_prs` buckets `pr_state = 'merged'` PRs only by
/// `updated_on`'s month (`updated_on` is this schema's merge-time proxy
/// for merged/closed rows -- see `sync.rs`/0001_init.sql) -- the same
/// "opened across every state, merged is merged-only" semantics as the
/// CLI's `monthly_opened_prs`/`monthly_merged_prs`. Uses the
/// ANSI-portable `substr(col, 1, 7)` ("YYYY-MM" out of an ISO 8601
/// timestamp) rather than SQLite-only `strftime`, keeping the
/// Postgres-migration path intact (§9). Zero-fills every month across
/// the full observed range (opened ∪ merged) so a chart's X axis never
/// gaps, matching the CLI's convention; returns an empty `Vec` when
/// there's no dated data at all for this workspace (e.g. every stored
/// row predates the `created_on` column, or the workspace has never been
/// scanned).
pub async fn monthly_trends(pool: &SqlitePool, workspace: &str) -> Result<Vec<MonthlyTrendRow>> {
    let opened: Vec<(String, i64)> = sqlx::query_as(
        "SELECT substr(created_on, 1, 7) AS month, COUNT(*) FROM prs \
         WHERE workspace = ? AND created_on != '' GROUP BY month",
    )
    .bind(workspace)
    .fetch_all(pool)
    .await
    .context("counting monthly opened prs")?;

    let merged: Vec<(String, i64)> = sqlx::query_as(
        "SELECT substr(updated_on, 1, 7) AS month, COUNT(*) FROM prs \
         WHERE workspace = ? AND pr_state = 'merged' AND updated_on != '' GROUP BY month",
    )
    .bind(workspace)
    .fetch_all(pool)
    .await
    .context("counting monthly merged prs")?;

    let opened: std::collections::HashMap<String, i64> = opened.into_iter().collect();
    let merged: std::collections::HashMap<String, i64> = merged.into_iter().collect();

    let mut months: Vec<&String> = opened.keys().chain(merged.keys()).collect();
    months.sort();
    months.dedup();
    let (Some(first), Some(last)) = (months.first(), months.last()) else {
        return Ok(Vec::new());
    };

    Ok(month_range(first, last)
        .into_iter()
        .map(|month| {
            let opened_prs = opened.get(&month).copied().unwrap_or(0);
            let merged_prs = merged.get(&month).copied().unwrap_or(0);
            MonthlyTrendRow {
                month,
                opened_prs,
                merged_prs,
            }
        })
        .collect())
}

/// Bucket granularity for `loc_trends` (§1.2 -- per-user LOC velocity,
/// the generalization of §1.2.1's global PR-count trend to a user ×
/// time-bucket matrix). `Month` reuses the same "YYYY-MM" string-slicing
/// convention as `monthly_trends`; `Week` uses an ISO 8601 week key
/// ("YYYY-Www", e.g. "2026-W05") since week numbers need real date math
/// (`chrono`, already a base dependency -- see `dateutil::parse_bb_ts`),
/// not string slicing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bucket {
    Week,
    Month,
}

impl Bucket {
    /// `?bucket=week`/`?bucket=month` query-param parsing (`GET
    /// /api/trends/loc`) -- anything else (including absent/misspelled)
    /// is the caller's job to default, not this function's.
    pub fn parse(s: &str) -> Option<Bucket> {
        match s {
            "week" => Some(Bucket::Week),
            "month" => Some(Bucket::Month),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Bucket::Week => "week",
            Bucket::Month => "month",
        }
    }
}

/// This bucket's key for one ISO 8601 timestamp, or `None` if `ts` can't
/// be parsed (only possible for `Week`, since `Month` never actually
/// parses -- it slices; a malformed `ts` would need to be shorter than 7
/// bytes to fail that, which `created_on`/`updated_on` never are once
/// non-empty).
fn bucket_key(bucket: Bucket, ts: &str) -> Option<String> {
    match bucket {
        Bucket::Month => ts.get(0..7).map(str::to_string),
        Bucket::Week => {
            use chrono::Datelike;
            let dt = crate::dateutil::parse_bb_ts(ts).ok()?;
            let iso = dt.iso_week();
            Some(format!("{:04}-W{:02}", iso.year(), iso.week()))
        }
    }
}

/// Every ISO week key ("YYYY-Www") from `start` to `end` inclusive,
/// walking real calendar weeks (Monday to Monday) rather than assuming
/// 52/53 weeks a year arithmetically -- a year can have 52 or 53 ISO
/// weeks, so the only correct way to enumerate them is to walk actual
/// dates and re-derive each one's ISO week, which is exactly what this
/// does. Returns an empty `Vec` if either key fails to parse (via
/// `NaiveDate::from_isoywd_opt`, which also rejects an out-of-range week
/// number like "2026-W54").
fn week_range(start: &str, end: &str) -> Vec<String> {
    use chrono::{Datelike, Duration, NaiveDate, Weekday};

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

/// One bucket's LOC delta for one user (§1.2): the dashboard-side,
/// per-user generalization of `monthly_trends`'s global PR counts.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LocTrendRow {
    pub bucket: String,
    pub user_name: String,
    pub lines_added: i64,
    pub lines_removed: i64,
}

/// Sums `lines_added`/`lines_removed` per user per `bucket`, counting
/// only `pr_state = 'merged'` PRs bucketed by `updated_on` (this schema's
/// merge-time proxy -- see `monthly_trends`'s doc comment) -- matching
/// ROADMAP.md §1.2's design sketch ("each PR... scoped to the bucket its
/// `merged_on` falls in"): only *delivered* code counts toward velocity,
/// the same "Delivered" convention the CLI's XLSX sheet already uses.
/// Zero-fills every (user, bucket) pair across the full observed bucket
/// range and every user who has ever had a merged PR in this workspace
/// (§1.2's "matrix", not just a flat per-bucket total) -- a user with no
/// activity in a given bucket still gets an explicit zero row rather than
/// a gap, matching every other zero-fill convention in this codebase.
/// Returns an empty `Vec` when there's no merged, dated PR data at all.
pub async fn loc_trends(
    pool: &SqlitePool,
    workspace: &str,
    bucket: Bucket,
) -> Result<Vec<LocTrendRow>> {
    let merged: Vec<(String, String, i64, i64)> = sqlx::query_as(
        "SELECT user_name, updated_on, lines_added, lines_removed FROM prs \
         WHERE workspace = ? AND pr_state = 'merged' AND updated_on != ''",
    )
    .bind(workspace)
    .fetch_all(pool)
    .await
    .context("reading merged prs for loc trends")?;

    let mut totals: std::collections::HashMap<(String, String), (i64, i64)> =
        std::collections::HashMap::new();
    for (user, updated_on, added, removed) in merged {
        let Some(key) = bucket_key(bucket, &updated_on) else {
            continue;
        };
        let entry = totals.entry((key, user)).or_insert((0, 0));
        entry.0 += added;
        entry.1 += removed;
    }

    if totals.is_empty() {
        return Ok(Vec::new());
    }

    let mut buckets: Vec<&str> = totals.keys().map(|(b, _)| b.as_str()).collect();
    buckets.sort_unstable();
    buckets.dedup();
    let mut users: Vec<&str> = totals.keys().map(|(_, u)| u.as_str()).collect();
    users.sort_unstable();
    users.dedup();

    let (Some(first), Some(last)) = (buckets.first(), buckets.last()) else {
        return Ok(Vec::new());
    };

    let mut out = Vec::new();
    for b in bucket_range(bucket, first, last) {
        for &user in &users {
            let (lines_added, lines_removed) = totals
                .get(&(b.clone(), user.to_string()))
                .copied()
                .unwrap_or((0, 0));
            out.push(LocTrendRow {
                bucket: b.clone(),
                user_name: user.to_string(),
                lines_added,
                lines_removed,
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    async fn test_pool() -> SqlitePool {
        let pool = connect("sqlite::memory:").await.unwrap();
        migrate(&pool).await.unwrap();
        pool
    }

    fn record(repo: &str, pr_id: i64, user: &str, state: &str, added: i64) -> PrRecord {
        PrRecord {
            repo: repo.to_string(),
            pr_id,
            user_name: user.to_string(),
            title: format!("PR {pr_id}"),
            created_on: "2026-01-01T00:00:00Z".to_string(),
            pr_state: state.to_string(),
            updated_on: "2026-01-01T00:00:00Z".to_string(),
            pr_url: format!("https://bitbucket.org/ws/{repo}/pull-requests/{pr_id}"),
            lines_added: added,
            lines_removed: 0,
            scanned_at: "2026-01-02T00:00:00Z".to_string(),
        }
    }

    /// Like `record`, but with explicit `created_on`/`updated_on` dates --
    /// used by the `monthly_trends` tests below, which need PRs spread
    /// across different months.
    fn dated_record(
        repo: &str,
        pr_id: i64,
        user: &str,
        state: &str,
        created_on: &str,
        updated_on: &str,
    ) -> PrRecord {
        PrRecord {
            created_on: created_on.to_string(),
            updated_on: updated_on.to_string(),
            ..record(repo, pr_id, user, state, 0)
        }
    }

    #[tokio::test]
    async fn migrate_is_idempotent() {
        let pool = test_pool().await;
        migrate(&pool).await.unwrap();
    }

    #[tokio::test]
    async fn replace_then_list_round_trips() {
        let pool = test_pool().await;
        replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
            .await
            .unwrap();

        let rows = list_prs(&pool, "aevainc", None).await.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].pr_id, 1);
        assert_eq!(rows[0].user_name, "Alice");
        assert_eq!(rows[0].lines_added, 20);
        assert!(rows[0].status_text.is_none());
    }

    #[tokio::test]
    async fn replace_prs_is_wholesale_per_workspace() {
        let pool = test_pool().await;
        replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
            .await
            .unwrap();
        // A second refresh with a disjoint PR set drops the first entirely.
        replace_prs(&pool, "aevainc", &[record("eve", 2, "Bob", "merged", 5)])
            .await
            .unwrap();

        let rows = list_prs(&pool, "aevainc", None).await.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].pr_id, 2);
        assert_eq!(rows[0].user_name, "Bob");
    }

    #[tokio::test]
    async fn replace_prs_does_not_touch_other_workspaces() {
        let pool = test_pool().await;
        replace_prs(&pool, "ws-a", &[record("eve", 1, "Alice", "open", 20)])
            .await
            .unwrap();
        replace_prs(&pool, "ws-b", &[record("eve", 2, "Bob", "open", 5)])
            .await
            .unwrap();

        assert_eq!(list_prs(&pool, "ws-a", None).await.unwrap().len(), 1);
        assert_eq!(list_prs(&pool, "ws-b", None).await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn list_prs_filters_by_state() {
        let pool = test_pool().await;
        replace_prs(
            &pool,
            "aevainc",
            &[
                record("eve", 1, "Alice", "open", 20),
                record("eve", 2, "Alice", "merged", 10),
            ],
        )
        .await
        .unwrap();

        let open = list_prs(&pool, "aevainc", Some("open")).await.unwrap();
        assert_eq!(open.len(), 1);
        assert_eq!(open[0].pr_id, 1);
    }

    #[tokio::test]
    async fn list_prs_page_slices_rows_and_reports_the_unsliced_total() {
        let pool = test_pool().await;
        replace_prs(
            &pool,
            "aevainc",
            &[
                record("eve", 1, "Alice", "open", 1),
                record("eve", 2, "Alice", "open", 2),
                record("eve", 3, "Alice", "open", 3),
            ],
        )
        .await
        .unwrap();

        let (page, total) = list_prs_page(&pool, "aevainc", None, 2, 0).await.unwrap();
        assert_eq!(page.len(), 2);
        assert_eq!(
            total, 3,
            "total must reflect all matching rows, not just the page"
        );

        let (page2, total2) = list_prs_page(&pool, "aevainc", None, 2, 2).await.unwrap();
        assert_eq!(page2.len(), 1);
        assert_eq!(total2, 3);
    }

    #[tokio::test]
    async fn list_prs_page_total_respects_the_state_filter() {
        let pool = test_pool().await;
        replace_prs(
            &pool,
            "aevainc",
            &[
                record("eve", 1, "Alice", "open", 1),
                record("eve", 2, "Alice", "merged", 2),
            ],
        )
        .await
        .unwrap();

        let (page, total) = list_prs_page(&pool, "aevainc", Some("open"), 50, 0)
            .await
            .unwrap();
        assert_eq!(page.len(), 1);
        assert_eq!(total, 1);
    }

    #[tokio::test]
    async fn upsert_override_then_list_joins_it() {
        let pool = test_pool().await;
        replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
            .await
            .unwrap();

        upsert_override(
            &pool,
            "aevainc",
            "eve",
            1,
            &OverridePatch {
                status_text: Some("Blocked".to_string()),
                status_color: Some("#e53935".to_string()),
                remarks: Some("waiting on infra".to_string()),
                updated_by: Some("alice".to_string()),
                updated_at: "2026-01-03T00:00:00Z".to_string(),
            },
        )
        .await
        .unwrap();

        let rows = list_prs(&pool, "aevainc", None).await.unwrap();
        assert_eq!(rows[0].status_text.as_deref(), Some("Blocked"));
        assert_eq!(rows[0].status_color.as_deref(), Some("#e53935"));
        assert_eq!(rows[0].remarks.as_deref(), Some("waiting on infra"));
        assert_eq!(rows[0].override_updated_by.as_deref(), Some("alice"));
    }

    #[tokio::test]
    async fn upsert_override_partial_update_leaves_other_fields_unchanged() {
        let pool = test_pool().await;
        replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
            .await
            .unwrap();

        upsert_override(
            &pool,
            "aevainc",
            "eve",
            1,
            &OverridePatch {
                status_text: Some("Blocked".to_string()),
                status_color: Some("#e53935".to_string()),
                remarks: Some("first remark".to_string()),
                updated_by: Some("alice".to_string()),
                updated_at: "2026-01-03T00:00:00Z".to_string(),
            },
        )
        .await
        .unwrap();

        // Only remarks changes; status_text/status_color/updated_by must survive.
        upsert_override(
            &pool,
            "aevainc",
            "eve",
            1,
            &OverridePatch {
                status_text: None,
                status_color: None,
                remarks: Some("updated remark".to_string()),
                updated_by: None,
                updated_at: "2026-01-04T00:00:00Z".to_string(),
            },
        )
        .await
        .unwrap();

        let rows = list_prs(&pool, "aevainc", None).await.unwrap();
        assert_eq!(rows[0].status_text.as_deref(), Some("Blocked"));
        assert_eq!(rows[0].status_color.as_deref(), Some("#e53935"));
        assert_eq!(rows[0].remarks.as_deref(), Some("updated remark"));
        assert_eq!(rows[0].override_updated_by.as_deref(), Some("alice"));
        assert_eq!(
            rows[0].override_updated_at.as_deref(),
            Some("2026-01-04T00:00:00Z")
        );
    }

    #[tokio::test]
    async fn override_survives_a_prs_state_transition() {
        let pool = test_pool().await;
        replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
            .await
            .unwrap();
        upsert_override(
            &pool,
            "aevainc",
            "eve",
            1,
            &OverridePatch {
                remarks: Some("still tracked".to_string()),
                updated_at: "2026-01-03T00:00:00Z".to_string(),
                ..Default::default()
            },
        )
        .await
        .unwrap();

        // Simulate the PR merging: a refresh rewrites `prs` (new state),
        // but `pr_overrides` is untouched since replace_prs never deletes
        // from it.
        replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "merged", 20)])
            .await
            .unwrap();

        let rows = list_prs(&pool, "aevainc", None).await.unwrap();
        assert_eq!(rows[0].pr_state, "merged");
        assert_eq!(rows[0].remarks.as_deref(), Some("still tracked"));
    }

    #[tokio::test]
    async fn list_prs_on_empty_workspace_is_empty() {
        let pool = test_pool().await;
        let rows = list_prs(&pool, "aevainc", None).await.unwrap();
        assert!(rows.is_empty());
    }

    #[tokio::test]
    async fn get_pr_returns_none_for_an_unknown_pr() {
        let pool = test_pool().await;
        replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
            .await
            .unwrap();

        assert!(get_pr(&pool, "aevainc", "eve", 2).await.unwrap().is_none());
        assert!(
            get_pr(&pool, "other-workspace", "eve", 1)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn get_pr_returns_the_joined_row_including_its_override() {
        let pool = test_pool().await;
        replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
            .await
            .unwrap();
        upsert_override(
            &pool,
            "aevainc",
            "eve",
            1,
            &OverridePatch {
                status_text: Some("Blocked".to_string()),
                updated_at: "2026-01-03T00:00:00Z".to_string(),
                ..Default::default()
            },
        )
        .await
        .unwrap();

        let row = get_pr(&pool, "aevainc", "eve", 1).await.unwrap().unwrap();
        assert_eq!(row.user_name, "Alice");
        assert_eq!(row.status_text.as_deref(), Some("Blocked"));
    }

    #[test]
    fn month_range_walks_inclusive_and_wraps_year_boundaries() {
        assert_eq!(
            month_range("2025-11", "2026-02"),
            vec!["2025-11", "2025-12", "2026-01", "2026-02"]
        );
        assert_eq!(month_range("2026-03", "2026-03"), vec!["2026-03"]);
    }

    #[test]
    fn month_range_returns_empty_on_unparsable_input() {
        assert!(month_range("not-a-month", "2026-02").is_empty());
    }

    #[tokio::test]
    async fn monthly_trends_is_empty_with_no_data() {
        let pool = test_pool().await;
        assert!(monthly_trends(&pool, "aevainc").await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn monthly_trends_zero_fills_months_with_no_activity() {
        let pool = test_pool().await;
        replace_prs(
            &pool,
            "aevainc",
            &[
                // Opened in January, merged in February.
                dated_record(
                    "eve",
                    1,
                    "Alice",
                    "merged",
                    "2026-01-15T00:00:00Z",
                    "2026-02-01T00:00:00Z",
                ),
                // Opened and closed (declined) in March -- counts as
                // "opened" but never "merged".
                dated_record(
                    "eve",
                    2,
                    "Alice",
                    "closed",
                    "2026-03-20T00:00:00Z",
                    "2026-03-25T00:00:00Z",
                ),
            ],
        )
        .await
        .unwrap();

        let trends = monthly_trends(&pool, "aevainc").await.unwrap();
        let months: Vec<&str> = trends.iter().map(|r| r.month.as_str()).collect();
        assert_eq!(months, vec!["2026-01", "2026-02", "2026-03"]);
        assert_eq!(trends[0].opened_prs, 1);
        assert_eq!(trends[0].merged_prs, 0);
        assert_eq!(trends[1].opened_prs, 0);
        assert_eq!(trends[1].merged_prs, 1);
        assert_eq!(trends[2].opened_prs, 1);
        assert_eq!(trends[2].merged_prs, 0);
    }

    #[tokio::test]
    async fn monthly_trends_scopes_to_one_workspace() {
        let pool = test_pool().await;
        replace_prs(
            &pool,
            "ws-a",
            &[dated_record(
                "eve",
                1,
                "Alice",
                "open",
                "2026-01-10T00:00:00Z",
                "2026-01-10T00:00:00Z",
            )],
        )
        .await
        .unwrap();

        assert!(monthly_trends(&pool, "ws-b").await.unwrap().is_empty());
        assert_eq!(monthly_trends(&pool, "ws-a").await.unwrap().len(), 1);
    }

    /// Like `dated_record`, but also sets `lines_added`/`lines_removed`
    /// -- `loc_trends` tests need to control those independently of
    /// `created_on`/`updated_on`.
    fn merged_loc_record(
        repo: &str,
        pr_id: i64,
        user: &str,
        updated_on: &str,
        added: i64,
        removed: i64,
    ) -> PrRecord {
        PrRecord {
            lines_added: added,
            lines_removed: removed,
            ..dated_record(repo, pr_id, user, "merged", updated_on, updated_on)
        }
    }

    #[test]
    fn bucket_parse_accepts_week_and_month_only() {
        assert_eq!(Bucket::parse("week"), Some(Bucket::Week));
        assert_eq!(Bucket::parse("month"), Some(Bucket::Month));
        assert_eq!(Bucket::parse("day"), None);
        assert_eq!(Bucket::parse(""), None);
    }

    #[test]
    fn week_range_walks_inclusive_and_handles_a_53_week_year() {
        // ISO week 2026-W01 starts Monday 2025-12-29; 2026 has 53 ISO
        // weeks (its Dec 31 is a Thursday), so the week after 2026-W52 is
        // 2026-W53, not 2027-W01 -- this is the case a naive "52 weeks a
        // year" arithmetic walk would get wrong.
        assert_eq!(
            week_range("2026-W52", "2027-W01"),
            vec!["2026-W52", "2026-W53", "2027-W01"]
        );
    }

    #[test]
    fn week_range_returns_empty_on_unparsable_input() {
        assert!(week_range("not-a-week", "2026-W02").is_empty());
        assert!(week_range("2026-W54", "2026-W55").is_empty());
    }

    #[tokio::test]
    async fn loc_trends_is_empty_with_no_merged_prs() {
        let pool = test_pool().await;
        replace_prs(
            &pool,
            "aevainc",
            &[dated_record(
                "eve",
                1,
                "Alice",
                "open",
                "2026-01-10T00:00:00Z",
                "2026-01-10T00:00:00Z",
            )],
        )
        .await
        .unwrap();

        assert!(
            loc_trends(&pool, "aevainc", Bucket::Month)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn loc_trends_zero_fills_the_user_by_bucket_matrix() {
        let pool = test_pool().await;
        replace_prs(
            &pool,
            "aevainc",
            &[
                // Alice merges in January and March; Bob only in
                // February -- the matrix must still emit Alice's zero
                // row for February and Bob's zero rows for January/March.
                merged_loc_record("eve", 1, "Alice", "2026-01-15T00:00:00Z", 100, 10),
                merged_loc_record("eve", 2, "Bob", "2026-02-10T00:00:00Z", 50, 5),
                merged_loc_record("eve", 3, "Alice", "2026-03-01T00:00:00Z", 20, 2),
            ],
        )
        .await
        .unwrap();

        let rows = loc_trends(&pool, "aevainc", Bucket::Month).await.unwrap();
        assert_eq!(rows.len(), 6, "3 months x 2 users");

        let find = |bucket: &str, user: &str| {
            rows.iter()
                .find(|r| r.bucket == bucket && r.user_name == user)
                .expect("missing row for bucket/user")
        };
        assert_eq!(find("2026-01", "Alice").lines_added, 100);
        assert_eq!(find("2026-01", "Bob").lines_added, 0);
        assert_eq!(find("2026-02", "Bob").lines_added, 50);
        assert_eq!(find("2026-02", "Alice").lines_added, 0);
        assert_eq!(find("2026-03", "Alice").lines_added, 20);
        assert_eq!(find("2026-03", "Alice").lines_removed, 2);
    }

    #[tokio::test]
    async fn loc_trends_ignores_open_and_closed_prs() {
        let pool = test_pool().await;
        replace_prs(
            &pool,
            "aevainc",
            &[
                merged_loc_record("eve", 1, "Alice", "2026-01-15T00:00:00Z", 100, 10),
                PrRecord {
                    lines_added: 999,
                    lines_removed: 999,
                    ..dated_record(
                        "eve",
                        2,
                        "Alice",
                        "closed",
                        "2026-01-16T00:00:00Z",
                        "2026-01-16T00:00:00Z",
                    )
                },
            ],
        )
        .await
        .unwrap();

        let rows = loc_trends(&pool, "aevainc", Bucket::Month).await.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].lines_added, 100);
    }

    #[tokio::test]
    async fn loc_trends_sums_multiple_merged_prs_in_the_same_bucket() {
        let pool = test_pool().await;
        replace_prs(
            &pool,
            "aevainc",
            &[
                merged_loc_record("eve", 1, "Alice", "2026-01-05T00:00:00Z", 100, 10),
                merged_loc_record("eve", 2, "Alice", "2026-01-25T00:00:00Z", 50, 5),
            ],
        )
        .await
        .unwrap();

        let rows = loc_trends(&pool, "aevainc", Bucket::Month).await.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].lines_added, 150);
        assert_eq!(rows[0].lines_removed, 15);
    }

    #[tokio::test]
    async fn loc_trends_buckets_by_iso_week_when_requested() {
        let pool = test_pool().await;
        replace_prs(
            &pool,
            "aevainc",
            &[
                // 2026-01-05 is a Monday, ISO week 2026-W02.
                merged_loc_record("eve", 1, "Alice", "2026-01-05T00:00:00Z", 100, 0),
                // 2026-01-12 is the following Monday, ISO week 2026-W03.
                merged_loc_record("eve", 2, "Alice", "2026-01-12T00:00:00Z", 10, 0),
            ],
        )
        .await
        .unwrap();

        let rows = loc_trends(&pool, "aevainc", Bucket::Week).await.unwrap();
        let buckets: Vec<&str> = rows.iter().map(|r| r.bucket.as_str()).collect();
        assert_eq!(buckets, vec!["2026-W02", "2026-W03"]);
    }

    #[tokio::test]
    async fn loc_trends_scopes_to_one_workspace() {
        let pool = test_pool().await;
        replace_prs(
            &pool,
            "ws-a",
            &[merged_loc_record(
                "eve",
                1,
                "Alice",
                "2026-01-10T00:00:00Z",
                100,
                0,
            )],
        )
        .await
        .unwrap();

        assert!(
            loc_trends(&pool, "ws-b", Bucket::Month)
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(loc_trends(&pool, "ws-a", Bucket::Month).await.unwrap().len(), 1);
    }
}
