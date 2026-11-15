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
