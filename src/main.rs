mod bitbucket;
mod cache;
mod cli;
mod comments;
mod config;
mod dateutil;
mod emit;
mod filters;
mod list_members;
mod progress;
mod rows;
mod summarize;

use anyhow::Result;
use bitbucket::{BitbucketClient, DiffstatFile, PAGELEN};
use cache::Cache;
use chrono::{DateTime, Utc};
use clap::Parser;
use cli::Args;
use comments::{LineStatsSummary, parse_unified_diff_line_stats, summarize_line_stats};
use config::Config;
use dateutil::{parse_bb_ts, to_utc_dt, within_window};
use filters::{ExcludeMatcher, resolve_exclude_patterns};
use progress::{format_duration, progress, progress_done};
use rows::{Row, RowType};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc;
use std::time::Instant;
use summarize::{DiffstatSummary, summarize_diffstat};
use threadpool::ThreadPool;

const MAX_WORKERS: usize = 8;

/// Bitbucket Cloud reports a PR's `state` as one of `OPEN`, `MERGED`,
/// `DECLINED`, `SUPERSEDED`. This tool tracks the two terminal-with-code-
/// change states: `MERGED` and `DECLINED` (surfaced to users as "closed").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PrState {
    Merged,
    Closed,
}

impl PrState {
    fn as_str(self) -> &'static str {
        match self {
            PrState::Merged => "merged",
            PrState::Closed => "closed",
        }
    }

    /// Sort key so merged PRs always list before closed ones within a
    /// user/repo, as requested: 0 sorts first.
    fn sort_rank(self) -> u8 {
        match self {
            PrState::Merged => 0,
            PrState::Closed => 1,
        }
    }
}

/// A matched PR (merged or closed) awaiting a diffstat, with the data
/// already known from the PR-list response (avoids a second round trip for
/// title/date).
#[derive(Clone)]
struct MatchedPr {
    author_uuid: String,
    pr_id: u64,
    title: String,
    merged_on: String,
    state: PrState,
}

/// Bitbucket Cloud's web (not API) URL for a pull request, so a reader can
/// click straight through to it from the report.
fn pr_url(workspace: &str, repo: &str, pr_id: u64) -> String {
    format!("https://bitbucket.org/{workspace}/{repo}/pull-requests/{pr_id}")
}

/// One PR's contribution, aggregated and ready to render.
struct PrDetail {
    id: u64,
    title: String,
    merged_on: String,
    state: PrState,
    url: String,
    added: i64,
    removed: i64,
    added_new: i64,
    removed_new: i64,
    added_modified: i64,
    removed_modified: i64,
    files: Vec<DiffstatFile>,
    /// Filled in by `apply_line_stats` when --line-stats is set; stays
    /// `None` otherwise so output doesn't imply a real (possibly zero)
    /// count was computed.
    line_stats: Option<LineStatsSummary>,
}

#[derive(Default, Clone, Copy)]
struct Stats {
    prs: u64,
    added: i64,
    removed: i64,
    added_new: i64,
    removed_new: i64,
    added_modified: i64,
    removed_modified: i64,
    comment_added: i64,
    comment_removed: i64,
    source_added: i64,
    source_removed: i64,
    blank_added: i64,
    blank_removed: i64,
}

impl Stats {
    fn total_change(&self) -> i64 {
        self.added + self.removed
    }
}

