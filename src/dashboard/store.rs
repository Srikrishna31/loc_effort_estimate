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
use sqlx::sqlite::SqlitePool;

/// A PR's naming/linking identity -- shared verbatim between `PrRecord`
/// (the write model) and `DashboardPrRow` (the read model). `workspace`
/// is deliberately not here: `PrRecord` never carries it (`replace_prs`
/// takes it as a separate transaction-scoped parameter instead), while
/// `DashboardPrRow` does, so it stays a standalone field on that struct.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, sqlx::FromRow)]
pub struct PrIdentity {
    pub repo: String,
    pub pr_id: i64,
    pub user_name: String,
    pub title: String,
    pub pr_url: String,
    /// `rows::PrIdentity::source_commit_hash`/`dest_commit_hash` (via
    /// `sync::rows_to_pr_records`) -- empty string (never `NULL`, see
    /// `0004_add_commit_hashes.sql`) for any row written before this
    /// column existed, or scanned from a `Row` built before `rows::
    /// PrIdentity` carried these fields. `dashboard::raw_hunk_cache`
    /// treats an empty-string hash the same as any other mismatch: a
    /// plain cache miss, not a special case.
    pub source_commit_hash: String,
    pub dest_commit_hash: String,
}

/// A PR's state/timeline -- shared verbatim between `PrRecord` and
/// `DashboardPrRow`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, sqlx::FromRow)]
pub struct PrLifecycle {
    /// The PR's true creation timestamp (`Row::identity::created_on`),
    /// ISO 8601. Added for monthly opened/merged trend reporting (phase
    /// 9, see `monthly_trends` below) -- empty string when the scan that
    /// wrote this record predates `Row` carrying `created_on` at all.
    pub created_on: String,
    /// "open" | "merged" | "closed" -- matches `pr_state::PrState::as_str()`.
    pub pr_state: String,
    pub updated_on: String,
}

/// A PR's diffstat/freshness, as of its last scan -- shared verbatim
/// between `PrRecord` and `DashboardPrRow`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, sqlx::FromRow)]
pub struct PrScanStats {
    pub lines_added: i64,
    pub lines_removed: i64,
    pub scanned_at: String,
    /// The PR's scored `rows::WeightedLocInfo`, pre-serialized to a JSON
    /// string (sqlx's native `TEXT` binding; see `weighted_loc_json`'s
    /// column doc in `0003_add_weighted_loc.sql`) -- `None` when this PR
    /// predates that column, or its last scan didn't run `--weighted-loc`-
    /// equivalent scoring (`dashboard::refresh` always does now, but a
    /// plain CLI `--dashboard-db` sync still only scores when
    /// `--weighted-loc` was also passed, see `sync::rows_to_pr_records`).
    /// `#[serde(rename = "weighted_loc")]` plus the raw-JSON-passthrough
    /// (de)serializers below mean the wire shape is a real nested object
    /// (`GT.weightedLocInfoDecoder`'s expected shape), not a
    /// double-encoded string -- only this Rust-side field/column name
    /// keeps the `_json` suffix, to stay honest about it being pre-
    /// serialized text in the DB.
    #[serde(
        rename = "weighted_loc",
        serialize_with = "serialize_raw_json_opt",
        deserialize_with = "deserialize_raw_json_opt",
        default
    )]
    pub weighted_loc_json: Option<String>,
}

/// Emits `v`'s already-serialized JSON text as a real embedded object/
/// `null`, not a JSON string -- see `PrScanStats::weighted_loc_json`'s
/// own doc comment for why this exists.
///
/// `rows::WeightedLocInfo::per_file` (`PR_FILE_LEVEL_CHARTS_PLAN.md` Phase
/// B) was added after many dashboards' `prs.weighted_loc_json` rows were
/// already written by an older binary -- those cached blobs have no
/// `per_file` key at all, which fails `Generated.Types.
/// weightedLocInfoDecoder`'s strict `Json.Decode.field "per_file"` on the
/// Elm side for every such row, not just a scattered few, until each PR
/// happens to get rescanned. Patched here, once, at the serving boundary
/// (not worth a bulk rescan/resync purely to backfill one field, and
/// resyncing costs Bitbucket API calls this project already treats as
/// rate-limit-sensitive) rather than requiring one. The common case (a
/// blob that already has `per_file`, or no cached blob at all) keeps the
/// original zero-copy `RawValue` passthrough; only a legacy blob pays the
/// parse-and-patch cost, and only until it's naturally rewritten by a
/// future scan.
fn serialize_raw_json_opt<S: serde::Serializer>(
    v: &Option<String>,
    s: S,
) -> Result<S::Ok, S::Error> {
    use serde::Serialize;
    match v {
        Some(raw) => match serde_json::from_str::<serde_json::Value>(raw) {
            Ok(serde_json::Value::Object(mut obj)) if !obj.contains_key("per_file") => {
                obj.insert("per_file".to_string(), serde_json::Value::Array(Vec::new()));
                serde_json::Value::Object(obj).serialize(s)
            }
            _ => serde_json::value::RawValue::from_string(raw.clone())
                .map_err(serde::ser::Error::custom)?
                .serialize(s),
        },
        None => s.serialize_none(),
    }
}

