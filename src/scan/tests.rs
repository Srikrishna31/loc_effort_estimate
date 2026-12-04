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

    let dest_matcher = ExcludeMatcher::new(&["main".to_string(), "release/*".to_string()]).unwrap();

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

    let ids: Vec<u64> = matched.iter().map(|m| m.meta.pr_id).collect();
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

    let ids: Vec<u64> = matched.iter().map(|m| m.meta.pr_id).collect();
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
    let mut completed = 0;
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
        || completed += 1,
    );

    assert!(
        outcome.is_err(),
        "the bad repo's failure must still propagate"
    );
    assert_eq!(completed, 1, "failed repositories do not count as complete");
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
            .mock(
                "GET",
                format!("/repositories/ws/{repo}/pullrequests").as_str(),
            )
            .match_query(mockito::Matcher::UrlEncoded(
                "q".into(),
                "author.uuid=\"{alice}\"".into(),
            ))
            .with_status(400)
            .with_body("BBQL not supported")
            .create();
        let pr_id = if repo == "r1" { 1 } else { 2 };
        let _list = server
            .mock(
                "GET",
                format!("/repositories/ws/{repo}/pullrequests").as_str(),
            )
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
    let mut completed = 0;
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
        || completed += 1,
    )
    .unwrap();

    assert_eq!(flush_count, 2, "cache still flushed once per repo");
    assert_eq!(completed, 2);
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

    let alice_prs = pr_details
        .get("{alice}")
        .expect("alice must have pr_details");
    assert_eq!(alice_prs["r1"].len(), 1);
    assert_eq!(alice_prs["r2"].len(), 1);

    // Both repos resolved the same uuid's display name the same way;
    // the merge must leave the correct final value, not panic/clobber.
    assert_eq!(
        uuid_to_name.get("{alice}").map(String::as_str),
        Some("Alice")
    );
    assert!(!raw_uuid_idents.contains("{alice}"));
}

