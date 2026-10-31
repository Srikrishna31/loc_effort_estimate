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
            "INSERT INTO prs (workspace, repo, pr_id, user_name, title, pr_state, \
             updated_on, pr_url, lines_added, lines_removed, scanned_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(workspace)
        .bind(&r.repo)
        .bind(r.pr_id)
        .bind(&r.user_name)
        .bind(&r.title)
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
        "SELECT p.workspace, p.repo, p.pr_id, p.user_name, p.title, p.pr_state, \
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
        "SELECT p.workspace, p.repo, p.pr_id, p.user_name, p.title, p.pr_state, \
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
        "SELECT p.workspace, p.repo, p.pr_id, p.user_name, p.title, p.pr_state, \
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
            pr_state: state.to_string(),
            updated_on: "2026-01-01T00:00:00Z".to_string(),
            pr_url: format!("https://bitbucket.org/ws/{repo}/pull-requests/{pr_id}"),
            lines_added: added,
            lines_removed: 0,
            scanned_at: "2026-01-02T00:00:00Z".to_string(),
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
}