/// The inverse of `serialize_raw_json_opt`: captures whatever JSON value
/// is at this position, unparsed, back into an owned `String` -- used
/// only by round-tripping tests (`PrScanStats`'s `Deserialize` is never
/// invoked on real request bodies; nothing lets a client PATCH weighted-
/// loc data directly).
fn deserialize_raw_json_opt<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<String>, D::Error> {
    let opt: Option<Box<serde_json::value::RawValue>> =
        serde::Deserialize::deserialize(d)?;
    Ok(opt.map(|rv| rv.get().to_string()))
}

/// One scanned PR, ready to be (re)written into the `prs` table. Field
/// names/shape mirror `stats::PrDetail` + the `Row` fields a dashboard
/// table needs (`DASHBOARD_DESIGN.md` §2) rather than introducing a new
/// data model; `replace_prs` is the only place this gets constructed from
/// real scan data (not yet wired -- see module docs).
#[derive(Debug, Clone)]
pub struct PrRecord {
    pub identity: PrIdentity,
    pub lifecycle: PrLifecycle,
    pub scan: PrScanStats,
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

/// The user-entered overlay on top of a scanned PR -- `None` on every
/// field when no override has ever been recorded for this PR.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize, sqlx::FromRow)]
pub struct PrOverlay {
    pub status_text: Option<String>,
    pub status_color: Option<String>,
    pub remarks: Option<String>,
    pub override_updated_by: Option<String>,
    pub override_updated_at: Option<String>,
}

/// One row of `prs LEFT JOIN pr_overrides` -- the shape `GET /api/prs`
/// returns (§6), now nested (`identity`/`lifecycle`/`scan`/`overlay`
/// instead of 16 flat fields) -- a breaking change to that JSON shape,
/// made deliberately rather than preserved via `#[serde(flatten)]` (see
/// the data-structure-refactor plan's step 9 sign-off). DB columns
/// mapped via `#[sqlx(flatten)]` are unaffected -- the `prs`/
/// `pr_overrides` tables still have the original flat column names.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, sqlx::FromRow)]
pub struct DashboardPrRow {
    pub workspace: String,
    #[sqlx(flatten)]
    pub identity: PrIdentity,
    #[sqlx(flatten)]
    pub lifecycle: PrLifecycle,
    #[sqlx(flatten)]
    pub scan: PrScanStats,
    #[sqlx(flatten)]
    pub overlay: PrOverlay,
}

/// Opens (creating the file/schema if absent) a connection pool for
/// `database_url`, e.g. `"sqlite://dashboard.sqlite?mode=rwc"` or
/// `"sqlite::memory:"`. Does not run migrations -- call `migrate` once per
/// process startup after this.
pub async fn connect(database_url: &str) -> Result<SqlitePool> {
    crate::database::connect(crate::database::options(database_url)?).await
}

/// Applies every not-yet-applied migration in `migrations/` (tracked via
/// sqlx's own `_sqlx_migrations` bookkeeping table) -- safe to call on
/// every startup.
pub(crate) use crate::database::migrate;

/// Replaces every `prs` row for `workspace` with `records` in one
/// transaction -- the "always safe to truncate+reinsert" refresh model
/// from §4 (scanned data has no history to preserve; `pr_overrides` is a
/// separate table and is never touched here).
#[cfg(test)]
pub async fn replace_prs(pool: &SqlitePool, workspace: &str, records: &[PrRecord]) -> Result<()> {
    replace_scan(pool, workspace, records, None).await
}

pub(super) async fn replace_scan(
    pool: &SqlitePool,
    workspace: &str,
    records: &[PrRecord],
    snapshot_json: Option<&str>,
) -> Result<()> {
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
             updated_on, pr_url, lines_added, lines_removed, scanned_at, weighted_loc_json, \
             source_commit_hash, dest_commit_hash) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(workspace)
        .bind(&r.identity.repo)
        .bind(r.identity.pr_id)
        .bind(&r.identity.user_name)
        .bind(&r.identity.title)
        .bind(&r.lifecycle.created_on)
        .bind(&r.lifecycle.pr_state)
        .bind(&r.lifecycle.updated_on)
        .bind(&r.identity.pr_url)
        .bind(r.scan.lines_added)
        .bind(r.scan.lines_removed)
        .bind(&r.scan.scanned_at)
        .bind(&r.scan.weighted_loc_json)
        .bind(&r.identity.source_commit_hash)
        .bind(&r.identity.dest_commit_hash)
        .execute(&mut *tx)
        .await
        .with_context(|| {
            format!(
                "inserting pr {workspace}/{}/{}",
                r.identity.repo, r.identity.pr_id
            )
        })?;
    }

    if let Some(payload) = snapshot_json {
        sqlx::query(
            "INSERT INTO report_snapshots (workspace, payload_json) VALUES (?, ?) \
             ON CONFLICT (workspace) DO UPDATE SET payload_json = excluded.payload_json",
        )
        .bind(workspace)
        .bind(payload)
        .execute(&mut *tx)
        .await
        .context("publishing the report snapshot")?;
    }

    tx.commit()
        .await
        .context("committing replace_prs transaction")
}