/// Merged-PR and closed-PR running totals for one user+repo, kept separate
/// so existing merged-only totals are undisturbed; combined "effort"
/// figures are derived by summing the two on demand.
#[derive(Default, Clone, Copy)]
struct RepoStats {
    merged: Stats,
    closed: Stats,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("ERROR: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let start = Instant::now();
    let args = Args::parse();
    let config = config::load_config(&args.config)?;

    let token = std::env::var("BB_API_TOKEN").ok();
    let Some(token) = token else {
        eprintln!("ERROR: set BB_API_TOKEN in the environment");
        std::process::exit(1);
    };

    let client = BitbucketClient::new(&token)?;

    if args.list_members {
        list_members::list_members(&client, &config.workspace, args.filter.as_deref());
        return Ok(());
    }

    let since = to_utc_dt(args.since.as_deref().or(config.since.as_deref()))?;
    let until = to_utc_dt(args.until.as_deref().or(config.until.as_deref()))?;

    let exclude_patterns =
        resolve_exclude_patterns(config.exclude_patterns.as_deref(), &args.exclude);
    let matcher = ExcludeMatcher::new(&exclude_patterns)?;

    let mut cache = cache::load_cache(args.cache.as_deref())?;

    let (mut uuid_to_name, mut raw_uuid_idents) = resolve_users(&client, &config)?;
    if uuid_to_name.is_empty() {
        eprintln!("ERROR: no users could be resolved, aborting");
        std::process::exit(1);
    }

    // results[uuid][repo] = RepoStats (merged + closed totals)
    let mut results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
    // pr_details[uuid][repo] = Vec<PrDetail>
    let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();

    let tracked_uuids: Vec<String> = uuid_to_name.keys().cloned().collect();

    for repo in &config.repos {
        scan_repo(
            &client,
            &config.workspace,
            repo,
            &tracked_uuids,
            &mut uuid_to_name,
            &mut raw_uuid_idents,
            since,
            until,
            &matcher,
            &mut cache,
            &mut results,
            &mut pr_details,
            args.line_stats,
        )?;
    }

    cache::save_cache(args.cache.as_deref(), &cache)?;

    // Any UUID with zero matching merged PRs never got a display_name from
    // an author object. Try one best-effort lookup (needs the 'account'
    // scope); if that fails too, fall back to showing the UUID as-is.
    for uuid in raw_uuid_idents.iter().cloned().collect::<Vec<_>>() {
        if let Ok(acct) = client.resolve_user(&uuid) {
            let name = acct
                .get("display_name")
                .and_then(|v| v.as_str())
                .unwrap_or(&uuid)
                .to_string();
            uuid_to_name.insert(uuid, name);
        }
    }

    let rows = build_rows(
        &uuid_to_name,
        &results,
        &mut pr_details,
        args.file_details,
        args.line_stats,
    );

    eprintln!(
        "Total time: {}",
        format_duration(start.elapsed().as_secs_f64())
    );

    emit::emit(&rows, args.output, args.outfile.as_deref(), args.charts)?;
    Ok(())
}

/// Resolve users to stable UUIDs so we match PR authors reliably. A UUID
/// given in config (e.g. "{abc-123-...}") is used as-is (needs no extra
/// scope). A username/nickname is first tried via /users/{id} (exact
/// match); if that fails (wrong case, nickname vs username, etc), fall
/// back to a case-insensitive search across workspace members. Both paths
/// need the `account` scope on the token.
fn resolve_users(
    client: &BitbucketClient,
    config: &Config,
) -> Result<(HashMap<String, String>, HashSet<String>)> {
    eprintln!("Resolving {} user(s)...", config.users.len());
    let mut uuid_to_name: HashMap<String, String> = HashMap::new();
    let mut raw_uuid_idents: HashSet<String> = HashSet::new();
    let mut member_index: Option<HashMap<String, Value>> = None;

    for ident in &config.users {
        if ident.starts_with('{') && ident.ends_with('}') {
            uuid_to_name.insert(ident.clone(), ident.clone());
            raw_uuid_idents.insert(ident.clone());
            continue;
        }

        match client.resolve_user(ident) {
            Ok(acct) => {
                let uuid = acct
                    .get("uuid")
                    .and_then(|v| v.as_str())
                    .unwrap_or(ident)
                    .to_string();
                let name = acct
                    .get("display_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or(ident)
                    .to_string();
                uuid_to_name.insert(uuid, name);
                continue;
            }
            Err(e) => {
                if member_index.is_none() {
                    eprintln!(
                        "  direct lookup failed; fetching workspace members to search by name..."
                    );
                    member_index = Some(client.build_member_index(&config.workspace)?);
                }
                // Guaranteed Some: either already populated from a prior
                // iteration, or just assigned above on this one.
                #[allow(clippy::unwrap_used)]
                let index = member_index.as_ref().unwrap();
                if let Some(member) = index.get(&ident.to_lowercase())
                    && let Some(uuid) = member.get("uuid").and_then(|v| v.as_str())
                {
                    let name = member
                        .get("display_name")
                        .and_then(|v| v.as_str())
                        .unwrap_or(ident)
                        .to_string();
                    uuid_to_name.insert(uuid.to_string(), name);
                    continue;
                }

                eprintln!("  WARNING: could not resolve user '{ident}': {e}");
                eprintln!(
                    "    (hint: usernames need the 'account' scope on your token; \
                     or pass the UUID directly in config to skip this lookup. \
                     Use --list-members to search by name.)"
                );
            }
        }
    }

    Ok((uuid_to_name, raw_uuid_idents))
}

fn scan_repo(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    tracked_uuids: &[String],
    uuid_to_name: &mut HashMap<String, String>,
    raw_uuid_idents: &mut HashSet<String>,
    since: Option<DateTime<Utc>>,
    until: Option<DateTime<Utc>>,
    matcher: &ExcludeMatcher,
    cache: &mut Cache,
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    line_stats: bool,
) -> Result<()> {
    let repo_start = Instant::now();
    eprintln!("Scanning repo {workspace}/{repo} ...");
    let url = format!(
        "{}/repositories/{workspace}/{repo}/pullrequests",
        bitbucket::API_ROOT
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
        eprintln!("  [{repo}] using server-side author filter");
    } else {
        eprintln!("  [{repo}] author filter not supported here; scanning all merged PRs");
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
            matched_prs.push(MatchedPr {
                author_uuid,
                pr_id,
                title,
                merged_on: merge_ts.unwrap_or_default(),
                state,
            });
            true
        },
    )?;

    progress_done();
    eprintln!(
        "  [{repo}] {} matching PR(s) (merged + closed), fetching diffstats...",
        matched_prs.len()
    );

    // Diffstat fetches are independent HTTP calls, so run them concurrently.
    // The cache stores raw, unfiltered per-file entries; filtering against
    // the current exclude patterns happens on every load (cache hit or
    // miss alike) so a cached PR is re-summarized correctly if the
    // exclude list has changed since it was cached.
    let mut to_fetch: Vec<MatchedPr> = Vec::new();
    for mp in matched_prs.clone() {
        let cache_key = format!("{workspace}/{repo}/{}", mp.pr_id);
        if let Some(files) = cache::cached_files(cache, &cache_key) {
            let summary = summarize_diffstat(&files, matcher);
            apply_diffstat(results, pr_details, workspace, repo, &mp, summary);
        } else {
            to_fetch.push(mp);
        }
    }

    if !to_fetch.is_empty() {
        let pool = ThreadPool::new(MAX_WORKERS.min(to_fetch.len().max(1)));
        let (tx, rx) = mpsc::channel();
        let total = to_fetch.len();

        for mp in to_fetch {
            let client = client.clone();
            let workspace = workspace.to_string();
            let repo_s = repo.to_string();
            let tx = tx.clone();
            pool.execute(move || {
                let result = client.fetch_diffstat_entries(&workspace, &repo_s, mp.pr_id);
                let _ = tx.send((mp, result));
            });
        }
        drop(tx);

        let mut done_count = 0usize;
        for (mp, result) in rx {
            let files = result?;
            let cache_key = format!("{workspace}/{repo}/{}", mp.pr_id);
            cache::store_cache_files(cache, cache_key, files.clone());
            let summary = summarize_diffstat(&files, matcher);
            apply_diffstat(results, pr_details, workspace, repo, &mp, summary);
            done_count += 1;
            progress(&format!(
                "  [{repo}] diffstats fetched: {done_count}/{total}"
            ));
        }
        progress_done();
    }

    // Optional second pass: fetch each PR's full diff and classify its
    // added/removed lines as comment/source/blank. Independent of the
    // diffstat fetch above (different endpoint, its own cache entry), so
    // it's only done when --line-stats is requested.
    if line_stats {
        let mut ls_to_fetch: Vec<MatchedPr> = Vec::new();
        for mp in matched_prs {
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
                ls_to_fetch.push(mp);
            }
        }

        if !ls_to_fetch.is_empty() {
            let pool = ThreadPool::new(MAX_WORKERS.min(ls_to_fetch.len().max(1)));
            let (tx, rx) = mpsc::channel();
            let total = ls_to_fetch.len();

            for mp in ls_to_fetch {
                let client = client.clone();
                let workspace = workspace.to_string();
                let repo_s = repo.to_string();
                let tx = tx.clone();
                pool.execute(move || {
                    let result = client
                        .fetch_pr_diff(&workspace, &repo_s, mp.pr_id)
                        .map(|text| parse_unified_diff_line_stats(&text));
                    let _ = tx.send((mp, result));
                });
            }
            drop(tx);

            let mut done_count = 0usize;
            for (mp, result) in rx {
                let files = result?;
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
                progress(&format!("  [{repo}] diffs fetched: {done_count}/{total}"));
            }
            progress_done();
        }
    }

