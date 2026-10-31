//! Scan one repo's merged+closed pull requests for the tracked users: list
//! PRs (optionally server-side author-filtered), match them against
//! tracked UUIDs within the since/until window, then fetch diffstats (and
//! optionally full diffs for --line-stats) for every match.
use crate::bitbucket::{BitbucketClient, PAGELEN};
use crate::cache::Cache;
use crate::comments::CommentStyleTable;
use crate::dateutil::{parse_bb_ts, within_window};
use crate::fetch::{fetch_diffstats, fetch_line_stats};
use crate::filters::ExcludeMatcher;
use crate::pr_state::{MatchedPr, PrState};
use crate::progress::{format_duration, progress, progress_done, status};
use crate::stats::{PrDetail, RepoStats};
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

/// Scan every configured repo in turn, flushing `cache` (via `flush_cache`)
/// immediately after each repo -- success or failure -- instead of only
/// once at the very end. This way a crash partway through a multi-repo
/// scan (network error, a repo that fails outright) never discards
/// completed repos' (or a failed repo's already-fetched PRs') diffstats,
/// which were already paid for with real API calls; the next run picks up
/// exactly where this one left off, cache-hit by cache-hit.
///
/// Stops at the first repo that errors (after flushing its partial
/// progress) and returns that error, matching the previous behavior of a
/// plain `for repo in repos { scan_repo(...)?; }` loop.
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
    mut flush_cache: impl FnMut(&Cache) -> Result<()>,
) -> Result<()> {
    for repo in repos {
        let scan_result = scan_repo(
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
        );
        flush_cache(cache)?;
        scan_result?;
    }
    Ok(())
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
        )?;
    }

    status(&format!(
        "  [{repo}] done in {}",
        format_duration(repo_start.elapsed().as_secs_f64())
    ));
    Ok(())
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
            matched_prs.push(MatchedPr {
                author_uuid,
                pr_id,
                title,
                merged_on: merge_ts.unwrap_or_default(),
                created_on,
                state,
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
    mut flush_cache: impl FnMut(&Cache) -> Result<()>,
) -> Result<()> {
    for repo in repos {
        let scan_result = scan_open_repo(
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
        );
        flush_cache(cache)?;
        scan_result?;
    }
    Ok(())
}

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
            matched_prs.push(MatchedPr {
                author_uuid,
                pr_id,
                title,
                merged_on: updated_ts.unwrap_or_default(),
                created_on,
                state: PrState::Open,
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
            |c| {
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
}