/// Regression test for the `mpsc`-channel rewrite of `run_repo_scans`'s
/// concurrent path: a repo that finishes quickly must get its cache
/// entry flushed as soon as *it* is done, without waiting for a slower
/// sibling repo in the same `repo_concurrency` batch to also finish.
/// Before that rewrite, every repo in a batch had to join (via
/// `thread::scope`'s own block returning) before *any* of their cache
/// entries were flushed, so a hard kill while a slow sibling was still
/// running would have discarded a fast sibling's already-completed,
/// already-paid-for-with-real-API-calls work too -- this pins the fix by
/// proving `r1`'s flush can observably happen while `r2` is still
/// mid-fetch, which was never possible under the old join-everything-
/// first design.
#[test]
fn repo_concurrency_above_one_flushes_a_finished_repo_before_a_slower_sibling_completes() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    let mut server = Server::new();

    // r1 ("fast") answers every request immediately.
    let _probe1 = server
        .mock("GET", "/repositories/ws/r1/pullrequests")
        .match_query(mockito::Matcher::UrlEncoded(
            "q".into(),
            "author.uuid=\"{alice}\"".into(),
        ))
        .with_status(400)
        .with_body("BBQL not supported")
        .create();
    let _list1 = server
        .mock("GET", "/repositories/ws/r1/pullrequests")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(
            r#"{"values": [
                {"id": 1, "state": "MERGED", "title": "work",
                 "updated_on": "2026-01-01T00:00:00Z",
                 "author": {"uuid": "{alice}", "display_name": "Alice"},
                 "destination": {"branch": {"name": "main"}}}
            ]}"#,
        )
        .create();
    let _diffstat1 = server
        .mock("GET", "/repositories/ws/r1/pullrequests/1/diffstat")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(
            r#"{"values": [
                {"status": "added", "lines_added": 3, "lines_removed": 0, "new": {"path": "a.py"}}
            ]}"#,
        )
        .create();

    // r2 ("slow") sleeps while answering its PR list, simulating a repo
    // that's still mid-fetch well after r1 has finished.
    let r2_still_working = Arc::new(AtomicBool::new(false));
    let r2_still_working_writer = Arc::clone(&r2_still_working);
    let _probe2 = server
        .mock("GET", "/repositories/ws/r2/pullrequests")
        .match_query(mockito::Matcher::UrlEncoded(
            "q".into(),
            "author.uuid=\"{alice}\"".into(),
        ))
        .with_status(400)
        .with_body("BBQL not supported")
        .create();
    let _list2 = server
        .mock("GET", "/repositories/ws/r2/pullrequests")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_chunked_body(move |w| {
            r2_still_working_writer.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(300));
            w.write_all(
                br#"{"values": [
                    {"id": 2, "state": "MERGED", "title": "work",
                     "updated_on": "2026-01-01T00:00:00Z",
                     "author": {"uuid": "{alice}", "display_name": "Alice"},
                     "destination": {"branch": {"name": "main"}}}
                ]}"#,
            )?;
            r2_still_working_writer.store(false, Ordering::SeqCst);
            Ok(())
        })
        .create();
    let _diffstat2 = server
        .mock("GET", "/repositories/ws/r2/pullrequests/2/diffstat")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(
            r#"{"values": [
                {"status": "added", "lines_added": 5, "lines_removed": 0, "new": {"path": "b.py"}}
            ]}"#,
        )
        .create();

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
    let repos = vec!["r1".to_string(), "r2".to_string()];

    let mut saw_r1_flushed_while_r2_still_running = false;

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
        |c| {
            if c.contains_key("ws/r1/1") && r2_still_working.load(Ordering::SeqCst) {
                saw_r1_flushed_while_r2_still_running = true;
            }
            Ok(())
        },
        || {},
    )
    .unwrap();

    assert!(
        saw_r1_flushed_while_r2_still_running,
        "r1's cache entry must be flushed while r2 (a slower sibling in \
         the same repo_concurrency batch) is still mid-fetch -- proving \
         flush happens per-repo-as-it-finishes rather than only once \
         every repo in the batch has joined"
    );
    assert!(cache.contains_key("ws/r1/1"));
    assert!(cache.contains_key("ws/r2/2"));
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
        || {},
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
            .mock(
                "GET",
                format!("/repositories/ws/{repo}/pullrequests").as_str(),
            )
            .match_query(mockito::Matcher::UrlEncoded(
                "q".into(),
                "author.uuid=\"{alice}\"".into(),
            ))
            .with_status(400)
            .with_body("BBQL not supported")
            .create();
        let pr_id = if repo == "r1" { 1 } else { 2 };
        let _list = server
            .mock(
                "GET",
                format!("/repositories/ws/{repo}/pullrequests").as_str(),
            )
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
            || {},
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
            concurrent_summary.result.added_points, serial_summary.result.added_points,
            "[{repo}] scored points must be identical regardless of repo_concurrency"
        );
    }
}

