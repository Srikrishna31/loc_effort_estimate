//! The two concurrent fetch phases run per repo: diffstats (always) and,
//! when `--line-stats` is set, full PR diffs for comment/source/blank
//! classification. Both follow the same shape: serve from cache where
//! possible, fetch the rest concurrently via a thread pool, apply results
//! as they arrive.
use crate::bitbucket::{BitbucketClient, DiffstatFile};
use crate::cache::{self, Cache};
use crate::comments::{CommentStyleTable, parse_unified_diff_line_stats, summarize_line_stats};
use crate::filters::ExcludeMatcher;
use crate::pr_state::{MatchedPr, PrState};
use crate::progress::{progress, progress_done, verbose};
use crate::stats::{PrDetail, RepoStats, apply_diffstat, apply_line_stats, apply_weighted_loc};
use crate::summarize::summarize_diffstat;
use crate::weighted_loc::{
    ComparisonMode, DiffAnalysisInput, InputCompleteness, WeightedLocConfig, score_pr_diff,
};
use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc;
use std::time::Instant;
use threadpool::ThreadPool;

/// Default size of the shared diffstat/diff-fetch worker pool (one pool,
/// built once in `main.rs`/`dashboard::refresh` and passed down through
/// `scan.rs`, shared by every repo scanned -- including repos scanned
/// concurrently via `--repo-concurrency`). Keeping this a single shared
/// pool, rather than a fresh one per repo, is what keeps total concurrent
/// Bitbucket HTTP requests bounded at `MAX_WORKERS` regardless of how many
/// repos run at once (see `ROADMAP.md` §4.2's "Open questions").
pub(crate) const MAX_WORKERS: usize = 8;

/// Diffstat fetches are independent HTTP calls, so run them concurrently
/// on `pool` (shared across every repo in this run -- see `MAX_WORKERS`).
/// The cache stores raw, unfiltered per-file entries; filtering against
/// the current exclude patterns happens on every load (cache hit or miss
/// alike) so a cached PR is re-summarized correctly if the exclude list
/// has changed since it was cached.
#[allow(clippy::too_many_arguments)]
pub(crate) fn fetch_diffstats(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    matched_prs: &[MatchedPr],
    matcher: &ExcludeMatcher,
    test_matcher: &ExcludeMatcher,
    cache: &mut Cache,
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    pool: &ThreadPool,
) -> Result<()> {
    let mut to_fetch: Vec<MatchedPr> = Vec::new();
    for mp in matched_prs.iter().cloned() {
        let cache_key = format!("{workspace}/{repo}/{}", mp.meta.pr_id);
        if let Some(files) = cache::cached_files(
            cache,
            &cache_key,
            &mp.commits.source_commit_hash,
            &mp.commits.dest_commit_hash,
        ) {
            let summary = summarize_diffstat(&files, matcher, test_matcher);
            apply_diffstat(results, pr_details, workspace, repo, &mp, summary);
        } else {
            to_fetch.push(mp);
        }
    }

    if to_fetch.is_empty() {
        return Ok(());
    }
    let (tx, rx) = mpsc::channel();
    let total = to_fetch.len();

    for mp in to_fetch {
        let client = client.clone();
        let workspace = workspace.to_string();
        let repo_s = repo.to_string();
        let tx = tx.clone();
        pool.execute(move || {
            let fetch_start = Instant::now();
            let result = client.fetch_diffstat_entries(&workspace, &repo_s, mp.meta.pr_id);
            let elapsed = fetch_start.elapsed().as_secs_f64();
            let _ = tx.send((mp, result, elapsed));
        });
    }
    drop(tx);

    let mut done_count = 0usize;
    for (mp, result, elapsed) in rx {
        let files = result?;
        let cache_key = format!("{workspace}/{repo}/{}", mp.meta.pr_id);
        cache::store_cache_files(
            cache,
            cache_key,
            files.clone(),
            mp.commits.source_commit_hash.clone(),
            mp.commits.dest_commit_hash.clone(),
        );
        let summary = summarize_diffstat(&files, matcher, test_matcher);
        apply_diffstat(results, pr_details, workspace, repo, &mp, summary);
        done_count += 1;
        verbose(&format!(
            "  [{repo}] PR {} diffstat fetched in {elapsed:.2}s",
            mp.meta.pr_id
        ));
        progress(&format!(
            "  [{repo}] diffstats fetched: {done_count}/{total}"
        ));
    }
    progress_done();
    Ok(())
}

