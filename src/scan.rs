//! Scan one repo's merged+closed pull requests for the tracked users: list
//! PRs (optionally server-side author-filtered), match them against
//! tracked UUIDs within the since/until window, then fetch diffstats (and
//! optionally full diffs for --line-stats) for every match.
use crate::bitbucket::{self, BitbucketClient, PAGELEN};
use crate::cache::Cache;
use crate::comments::CommentStyleTable;
use crate::dateutil::{parse_bb_ts, within_window};
use crate::fetch::{fetch_diffstats, fetch_line_stats};
use crate::filters::ExcludeMatcher;
use crate::pr_state::{MatchedPr, PrState};
use crate::progress::{format_duration, progress, progress_done};
use crate::stats::{PrDetail, RepoStats};
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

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
    styles: &CommentStyleTable,
    cache: &mut Cache,
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    line_stats: bool,
) -> Result<()> {
    let repo_start = Instant::now();
    eprintln!("Scanning repo {workspace}/{repo} ...");

    let matched_prs = match_prs_in_repo(
        client,
        workspace,
        repo,
        tracked_uuids,
        uuid_to_name,
        raw_uuid_idents,
        since,
        until,
    )?;

    progress_done();
    eprintln!(
        "  [{repo}] {} matching PR(s) (merged + closed), fetching diffstats...",
        matched_prs.len()
    );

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

    eprintln!(
        "  [{repo}] done in {}",
        format_duration(repo_start.elapsed().as_secs_f64())
    );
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
) -> Result<Vec<MatchedPr>> {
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

    Ok(matched_prs)
}