    eprintln!(
        "  [{repo}] done in {}",
        format_duration(repo_start.elapsed().as_secs_f64())
    );
    Ok(())
}

/// Borrow the `Stats` bucket (merged or closed) matching a PR's state.
fn stats_bucket_for(repo_stats: &mut RepoStats, state: PrState) -> &mut Stats {
    match state {
        PrState::Merged => &mut repo_stats.merged,
        PrState::Closed => &mut repo_stats.closed,
    }
}

fn apply_diffstat(
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    workspace: &str,
    repo: &str,
    mp: &MatchedPr,
    summary: DiffstatSummary,
) {
    let repo_stats = results
        .entry(mp.author_uuid.clone())
        .or_default()
        .entry(repo.to_string())
        .or_default();
    let stats = stats_bucket_for(repo_stats, mp.state);
    stats.prs += 1;
    stats.added += summary.added;
    stats.removed += summary.removed;
    stats.added_new += summary.added_new;
    stats.removed_new += summary.removed_new;
    stats.added_modified += summary.added_modified;
    stats.removed_modified += summary.removed_modified;

    pr_details
        .entry(mp.author_uuid.clone())
        .or_default()
        .entry(repo.to_string())
        .or_default()
        .push(PrDetail {
            id: mp.pr_id,
            title: mp.title.clone(),
            merged_on: mp.merged_on.clone(),
            state: mp.state,
            url: pr_url(workspace, repo, mp.pr_id),
            added: summary.added,
            removed: summary.removed,
            added_new: summary.added_new,
            removed_new: summary.removed_new,
            added_modified: summary.added_modified,
            removed_modified: summary.removed_modified,
            files: summary.files,
            line_stats: None,
        });
}