/// Optional second pass: fetch each PR's full diff and classify its
/// added/removed lines as comment/source/blank. Independent of the
/// diffstat fetch (different endpoint, its own cache entry), so it's only
/// run when --line-stats is requested. Shares `pool` with
/// `fetch_diffstats` (see `MAX_WORKERS`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn fetch_line_stats(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    matched_prs: &[MatchedPr],
    matcher: &ExcludeMatcher,
    styles: &CommentStyleTable,
    cache: &mut Cache,
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    pool: &ThreadPool,
) -> Result<()> {
    let mut to_fetch: Vec<MatchedPr> = Vec::new();
    for mp in matched_prs.iter().cloned() {
        let cache_key = format!("{workspace}/{repo}/{}", mp.meta.pr_id);
        if let Some(files) = cache::cached_line_stats(
            cache,
            &cache_key,
            &mp.commits.source_commit_hash,
            &mp.commits.dest_commit_hash,
        ) {
            let summary = summarize_line_stats(&files, matcher);
            apply_line_stats(
                results,
                pr_details,
                &mp.meta.author_uuid,
                repo,
                mp.meta.pr_id,
                mp.meta.state,
                summary,
            );
        } else {
            to_fetch.push(mp);
        }
    }

    if to_fetch.is_empty() {
        return Ok(());
    }
    let (tx, rx) = mpsc::channel();
    let total = to_fetch.len();

    for mp in to_fetch {
        let client = client.clone();
        let workspace = workspace.to_string();
        let repo_s = repo.to_string();
        let tx = tx.clone();
        pool.execute(move || {
            let fetch_start = Instant::now();
            let result = client.fetch_pr_diff(&workspace, &repo_s, mp.meta.pr_id);
            let elapsed = fetch_start.elapsed().as_secs_f64();
            let _ = tx.send((mp, result, elapsed));
        });
    }
    drop(tx);

    let mut done_count = 0usize;
    for (mp, result, elapsed) in rx {
        let text = result?;
        let files = parse_unified_diff_line_stats(&text, styles);
        let cache_key = format!("{workspace}/{repo}/{}", mp.meta.pr_id);
        cache::store_cache_line_stats(
            cache,
            cache_key,
            files.clone(),
            mp.commits.source_commit_hash.clone(),
            mp.commits.dest_commit_hash.clone(),
        );
        let summary = summarize_line_stats(&files, matcher);
        apply_line_stats(
            results,
            pr_details,
            &mp.meta.author_uuid,
            repo,
            mp.meta.pr_id,
            mp.meta.state,
            summary,
        );
        done_count += 1;
        verbose(&format!(
            "  [{repo}] PR {} diff fetched in {elapsed:.2}s",
            mp.meta.pr_id
        ));
        progress(&format!("  [{repo}] diffs fetched: {done_count}/{total}"));
    }
    progress_done();
    Ok(())
}

