//! The two concurrent fetch phases run per repo: diffstats (always) and,
//! when `--line-stats` is set, full PR diffs for comment/source/blank
//! classification. Both follow the same shape: serve from cache where
//! possible, fetch the rest concurrently via a thread pool, apply results
//! as they arrive.
use crate::bitbucket::BitbucketClient;
use crate::cache::{self, Cache};
use crate::comments::{CommentStyleTable, parse_unified_diff_line_stats, summarize_line_stats};
use crate::filters::ExcludeMatcher;
use crate::pr_state::MatchedPr;
use crate::progress::{progress, progress_done, verbose};
use crate::stats::{PrDetail, RepoStats, apply_diffstat, apply_line_stats};
use crate::summarize::summarize_diffstat;
use anyhow::Result;
use std::collections::HashMap;
use std::sync::mpsc;
use std::time::Instant;
use threadpool::ThreadPool;

const MAX_WORKERS: usize = 8;

/// Diffstat fetches are independent HTTP calls, so run them concurrently.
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
) -> Result<()> {
    let mut to_fetch: Vec<MatchedPr> = Vec::new();
    for mp in matched_prs.iter().cloned() {
        let cache_key = format!("{workspace}/{repo}/{}", mp.pr_id);
        if let Some(files) = cache::cached_files(cache, &cache_key) {
            let summary = summarize_diffstat(&files, matcher, test_matcher);
            apply_diffstat(results, pr_details, workspace, repo, &mp, summary);
        } else {
            to_fetch.push(mp);
        }
    }

    if to_fetch.is_empty() {
        return Ok(());
    }
    let pool = ThreadPool::new(MAX_WORKERS.min(to_fetch.len().max(1)));
    let (tx, rx) = mpsc::channel();
    let total = to_fetch.len();

    for mp in to_fetch {
        let client = client.clone();
        let workspace = workspace.to_string();
        let repo_s = repo.to_string();
        let tx = tx.clone();
        pool.execute(move || {
            let fetch_start = Instant::now();
            let result = client.fetch_diffstat_entries(&workspace, &repo_s, mp.pr_id);
            let elapsed = fetch_start.elapsed().as_secs_f64();
            let _ = tx.send((mp, result, elapsed));
        });
    }
    drop(tx);

    let mut done_count = 0usize;
    for (mp, result, elapsed) in rx {
        let files = result?;
        let cache_key = format!("{workspace}/{repo}/{}", mp.pr_id);
        cache::store_cache_files(cache, cache_key, files.clone());
        let summary = summarize_diffstat(&files, matcher, test_matcher);
        apply_diffstat(results, pr_details, workspace, repo, &mp, summary);
        done_count += 1;
        verbose(&format!(
            "  [{repo}] PR {} diffstat fetched in {elapsed:.2}s",
            mp.pr_id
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
/// run when --line-stats is requested.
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
) -> Result<()> {
    let mut to_fetch: Vec<MatchedPr> = Vec::new();
    for mp in matched_prs.iter().cloned() {
        let cache_key = format!("{workspace}/{repo}/{}", mp.pr_id);
        if let Some(files) = cache::cached_line_stats(cache, &cache_key) {
            let summary = summarize_line_stats(&files, matcher);
            apply_line_stats(
                results,
                pr_details,
                &mp.author_uuid,
                repo,
                mp.pr_id,
                mp.state,
                summary,
            );
        } else {
            to_fetch.push(mp);
        }
    }

    if to_fetch.is_empty() {
        return Ok(());
    }
    let pool = ThreadPool::new(MAX_WORKERS.min(to_fetch.len().max(1)));
    let (tx, rx) = mpsc::channel();
    let total = to_fetch.len();

    for mp in to_fetch {
        let client = client.clone();
        let workspace = workspace.to_string();
        let repo_s = repo.to_string();
        let tx = tx.clone();
        pool.execute(move || {
            let fetch_start = Instant::now();
            let result = client.fetch_pr_diff(&workspace, &repo_s, mp.pr_id);
            let elapsed = fetch_start.elapsed().as_secs_f64();
            let _ = tx.send((mp, result, elapsed));
        });
    }
    drop(tx);

    let mut done_count = 0usize;
    for (mp, result, elapsed) in rx {
        let text = result?;
        let files = parse_unified_diff_line_stats(&text, styles);
        let cache_key = format!("{workspace}/{repo}/{}", mp.pr_id);
        cache::store_cache_line_stats(cache, cache_key, files.clone());
        let summary = summarize_line_stats(&files, matcher);
        apply_line_stats(
            results,
            pr_details,
            &mp.author_uuid,
            repo,
            mp.pr_id,
            mp.state,
            summary,
        );
        done_count += 1;
        verbose(&format!(
            "  [{repo}] PR {} diff fetched in {elapsed:.2}s",
            mp.pr_id
        ));
        progress(&format!("  [{repo}] diffs fetched: {done_count}/{total}"));
    }
    progress_done();
    Ok(())
}