/// Attach a PR's comment/source/blank line-stats summary to both the
/// running per-user/repo totals and the matching `PrDetail` entry (found
/// by linear scan — PR counts per user+repo are small enough that this is
/// simpler than threading an extra index through `scan_repo`).
fn apply_line_stats(
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    author_uuid: &str,
    repo: &str,
    pr_id: u64,
    state: PrState,
    summary: LineStatsSummary,
) {
    let repo_stats = results
        .entry(author_uuid.to_string())
        .or_default()
        .entry(repo.to_string())
        .or_default();
    let stats = stats_bucket_for(repo_stats, state);
    stats.comment_added += summary.comment_added;
    stats.comment_removed += summary.comment_removed;
    stats.source_added += summary.source_added;
    stats.source_removed += summary.source_removed;
    stats.blank_added += summary.blank_added;
    stats.blank_removed += summary.blank_removed;

    if let Some(pr) = pr_details
        .get_mut(author_uuid)
        .and_then(|m| m.get_mut(repo))
        .and_then(|v| v.iter_mut().find(|p| p.id == pr_id))
    {
        pr.line_stats = Some(summary);
    }
}

fn pr_row(name: &str, repo: &str, pr: &PrDetail) -> Row {
    let ls = pr.line_stats;
    Row {
        row_type: RowType::Pr,
        user: name.to_string(),
        repo: repo.to_string(),
        pr_id: Some(pr.id),
        title: Some(pr.title.clone()),
        merged_on: Some(pr.merged_on.clone()),
        pr_state: Some(pr.state.as_str().to_string()),
        pr_url: Some(pr.url.clone()),
        file_path: None,
        file_status: None,
        prs: None,
        lines_added: pr.added,
        lines_removed: pr.removed,
        lines_net: pr.added - pr.removed,
        lines_total_change: pr.added + pr.removed,
        lines_added_new: Some(pr.added_new),
        lines_removed_new: Some(pr.removed_new),
        lines_added_modified: Some(pr.added_modified),
        lines_removed_modified: Some(pr.removed_modified),
        comment_lines_added: ls.map(|s| s.comment_added),
        comment_lines_removed: ls.map(|s| s.comment_removed),
        source_lines_added: ls.map(|s| s.source_added),
        source_lines_removed: ls.map(|s| s.source_removed),
        blank_lines_added: ls.map(|s| s.blank_added),
        blank_lines_removed: ls.map(|s| s.blank_removed),
        delivered_prs: None,
        delivered_lines_added: None,
        delivered_lines_removed: None,
        delivered_lines_net: None,
        delivered_lines_total_change: None,
        closed_prs: None,
        closed_lines_added: None,
        closed_lines_removed: None,
        closed_lines_net: None,
        closed_lines_total_change: None,
    }
}