/// Optional third pass (`--file-churn`): for every changed file across
/// this repo's already-fetched merged+closed PRs with real content churn
/// (`lines_added + lines_removed > 0`) and no `pre_pr_lines` yet, fetch
/// that file's pre-PR raw content (`BitbucketClient::
/// fetch_file_content_at`, keyed by the PR's `dest_commit_hash`, looked
/// up under `old_path` when the file was renamed) and record its line
/// count directly onto the matching `DiffstatFile::pre_pr_lines` entry
/// inside `pr_details` -- `churn_stats::build_churn_file_rows` reads it
/// from there. A file with zero churn (binary, or a rename with no
/// content change) never needs a fetch at all: `churn_stats` gives it
/// `churn_pct = Some(0.0)` regardless of pre-PR size, so skipping the
/// request here is both an optimization and the source of that
/// zero-for-untrackable rule.
///
/// Because `DiffstatFile::pre_pr_lines` is itself part of the cached
/// per-file diffstat entries (`cache::cached_files`/`store_cache_files`),
/// a file whose pre-PR size was already fetched on a previous run is
/// never re-fetched: `fetch_diffstats`' cache hit already carries forward
/// whatever `pre_pr_lines` was last stored, and this pass only builds a
/// job for an entry still showing `None`.
///
/// Shares `pool` with `fetch_diffstats`/`fetch_line_stats` (see
/// `MAX_WORKERS`). Open PRs never run this pass (see
/// `scan::scan_open_repo`), since the High-Churn Files section only
/// covers merged+closed work.
pub(crate) fn fetch_churn_file_content(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    cache: &mut Cache,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    pool: &ThreadPool,
) -> Result<()> {
    struct Job {
        uuid: String,
        pr_id: u64,
        file_idx: usize,
        dest_commit_hash: String,
        fetch_path: String,
    }

    let mut jobs = Vec::new();
    for (uuid, per_repo) in pr_details.iter() {
        let Some(prs) = per_repo.get(repo) else {
            continue;
        };
        for pr in prs {
            for (idx, file) in pr.files.iter().enumerate() {
                if file.pre_pr_lines.is_some() {
                    continue;
                }
                if file.lines_added + file.lines_removed == 0 {
                    continue;
                }
                let fetch_path = file.old_path.clone().unwrap_or_else(|| file.path.clone());
                jobs.push(Job {
                    uuid: uuid.clone(),
                    pr_id: pr.id,
                    file_idx: idx,
                    dest_commit_hash: pr.dest_commit_hash.clone(),
                    fetch_path,
                });
            }
        }
    }

    if jobs.is_empty() {
        return Ok(());
    }
    let (tx, rx) = mpsc::channel();
    let total = jobs.len();

    for job in jobs {
        let client = client.clone();
        let workspace = workspace.to_string();
        let repo_s = repo.to_string();
        let tx = tx.clone();
        pool.execute(move || {
            let fetch_start = Instant::now();
            let result = client.fetch_file_content_at(
                &workspace,
                &repo_s,
                &job.dest_commit_hash,
                &job.fetch_path,
            );
            let elapsed = fetch_start.elapsed().as_secs_f64();
            let _ = tx.send((job, result, elapsed));
        });
    }
    drop(tx);

    let mut touched: HashSet<(String, u64)> = HashSet::new();
    let mut done_count = 0usize;
    for (job, result, elapsed) in rx {
        let content = result?;
        // A brand-new file (added in this PR) has no pre-PR version at
        // all -- Bitbucket 404s, `fetch_file_content_at` returns `None`,
        // and we record a pre-PR size of 0 lines; `churn_stats` turns
        // that into a flat 100% churn rather than a divide-by-zero.
        let line_count = content.map(|t| t.lines().count() as i64).unwrap_or(0);
        if let Some(prs) = pr_details.get_mut(&job.uuid).and_then(|m| m.get_mut(repo))
            && let Some(pr) = prs.iter_mut().find(|p| p.id == job.pr_id)
            && let Some(file) = pr.files.get_mut(job.file_idx)
        {
            file.pre_pr_lines = Some(line_count);
            touched.insert((job.uuid.clone(), job.pr_id));
        }
        done_count += 1;
        verbose(&format!(
            "  [{repo}] PR {} file content fetched in {elapsed:.2}s",
            job.pr_id
        ));
        progress(&format!(
            "  [{repo}] file contents fetched: {done_count}/{total}"
        ));
    }
    progress_done();

    for (uuid, pr_id) in touched {
        if let Some(prs) = pr_details.get(&uuid).and_then(|m| m.get(repo))
            && let Some(pr) = prs.iter().find(|p| p.id == pr_id)
        {
            let cache_key = format!("{workspace}/{repo}/{pr_id}");
            cache::store_cache_files(
                cache,
                cache_key,
                pr.files.clone(),
                pr.source_commit_hash.clone(),
                pr.dest_commit_hash.clone(),
            );
        }
    }
    Ok(())
}

