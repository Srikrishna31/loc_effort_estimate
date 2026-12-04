//! Phase 7 Tier 2 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 7 task 3):
//! `POST /api/rescan`'s actual work -- re-scores one already-scanned PR
//! under a reviewer-adjusted `EffortWeights`, reusing the raw-hunk cache
//! (`raw_hunk_cache`) on anything but the first rescan for that PR.
//!
//! Composed from the same primitives `fetch_weighted_loc`
//! (`fetch.rs`, the full-scan orchestrator) uses -- `fetch_pr_diff`,
//! `fetch_diffstat_entries`, `fetch_weighted_loc_snapshots`,
//! `score_pr_diff` -- but scoped to one PR instead of a whole repo scan,
//! and with no on-disk `--weighted-loc` cache involved (that cache keys
//! on `config_fingerprint`, i.e. it's *for* a fixed weight set; Tier 2's
//! entire point is trying many different weight sets against the same
//! PR, which is exactly what `raw_hunk_cache` is keyed to support
//! instead -- see that module's doc comment).
use crate::bitbucket::BitbucketClient;
use crate::comments::CommentStyleTable;
use crate::config::Config;
use crate::filters::{ExcludeMatcher, resolve_exclude_patterns, resolve_test_file_patterns};
use crate::weighted_loc::{
    ComparisonMode, CompiledTagPatterns, ComplexityStyleTable, DiffAnalysisInput, EffortWeights,
    InputCompleteness, WeightedLocSummary, score_pr_diff,
};
use anyhow::{Context, Result};
use threadpool::ThreadPool;

use super::raw_hunk_cache::CachedHunk;

/// How many of one PR's files `fetch_fresh_hunk` fetches pre-PR
/// snapshots for concurrently. `server::post_rescan`'s
/// `rescan_semaphore` divides `fetch::MAX_WORKERS` by this constant
/// (rather than using `MAX_WORKERS` directly as the number of concurrent
/// rescans) precisely because this fan-out happens *inside* each
/// in-flight rescan -- `N` concurrent rescans mean up to `N *
/// SNAPSHOT_FETCH_WORKERS` concurrent Bitbucket connections, not `N`.
/// Missing that multiplication the first time this was capped is why an
/// 8-wide rescan semaphore still tripped Bitbucket's rate limit as hard
/// as no cap at all (up to 32 concurrent connections, not 8).
pub(crate) const SNAPSHOT_FETCH_WORKERS: usize = 4;

/// Fetches (on a cache miss) one PR's diff text, diffstat entries, and
/// pre-PR file snapshots from Bitbucket -- the same three calls
/// `fetch_weighted_loc`/`fetch_weighted_loc_snapshots` make for a full
/// scan, just for one PR, run serially (no `ThreadPool` fan-out across
/// PRs, since there's only one here; `fetch_weighted_loc_snapshots`
/// still parallelizes this one PR's own files across a small local
/// pool, `SNAPSHOT_FETCH_WORKERS` wide).
fn fetch_fresh_hunk(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    pr_id: u64,
    pr_state: &str,
    dest_commit_hash: &str,
) -> Result<Option<CachedHunk>> {
    let diff_text = client
        .fetch_pr_diff(workspace, repo, pr_id)
        .with_context(|| format!("fetching diff for {workspace}/{repo}/{pr_id}"))?;
    if crate::pr_state::PrState::missing_merged_diff(pr_state, &diff_text) {
        return Ok(None);
    }
    let files = client
        .fetch_diffstat_entries(workspace, repo, pr_id)
        .with_context(|| format!("fetching diffstat for {workspace}/{repo}/{pr_id}"))?;
    let pool = ThreadPool::new(SNAPSHOT_FETCH_WORKERS);
    let original_snapshots = crate::fetch::fetch_weighted_loc_snapshots(
        client,
        workspace,
        repo,
        dest_commit_hash,
        &files,
        &pool,
    )
    .with_context(|| format!("fetching pre-PR snapshots for {workspace}/{repo}/{pr_id}"))?;
    Ok(Some(CachedHunk {
        diff_text,
        original_snapshots,
    }))
}

/// Runs the blocking part of a rescan: obtain the raw hunk (`cached`, if
/// a prior rescan already has a fresh one; otherwise a live Bitbucket
/// fetch via `fetch_fresh_hunk`) and score it under `weights`. Returns
/// the summary (or `None` for an unavailable merged diff) plus, only on
/// a successful cache miss, the freshly-fetched hunk for
/// the caller to persist into `raw_hunk_cache` -- `None` on a cache hit
/// means there's nothing new to write back.
///
/// Synchronous/blocking throughout (the one Bitbucket fetch path uses
/// `reqwest::blocking`, same as every other `BitbucketClient` call) --
/// callers on an async handler must run this inside `spawn_blocking`,
/// exactly like `server::post_scan` already does for the full-scan path.
#[allow(clippy::too_many_arguments)]
pub(crate) fn rescan_blocking(
    client: &BitbucketClient,
    config: &Config,
    workspace: &str,
    repo: &str,
    pr_id: u64,
    pr_state: &str,
    source_commit_hash: &str,
    dest_commit_hash: &str,
    cached: Option<CachedHunk>,
    weights: EffortWeights,
) -> Result<(Option<WeightedLocSummary>, Option<CachedHunk>)> {
    let missing_diff = |hunk: &CachedHunk| {
        crate::pr_state::PrState::missing_merged_diff(pr_state, &hunk.diff_text)
    };
    let (hunk, fresh) = match cached.filter(|hunk| !missing_diff(hunk)) {
        Some(hunk) => (hunk, None),
        None => {
            let Some(hunk) =
                fetch_fresh_hunk(client, workspace, repo, pr_id, pr_state, dest_commit_hash)?
            else {
                return Ok((None, None));
            };
            (hunk.clone(), Some(hunk))
        }
    };

    let exclude_patterns =
        resolve_exclude_patterns(config.filters.exclude_patterns.as_deref(), &[]);
    let exclude_matcher =
        ExcludeMatcher::new(&exclude_patterns).context("compiling exclude patterns for rescan")?;
    let test_file_patterns =
        resolve_test_file_patterns(config.filters.test_file_patterns.as_deref(), &[]);
    let test_matcher =
        ExcludeMatcher::new(&test_file_patterns).context("compiling test patterns for rescan")?;
    let comment_styles = CommentStyleTable::with_overrides(&config.output.comment_styles);
    let complexity_styles = ComplexityStyleTable::built_in();
    let tag_patterns = CompiledTagPatterns::new(&weights.traceability.traceability_tag_patterns)
        .map_err(|e| anyhow::anyhow!("invalid traceability_tag_patterns: {e}"))?;

    let input = DiffAnalysisInput {
        diff_text: hunk.diff_text,
        source_commit_hash: source_commit_hash.to_string(),
        dest_commit_hash: dest_commit_hash.to_string(),
        comparison_mode: ComparisonMode::DirectDiff,
        original_snapshots: hunk.original_snapshots,
        completeness: InputCompleteness::default(),
    };

    let summary = score_pr_diff(
        &input,
        &comment_styles,
        &complexity_styles,
        &tag_patterns,
        &test_matcher,
        &exclude_matcher,
        &weights,
    )
    .map_err(|e| anyhow::anyhow!("scoring {workspace}/{repo}/{pr_id}: {e}"))?;

    Ok((Some(summary), fresh))
}

#[cfg(test)]
mod tests;