fn file_row(name: &str, repo: &str, pr_id: u64, pr_state: PrState, file: &DiffstatFile) -> Row {
    Row {
        row_type: RowType::File,
        user: name.to_string(),
        repo: repo.to_string(),
        pr_id: Some(pr_id),
        title: None,
        merged_on: None,
        pr_state: Some(pr_state.as_str().to_string()),
        pr_url: None,
        file_path: Some(file.path.clone()),
        file_status: Some(file.status.clone()),
        prs: None,
        lines_added: file.lines_added,
        lines_removed: file.lines_removed,
        lines_net: file.lines_added - file.lines_removed,
        lines_total_change: file.lines_added + file.lines_removed,
        lines_added_new: None,
        lines_removed_new: None,
        lines_added_modified: None,
        lines_removed_modified: None,
        comment_lines_added: None,
        comment_lines_removed: None,
        source_lines_added: None,
        source_lines_removed: None,
        blank_lines_added: None,
        blank_lines_removed: None,
        delivered_prs: None,
        delivered_lines_added: None,
        delivered_lines_removed: None,
        delivered_lines_net: None,
        delivered_lines_total_change: None,
        closed_prs: None,
        closed_lines_added: None,
        closed_lines_removed: None,
        closed_lines_net: None,
        closed_lines_total_change: None,
    }
}

/// Build a subtotal/total/grand_total row. The headline `prs`/`lines_added`/
/// `lines_removed`/`lines_net`/`lines_total_change` are **total effort**:
/// merged + closed combined, so declined work is counted in the sum a reader
/// sees first. `delivered_*` breaks out the merged-only subset (what
/// actually shipped, i.e. "Delivered (Merged)") and `closed_*` the
/// closed-only subset; `delivered_*` + `closed_*` always equals the
/// headline. The new-files/modified-files breakdown and --line-stats detail
/// stay merged-only (they describe delivered code, not declined attempts).
fn summary_row(
    row_type: RowType,
    name: &str,
    repo: &str,
    merged: &Stats,
    closed: &Stats,
    line_stats: bool,
) -> Row {
    let effort_prs = merged.prs + closed.prs;
    let effort_added = merged.added + closed.added;
    let effort_removed = merged.removed + closed.removed;
    Row {
        row_type,
        user: name.to_string(),
        repo: repo.to_string(),
        pr_id: None,
        title: None,
        merged_on: None,
        pr_state: None,
        pr_url: None,
        file_path: None,
        file_status: None,
        prs: Some(effort_prs),
        lines_added: effort_added,
        lines_removed: effort_removed,
        lines_net: effort_added - effort_removed,
        lines_total_change: effort_added + effort_removed,
        lines_added_new: Some(merged.added_new),
        lines_removed_new: Some(merged.removed_new),
        lines_added_modified: Some(merged.added_modified),
        lines_removed_modified: Some(merged.removed_modified),
        comment_lines_added: line_stats.then_some(merged.comment_added),
        comment_lines_removed: line_stats.then_some(merged.comment_removed),
        source_lines_added: line_stats.then_some(merged.source_added),
        source_lines_removed: line_stats.then_some(merged.source_removed),
        blank_lines_added: line_stats.then_some(merged.blank_added),
        blank_lines_removed: line_stats.then_some(merged.blank_removed),
        delivered_prs: Some(merged.prs),
        delivered_lines_added: Some(merged.added),
        delivered_lines_removed: Some(merged.removed),
        delivered_lines_net: Some(merged.added - merged.removed),
        delivered_lines_total_change: Some(merged.total_change()),
        closed_prs: Some(closed.prs),
        closed_lines_added: Some(closed.added),
        closed_lines_removed: Some(closed.removed),
        closed_lines_net: Some(closed.added - closed.removed),
        closed_lines_total_change: Some(closed.total_change()),
    }
}