/// Phase 9 (`WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 9): fetch one
/// PR's non-new changed files' pre-PR (`dest_commit_hash`) raw content,
/// building the `original_snapshots` map `weighted_loc::DiffAnalysisInput`
/// carries to resolve `needs_context` blocks and compute baseline
/// original-line counts (`weighted_loc::summary`'s `fold_baseline_counts`).
///
/// Mirrors `fetch_churn_file_content`'s fetch mechanics exactly (same
/// `fetch_file_content_at` call, same `old_path.unwrap_or(path)` rename
/// convention), but is scoped to **one already-fetched PR's diffstat
/// entries** rather than scanning every PR in `pr_details`, and returns
/// full text directly rather than writing a line count onto
/// `DiffstatFile::pre_pr_lines` -- Phase 9's scorer needs the actual
/// content, not just a count.
///
/// Per the approved Phase 9 fetch-scope decision, every non-new file is
/// fetched (not only `needs_context`-flagged ones), so the resulting
/// baseline original-line counts are as complete as the fetch allows,
/// not merely "just enough to resolve ambiguity". A brand-new file
/// (`status == "added"`) is skipped entirely -- its original content is 0
/// by construction, no fetch needed.
///
/// Called from `fetch_weighted_loc` below, once per PR, after that PR's
/// diff text is already in hand.
pub(crate) fn fetch_weighted_loc_snapshots(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    dest_commit_hash: &str,
    files: &[DiffstatFile],
    pool: &ThreadPool,
) -> Result<HashMap<String, Option<String>>> {
    let fetch_paths: Vec<String> = files
        .iter()
        .filter(|f| f.status != "added")
        .map(|f| f.old_path.clone().unwrap_or_else(|| f.path.clone()))
        .collect();

    let mut snapshots = HashMap::new();
    if fetch_paths.is_empty() {
        return Ok(snapshots);
    }

    let (tx, rx) = mpsc::channel();
    for fetch_path in fetch_paths {
        let client = client.clone();
        let workspace = workspace.to_string();
        let repo_s = repo.to_string();
        let commit = dest_commit_hash.to_string();
        let tx = tx.clone();
        pool.execute(move || {
            let result = client.fetch_file_content_at(&workspace, &repo_s, &commit, &fetch_path);
            let _ = tx.send((fetch_path, result));
        });
    }
    drop(tx);

    for (fetch_path, result) in rx {
        // `Ok(None)` (404) is anomalous here -- the filter above already
        // excludes brand-new files, so a genuine 404 on a declared
        // non-new file means the fetch didn't give us anything usable,
        // not that the file never existed. Recorded as a known-failed
        // fetch (`Some(None)`), same as any other failure -- never
        // silently coerced into "never asked" (see
        // `DiffAnalysisInput::original_snapshots`'s doc comment).
        let content = result?;
        snapshots.insert(fetch_path, content);
    }
    Ok(snapshots)
}

