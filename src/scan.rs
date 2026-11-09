//! Scan one repo's merged+closed pull requests for the tracked users: list
//! PRs (optionally server-side author-filtered), match them against
//! tracked UUIDs within the since/until window, then fetch diffstats (and
//! optionally full diffs for --line-stats) for every match.
use crate::bitbucket::{BitbucketClient, PAGELEN};
use crate::cache::Cache;
use crate::comments::CommentStyleTable;
use crate::dateutil::{parse_bb_ts, within_window};
use crate::fetch::{fetch_churn_file_content, fetch_diffstats, fetch_line_stats, fetch_weighted_loc};
use crate::filters::ExcludeMatcher;
use crate::pr_state::{MatchedPr, PrState};
use crate::progress::{format_duration, progress, progress_done, status};
use crate::stats::{PrDetail, RepoStats};
use crate::weighted_loc::WeightedLocConfig;
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use threadpool::ThreadPool;

/// Scan every configured repo, flushing `cache` (via `flush_cache`)
/// immediately after each repo -- success or failure -- instead of only
/// once at the very end. This way a crash partway through a multi-repo
/// scan (network error, a repo that fails outright) never discards
/// completed repos' (or a failed repo's already-fetched PRs') diffstats,
/// which were already paid for with real API calls; the next run picks up
/// exactly where this one left off, cache-hit by cache-hit.
///
/// `pool` is one diffstat/diff-fetch worker pool (`fetch::MAX_WORKERS`)
/// shared across every repo this call scans -- including repos scanned
/// concurrently -- so total in-flight Bitbucket HTTP requests stay bounded
/// regardless of `repo_concurrency` (ROADMAP.md §4.2's "global shared
/// pool" answer to its own open question). `repo_concurrency` (normally
/// `--repo-concurrency`, default 1) is how many repos run at once; see
/// `run_repo_scans` for exactly what changes once it's above 1.
#[allow(clippy::too_many_arguments)]
pub(crate) fn scan_all_repos(
    client: &BitbucketClient,
    workspace: &str,
    repos: &[String],
    tracked_uuids: &[String],
    uuid_to_name: &mut HashMap<String, String>,
    raw_uuid_idents: &mut HashSet<String>,
    since: Option<DateTime<Utc>>,
    until: Option<DateTime<Utc>>,
    matcher: &ExcludeMatcher,
    test_matcher: &ExcludeMatcher,
    dest_branch_matcher: Option<&ExcludeMatcher>,
    styles: &CommentStyleTable,
    cache: &mut Cache,
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    line_stats: bool,
    file_churn: bool,
    weighted_loc: &WeightedLocConfig,
    pool: &ThreadPool,
    repo_concurrency: usize,
    flush_cache: impl FnMut(&Cache) -> Result<()>,
) -> Result<()> {
    run_repo_scans(
        scan_repo,
        client,
        workspace,
        repos,
        tracked_uuids,
        uuid_to_name,
        raw_uuid_idents,
        since,
        until,
        matcher,
        test_matcher,
        dest_branch_matcher,
        styles,
        cache,
        results,
        pr_details,
        line_stats,
        file_churn,
        weighted_loc,
        pool,
        repo_concurrency,
        flush_cache,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn scan_repo(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    tracked_uuids: &[String],
    uuid_to_name: &mut HashMap<String, String>,
    raw_uuid_idents: &mut HashSet<String>,
    since: Option<DateTime<Utc>>,
    until: Option<DateTime<Utc>>,
    matcher: &ExcludeMatcher,
    test_matcher: &ExcludeMatcher,
    dest_branch_matcher: Option<&ExcludeMatcher>,
    styles: &CommentStyleTable,
    cache: &mut Cache,
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    line_stats: bool,
    file_churn: bool,
    weighted_loc: &WeightedLocConfig,
    pool: &ThreadPool,
) -> Result<()> {
    let repo_start = Instant::now();
    status(&format!("Scanning repo {workspace}/{repo} ..."));

    let matched_prs = match_prs_in_repo(
        client,
        workspace,
        repo,
        tracked_uuids,
        uuid_to_name,
        raw_uuid_idents,
        since,
        until,
        dest_branch_matcher,
    )?;

    progress_done();
    status(&format!(
        "  [{repo}] {} matching PR(s) (merged + closed), fetching diffstats...",
        matched_prs.len()
    ));

    fetch_diffstats(
        client,
        workspace,
        repo,
        &matched_prs,
        matcher,
        test_matcher,
        cache,
        results,
        pr_details,
        pool,
    )?;

    if line_stats {
        fetch_line_stats(
            client,
            workspace,
            repo,
            &matched_prs,
            matcher,
            styles,
            cache,
            results,
            pr_details,
            pool,
        )?;
    }

    if file_churn {
        fetch_churn_file_content(client, workspace, repo, cache, pr_details, pool)?;
    }

    if weighted_loc.enabled {
        fetch_weighted_loc(
            client,
            workspace,
            repo,
            &matched_prs,
            matcher,
            test_matcher,
            styles,
            weighted_loc,
            cache,
            results,
            pr_details,
            pool,
        )?;
    }

    status(&format!(
        "  [{repo}] done in {}",
        format_duration(repo_start.elapsed().as_secs_f64())
    ));
    Ok(())
}

/// Matches `scan_repo`'s and `scan_open_repo`'s identical parameter list,
/// so `run_repo_scans` can dispatch to either as a plain function pointer
/// instead of duplicating its chunking/merge logic for each.
type ScanRepoFn = fn(
    &BitbucketClient,
    &str,
    &str,
    &[String],
    &mut HashMap<String, String>,
    &mut HashSet<String>,
    Option<DateTime<Utc>>,
    Option<DateTime<Utc>>,
    &ExcludeMatcher,
    &ExcludeMatcher,
    Option<&ExcludeMatcher>,
    &CommentStyleTable,
    &mut Cache,
    &mut HashMap<String, HashMap<String, RepoStats>>,
    &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    bool,
    bool,
    &WeightedLocConfig,
    &ThreadPool,
) -> Result<()>;

/// One repo's worth of thread-local state handed back after a concurrent
/// scan, ready to be merged into the caller's real maps. See
/// `run_repo_scans`'s "concurrent path" for why each thread works on its
/// own clone rather than a shared `&mut`/`Mutex`.
struct RepoScanOutcome {
    cache: Cache,
    names: HashMap<String, String>,
    raw: HashSet<String>,
    results: HashMap<String, HashMap<String, RepoStats>>,
    pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>>,
    result: Result<()>,
}

/// Shared implementation behind `scan_all_repos` and `scan_all_open_repos`
/// (`scan_one` is `scan_repo`/`scan_open_repo` respectively): scans
/// `repos` in batches of `repo_concurrency.max(1)`, flushing `cache` after
/// every repo -- success or failure -- same as the old fully-serial loop.
///
/// `repo_concurrency <= 1` (the `--repo-concurrency` default) takes a
/// fast path that is *exactly* the original serial loop: each repo scans
/// directly against the real `uuid_to_name`/`raw_uuid_idents`/`cache`/
/// `results`/`pr_details`, so default behavior (including "stop at the
/// first repo that errors") is unchanged byte-for-byte.
///
/// Above that, repos within one batch run on their own scoped thread
/// against a private clone of the shared state (see `RepoScanOutcome`),
/// then get merged back in `repos`' original order once the whole batch
/// finishes:
/// - `cache` entries are namespaced `workspace/repo/pr_id`
///   (`cache.rs`), so two repos' entries never collide -- each thread
///   only needs (and is handed) its own repo's slice, and merging it back
///   is a plain `extend`.
/// - `results`/`pr_details` are keyed `uuid -> repo -> ..`; repos in a
///   batch are distinct so the only overlap is the outer `uuid` map when
///   two repos share a contributor, which a plain inner-map `extend` after
///   the batch joins handles with no lost updates.
/// - `uuid_to_name`/`raw_uuid_idents` can genuinely be touched by two
///   repos in the same batch for the same contributor (e.g. the uuid's
///   display-name backfill); each thread gets a clone taken before the
///   batch starts, and only the entries it actually changed are folded
///   back (see `merge_user_resolution`), so two repos resolving the same
///   uuid the same way is a harmless no-op race rather than a data race.
///
/// One real behavior change above `repo_concurrency == 1`: every repo in
/// a batch has already run by the time an error is noticed (there is no
/// "stop before starting the next repo" once a batch is in flight), so an
/// error is only guaranteed to stop the *next* batch from starting, not
/// mid-batch. Every repo up to and including the failing one still gets
/// its cache flushed.
#[allow(clippy::too_many_arguments)]
fn run_repo_scans(
    scan_one: ScanRepoFn,
    client: &BitbucketClient,
    workspace: &str,
    repos: &[String],
    tracked_uuids: &[String],
    uuid_to_name: &mut HashMap<String, String>,
    raw_uuid_idents: &mut HashSet<String>,
    since: Option<DateTime<Utc>>,
    until: Option<DateTime<Utc>>,
    matcher: &ExcludeMatcher,
    test_matcher: &ExcludeMatcher,
    dest_branch_matcher: Option<&ExcludeMatcher>,
    styles: &CommentStyleTable,
    cache: &mut Cache,
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    line_stats: bool,
    file_churn: bool,
    weighted_loc: &WeightedLocConfig,
    pool: &ThreadPool,
    repo_concurrency: usize,
    mut flush_cache: impl FnMut(&Cache) -> Result<()>,
) -> Result<()> {
    let chunk_size = repo_concurrency.max(1);

    for chunk in repos.chunks(chunk_size) {
        if chunk.len() == 1 {
            let repo = &chunk[0];
            let scan_result = scan_one(
                client,
                workspace,
                repo,
                tracked_uuids,
                uuid_to_name,
                raw_uuid_idents,
                since,
                until,
                matcher,
                test_matcher,
                dest_branch_matcher,
                styles,
                cache,
                results,
                pr_details,
                line_stats,
                file_churn,
                weighted_loc,
                pool,
            );
            flush_cache(cache)?;
            scan_result?;
            continue;
        }

        let before_names = uuid_to_name.clone();
        let before_raw = raw_uuid_idents.clone();

        let outcomes: Vec<RepoScanOutcome> = std::thread::scope(|scope| {
            let handles: Vec<_> = chunk
                .iter()
                .map(|repo| {
                    let repo_prefix = format!("{workspace}/{repo}/");
                    let mut local_cache: Cache = cache
                        .iter()
                        .filter(|(k, _)| k.starts_with(&repo_prefix))
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect();
                    let mut local_names = before_names.clone();
                    let mut local_raw = before_raw.clone();
                    scope.spawn(move || {
                        let mut local_results = HashMap::new();
                        let mut local_pr_details = HashMap::new();
                        let result = scan_one(
                            client,
                            workspace,
                            repo,
                            tracked_uuids,
                            &mut local_names,
                            &mut local_raw,
                            since,
                            until,
                            matcher,
                            test_matcher,
                            dest_branch_matcher,
                            styles,
                            &mut local_cache,
                            &mut local_results,
                            &mut local_pr_details,
                            line_stats,
                            file_churn,
                            weighted_loc,
                            pool,
                        );
                        RepoScanOutcome {
                            cache: local_cache,
                            names: local_names,
                            raw: local_raw,
                            results: local_results,
                            pr_details: local_pr_details,
                            result,
                        }
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
                .collect()
        });

        let mut first_err = None;
        for outcome in outcomes {
            cache.extend(outcome.cache);
            merge_user_resolution(
                &before_names,
                &before_raw,
                outcome.names,
                outcome.raw,
                uuid_to_name,
                raw_uuid_idents,
            );
            for (uuid, repo_map) in outcome.results {
                results.entry(uuid).or_default().extend(repo_map);
            }
            for (uuid, repo_map) in outcome.pr_details {
                pr_details.entry(uuid).or_default().extend(repo_map);
            }
            flush_cache(cache)?;
            if first_err.is_none() {
                first_err = outcome.result.err();
            }
        }
        if let Some(err) = first_err {
            return Err(err);
        }
    }
    Ok(())
}

/// Fold one thread's `uuid_to_name`/`raw_uuid_idents` clone back into the
/// shared maps, applying only what that thread actually changed relative
/// to the `before_*` snapshot every thread in the batch started from --
/// see `run_repo_scans`'s doc comment for why this (rather than a `Mutex`)
/// is safe here.
fn merge_user_resolution(
    before_names: &HashMap<String, String>,
    before_raw: &HashSet<String>,
    local_names: HashMap<String, String>,
    local_raw: HashSet<String>,
    uuid_to_name: &mut HashMap<String, String>,
    raw_uuid_idents: &mut HashSet<String>,
) {
    for uuid in before_raw {
        if local_raw.contains(uuid) {
            continue;
        }
        // This thread resolved `uuid`'s display name -- `local_names`
        // holds the value it resolved to.
        raw_uuid_idents.remove(uuid);
        if let Some(name) = local_names.get(uuid)
            && before_names.get(uuid) != Some(name)
        {
            uuid_to_name.insert(uuid.clone(), name.clone());
        }
    }
}

/// List a repo's merged+closed PRs (narrowed server-side to the tracked
/// authors wherever the instance accepts a BBQL `q` filter) and match them
/// against tracked UUIDs within the since/until window.
fn match_prs_in_repo(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    tracked_uuids: &[String],
    uuid_to_name: &mut HashMap<String, String>,
    raw_uuid_idents: &mut HashSet<String>,
    since: Option<DateTime<Utc>>,
    until: Option<DateTime<Utc>>,
    dest_branch_matcher: Option<&ExcludeMatcher>,
) -> Result<Vec<MatchedPr>> {
    let url = format!(
        "{}/repositories/{workspace}/{repo}/pullrequests",
        client.base_url()
    );

    // Bitbucket Cloud's pullrequests endpoint accepts a repeated `state`
    // parameter to match more than one state in a single call (see "List
    // pull requests" in the API docs), so merged and closed PRs come back
    // interleaved and sorted together by -updated_on in one pass.
    let mut params: Vec<(&str, String)> = vec![
        ("state", "MERGED".to_string()),
        ("state", "DECLINED".to_string()),
        ("pagelen", PAGELEN.to_string()),
        ("sort", "-updated_on".to_string()),
    ];

    // Narrow the PR listing itself to our tracked authors wherever the
    // instance accepts a BBQL `q` filter, instead of scanning every merged
    // PR and discarding most of them client-side.
    if client.supports_author_query(workspace, repo, tracked_uuids)? {
        let author_q = tracked_uuids
            .iter()
            .map(|u| format!("author.uuid=\"{u}\""))
            .collect::<Vec<_>>()
            .join(" OR ");
        params.push(("q", author_q));
        status(&format!("  [{repo}] using server-side author filter"));
    } else {
        status(&format!(
            "  [{repo}] author filter not supported here; scanning all merged PRs"
        ));
    }

    let mut matched_prs: Vec<MatchedPr> = Vec::new();
    let matched_count = std::cell::Cell::new(0usize);

    client.paginate_stream(
        &url,
        &params,
        |pr_fetched, total| {
            let total_str = total
                .map(|t| t.to_string())
                .unwrap_or_else(|| "?".to_string());
            progress(&format!(
                "  [{repo}] PRs scanned: {pr_fetched}/{total_str} | matched: {}",
                matched_count.get()
            ));
        },
        |pr| {
            // `state=MERGED` and `state=DECLINED` are already sent as
            // server-side filters above, so Bitbucket only returns PRs in
            // those two states. Map to our PrState; anything else (OPEN,
            // SUPERSEDED, or a future state) is skipped defensively.
            let state = match pr.get("state").and_then(|v| v.as_str()) {
                Some("MERGED") => PrState::Merged,
                Some("DECLINED") => PrState::Closed,
                _ => return true,
            };

            // Bitbucket Cloud's PR objects already include the destination
            // branch in the same response used for state/author/etc, so
            // `--dest-branch` costs no extra API call — just one more
            // field read and filter condition here.
            if let Some(dest_matcher) = dest_branch_matcher {
                let dest_branch = pr
                    .get("destination")
                    .and_then(|d| d.get("branch"))
                    .and_then(|b| b.get("name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if !dest_matcher.matches_branch(dest_branch) {
                    return true;
                }
            }

            let author = pr.get("author").cloned().unwrap_or(Value::Null);
            let author_uuid = match author.get("uuid").and_then(|v| v.as_str()) {
                Some(u) => u.to_string(),
                None => return true,
            };
            if !uuid_to_name.contains_key(&author_uuid) {
                return true;
            }

            // Fill in the real display_name the first time we see this
            // author, for users whose config entry was a bare UUID.
            if raw_uuid_idents.contains(&author_uuid)
                && let Some(real_name) = author.get("display_name").and_then(|v| v.as_str())
            {
                uuid_to_name.insert(author_uuid.clone(), real_name.to_string());
                raw_uuid_idents.remove(&author_uuid);
            }

            let merge_ts = pr
                .get("updated_on")
                .and_then(|v| v.as_str())
                .map(str::to_string);
            if let Some(ts) = &merge_ts {
                match within_window(ts, since, until) {
                    Ok(true) => {}
                    Ok(false) => {
                        // results are sorted by -updated_on, so once we're
                        // older than `since` for this repo we can stop
                        // early.
                        if let Some(since) = since
                            && let Ok(parsed) = parse_bb_ts(ts)
                            && parsed < since
                        {
                            return false;
                        }
                        return true;
                    }
                    Err(_) => return true,
                }
            }

            matched_count.set(matched_count.get() + 1);
            progress(&format!(
                "  [{repo}] PRs scanned: .. | matched: {}",
                matched_count.get()
            ));

            let pr_id = pr.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
            let title = pr
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let created_on = pr
                .get("created_on")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let dest_commit_hash = pr
                .get("destination")
                .and_then(|d| d.get("commit"))
                .and_then(|c| c.get("hash"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let source_commit_hash = pr
                .get("source")
                .and_then(|s| s.get("commit"))
                .and_then(|c| c.get("hash"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            matched_prs.push(MatchedPr {
                author_uuid,
                pr_id,
                title,
                merged_on: merge_ts.unwrap_or_default(),
                created_on,
                state,
                dest_commit_hash,
                source_commit_hash,
            });
            true
        },
    )?;

    Ok(matched_prs)
}

/// Same shape as `scan_all_repos`, but for the separate, optional
/// "Open/WIP PRs" table (on by default; disabled with `--no-open-prs`):
/// scans every configured repo's still-OPEN pull requests (never
/// merged/closed ones -- that's `scan_all_repos`'s job) into their own
/// `results`/`pr_details` maps, keeping the two scans' data completely
/// separate so the main Report table and Delivered/Module summaries are
/// unaffected either way. Shares `fetch_diffstats`/`fetch_line_stats`
/// (and their cache) with the merged/closed scan, since a PR's cache key
/// is just `{workspace}/{repo}/{pr_id}` regardless of state.
#[allow(clippy::too_many_arguments)]
pub(crate) fn scan_all_open_repos(
    client: &BitbucketClient,
    workspace: &str,
    repos: &[String],
    tracked_uuids: &[String],
    uuid_to_name: &mut HashMap<String, String>,
    raw_uuid_idents: &mut HashSet<String>,
    since: Option<DateTime<Utc>>,
    until: Option<DateTime<Utc>>,
    matcher: &ExcludeMatcher,
    test_matcher: &ExcludeMatcher,
    dest_branch_matcher: Option<&ExcludeMatcher>,
    styles: &CommentStyleTable,
    cache: &mut Cache,
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    line_stats: bool,
    pool: &ThreadPool,
    repo_concurrency: usize,
    flush_cache: impl FnMut(&Cache) -> Result<()>,
) -> Result<()> {
    // Weighted-loc is a merged+closed-PR-only feature for now, same as
    // High-Churn Files below (see `WeightedLocConfig::disabled`'s doc
    // comment): the separate Open/WIP PRs scan never runs
    // `fetch_weighted_loc` regardless of `--weighted-loc`.
    let weighted_loc = WeightedLocConfig::disabled();
    run_repo_scans(
        scan_open_repo,
        client,
        workspace,
        repos,
        tracked_uuids,
        uuid_to_name,
        raw_uuid_idents,
        since,
        until,
        matcher,
        test_matcher,
        dest_branch_matcher,
        styles,
        cache,
        results,
        pr_details,
        line_stats,
        // High-Churn Files is a merged+closed-PR-only feature (see
        // `fetch::fetch_churn_file_content`'s doc comment); the separate
        // Open/WIP PRs scan never runs that pass, so this is always
        // `false` here regardless of `--file-churn`.
        false,
        &weighted_loc,
        pool,
        repo_concurrency,
        flush_cache,
    )
}

/// Same shape as `scan_repo`, but for the Open/WIP PRs pass -- never runs
/// the High-Churn Files fetch nor the weighted-loc scoring pass (see
/// `scan_all_open_repos`'s call above), so the trailing `bool` and
/// `&WeightedLocConfig` (required to match `ScanRepoFn`'s signature) are
/// always `false`/disabled and intentionally unused here.
#[allow(clippy::too_many_arguments)]
fn scan_open_repo(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    tracked_uuids: &[String],
    uuid_to_name: &mut HashMap<String, String>,
    raw_uuid_idents: &mut HashSet<String>,
    since: Option<DateTime<Utc>>,
    until: Option<DateTime<Utc>>,
    matcher: &ExcludeMatcher,
    test_matcher: &ExcludeMatcher,
    dest_branch_matcher: Option<&ExcludeMatcher>,
    styles: &CommentStyleTable,
    cache: &mut Cache,
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    line_stats: bool,
    _file_churn: bool,
    _weighted_loc: &WeightedLocConfig,
    pool: &ThreadPool,
) -> Result<()> {
    let repo_start = Instant::now();
    status(&format!("Scanning repo {workspace}/{repo} for open PRs..."));

    let matched_prs = match_open_prs_in_repo(
        client,
        workspace,
        repo,
        tracked_uuids,
        uuid_to_name,
        raw_uuid_idents,
        since,
        until,
        dest_branch_matcher,
    )?;

    progress_done();
    status(&format!(
        "  [{repo}] {} matching open PR(s), fetching diffstats...",
        matched_prs.len()
    ));

    fetch_diffstats(
        client,
        workspace,
        repo,
        &matched_prs,
        matcher,
        test_matcher,
        cache,
        results,
        pr_details,
        pool,
    )?;

    if line_stats {
        fetch_line_stats(
            client,
            workspace,
            repo,
            &matched_prs,
            matcher,
            styles,
            cache,
            results,
            pr_details,
            pool,
        )?;
    }

    status(&format!(
        "  [{repo}] open-PR scan done in {}",
        format_duration(repo_start.elapsed().as_secs_f64())
    ));
    Ok(())
}

/// Same as `match_prs_in_repo`, but lists only still-OPEN pull requests
/// (`state=OPEN`) instead of `MERGED`/`DECLINED`. `since`/`until` still
/// apply, matched against the PR's `updated_on` (an open PR has no
/// `merged_on`, so this is the closest equivalent Bitbucket exposes), and
/// the early-stop-once-older-than-`since` optimization still holds since
/// the listing is still sorted by `-updated_on`.
///
/// Draft pull requests are included here with no special-casing: Bitbucket
/// reports a draft PR's `state` as `OPEN` too (`draft` is a separate
/// boolean this tool doesn't read), so filtering on `state=OPEN` alone
/// already counts them into the "Open/WIP PRs" table/dashboard board —
/// see `DASHBOARD_DESIGN.md` §10's "Draft PRs" note.
fn match_open_prs_in_repo(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    tracked_uuids: &[String],
    uuid_to_name: &mut HashMap<String, String>,
    raw_uuid_idents: &mut HashSet<String>,
    since: Option<DateTime<Utc>>,
    until: Option<DateTime<Utc>>,
    dest_branch_matcher: Option<&ExcludeMatcher>,
) -> Result<Vec<MatchedPr>> {
    let url = format!(
        "{}/repositories/{workspace}/{repo}/pullrequests",
        client.base_url()
    );

    let mut params: Vec<(&str, String)> = vec![
        ("state", "OPEN".to_string()),
        ("pagelen", PAGELEN.to_string()),
        ("sort", "-updated_on".to_string()),
    ];

    if client.supports_author_query(workspace, repo, tracked_uuids)? {
        let author_q = tracked_uuids
            .iter()
            .map(|u| format!("author.uuid=\"{u}\""))
            .collect::<Vec<_>>()
            .join(" OR ");
        params.push(("q", author_q));
        status(&format!(
            "  [{repo}] using server-side author filter (open PRs)"
        ));
    } else {
        status(&format!(
            "  [{repo}] author filter not supported here; scanning all open PRs"
        ));
    }

    let mut matched_prs: Vec<MatchedPr> = Vec::new();
    let matched_count = std::cell::Cell::new(0usize);

    client.paginate_stream(
        &url,
        &params,
        |pr_fetched, total| {
            let total_str = total
                .map(|t| t.to_string())
                .unwrap_or_else(|| "?".to_string());
            progress(&format!(
                "  [{repo}] open PRs scanned: {pr_fetched}/{total_str} | matched: {}",
                matched_count.get()
            ));
        },
        |pr| {
            // `state=OPEN` is already sent as a server-side filter above,
            // so Bitbucket only returns open PRs; anything else is
            // skipped defensively.
            if pr.get("state").and_then(|v| v.as_str()) != Some("OPEN") {
                return true;
            }

            if let Some(dest_matcher) = dest_branch_matcher {
                let dest_branch = pr
                    .get("destination")
                    .and_then(|d| d.get("branch"))
                    .and_then(|b| b.get("name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if !dest_matcher.matches_branch(dest_branch) {
                    return true;
                }
            }

            let author = pr.get("author").cloned().unwrap_or(Value::Null);
            let author_uuid = match author.get("uuid").and_then(|v| v.as_str()) {
                Some(u) => u.to_string(),
                None => return true,
            };
            if !uuid_to_name.contains_key(&author_uuid) {
                return true;
            }

            if raw_uuid_idents.contains(&author_uuid)
                && let Some(real_name) = author.get("display_name").and_then(|v| v.as_str())
            {
                uuid_to_name.insert(author_uuid.clone(), real_name.to_string());
                raw_uuid_idents.remove(&author_uuid);
            }

            let updated_ts = pr
                .get("updated_on")
                .and_then(|v| v.as_str())
                .map(str::to_string);
            if let Some(ts) = &updated_ts {
                match within_window(ts, since, until) {
                    Ok(true) => {}
                    Ok(false) => {
                        if let Some(since) = since
                            && let Ok(parsed) = parse_bb_ts(ts)
                            && parsed < since
                        {
                            return false;
                        }
                        return true;
                    }
                    Err(_) => return true,
                }
            }

            matched_count.set(matched_count.get() + 1);
            progress(&format!(
                "  [{repo}] open PRs scanned: .. | matched: {}",
                matched_count.get()
            ));

            let pr_id = pr.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
            let title = pr
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let created_on = pr
                .get("created_on")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let dest_commit_hash = pr
                .get("destination")
                .and_then(|d| d.get("commit"))
                .and_then(|c| c.get("hash"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let source_commit_hash = pr
                .get("source")
                .and_then(|s| s.get("commit"))
                .and_then(|c| c.get("hash"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            matched_prs.push(MatchedPr {
                author_uuid,
                pr_id,
                title,
                merged_on: updated_ts.unwrap_or_default(),
                created_on,
                state: PrState::Open,
                dest_commit_hash,
                source_commit_hash,
            });
            true
        },
    )?;

    Ok(matched_prs)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::comments::CommentStyleTable;
    use mockito::Server;

    #[test]
    fn dest_branch_filter_keeps_only_matching_destination() {
        let mut server = Server::new();
        let _probe = server
            .mock("GET", "/repositories/ws/repo/pullrequests")
            .match_query(mockito::Matcher::UrlEncoded(
                "q".into(),
                "author.uuid=\"{alice}\"".into(),
            ))
            .with_status(400)
            .with_body("BBQL not supported")
            .create();
        let _list = server
            .mock("GET", "/repositories/ws/repo/pullrequests")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"id": 1, "state": "MERGED", "updated_on": "2026-01-01T00:00:00Z",
                     "author": {"uuid": "{alice}", "display_name": "Alice"},
                     "destination": {"branch": {"name": "main"}}},
                    {"id": 2, "state": "MERGED", "updated_on": "2026-01-02T00:00:00Z",
                     "author": {"uuid": "{alice}", "display_name": "Alice"},
                     "destination": {"branch": {"name": "feature/x"}}},
                    {"id": 3, "state": "MERGED", "updated_on": "2026-01-03T00:00:00Z",
                     "author": {"uuid": "{alice}", "display_name": "Alice"},
                     "destination": {"branch": {"name": "release/2026.1"}}}
                ]}"#,
            )
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("{alice}".to_string(), "Alice".to_string());
        let mut raw_uuid_idents = HashSet::new();

        let dest_matcher =
            ExcludeMatcher::new(&["main".to_string(), "release/*".to_string()]).unwrap();

        let matched = match_prs_in_repo(
            &client,
            "ws",
            "repo",
            &["{alice}".to_string()],
            &mut uuid_to_name,
            &mut raw_uuid_idents,
            None,
            None,
            Some(&dest_matcher),
        )
        .unwrap();

        let ids: Vec<u64> = matched.iter().map(|m| m.pr_id).collect();
        assert_eq!(ids, vec![1, 3], "only PRs into main/release/* should match");
    }

    #[test]
    fn no_dest_branch_filter_matches_every_destination() {
        let mut server = Server::new();
        let _probe = server
            .mock("GET", "/repositories/ws/repo/pullrequests")
            .match_query(mockito::Matcher::UrlEncoded(
                "q".into(),
                "author.uuid=\"{alice}\"".into(),
            ))
            .with_status(400)
            .with_body("BBQL not supported")
            .create();
        let _list = server
            .mock("GET", "/repositories/ws/repo/pullrequests")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"id": 1, "state": "MERGED", "updated_on": "2026-01-01T00:00:00Z",
                     "author": {"uuid": "{alice}", "display_name": "Alice"},
                     "destination": {"branch": {"name": "main"}}},
                    {"id": 2, "state": "MERGED", "updated_on": "2026-01-02T00:00:00Z",
                     "author": {"uuid": "{alice}", "display_name": "Alice"},
                     "destination": {"branch": {"name": "feature/x"}}}
                ]}"#,
            )
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("{alice}".to_string(), "Alice".to_string());
        let mut raw_uuid_idents = HashSet::new();

        let matched = match_prs_in_repo(
            &client,
            "ws",
            "repo",
            &["{alice}".to_string()],
            &mut uuid_to_name,
            &mut raw_uuid_idents,
            None,
            None,
            None,
        )
        .unwrap();

        let ids: Vec<u64> = matched.iter().map(|m| m.pr_id).collect();
        assert_eq!(ids, vec![1, 2]);
    }

    /// Regression test for the retry/resume fix: if a later repo in a
    /// multi-repo scan fails outright, the cache must already have been
    /// flushed for every repo that completed before it -- not just once
    /// at the very end, which would otherwise discard that completed
    /// work on a crash.
    #[test]
    fn scan_all_repos_flushes_cache_after_each_repo_even_when_a_later_repo_fails() {
        let mut server = Server::new();
        let _good_list = server
            .mock("GET", "/repositories/ws/good/pullrequests")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"id": 1, "state": "MERGED", "updated_on": "2026-01-01T00:00:00Z",
                     "title": "Add feature",
                     "author": {"uuid": "{alice}", "display_name": "Alice"},
                     "destination": {"branch": {"name": "main"}}}
                ]}"#,
            )
            .create();
        let _good_diffstat = server
            .mock("GET", "/repositories/ws/good/pullrequests/1/diffstat")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"status": "added", "lines_added": 5, "lines_removed": 0, "new": {"path": "a.py"}}
                ]}"#,
            )
            .create();
        // "bad" repo's PR list fails outright (400, not 429/5xx, so no
        // retry/backoff delay -- fails on the first attempt).
        let _bad_list = server
            .mock("GET", "/repositories/ws/bad/pullrequests")
            .match_query(mockito::Matcher::Any)
            .with_status(400)
            .with_body("repo not found")
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("{alice}".to_string(), "Alice".to_string());
        let mut raw_uuid_idents = HashSet::new();
        let matcher = ExcludeMatcher::new(&[]).unwrap();
        let test_matcher = ExcludeMatcher::new(&[]).unwrap();
        let styles = CommentStyleTable::built_in();
        let mut cache: Cache = HashMap::new();
        let mut results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();

        let mut flush_snapshots: Vec<Cache> = Vec::new();
        let repos = vec!["good".to_string(), "bad".to_string()];

        let outcome = scan_all_repos(
            &client,
            "ws",
            &repos,
            &["{alice}".to_string()],
            &mut uuid_to_name,
            &mut raw_uuid_idents,
            None,
            None,
            &matcher,
            &test_matcher,
            None,
            &styles,
            &mut cache,
            &mut results,
            &mut pr_details,
            false,
            false,
            &WeightedLocConfig::disabled(),
            &ThreadPool::new(1),
            1,
            |c: &Cache| {
                flush_snapshots.push(c.clone());
                Ok(())
            },
        );

        assert!(
            outcome.is_err(),
            "the bad repo's failure must still propagate"
        );
        assert_eq!(
            flush_snapshots.len(),
            2,
            "cache must be flushed once per repo, including the failing one"
        );
        assert!(
            flush_snapshots[0].contains_key("ws/good/1"),
            "the good repo's diffstat must already be flushed before the bad repo runs"
        );
        // The in-memory cache handed to scan_all_repos is also left with
        // the good repo's work intact for the caller to inspect/flush
        // again if it wants, even though the overall call errored.
        assert!(cache.contains_key("ws/good/1"));
    }

    /// `repo_concurrency > 1` scans a batch of repos on their own scoped
    /// threads against private clones of the shared state (see
    /// `run_repo_scans`), then merges the results back. Two repos sharing
    /// a contributor (`alice`, here) exercises exactly the merge path
    /// that a fully-partitioned-by-repo scheme wouldn't need: both
    /// threads touch `results`/`pr_details`/`uuid_to_name` for the same
    /// uuid, and nothing may be lost or clobbered in the merge.
    #[test]
    fn repo_concurrency_above_one_merges_every_repos_results_and_cache() {
        let mut server = Server::new();
        for repo in ["r1", "r2"] {
            let _probe = server
                .mock("GET", format!("/repositories/ws/{repo}/pullrequests").as_str())
                .match_query(mockito::Matcher::UrlEncoded(
                    "q".into(),
                    "author.uuid=\"{alice}\"".into(),
                ))
                .with_status(400)
                .with_body("BBQL not supported")
                .create();
            let pr_id = if repo == "r1" { 1 } else { 2 };
            let _list = server
                .mock("GET", format!("/repositories/ws/{repo}/pullrequests").as_str())
                .match_query(mockito::Matcher::Any)
                .with_status(200)
                .with_body(format!(
                    r#"{{"values": [
                        {{"id": {pr_id}, "state": "MERGED", "title": "work",
                         "updated_on": "2026-01-01T00:00:00Z",
                         "author": {{"uuid": "{{alice}}", "display_name": "Alice"}},
                         "destination": {{"branch": {{"name": "main"}}}}}}
                    ]}}"#
                ))
                .create();
            let _diffstat = server
                .mock(
                    "GET",
                    format!("/repositories/ws/{repo}/pullrequests/{pr_id}/diffstat").as_str(),
                )
                .match_query(mockito::Matcher::Any)
                .with_status(200)
                .with_body(
                    r#"{"values": [
                        {"status": "added", "lines_added": 3, "lines_removed": 0, "new": {"path": "a.py"}}
                    ]}"#,
                )
                .create();
        }

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("{alice}".to_string(), "{alice}".to_string());
        let mut raw_uuid_idents = HashSet::new();
        raw_uuid_idents.insert("{alice}".to_string());
        let matcher = ExcludeMatcher::new(&[]).unwrap();
        let test_matcher = ExcludeMatcher::new(&[]).unwrap();
        let styles = CommentStyleTable::built_in();
        let mut cache: Cache = HashMap::new();
        let mut results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();

        let mut flush_count = 0usize;
        let repos = vec!["r1".to_string(), "r2".to_string()];

        scan_all_repos(
            &client,
            "ws",
            &repos,
            &["{alice}".to_string()],
            &mut uuid_to_name,
            &mut raw_uuid_idents,
            None,
            None,
            &matcher,
            &test_matcher,
            None,
            &styles,
            &mut cache,
            &mut results,
            &mut pr_details,
            false,
            false,
            &WeightedLocConfig::disabled(),
            &ThreadPool::new(4),
            2,
            |_c| {
                flush_count += 1;
                Ok(())
            },
        )
        .unwrap();

        assert_eq!(flush_count, 2, "cache still flushed once per repo");
        assert!(cache.contains_key("ws/r1/1"));
        assert!(cache.contains_key("ws/r2/2"));

        let alice_repos = results.get("{alice}").expect("alice must have results");
        assert_eq!(
            alice_repos.len(),
            2,
            "both repos' contributions must be present under the shared uuid"
        );
        assert_eq!(alice_repos["r1"].merged.prs, 1);
        assert_eq!(alice_repos["r2"].merged.prs, 1);

        let alice_prs = pr_details.get("{alice}").expect("alice must have pr_details");
        assert_eq!(alice_prs["r1"].len(), 1);
        assert_eq!(alice_prs["r2"].len(), 1);

        // Both repos resolved the same uuid's display name the same way;
        // the merge must leave the correct final value, not panic/clobber.
        assert_eq!(uuid_to_name.get("{alice}").map(String::as_str), Some("Alice"));
        assert!(!raw_uuid_idents.contains("{alice}"));
    }

    /// `scan_all_open_repos` hardcodes `WeightedLocConfig::disabled()`
    /// internally (see its own doc comment) rather than accepting one
    /// from the caller, so there is no way to even pass it an enabled
    /// config here -- which is itself the point: the Open/WIP PRs pass
    /// must never score weighted-loc, regardless of what `--weighted-loc`
    /// is set to on the merged/closed scan this same run also performs.
    #[test]
    fn open_pr_scan_path_never_produces_a_weighted_loc_score() {
        let mut server = Server::new();
        let _probe = server
            .mock("GET", "/repositories/ws/repo/pullrequests")
            .match_query(mockito::Matcher::UrlEncoded(
                "q".into(),
                "author.uuid=\"{alice}\"".into(),
            ))
            .with_status(400)
            .with_body("BBQL not supported")
            .create();
        let _list = server
            .mock("GET", "/repositories/ws/repo/pullrequests")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"id": 1, "state": "OPEN", "title": "wip",
                     "updated_on": "2026-01-01T00:00:00Z",
                     "author": {"uuid": "{alice}", "display_name": "Alice"},
                     "destination": {"branch": {"name": "main"}}}
                ]}"#,
            )
            .create();
        let _diffstat = server
            .mock("GET", "/repositories/ws/repo/pullrequests/1/diffstat")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"status": "added", "lines_added": 5, "lines_removed": 0, "new": {"path": "a.py"}}
                ]}"#,
            )
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("{alice}".to_string(), "Alice".to_string());
        let mut raw_uuid_idents = HashSet::new();
        let matcher = ExcludeMatcher::new(&[]).unwrap();
        let test_matcher = ExcludeMatcher::new(&[]).unwrap();
        let styles = CommentStyleTable::built_in();
        let mut cache: Cache = HashMap::new();
        let mut results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();

        scan_all_open_repos(
            &client,
            "ws",
            &["repo".to_string()],
            &["{alice}".to_string()],
            &mut uuid_to_name,
            &mut raw_uuid_idents,
            None,
            None,
            &matcher,
            &test_matcher,
            None,
            &styles,
            &mut cache,
            &mut results,
            &mut pr_details,
            false,
            &ThreadPool::new(1),
            1,
            |_c| Ok(()),
        )
        .unwrap();

        let alice_prs = pr_details
            .get("{alice}")
            .and_then(|m| m.get("repo"))
            .expect("alice's open PR must be recorded");
        assert_eq!(alice_prs.len(), 1);
        assert!(
            alice_prs[0].weighted_loc.is_none(),
            "the open/WIP PRs scan must never carry a weighted-loc score"
        );
    }

    /// `repo_concurrency > 1`'s per-repo scoped-thread merge (see
    /// `repo_concurrency_above_one_merges_every_repos_results_and_cache`
    /// above) must behave identically once `--weighted-loc` is also
    /// enabled: every PR across every repo in the batch still ends up
    /// with a real (non-`None`) `WeightedLocSummary`, and the scored
    /// points are deterministic regardless of which thread happened to
    /// process which repo.
    #[test]
    fn repo_concurrency_above_one_scores_weighted_loc_consistently_across_repos() {
        let mut server = Server::new();
        for repo in ["r1", "r2"] {
            let _probe = server
                .mock("GET", format!("/repositories/ws/{repo}/pullrequests").as_str())
                .match_query(mockito::Matcher::UrlEncoded(
                    "q".into(),
                    "author.uuid=\"{alice}\"".into(),
                ))
                .with_status(400)
                .with_body("BBQL not supported")
                .create();
            let pr_id = if repo == "r1" { 1 } else { 2 };
            let _list = server
                .mock("GET", format!("/repositories/ws/{repo}/pullrequests").as_str())
                .match_query(mockito::Matcher::Any)
                .with_status(200)
                .with_body(format!(
                    r#"{{"values": [
                        {{"id": {pr_id}, "state": "MERGED", "title": "work",
                         "updated_on": "2026-01-01T00:00:00Z",
                         "author": {{"uuid": "{{alice}}", "display_name": "Alice"}},
                         "destination": {{"branch": {{"name": "main"}}}}}}
                    ]}}"#
                ))
                .create();
            let _diffstat = server
                .mock(
                    "GET",
                    format!("/repositories/ws/{repo}/pullrequests/{pr_id}/diffstat").as_str(),
                )
                .match_query(mockito::Matcher::Any)
                .with_status(200)
                .with_body(
                    r#"{"values": [
                        {"status": "added", "lines_added": 3, "lines_removed": 0, "new": {"path": "a.py"}}
                    ]}"#,
                )
                .create();
            // A new-file diff: `fetch_weighted_loc` never needs a pre-PR
            // snapshot fetch for an "added" diffstat entry (see
            // `fetch_weighted_loc_snapshots`'s own filter), so this is the
            // only extra endpoint weighted-loc scoring needs here.
            let _diff = server
                .mock(
                    "GET",
                    format!("/repositories/ws/{repo}/pullrequests/{pr_id}/diff").as_str(),
                )
                .with_status(200)
                .with_body(
                    "diff --git a/a.py b/a.py\n\
                     new file mode 100644\n\
                     --- /dev/null\n\
                     +++ b/a.py\n\
                     @@ -0,0 +1,3 @@\n\
                     +def foo():\n\
                     +    return 1\n\
                     +\n",
                )
                .create();
        }

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let weights = crate::weighted_loc::EffortWeights::default();
        let weighted_loc = WeightedLocConfig::new(true, weights).unwrap();

        let run = |repo_concurrency: usize| {
            let mut uuid_to_name = HashMap::new();
            uuid_to_name.insert("{alice}".to_string(), "{alice}".to_string());
            let mut raw_uuid_idents = HashSet::new();
            raw_uuid_idents.insert("{alice}".to_string());
            let matcher = ExcludeMatcher::new(&[]).unwrap();
            let test_matcher = ExcludeMatcher::new(&[]).unwrap();
            let styles = CommentStyleTable::built_in();
            let mut cache: Cache = HashMap::new();
            let mut results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
            let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
            let repos = vec!["r1".to_string(), "r2".to_string()];

            scan_all_repos(
                &client,
                "ws",
                &repos,
                &["{alice}".to_string()],
                &mut uuid_to_name,
                &mut raw_uuid_idents,
                None,
                None,
                &matcher,
                &test_matcher,
                None,
                &styles,
                &mut cache,
                &mut results,
                &mut pr_details,
                false,
                false,
                &weighted_loc,
                &ThreadPool::new(4),
                repo_concurrency,
                |_c| Ok(()),
            )
            .unwrap();
            pr_details
        };

        let concurrent = run(2);
        let serial = run(1);

        let alice_concurrent = concurrent
            .get("{alice}")
            .expect("alice must have pr_details (concurrent)");
        let alice_serial = serial
            .get("{alice}")
            .expect("alice must have pr_details (serial)");
        assert_eq!(alice_concurrent.len(), 2, "both repos must be present");
        assert_eq!(alice_serial.len(), 2, "both repos must be present");

        for repo in ["r1", "r2"] {
            let concurrent_prs = &alice_concurrent[repo];
            let serial_prs = &alice_serial[repo];
            assert_eq!(concurrent_prs.len(), 1);
            assert_eq!(serial_prs.len(), 1);

            assert!(
                concurrent_prs[0].weighted_loc.is_some(),
                "[{repo}] concurrent PR must carry a weighted-loc score"
            );
            assert!(
                serial_prs[0].weighted_loc.is_some(),
                "[{repo}] serial PR must carry a weighted-loc score"
            );
            let concurrent_summary = concurrent_prs[0].weighted_loc.as_ref().unwrap();
            let serial_summary = serial_prs[0].weighted_loc.as_ref().unwrap();

            assert_eq!(
                concurrent_summary.added_points, serial_summary.added_points,
                "[{repo}] scored points must be identical regardless of repo_concurrency"
            );
        }
    }
}