pub(super) async fn report_snapshot(pool: &SqlitePool, workspace: &str) -> Result<Option<String>> {
    sqlx::query_scalar("SELECT payload_json FROM report_snapshots WHERE workspace = ?")
        .bind(workspace)
        .fetch_optional(pool)
        .await
        .context("reading the report snapshot")
}

/// Return the module rows from the same publication as the hosted report.
/// `None` means no snapshot has been published, not a scan with no modules.
pub(super) async fn report_modules(pool: &SqlitePool, workspace: &str) -> Result<Option<String>> {
    sqlx::query_scalar(
        "SELECT (SELECT json_group_array(json(r.value)) \
         FROM json_each(s.payload_json, '$.rows') r \
         WHERE json_extract(r.value, '$.identity.row_type') = 'module') \
         FROM report_snapshots s WHERE s.workspace = ?",
    )
    .bind(workspace)
    .fetch_optional(pool)
    .await
    .context("reading module rows from the report snapshot")
}

/// Read the publication stamp and at most one PR's file-review inputs.
/// Don't copy or decode all report rows for each opened file.
pub(super) async fn report_file_input(
    pool: &SqlitePool,
    workspace: &str,
    repo: &str,
    pr_id: i64,
) -> Result<Option<(String, Option<String>)>> {
    sqlx::query_as(
        "SELECT json_extract(s.payload_json, '$.scanned_at'), \
         (SELECT entry.value FROM json_each(s.payload_json, '$.file_review') entry \
          WHERE json_extract(entry.value, '$.repo') = ? \
            AND json_extract(entry.value, '$.pr_id') = ? LIMIT 1) \
         FROM report_snapshots s \
         WHERE s.workspace = ? AND json_extract(s.payload_json, '$.version') = 1",
    )
    .bind(repo)
    .bind(pr_id)
    .bind(workspace)
    .fetch_optional(pool)
    .await
    .context("reading published file review inputs")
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

/// Phase 7 Tier 2: overwrites one PR's `weighted_loc_json` in place after
/// a `POST /api/rescan` recomputes it under a reviewer-adjusted
/// `EffortWeights` -- unlike `replace_prs` (which truncates+reinserts
/// every `prs` row for a whole workspace on a fresh scan), this only
/// ever touches the one row a rescan targeted, and never touches
/// `pr_overrides`. `None` clears the column back to "unscored" (never
/// produced by `dashboard::rescan` today, but kept symmetrical with
/// `PrScanStats::weighted_loc_json` itself being an `Option`).
pub async fn update_weighted_loc_json(
    pool: &SqlitePool,
    workspace: &str,
    repo: &str,
    pr_id: i64,
    weighted_loc_json: Option<&str>,
) -> Result<()> {
    sqlx::query(
        "UPDATE prs SET weighted_loc_json = ? \
         WHERE workspace = ? AND repo = ? AND pr_id = ?",
    )
    .bind(weighted_loc_json)
    .bind(workspace)
    .bind(repo)
    .bind(pr_id)
    .execute(pool)
    .await
    .with_context(|| format!("updating weighted_loc_json for {workspace}/{repo}/{pr_id}"))?;
    Ok(())
}

/// Phase 7 Tier 2 ("save as defaults", `0006_add_weights_audit.sql`):
/// appends one row to the audit trail every time a reviewer's edited
/// `EffortWeights` gets written back into the project's config file via
/// `dashboard::weights_patch`. Never updated/deleted -- one call, one
/// new row; `weights_json` is the full (already-serialized) weights
/// payload actually applied, not just a diff.
pub async fn insert_weights_audit(
    pool: &SqlitePool,
    workspace: &str,
    updated_by: &str,
    updated_at: &str,
    weights_json: &str,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO weights_audit (workspace, updated_by, updated_at, weights_json) \
         VALUES (?, ?, ?, ?)",
    )
    .bind(workspace)
    .bind(updated_by)
    .bind(updated_at)
    .bind(weights_json)
    .execute(pool)
    .await
    .with_context(|| format!("recording weights audit entry for {workspace}"))?;
    Ok(())
}