/// Phase 10: the real `--weighted-loc` orchestrator -- fetches each PR's
/// full diff (same endpoint as `fetch_line_stats`, its own cache entry),
/// then that PR's pre-PR file snapshots (`fetch_weighted_loc_snapshots`),
/// assembles a `DiffAnalysisInput`, and calls the pure `score_pr_diff`
/// scorer, folding the result into `results`/`pr_details` via
/// `apply_weighted_loc` -- mirrors `fetch_line_stats`'s cache-then-fetch
/// shape, with one extra per-PR step (the snapshot fetch) that
/// `fetch_line_stats` doesn't need.
///
/// Diff-text fetches run concurrently across all to-fetch PRs first (one
/// wave, like `fetch_line_stats`); each PR's snapshot fetch and scoring
/// then happens in a second, per-PR pass, since `fetch_weighted_loc_snapshots`
/// itself already parallelizes across that one PR's files on `pool`.
///
/// A PR whose diffstat entries aren't in `pr_details` yet (should not
/// happen in practice -- `fetch_diffstats` always runs first in both
/// `scan_repo` and `scan_open_repo`) is scored with an empty file list
/// rather than skipped outright: `score_pr_diff` still produces a valid
/// summary from `diff_text` alone, just with every file's original line
/// count unknown (`BaselineScope::files_with_unknown_original`) instead
/// of silently dropping the PR from weighted-loc output entirely.
///
/// A PR whose diff fails to parse or score (`WeightedLocError`), or
/// whose diff/snapshot *fetch* itself fails (network error, or Bitbucket
/// retry exhaustion -- `bitbucket::retry::MAX_RETRIES`), is logged and
/// left with `PrDetail::weighted_loc == None` -- never a silent
/// `Some(score: 0)` -- so this one PR's failure never aborts the whole
/// repo scan (and, critically for `dashboard::refresh`'s full-repo-set
/// scan, never aborts every other PR still waiting to be scored).
#[allow(clippy::too_many_arguments)]
pub(crate) fn fetch_weighted_loc(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    matched_prs: &[MatchedPr],
    exclude_matcher: &ExcludeMatcher,
    test_matcher: &ExcludeMatcher,
    comment_styles: &CommentStyleTable,
    config: &WeightedLocConfig,
    cache: &mut Cache,
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    pool: &ThreadPool,
) -> Result<()> {
    let mut to_fetch: Vec<MatchedPr> = Vec::new();
    for mp in matched_prs.iter().cloned() {
        let cache_key = format!("{workspace}/{repo}/{}", mp.meta.pr_id);
        if let Some(summary) = cache::cached_weighted_loc(
            cache,
            &cache_key,
            config.config_fingerprint,
            &mp.commits.source_commit_hash,
            &mp.commits.dest_commit_hash,
        ) && (!config.require_diff_fingerprint || summary.provenance.diff_fingerprint.is_some())
        {
            apply_weighted_loc(
                results,
                pr_details,
                &mp.meta.author_uuid,
                repo,
                mp.meta.pr_id,
                mp.meta.state,
                summary,
            );
        } else {
            to_fetch.push(mp);
        }
    }

    if to_fetch.is_empty() {
        return Ok(());
    }
    let (tx, rx) = mpsc::channel();
    let total = to_fetch.len();

    for mp in to_fetch {
        let client = client.clone();
        let workspace_s = workspace.to_string();
        let repo_s = repo.to_string();
        let tx = tx.clone();
        pool.execute(move || {
            let fetch_start = Instant::now();
            let result = client.fetch_pr_diff(&workspace_s, &repo_s, mp.meta.pr_id);
            let elapsed = fetch_start.elapsed().as_secs_f64();
            let _ = tx.send((mp, result, elapsed));
        });
    }
    drop(tx);

    let mut done_count = 0usize;
    for (mp, result, elapsed) in rx {
        let diff_text = match result {
            Ok(text) if PrState::missing_merged_diff(mp.meta.state.as_str(), &text) => {
                eprintln!(
                    "  [{repo}] PR {} weighted-loc unavailable: Bitbucket returned an empty merged PR diff",
                    mp.meta.pr_id
                );
                done_count += 1;
                progress(&format!(
                    "  [{repo}] weighted-loc scored: {done_count}/{total}"
                ));
                continue;
            }
            Ok(text) => text,
            Err(err) => {
                eprintln!(
                    "  [{repo}] PR {} weighted-loc diff fetch failed, skipping this PR: {err}",
                    mp.meta.pr_id
                );
                done_count += 1;
                progress(&format!(
                    "  [{repo}] weighted-loc scored: {done_count}/{total}"
                ));
                continue;
            }
        };
        verbose(&format!(
            "  [{repo}] PR {} weighted-loc diff fetched in {elapsed:.2}s",
            mp.meta.pr_id
        ));

        let files = pr_details
            .get(&mp.meta.author_uuid)
            .and_then(|m| m.get(repo))
            .and_then(|v| v.iter().find(|p| p.id == mp.meta.pr_id))
            .map(|p| p.files.clone())
            .unwrap_or_default();

        let snapshot_start = Instant::now();
        let original_snapshots = match fetch_weighted_loc_snapshots(
            client,
            workspace,
            repo,
            &mp.commits.dest_commit_hash,
            &files,
            pool,
        ) {
            Ok(snapshots) => snapshots,
            Err(err) => {
                eprintln!(
                    "  [{repo}] PR {} weighted-loc snapshot fetch failed, skipping this PR: {err}",
                    mp.meta.pr_id
                );
                done_count += 1;
                progress(&format!(
                    "  [{repo}] weighted-loc scored: {done_count}/{total}"
                ));
                continue;
            }
        };
        verbose(&format!(
            "  [{repo}] PR {} weighted-loc snapshots fetched in {:.2}s",
            mp.meta.pr_id,
            snapshot_start.elapsed().as_secs_f64()
        ));

        let input = DiffAnalysisInput {
            diff_text,
            source_commit_hash: mp.commits.source_commit_hash.clone(),
            dest_commit_hash: mp.commits.dest_commit_hash.clone(),
            comparison_mode: ComparisonMode::DirectDiff,
            original_snapshots,
            completeness: InputCompleteness::default(),
        };

        match score_pr_diff(
            &input,
            comment_styles,
            &config.complexity_styles,
            &config.tag_patterns,
            test_matcher,
            exclude_matcher,
            &config.weights,
        ) {
            Ok(summary) => {
                let cache_key = format!("{workspace}/{repo}/{}", mp.meta.pr_id);
                cache::store_cache_weighted_loc(
                    cache,
                    cache_key,
                    summary.clone(),
                    config.config_fingerprint,
                );
                apply_weighted_loc(
                    results,
                    pr_details,
                    &mp.meta.author_uuid,
                    repo,
                    mp.meta.pr_id,
                    mp.meta.state,
                    summary,
                );
            }
            Err(err) => {
                verbose(&format!(
                    "  [{repo}] PR {} weighted-loc scoring skipped: {err}",
                    mp.meta.pr_id
                ));
            }
        }

        done_count += 1;
        progress(&format!(
            "  [{repo}] weighted-loc scored: {done_count}/{total}"
        ));
    }
    progress_done();
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::bitbucket::BitbucketClient;
    use mockito::Server;

    fn file(path: &str, status: &str, old_path: Option<&str>) -> DiffstatFile {
        DiffstatFile {
            path: path.to_string(),
            status: status.to_string(),
            lines_added: 1,
            lines_removed: 1,
            old_path: old_path.map(str::to_string),
            pre_pr_lines: None,
        }
    }

    #[test]
    fn skips_added_files_and_fetches_the_rest_keyed_by_old_path() {
        let mut server = Server::new();
        let modified_mock = server
            .mock("GET", "/repositories/ws/repo/src/deadbeef/src/a.py")
            .with_status(200)
            .with_body("one\ntwo\n")
            .create();
        let renamed_mock = server
            .mock("GET", "/repositories/ws/repo/src/deadbeef/src/old_b.py")
            .with_status(200)
            .with_body("three\n")
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let files = vec![
            file("src/new.py", "added", None),
            file("src/a.py", "modified", None),
            file("src/b.py", "renamed", Some("src/old_b.py")),
        ];
        let pool = ThreadPool::new(2);
        let snapshots =
            fetch_weighted_loc_snapshots(&client, "ws", "repo", "deadbeef", &files, &pool).unwrap();

        modified_mock.assert();
        renamed_mock.assert();
        assert_eq!(snapshots.len(), 2);
        assert_eq!(
            snapshots.get("src/a.py"),
            Some(&Some("one\ntwo\n".to_string()))
        );
        assert_eq!(
            snapshots.get("src/old_b.py"),
            Some(&Some("three\n".to_string()))
        );
        assert!(!snapshots.contains_key("src/new.py"));
    }

    #[test]
    fn a_404_on_a_declared_non_new_file_is_recorded_as_a_known_failure() {
        let mut server = Server::new();
        server
            .mock("GET", "/repositories/ws/repo/src/deadbeef/src/gone.py")
            .with_status(404)
            .with_body(r#"{"error": {"message": "not found"}}"#)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let files = vec![file("src/gone.py", "modified", None)];
        let pool = ThreadPool::new(1);
        let snapshots =
            fetch_weighted_loc_snapshots(&client, "ws", "repo", "deadbeef", &files, &pool).unwrap();

        // Key present but value `None`: "attempted and failed", not "never
        // asked" -- see `DiffAnalysisInput::original_snapshots`'s doc.
        assert_eq!(snapshots.get("src/gone.py"), Some(&None));
    }

    #[test]
    fn no_non_new_files_short_circuits_without_any_request() {
        let server = Server::new();
        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let files = vec![file("src/new.py", "added", None)];
        let pool = ThreadPool::new(1);
        let snapshots =
            fetch_weighted_loc_snapshots(&client, "ws", "repo", "deadbeef", &files, &pool).unwrap();
        assert!(snapshots.is_empty());
    }

    fn matched_pr(pr_id: u64) -> crate::pr_state::MatchedPr {
        crate::pr_state::MatchedPr {
            meta: crate::pr_state::PrMeta {
                author_uuid: "{author}".to_string(),
                pr_id,
                title: format!("PR {pr_id}"),
                merged_on: "2024-01-01T00:00:00+00:00".to_string(),
                created_on: "2024-01-01T00:00:00+00:00".to_string(),
                state: crate::pr_state::PrState::Merged,
            },
            commits: crate::pr_state::CommitRefs {
                dest_commit_hash: "deadbeef".to_string(),
                source_commit_hash: "cafef00d".to_string(),
            },
        }
    }

    fn pr_detail(pr_id: u64, files: Vec<DiffstatFile>) -> PrDetail {
        PrDetail {
            id: pr_id,
            title: format!("PR {pr_id}"),
            merged_on: "2024-01-01T00:00:00+00:00".to_string(),
            created_on: "2024-01-01T00:00:00+00:00".to_string(),
            state: crate::pr_state::PrState::Merged,
            dest_commit_hash: "deadbeef".to_string(),
            source_commit_hash: "cafef00d".to_string(),
            url: String::new(),
            total: Default::default(),
            new: Default::default(),
            modified: Default::default(),
            test: Default::default(),
            production: Default::default(),
            files,
            line_stats: None,
            weighted_loc: None,
        }
    }

    /// Reproduces the real-world incident this test guards against: PR 1's
    /// diff fetch persistently fails (retries exhausted, surfaced here as a
    /// fast, non-retried 403 so the test doesn't actually sleep through
    /// `retry::MAX_RETRIES`' backoff) while PR 2 fetches and scores fine.
    /// Before this fix, `result?`/`fetch_weighted_loc_snapshots(..)?` would
    /// propagate PR 1's error straight out of `fetch_weighted_loc`, losing
    /// PR 2's otherwise-successful score too -- exactly the all-or-nothing
    /// failure `dashboard::refresh`'s full scan hit in practice.
    #[test]
    fn missing_diffs_do_not_lose_another_prs_score() {
        let mut server = Server::new();
        server
            .mock("GET", "/repositories/ws/repo/pullrequests/1/diff")
            .with_status(403)
            .with_body(r#"{"error": {"message": "forbidden"}}"#)
            .create();
        server
            .mock("GET", "/repositories/ws/repo/pullrequests/2/diff")
            .with_status(200)
            .with_header("content-type", "text/plain")
            .with_body(
                "diff --git a/src/a.py b/src/a.py\n--- a/src/a.py\n+++ b/src/a.py\n@@ -1,1 +1,2 @@\n one\n+two\n",
            )
            .create();
        server
            .mock("GET", "/repositories/ws/repo/src/deadbeef/src/a.py")
            .with_status(200)
            .with_header("content-type", "text/plain")
            .with_body("one\n")
            .create();
        let empty = server
            .mock("GET", "/repositories/ws/repo/pullrequests/3/diff")
            .with_status(200)
            .with_body("")
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let matched_prs = vec![matched_pr(1), matched_pr(2), matched_pr(3)];
        let files = vec![file("src/a.py", "modified", None)];
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.insert(
            "{author}".to_string(),
            HashMap::from([(
                "repo".to_string(),
                vec![
                    pr_detail(1, files.clone()),
                    pr_detail(2, files),
                    pr_detail(3, vec![]),
                ],
            )]),
        );
        let mut results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
        let mut cache = Cache::new();
        let exclude = ExcludeMatcher::new(&[]).unwrap();
        let config =
            WeightedLocConfig::new(true, crate::weighted_loc::EffortWeights::default()).unwrap();
        let pool = ThreadPool::new(2);

        fetch_weighted_loc(
            &client,
            "ws",
            "repo",
            &matched_prs,
            &exclude,
            &exclude,
            &CommentStyleTable::built_in(),
            &config,
            &mut cache,
            &mut results,
            &mut pr_details,
            &pool,
        )
        .expect("one PR's persistent fetch failure must not abort the whole batch");

        let details = &pr_details["{author}"]["repo"];
        let pr1 = details.iter().find(|p| p.id == 1).unwrap();
        let pr2 = details.iter().find(|p| p.id == 2).unwrap();
        let pr3 = details.iter().find(|p| p.id == 3).unwrap();
        assert!(
            pr1.weighted_loc.is_none(),
            "PR 1's persistent fetch failure must leave it unscored, not aborted-but-cached"
        );
        assert!(
            pr2.weighted_loc.is_some(),
            "PR 2 must still be scored despite PR 1's fetch failure"
        );
        empty.assert();
        assert!(pr3.weighted_loc.is_none());
        assert!(!cache.contains_key("ws/repo/3"));
        let row = crate::row_builders::weighted_loc_info_from_summary(pr3.weighted_loc.as_ref());
        assert_eq!(row.status, "unavailable");
        assert_eq!(row.points_added, None);
    }
}
