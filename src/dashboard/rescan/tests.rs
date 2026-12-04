#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::config::{FilterConfig, OutputConfig, ScopeConfig};
use mockito::Server;
use std::collections::HashMap;

fn test_config() -> Config {
    Config {
        scope: ScopeConfig {
            workspace: "ws".to_string(),
            repos: vec!["repo".to_string()],
            users: vec![],
            since: None,
            until: None,
        },
        filters: FilterConfig {
            exclude_patterns: None,
            test_file_patterns: None,
            dest_branch_patterns: None,
        },
        output: OutputConfig {
            comment_styles: HashMap::new(),
            modules: None,
            effort_weights: None,
        },
    }
}

fn sample_diff() -> String {
    [
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,2 +1,2 @@",
        "-int a = 1;",
        "+int a = 222222222;",
        " int b;",
        "",
    ]
    .join("\n")
}

/// Exit criterion from `ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 7:
/// "a second Tier‑2 rescan for the same PR completes with no Bitbucket
/// API call" -- no mock routes are registered here at all, so any
/// fetch attempt would 501 and fail the test via the propagated error.
#[test]
fn cache_hit_never_calls_bitbucket() {
    let server = Server::new();
    let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
    let config = test_config();
    let cached = CachedHunk {
        diff_text: sample_diff(),
        original_snapshots: HashMap::new(),
    };

    let (summary, fresh) = rescan_blocking(
        &client,
        &config,
        "ws",
        "repo",
        42,
        "merged",
        "src123",
        "dest456",
        Some(cached),
        EffortWeights::default(),
    )
    .unwrap();

    assert!(
        fresh.is_none(),
        "a cache hit must not produce a fresh entry to persist"
    );
    assert!(
        summary.unwrap().result.added_points > 0.0,
        "fixture must score something"
    );
}

#[test]
fn cache_miss_fetches_from_bitbucket_and_returns_a_fresh_entry() {
    let mut server = Server::new();
    let diff_mock = server
        .mock("GET", "/repositories/ws/repo/pullrequests/42/diff")
        .with_status(200)
        .with_body(sample_diff())
        .create();
    let diffstat_mock = server
        .mock("GET", "/repositories/ws/repo/pullrequests/42/diffstat")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(
            r#"{"values": [
                {"status": "added", "new": {"path": "f.c"}, "lines_added": 1, "lines_removed": 1}
            ]}"#,
        )
        .create();

    let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
    let config = test_config();

    let (summary, fresh) = rescan_blocking(
        &client,
        &config,
        "ws",
        "repo",
        42,
        "merged",
        "src123",
        "dest456",
        None,
        EffortWeights::default(),
    )
    .unwrap();

    diff_mock.assert();
    diffstat_mock.assert();
    let fresh = fresh.expect("a cache miss must return a fresh entry to persist");
    assert_eq!(fresh.diff_text, sample_diff());
    assert!(
        fresh.original_snapshots.is_empty(),
        "the only diffstat file is 'added', so no snapshot fetch is needed"
    );
    assert!(
        summary.unwrap().result.added_points > 0.0,
        "fixture must score something"
    );
}

#[test]
fn empty_merged_diff_is_unavailable_and_not_cached() {
    let mut server = Server::new();
    let diff = server
        .mock("GET", "/repositories/ws/repo/pullrequests/42/diff")
        .with_status(200)
        .with_body("")
        .create();
    let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
    let old_empty_cache_entry = CachedHunk {
        diff_text: String::new(),
        original_snapshots: HashMap::new(),
    };
    let (summary, fresh) = rescan_blocking(
        &client,
        &test_config(),
        "ws",
        "repo",
        42,
        "merged",
        "src123",
        "dest456",
        Some(old_empty_cache_entry),
        EffortWeights::default(),
    )
    .unwrap();
    diff.assert();
    assert!(summary.is_none());
    assert!(fresh.is_none());
}