fn build_rows(
    uuid_to_name: &HashMap<String, String>,
    results: &HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    file_details: bool,
    line_stats: bool,
) -> Vec<Row> {
    let mut rows = Vec::new();

    for (uuid, per_repo) in results {
        let name = uuid_to_name
            .get(uuid)
            .cloned()
            .unwrap_or_else(|| uuid.clone());
        let mut total_merged = Stats::default();
        let mut total_closed = Stats::default();

        for (repo, repo_stats) in per_repo {
            if let Some(details) = pr_details.get_mut(uuid).and_then(|m| m.get_mut(repo)) {
                // Merged PRs first, closed PRs after (per the requested
                // ordering); newest-first within each group.
                details.sort_by(|a, b| {
                    a.state
                        .sort_rank()
                        .cmp(&b.state.sort_rank())
                        .then_with(|| b.merged_on.cmp(&a.merged_on))
                });
                for pr in details.iter() {
                    rows.push(pr_row(&name, repo, pr));
                    if file_details {
                        for file in &pr.files {
                            rows.push(file_row(&name, repo, pr.id, pr.state, file));
                        }
                    }
                }
            }
            rows.push(summary_row(
                RowType::Subtotal,
                &name,
                repo,
                &repo_stats.merged,
                &repo_stats.closed,
                line_stats,
            ));
            total_merged = accumulate(total_merged, &repo_stats.merged);
            total_closed = accumulate(total_closed, &repo_stats.closed);
        }

        rows.push(summary_row(
            RowType::Total,
            &name,
            "TOTAL",
            &total_merged,
            &total_closed,
            line_stats,
        ));
    }

    // Users resolved but with zero matching merged PRs still show up with a
    // TOTAL=0 row.
    let seen_users: HashSet<String> = rows
        .iter()
        .filter(|r| matches!(r.row_type, RowType::Total))
        .map(|r| r.user.clone())
        .collect();
    for name in uuid_to_name.values() {
        if !seen_users.contains(name.as_str()) {
            rows.push(summary_row(
                RowType::Total,
                name,
                "TOTAL",
                &Stats::default(),
                &Stats::default(),
                line_stats,
            ));
        }
    }

    // Grand total: sums every user's "total" row into one final row, so the
    // report always ends with a single across-all-users figure. Pulled from
    // `delivered_*`/`closed_*` (not the headline fields, which are already
    // merged+closed combined) to avoid double-counting closed work.
    let mut grand_merged = Stats::default();
    let mut grand_closed = Stats::default();
    for r in rows.iter().filter(|r| matches!(r.row_type, RowType::Total)) {
        grand_merged.prs += r.delivered_prs.unwrap_or(0);
        grand_merged.added += r.delivered_lines_added.unwrap_or(0);
        grand_merged.removed += r.delivered_lines_removed.unwrap_or(0);
        grand_merged.added_new += r.lines_added_new.unwrap_or(0);
        grand_merged.removed_new += r.lines_removed_new.unwrap_or(0);
        grand_merged.added_modified += r.lines_added_modified.unwrap_or(0);
        grand_merged.removed_modified += r.lines_removed_modified.unwrap_or(0);
        if line_stats {
            grand_merged.comment_added += r.comment_lines_added.unwrap_or(0);
            grand_merged.comment_removed += r.comment_lines_removed.unwrap_or(0);
            grand_merged.source_added += r.source_lines_added.unwrap_or(0);
            grand_merged.source_removed += r.source_lines_removed.unwrap_or(0);
            grand_merged.blank_added += r.blank_lines_added.unwrap_or(0);
            grand_merged.blank_removed += r.blank_lines_removed.unwrap_or(0);
        }
        grand_closed.prs += r.closed_prs.unwrap_or(0);
        grand_closed.added += r.closed_lines_added.unwrap_or(0);
        grand_closed.removed += r.closed_lines_removed.unwrap_or(0);
    }
    rows.push(summary_row(
        RowType::GrandTotal,
        "GRAND TOTAL",
        "TOTAL",
        &grand_merged,
        &grand_closed,
        line_stats,
    ));

    rows
}

/// Fold `stats` into a running accumulator, field by field.
fn accumulate(mut acc: Stats, stats: &Stats) -> Stats {
    acc.prs += stats.prs;
    acc.added += stats.added;
    acc.removed += stats.removed;
    acc.added_new += stats.added_new;
    acc.removed_new += stats.removed_new;
    acc.added_modified += stats.added_modified;
    acc.removed_modified += stats.removed_modified;
    acc.comment_added += stats.comment_added;
    acc.comment_removed += stats.comment_removed;
    acc.source_added += stats.source_added;
    acc.source_removed += stats.source_removed;
    acc.blank_added += stats.blank_added;
    acc.blank_removed += stats.blank_removed;
    acc
}