/// End-to-end regression for `CROSS_PR_MOVE_DETECTION_PLAN.md`'s two
/// remaining testing-plan items together: this drives two real PRs
/// through `scan_all_repos` (i.e. through `score_pr_diff`, exactly like
/// `main.rs` does) so one PR's deleted block and the other's
/// near-verbatim re-added block each become a genuine
/// `UnresolvedSpan` -- not hand-built like `cross_pr_move.rs`'s own
/// unit tests -- then proves both halves of the `--cross-pr-move-detect`
/// contract documented on `cross_pr_move`'s module doc comment
/// ("passing only `--weighted-loc` is byte-identical to today's
/// output"):
///   1. with the correction pass never invoked (flag absent), the
///      scored output is exactly what plain `scan_all_repos` +
///      `build_rows` always produced -- deterministic, un-adjusted
///      New/Removed points on both PRs;
///   2. with the correction pass invoked (flag present) on an
///      independently re-scanned `pr_details` (same mock server, same
///      two PRs -- `PrDetail` carries no `Clone`, so each branch below
///      re-runs `scan_all_repos` rather than cloning one scan's
///      output), the pair resolves to a move: the deletion's
///      `removed_points` drops to 0 and both sides carry a non-zero
///      `moved_lines_cross_pr`, and the serialized row output differs
///      from (1).
#[test]
fn cross_pr_move_detect_flag_off_is_byte_identical_flag_on_resolves_the_move() {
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
                {"id": 1, "state": "MERGED", "title": "drop the shipping helper",
                 "updated_on": "2026-01-01T00:00:00Z",
                 "author": {"uuid": "{alice}", "display_name": "Alice"},
                 "destination": {"branch": {"name": "main"}, "commit": {"hash": "dst1"}}},
                {"id": 2, "state": "MERGED", "title": "add shipping helper elsewhere",
                 "updated_on": "2026-01-15T00:00:00Z",
                 "author": {"uuid": "{alice}", "display_name": "Alice"},
                 "destination": {"branch": {"name": "main"}, "commit": {"hash": "dst2"}}}
            ]}"#,
        )
        .create();

    // PR 1: deletes the `compute_shipping_cost` block from `shipping.py`,
    // leaving its unrelated neighbour untouched.
    let _diffstat1 = server
        .mock("GET", "/repositories/ws/repo/pullrequests/1/diffstat")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(
            r#"{"values": [
                {"status": "modified", "lines_added": 0, "lines_removed": 5,
                 "old": {"path": "shipping.py"}, "new": {"path": "shipping.py"}}
            ]}"#,
        )
        .create();
    let _diff1 = server
        .mock("GET", "/repositories/ws/repo/pullrequests/1/diff")
        .with_status(200)
        .with_body(
            "diff --git a/shipping.py b/shipping.py\n\
             --- a/shipping.py\n\
             +++ b/shipping.py\n\
             @@ -1,7 +1,2 @@\n\
             -def compute_shipping_cost(weight, distance):\n\
             -    base_fee = 5.0\n\
             -    rate_per_unit = 0.75\n\
             -    return base_fee + rate_per_unit * weight * distance\n\
             -\n\
             \u{20}def unrelated_helper():\n\
             \u{20}    return 42\n",
        )
        .create();
    // Pre-PR snapshot of `shipping.py`, fetched because `fetch_weighted_loc_snapshots`
    // always fetches non-"added" files regardless of `needs_context`.
    let _snapshot1 = server
        .mock("GET", "/repositories/ws/repo/src/dst1/shipping.py")
        .with_status(200)
        .with_body(
            "def compute_shipping_cost(weight, distance):\n\
             \u{20}   base_fee = 5.0\n\
             \u{20}   rate_per_unit = 0.75\n\
             \u{20}   return base_fee + rate_per_unit * weight * distance\n\
             \n\
             def unrelated_helper():\n\
             \u{20}   return 42\n",
        )
        .create();

    // PR 2: adds the identical `compute_shipping_cost` block, verbatim, in
    // a brand-new file -- a classic cross-PR move.
    let _diffstat2 = server
        .mock("GET", "/repositories/ws/repo/pullrequests/2/diffstat")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(
            r#"{"values": [
                {"status": "added", "lines_added": 4, "lines_removed": 0,
                 "new": {"path": "new_shipping.py"}}
            ]}"#,
        )
        .create();
    let _diff2 = server
        .mock("GET", "/repositories/ws/repo/pullrequests/2/diff")
        .with_status(200)
        .with_body(
            "diff --git a/new_shipping.py b/new_shipping.py\n\
             new file mode 100644\n\
             --- /dev/null\n\
             +++ b/new_shipping.py\n\
             @@ -0,0 +1,4 @@\n\
             +def compute_shipping_cost(weight, distance):\n\
             +    base_fee = 5.0\n\
             +    rate_per_unit = 0.75\n\
             +    return base_fee + rate_per_unit * weight * distance\n",
        )
        .create();

    let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
    let weights = crate::weighted_loc::EffortWeights::default();
    let weighted_loc = WeightedLocConfig::new(true, weights).unwrap();

    // `PrDetail` carries no `Clone`, so each flag on/off branch gets its
    // own fresh scan against the same mock server (mockito mocks match
    // any number of requests by default) rather than cloning one scan's
    // `pr_details`.
    type ScanOutput = (
        HashMap<String, String>,
        HashMap<String, HashMap<String, RepoStats>>,
        HashMap<String, HashMap<String, Vec<PrDetail>>>,
    );
    let run_scan = |client: &BitbucketClient, weighted_loc: &WeightedLocConfig| -> ScanOutput {
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("{alice}".to_string(), "Alice".to_string());
        let mut raw_uuid_idents = HashSet::new();
        let matcher = ExcludeMatcher::new(&[]).unwrap();
        let test_matcher = ExcludeMatcher::new(&[]).unwrap();
        let styles = CommentStyleTable::built_in();
        let mut cache: Cache = HashMap::new();
        let mut results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        let repos = vec!["repo".to_string()];

        scan_all_repos(
            client,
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
            weighted_loc,
            &ThreadPool::new(2),
            1,
            |_c| Ok(()),
            || {},
        )
        .unwrap();

        (uuid_to_name, results, pr_details)
    };

    // --- Sanity: before any correction, PR 1's deletion scores as a
    // plain Removed charge and PR 2's addition as a plain New charge. ---
    let (_, _, sanity_pr_details) = run_scan(&client, &weighted_loc);
    let scored = &sanity_pr_details["{alice}"]["repo"];
    assert_eq!(scored.len(), 2);
    assert!(
        scored
            .iter()
            .find(|p| p.id == 1)
            .unwrap()
            .weighted_loc
            .as_ref()
            .unwrap()
            .result
            .removed_points
            > 0.0,
        "sanity: PR 1's deletion must have scored as Removed before any correction"
    );
    assert!(
        scored
            .iter()
            .find(|p| p.id == 2)
            .unwrap()
            .weighted_loc
            .as_ref()
            .unwrap()
            .result
            .added_points
            > 0.0,
        "sanity: PR 2's addition must have scored as New before any correction"
    );

    // --- Flag absent: never call the correction pass at all. ---
    let (uuid_to_name, results, mut pr_details_flag_off) = run_scan(&client, &weighted_loc);
    let rows_flag_off = crate::build_rows::build_rows(
        &uuid_to_name,
        &results,
        &mut pr_details_flag_off,
        false,
        false,
        true,
    );
    let json_flag_off = serde_json::to_string(&rows_flag_off).unwrap();

    // A second, fully independent re-scan with the correction pass still
    // never invoked must be byte-identical: nothing about skipping
    // `--cross-pr-move-detect` is nondeterministic.
    let (uuid_to_name_again, results_again, mut pr_details_flag_off_again) =
        run_scan(&client, &weighted_loc);
    let rows_flag_off_again = crate::build_rows::build_rows(
        &uuid_to_name_again,
        &results_again,
        &mut pr_details_flag_off_again,
        false,
        false,
        true,
    );
    assert_eq!(
        json_flag_off,
        serde_json::to_string(&rows_flag_off_again).unwrap(),
        "with --cross-pr-move-detect absent, output must be byte-identical across runs"
    );

    let unflagged_removed = pr_details_flag_off["{alice}"]["repo"]
        .iter()
        .find(|p| p.id == 1)
        .unwrap()
        .weighted_loc
        .as_ref()
        .unwrap();
    assert!(
        unflagged_removed.result.removed_points > 0.0,
        "flag absent: PR 1's removed_points must stay a plain Removed charge"
    );
    assert_eq!(
        unflagged_removed.metadata.moved_lines_cross_pr, 0,
        "flag absent: moved_lines_cross_pr must stay 0 with the pass never invoked"
    );

    // --- Flag present: run the correction pass on its own fresh scan. ---
    let (uuid_to_name_on, results_on, mut pr_details_flag_on) = run_scan(&client, &weighted_loc);
    let spans = crate::weighted_loc::collect_cross_pr_spans(&pr_details_flag_on);
    let outcomes = crate::weighted_loc::detect_cross_pr_moves(
        &spans,
        &weighted_loc.weights.cross_pr_move,
        &weighted_loc.weights,
    );
    crate::weighted_loc::apply_cross_pr_corrections(
        &mut pr_details_flag_on,
        &spans,
        &outcomes,
        &weighted_loc.weights,
    );

    let corrected_removed = pr_details_flag_on["{alice}"]["repo"]
        .iter()
        .find(|p| p.id == 1)
        .unwrap()
        .weighted_loc
        .as_ref()
        .unwrap();
    let corrected_added = pr_details_flag_on["{alice}"]["repo"]
        .iter()
        .find(|p| p.id == 2)
        .unwrap()
        .weighted_loc
        .as_ref()
        .unwrap();
    assert_eq!(
        corrected_removed.result.removed_points, 0.0,
        "flag present: the matched deletion's removed_points must resolve to a move, not a Removed charge"
    );
    assert!(
        corrected_removed.metadata.moved_lines_cross_pr > 0
            || corrected_added.metadata.moved_lines_cross_pr > 0,
        "flag present: at least one side of the matched pair must carry moved_lines_cross_pr"
    );
    let file = &corrected_added.result.per_file["new_shipping.py"];
    for (points, artifact, raw) in [
        (
            corrected_added.result.added_points,
            &corrected_added.result.by_artifact,
            &corrected_added.result.raw_grid,
        ),
        (file.added_points, &file.by_artifact, &file.raw_grid),
    ] {
        assert!(points > 0.0);
        assert!((points - artifact.production).abs() < 1e-9);
        assert!(raw[&crate::weighted_loc::Bucket::New].production.abs() < 1e-9);
        assert!(raw[&crate::weighted_loc::Bucket::Move].production > 0.0);
    }

    let rows_flag_on = crate::build_rows::build_rows(
        &uuid_to_name_on,
        &results_on,
        &mut pr_details_flag_on,
        false,
        false,
        true,
    );
    let json_flag_on = serde_json::to_string(&rows_flag_on).unwrap();
    assert_ne!(
        json_flag_off, json_flag_on,
        "flag present must visibly change rendered output versus flag absent"
    );
}

