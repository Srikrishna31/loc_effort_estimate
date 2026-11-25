//! Phase 7 Tier 2 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 7 task 2):
//! one cached entry per `(workspace, repo, pr_id)`, holding the already-
//! fetched diff text and pre-PR file snapshots a `POST /api/rescan`
//! needs to re-run `score_pr_diff` under a different `EffortWeights`.
//!
//! Keyed by commit hashes, not `config_fingerprint` (`src/cache.rs:63-65`'s
//! on-disk `--weighted-loc` cache): a raw hunk doesn't change when
//! weights change, only when the PR's own `source_commit_hash`/
//! `dest_commit_hash` do (a force-push or a fresh base-branch merge). A
//! stored row whose commit hashes no longer match the `prs` table's
//! current ones for that PR is therefore a plain cache miss, not deleted
//! here -- the next successful rescan's `store` call overwrites it in
//! place (`INSERT ... ON CONFLICT DO UPDATE`).
//!
//! No eviction/TTL policy yet -- known, explicitly-flagged gap (see
//! `0005_add_raw_hunk_cache.sql`'s doc comment and
//! `ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 7 task 2c): this table
//! only grows for now.
use anyhow::{Context, Result};
use chrono::Utc;
use sqlx::sqlite::SqlitePool;
use std::collections::HashMap;

/// One cache entry's payload -- everything `dashboard::rescan` needs to
/// rebuild a `weighted_loc::DiffAnalysisInput` without re-fetching from
/// Bitbucket.
#[derive(Debug, Clone)]
pub(crate) struct CachedHunk {
    pub(crate) diff_text: String,
    pub(crate) original_snapshots: HashMap<String, Option<String>>,
}

#[derive(sqlx::FromRow)]
struct CachedHunkRow {
    source_commit_hash: String,
    dest_commit_hash: String,
    diff_text: String,
    original_snapshots_json: String,
}

/// Looks up the cached raw hunk for one PR, returning `None` on an
/// outright miss (never cached) *or* a stale hit (cached, but for a
/// different pair of commit hashes than `source_commit_hash`/
/// `dest_commit_hash` -- see the module doc for why that's a miss, not
/// an error). Never deletes a stale row itself; `store` below overwrites
/// it the next time a fresh fetch succeeds.
pub(crate) async fn get_cached(
    pool: &SqlitePool,
    workspace: &str,
    repo: &str,
    pr_id: i64,
    source_commit_hash: &str,
    dest_commit_hash: &str,
) -> Result<Option<CachedHunk>> {
    let row = sqlx::query_as::<_, CachedHunkRow>(
        "SELECT source_commit_hash, dest_commit_hash, diff_text, original_snapshots_json \
         FROM raw_hunk_cache WHERE workspace = ? AND repo = ? AND pr_id = ?",
    )
    .bind(workspace)
    .bind(repo)
    .bind(pr_id)
    .fetch_optional(pool)
    .await
    .with_context(|| format!("reading raw hunk cache for {workspace}/{repo}/{pr_id}"))?;

    let Some(row) = row else {
        return Ok(None);
    };
    if row.source_commit_hash != source_commit_hash || row.dest_commit_hash != dest_commit_hash {
        return Ok(None);
    }
    let original_snapshots = serde_json::from_str(&row.original_snapshots_json)
        .context("parsing cached original_snapshots_json")?;
    Ok(Some(CachedHunk {
        diff_text: row.diff_text,
        original_snapshots,
    }))
}

/// Writes (or overwrites) the cached raw hunk for one PR -- called after
/// a `POST /api/rescan` cache miss successfully fetches fresh data from
/// Bitbucket, so the *next* rescan for this PR (any weight set) hits
/// this cache instead (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 7
/// task 2b).
pub(crate) async fn store(
    pool: &SqlitePool,
    workspace: &str,
    repo: &str,
    pr_id: i64,
    source_commit_hash: &str,
    dest_commit_hash: &str,
    hunk: &CachedHunk,
) -> Result<()> {
    let original_snapshots_json = serde_json::to_string(&hunk.original_snapshots)
        .context("serializing original_snapshots for raw hunk cache")?;
    sqlx::query(
        "INSERT INTO raw_hunk_cache \
         (workspace, repo, pr_id, source_commit_hash, dest_commit_hash, diff_text, \
          original_snapshots_json, cached_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
         ON CONFLICT (workspace, repo, pr_id) DO UPDATE SET \
           source_commit_hash = excluded.source_commit_hash, \
           dest_commit_hash = excluded.dest_commit_hash, \
           diff_text = excluded.diff_text, \
           original_snapshots_json = excluded.original_snapshots_json, \
           cached_at = excluded.cached_at",
    )
    .bind(workspace)
    .bind(repo)
    .bind(pr_id)
    .bind(source_commit_hash)
    .bind(dest_commit_hash)
    .bind(&hunk.diff_text)
    .bind(&original_snapshots_json)
    .bind(Utc::now().to_rfc3339())
    .execute(pool)
    .await
    .with_context(|| format!("writing raw hunk cache for {workspace}/{repo}/{pr_id}"))?;
    Ok(())
}

#[cfg(test)]
mod tests;