/// The joined read (§4/§6): every `prs` row for `workspace`, left-joined
/// with its override if one exists, optionally restricted to one
/// `pr_state` (`"open"`/`"merged"`/`"closed"`). Newest-updated first.
// Superseded in production by list_prs_page for GET /api/prs (Phase 6
// Slices 6a/6b moved GET /, GET /history onto the paginated JSON API);
// also used directly by `server::get_module_summary` (an unpaginated,
// full-table read is exactly what it needs to find every merged/closed
// PR to re-fetch) and exercised by store/sync tests.
pub async fn list_prs(
    pool: &SqlitePool,
    workspace: &str,
    state_filter: Option<&str>,
) -> Result<Vec<DashboardPrRow>> {
    let rows = sqlx::query_as::<_, DashboardPrRow>(
        "SELECT p.workspace, p.repo, p.pr_id, p.user_name, p.title, p.created_on, p.pr_state, \
                p.updated_on, p.pr_url, p.lines_added, p.lines_removed, p.scanned_at, \
                p.weighted_loc_json, p.source_commit_hash, p.dest_commit_hash, \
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
/// is untouched -- still exercised by store/sync tests directly -- even
/// though, after Phase 6 Slices 6a/6b, no production caller reaches it
/// anymore: `GET /`/`GET /history` are both bare `DashboardMain.elm`
/// mounts now, and the client-side table they render fetches its own
/// rows from `GET /api/prs`, which calls this function (`list_prs_page`),
/// not `list_prs`.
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
                p.weighted_loc_json, p.source_commit_hash, p.dest_commit_hash, \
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
                p.weighted_loc_json, p.source_commit_hash, p.dest_commit_hash, \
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

/// Per-user merged/closed PR totals, shaped as `RowType::Total` rows --
/// the dashboard's "KPI Strip"/"Delivered (Merged) Summary" data source
/// (`DASHBOARD_PARITY_PLAN.md`'s gap table), computed fresh on every
/// request straight from `prs` rather than cached: a plain `GROUP BY`
/// over the whole table is cheap even at a few thousand rows, same
/// "lazy, no new SQLite schema" choice as `loc_trends`/`monthly_trends`.
///
/// Only `identity.user`, `identity.prs`, `counts.total`, and
/// `summary.{delivered,closed}` are filled in -- the dashboard's `prs`
/// table carries no new/modified/test/production file-type split, no
/// `--line-stats` detail, and no per-user weighted-loc rollup, so this
/// explicitly clears `counts.breakdown` (`row_builders::summary_row`
/// always sets it) back to `None` rather than showing a fabricated zero:
/// `None` is the honest "not tracked here" value, `Some(all-zero)` would
/// read as "genuinely no test/production lines", which isn't true.
pub async fn delivered_summary_rows(pool: &SqlitePool, workspace: &str) -> Result<Vec<crate::rows::Row>> {
    let agg: Vec<(String, String, i64, i64, i64)> = sqlx::query_as(
        "SELECT user_name, pr_state, COUNT(*), COALESCE(SUM(lines_added), 0), \
         COALESCE(SUM(lines_removed), 0) FROM prs \
         WHERE workspace = ? AND pr_state IN ('merged', 'closed') \
         GROUP BY user_name, pr_state",
    )
    .bind(workspace)
    .fetch_all(pool)
    .await
    .context("reading per-user merged/closed totals")?;

    #[derive(Default, Clone, Copy)]
    struct UserTotals {
        merged: crate::stats::Stats,
        closed: crate::stats::Stats,
    }

    let mut by_user: std::collections::BTreeMap<String, UserTotals> = std::collections::BTreeMap::new();
    for (user, state, count, added, removed) in agg {
        let entry = by_user.entry(user).or_default();
        let bucket = if state == "merged" {
            &mut entry.merged
        } else {
            &mut entry.closed
        };
        bucket.prs = count.max(0) as u64;
        bucket.total = crate::stats::LineDelta { added, removed };
    }

    Ok(by_user
        .into_iter()
        .map(|(user, t)| {
            let mut row = crate::row_builders::summary_row(
                crate::rows::RowType::Total,
                &user,
                "",
                &t.merged,
                &t.closed,
                false,
                false,
            );
            row.counts.breakdown = None;
            row
        })
        .collect())
}

/// Per-`(bucket, user)` PR-opened/PR-merged counts plus merged-only LOC,
/// shaped as `RowType::LocVelocity` rows -- the dashboard's "LOC Velocity
/// by User" data source, reusing `loc_trends`'s own bucketing but kept as
/// a separate function/endpoint rather than changing `loc_trends`'s own
/// wire shape (that one already backs `GET /api/trends/loc.xlsx` and this
/// page's own `viewLocTrendTable`, neither of which needs the PR counts
/// this adds). "Opened" is bucketed by `created_on` across every PR state
/// (a PR opened this bucket, whatever later happened to it); "merged" is
/// bucketed by `updated_on` on `pr_state = 'merged'` rows only, the same
/// merge-time proxy `loc_trends`/`monthly_trends` already use.
pub async fn loc_velocity_rows(
    pool: &SqlitePool,
    workspace: &str,
    bucket: Bucket,
) -> Result<Vec<crate::rows::Row>> {
    let merged: Vec<(String, String, i64, i64)> = sqlx::query_as(
        "SELECT user_name, updated_on, lines_added, lines_removed FROM prs \
         WHERE workspace = ? AND pr_state = 'merged' AND updated_on != ''",
    )
    .bind(workspace)
    .fetch_all(pool)
    .await
    .context("reading merged prs for loc velocity")?;

    let opened: Vec<(String, String)> = sqlx::query_as(
        "SELECT user_name, created_on FROM prs WHERE workspace = ? AND created_on != ''",
    )
    .bind(workspace)
    .fetch_all(pool)
    .await
    .context("reading prs for loc velocity opened counts")?;

    #[derive(Default, Clone, Copy)]
    struct Cell {
        lines_added: i64,
        lines_removed: i64,
        prs_merged: i64,
        prs_opened: i64,
    }

    let mut cells: std::collections::HashMap<(String, String), Cell> = std::collections::HashMap::new();
    for (user, updated_on, added, removed) in merged {
        let Some(key) = bucket_key(bucket, &updated_on) else {
            continue;
        };
        let cell = cells.entry((key, user)).or_default();
        cell.lines_added += added;
        cell.lines_removed += removed;
        cell.prs_merged += 1;
    }
    for (user, created_on) in opened {
        let Some(key) = bucket_key(bucket, &created_on) else {
            continue;
        };
        cells.entry((key, user)).or_default().prs_opened += 1;
    }

    if cells.is_empty() {
        return Ok(Vec::new());
    }

    let mut buckets: Vec<&str> = cells.keys().map(|(b, _)| b.as_str()).collect();
    buckets.sort_unstable();
    buckets.dedup();
    let mut users: Vec<&str> = cells.keys().map(|(_, u)| u.as_str()).collect();
    users.sort_unstable();
    users.dedup();

    let (Some(first), Some(last)) = (buckets.first(), buckets.last()) else {
        return Ok(Vec::new());
    };

    let mut out = Vec::new();
    for b in bucket_range(bucket, first, last) {
        for &user in &users {
            let cell = cells
                .get(&(b.clone(), user.to_string()))
                .copied()
                .unwrap_or_default();
            out.push(crate::row_builders::loc_velocity_row(
                &b,
                user,
                cell.prs_opened,
                cell.prs_merged,
                cell.lines_added,
                cell.lines_removed,
            ));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