/// `COPY_FROM_UNTOUCHED_CODE_DETECTION_PLAN.md`'s `--copy-detect`
/// analogue of the `--cross-pr-move-detect` test just above: one real PR
/// adds a brand-new file whose content is a byte-for-byte copy of a file
/// that already exists elsewhere in the repo tree and that no PR ever
/// touched, so the addition becomes a genuine `New`-origin
/// `UnresolvedSpan` (not hand-built) before `run_copy_detect` ever sees
/// it. Proves `run_copy_detect`'s own zero-default-behavior-change
/// contract (`ScoringMetadata::copied_lines`'s doc comment):
///   1. with `run_copy_detect` never invoked (flag absent), the scored
///      output is exactly what plain `scan_all_repos` + `build_rows`
///      always produced -- deterministic, un-adjusted New points and
///      zero `copied_lines`;
///   2. with `run_copy_detect` invoked (flag present) on an
///      independently re-scanned `pr_details`, the addition resolves to
///      a copy: `copied_lines` becomes non-zero and the serialized row
///      output differs from (1).
#[test]
fn copy_detect_flag_off_is_byte_identical_flag_on_resolves_the_copy() {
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
                {"id": 1, "state": "MERGED", "title": "add shipping cost helper",
                 "updated_on": "2026-01-01T00:00:00Z",
                 "author": {"uuid": "{alice}", "display_name": "Alice"},
                 "source": {"commit": {"hash": "src1"}},
                 "destination": {"branch": {"name": "main"}, "commit": {"hash": "dst1"}}}
            ]}"#,
        )
        .create();

    // PR 1 adds a brand-new file whose content is a verbatim copy of
    // `shipping_lib.rs`, which already exists in the repo tree at `dst1`
    // and which this PR's own diff never touches.
    let copied_text = "fn compute_shipping_cost(weight: f64, distance: f64, surcharge: bool, priority: bool) -> f64 {\n\
         \u{20}   let base_fee = 5.0;\n\
         \u{20}   let rate_per_unit = 0.75;\n\
         \u{20}   let mut total = base_fee + rate_per_unit * weight * distance;\n\
         \u{20}   if surcharge {\n\
         \u{20}       total = total + 2.5;\n\
         \u{20}   }\n\
         \u{20}   if priority {\n\
         \u{20}       total = total + 4.0;\n\
         \u{20}   }\n\
         \u{20}   if distance > 100.0 {\n\
         \u{20}       total = total + 1.0;\n\
         \u{20}   }\n\
         \u{20}   if weight > 50.0 {\n\
         \u{20}       total = total + 1.5;\n\
         \u{20}   }\n\
         \u{20}   if weight > 200.0 {\n\
         \u{20}       total = total + 3.25;\n\
         \u{20}   }\n\
         \u{20}   return total;\n\
         }\n";
    let _diffstat1 = server
        .mock("GET", "/repositories/ws/repo/pullrequests/1/diffstat")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(
            r#"{"values": [
                {"status": "added", "lines_added": 21, "lines_removed": 0,
                 "new": {"path": "new_shipping.rs"}}
            ]}"#,
        )
        .create();
    let diff_body = format!(
        "diff --git a/new_shipping.rs b/new_shipping.rs\n\
         new file mode 100644\n\
         --- /dev/null\n\
         +++ b/new_shipping.rs\n\
         @@ -0,0 +1,21 @@\n{}",
        copied_text
            .lines()
            .map(|line| format!("+{line}\n"))
            .collect::<String>()
    );
    let _diff1 = server
        .mock("GET", "/repositories/ws/repo/pullrequests/1/diff")
        .with_status(200)
        .with_body(diff_body)
        .create();

    // The destination reference gives three identical hints, but the
    // merge base confirms only a different, preexisting path.
    let _base = server
        .mock("GET", "/repositories/ws/repo/merge-base/src1..dst1")
        .with_body(r#"{"hash":"base1"}"#)
        .create();
    let _tree_root = server
        .mock("GET", "/repositories/ws/repo/src/dst1/")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(
            r#"{"values": [
          {"type": "commit_file", "path": "shipping_lib.rs"},
          {"type": "commit_file", "path": "new_shipping.rs"},
          {"type": "commit_file", "path": "later.rs"}
        ]}"#,
        )
        .create();
    let _tree_content = server
        .mock("GET", "/repositories/ws/repo/src/dst1/shipping_lib.rs")
        .with_status(200)
        .with_body(copied_text)
        .create();
    let _later_hint = server
        .mock("GET", "/repositories/ws/repo/src/dst1/later.rs")
        .with_body(copied_text)
        .create();
    let _self_hint = server
        .mock("GET", "/repositories/ws/repo/src/dst1/new_shipping.rs")
        .with_body(copied_text)
        .create();
    let _later = server
        .mock("GET", "/repositories/ws/repo/src/base1/later.rs")
        .with_status(404)
        .create();
    let historical = server
        .mock("GET", "/repositories/ws/repo/src/base1/shipping_lib.rs")
        .with_body(copied_text)
        .create();
    let same_path = server
        .mock("GET", "/repositories/ws/repo/src/base1/new_shipping.rs")
        .with_body(copied_text)
        .expect(0)
        .create();

    let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
    let weights = crate::weighted_loc::EffortWeights::default();
    let weighted_loc = WeightedLocConfig::new(true, weights).unwrap();

    type ScanOutput = (
        HashMap<String, String>,
        HashMap<String, HashMap<String, RepoStats>>,
        HashMap<String, HashMap<String, Vec<PrDetail>>>,
    );
    let run_scan = |client: &BitbucketClient, weighted_loc: &WeightedLocConfig| -> ScanOutput {
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("{alice}".to_string(), "Alice".to_string());
        let mut raw_uuid_idents = HashSet::new();
        let matcher = ExcludeMatcher::new(&[]).unwrap();
        let test_matcher = ExcludeMatcher::new(&[]).unwrap();
        let styles = CommentStyleTable::built_in();
        let mut cache: Cache = HashMap::new();
        let mut results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        let repos = vec!["repo".to_string()];

        scan_all_repos(
            client,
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
            weighted_loc,
            &ThreadPool::new(2),
            1,
            |_c| Ok(()),
            || {},
        )
        .unwrap();

        (uuid_to_name, results, pr_details)
    };

    // --- Sanity: before any correction, PR 1's addition scores as a
    // plain New charge. ---
    let (_, _, sanity_pr_details) = run_scan(&client, &weighted_loc);
    let scored = &sanity_pr_details["{alice}"]["repo"];
    assert_eq!(scored.len(), 1);
    assert!(
        scored[0].weighted_loc.as_ref().unwrap().result.added_points > 0.0,
        "sanity: PR 1's addition must have scored as New before any correction"
    );
    assert_eq!(
        scored[0]
            .weighted_loc
            .as_ref()
            .unwrap()
            .metadata
            .copied_lines,
        0,
        "sanity: copied_lines must be 0 before any correction"
    );

    // --- Flag absent: never call `run_copy_detect` at all. ---
    let (uuid_to_name, results, mut pr_details_flag_off) = run_scan(&client, &weighted_loc);
    let rows_flag_off = crate::build_rows::build_rows(
        &uuid_to_name,
        &results,
        &mut pr_details_flag_off,
        false,
        false,
        true,
    );
    let json_flag_off = serde_json::to_string(&rows_flag_off).unwrap();

    // A second, fully independent re-scan with `run_copy_detect` still
    // never invoked must be byte-identical: nothing about skipping
    // `--copy-detect` is nondeterministic.
    let (uuid_to_name_again, results_again, mut pr_details_flag_off_again) =
        run_scan(&client, &weighted_loc);
    let rows_flag_off_again = crate::build_rows::build_rows(
        &uuid_to_name_again,
        &results_again,
        &mut pr_details_flag_off_again,
        false,
        false,
        true,
    );
    assert_eq!(
        json_flag_off,
        serde_json::to_string(&rows_flag_off_again).unwrap(),
        "with --copy-detect absent, output must be byte-identical across runs"
    );

    let unflagged = pr_details_flag_off["{alice}"]["repo"][0]
        .weighted_loc
        .as_ref()
        .unwrap();
    assert!(
        unflagged.result.added_points > 0.0,
        "flag absent: PR 1's addition must stay a plain New charge"
    );
    assert_eq!(
        unflagged.metadata.copied_lines, 0,
        "flag absent: copied_lines must stay 0 with run_copy_detect never invoked"
    );

    // --- Flag present: run `run_copy_detect` on its own fresh scan. ---
    let (uuid_to_name_on, results_on, mut pr_details_flag_on) = run_scan(&client, &weighted_loc);
    let pool = ThreadPool::new(2);
    let mut cache_on: Cache = HashMap::new();
    let exclude = ExcludeMatcher::new(&[]).unwrap();
    crate::weighted_loc::run_copy_detect(
        &client,
        "ws",
        &mut pr_details_flag_on,
        &exclude,
        &weighted_loc.weights,
        &pool,
        &mut cache_on,
        &HashSet::new(),
    );

    let corrected = pr_details_flag_on["{alice}"]["repo"][0]
        .weighted_loc
        .as_ref()
        .unwrap();
    assert!(
        corrected.metadata.copied_lines > 0,
        "flag present: the matched addition must carry a non-zero copied_lines"
    );
    let copy = corrected
        .provenance
        .evidence
        .iter()
        .find(|e| !e.copy_sources.is_empty())
        .unwrap();
    assert_eq!(copy.copy_sources.len(), 1);
    assert_eq!(copy.copy_sources[0].path, "shipping_lib.rs");
    assert_eq!(copy.copy_sources[0].commit, "base1");
    let file = &corrected.result.per_file["new_shipping.rs"];
    assert_eq!(file.added_points, corrected.result.added_points);
    assert_eq!(file.copied_lines, corrected.metadata.copied_lines);
    let copy_bucket = crate::weighted_loc::Bucket::Copy;
    let copy_units = file.raw_grid[&copy_bucket].production;
    assert!(copy_units > 0.0);
    let by_shape = &file.raw_grid_by_shape[&copy_bucket];
    assert!(
        (by_shape.plain.production + by_shape.branch.production + by_shape.nested.production
            - copy_units)
            .abs()
            < 1e-9
    );
    assert!((file.neutral_content_grid[&copy_bucket].code - copy_units).abs() < 1e-9);
    historical.assert();
    same_path.assert();

    let rows_flag_on = crate::build_rows::build_rows(
        &uuid_to_name_on,
        &results_on,
        &mut pr_details_flag_on,
        false,
        false,
        true,
    );
    let json_flag_on = serde_json::to_string(&rows_flag_on).unwrap();
    assert_ne!(
        json_flag_off, json_flag_on,
        "flag present must visibly change rendered output versus flag absent"
    );

    // The standalone workbook exposes verified sources even without
    // --file-details. Verify the commit-pinned hyperlink, not just totals.
    let evidence =
        crate::emit::evidence::collect(&pr_details_flag_on, &weighted_loc.weights, false, "ws");
    let path = std::env::temp_dir().join(format!("copy-evidence-{}.xlsx", std::process::id()));
    crate::emit::emit(
        &rows_flag_on,
        crate::cli::OutputFormat::Xlsx,
        path.to_str(),
        false,
        crate::cli::HtmlUi::Modern,
        &weighted_loc.weights,
        Some(&evidence),
    )
    .unwrap();
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    let mut xlsx = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut workbook = String::new();
    std::io::Read::read_to_string(&mut xlsx.by_name("xl/workbook.xml").unwrap(), &mut workbook)
        .unwrap();
    assert!(workbook.contains("Copy Sources"));
    let mut relationships = String::new();
    for i in 0..xlsx.len() {
        let mut member = xlsx.by_index(i).unwrap();
        if member
            .name()
            .is_ok_and(|name| name.starts_with("xl/worksheets/_rels/"))
        {
            std::io::Read::read_to_string(&mut member, &mut relationships).unwrap();
        }
    }
    assert!(relationships.contains("https://bitbucket.org/ws/repo/src/base1/shipping_lib.rs"));
}
