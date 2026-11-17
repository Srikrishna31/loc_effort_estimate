//! Copy-from-untouched-code detection
//! (`COPY_FROM_UNTOUCHED_CODE_DETECTION_PLAN.md`): finds a PR's near-
//! verbatim copies of content that already exists elsewhere in the repo
//! tree and was never touched by any PR's diff, so `cross_pr_move.rs`'s
//! delete-then-readd matching (which can only ever see content *some*
//! PR's diff touched) structurally cannot catch it. Only runs when
//! `--copy-detect` is passed (`CopyDetectParams`, `types.rs`); not yet
//! wired into the CLI/scan pipeline.
//!
//! This module currently implements the plan's Step 3 ("tree-walk +
//! fetch"): `walk_repo_tree` recursively lists a repo's tree at one
//! commit via `BitbucketClient::fetch_tree_entries`, applying the same
//! `ExcludeMatcher` used for diffstat filtering and enforcing
//! `CopyDetectParams::copy_detect_max_tree_files` as a per-repo hard cap
//! (plan sub-decision E: log + skip the whole repo over the cap, not a
//! partial index or a hard failure -- see `TreeWalkOutcome::
//! LimitExceeded`); `fetch_tree_file_contents` then fetches every
//! surviving file's content concurrently on the shared worker pool, the
//! same shape as `fetch.rs`'s `fetch_diffstats`/`fetch_line_stats`. Step
//! 4 (shingle/MinHash/LSH index build over this output) is not
//! implemented yet.
use crate::bitbucket::{BitbucketClient, TreeEntryKind};
use crate::filters::ExcludeMatcher;
use anyhow::Result;
use std::collections::VecDeque;
use std::sync::mpsc;
use threadpool::ThreadPool;

/// Outcome of `walk_repo_tree`: every surviving file path (binary-
/// attributed and `ExcludeMatcher`-matched entries already dropped), or
/// a `LimitExceeded` marker the moment the surviving count would exceed
/// the configured cap -- the per-repo analogue of `SpanOutcome::
/// MatchingLimited`'s precedent (`move_detect.rs`): a budget-exhausted
/// outcome stays visible rather than being silently truncated.
#[allow(dead_code)] // reserved for copy-detect Step 4/5 wiring, not constructed outside tests yet
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TreeWalkOutcome {
    Paths(Vec<String>),
    LimitExceeded,
}

/// Recursively list every non-excluded, non-binary file path in `repo`'s
/// tree at `commit`, breadth-first from the root (`path = ""`) via an
/// explicit queue of pending directories -- each `commit_directory`
/// entry's own `path` feeds back into `fetch_tree_entries` rather than
/// the API's own `max_depth` (see that function's own doc for why).
/// Stops the moment the surviving file count would exceed `max_files`,
/// without walking any further subdirectories (plan sub-decision E: the
/// caller logs this as a documented limitation and skips copy-detection
/// for the whole repo, rather than indexing a silently-partial tree).
#[allow(dead_code)] // reserved for copy-detect Step 4/5 wiring, not called from the scan pipeline yet
pub(crate) fn walk_repo_tree(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    commit: &str,
    exclude: &ExcludeMatcher,
    max_files: u64,
) -> Result<TreeWalkOutcome> {
    let mut paths = Vec::new();
    let mut pending: VecDeque<String> = VecDeque::new();
    pending.push_back(String::new());

    while let Some(dir_path) = pending.pop_front() {
        let entries = client.fetch_tree_entries(workspace, repo, commit, &dir_path)?;
        for entry in entries {
            if exclude.is_excluded(&entry.path) {
                continue;
            }
            match entry.kind {
                TreeEntryKind::Directory => pending.push_back(entry.path),
                TreeEntryKind::File => {
                    if entry.is_binary {
                        continue;
                    }
                    paths.push(entry.path);
                    if paths.len() as u64 > max_files {
                        return Ok(TreeWalkOutcome::LimitExceeded);
                    }
                }
            }
        }
    }
    // Deterministic ordering for downstream index-build reproducibility
    // and for test assertions -- `pending`'s BFS order otherwise depends
    // on Bitbucket's own per-page entry ordering.
    paths.sort();
    Ok(TreeWalkOutcome::Paths(paths))
}

/// Fetch every surviving file path's full content at `commit`,
/// concurrently on `pool` -- same shape as `fetch.rs`'s
/// `fetch_diffstats`/`fetch_line_stats` (one shared `mpsc` channel, one
/// `pool.execute` per path). A `None` result (`fetch_file_content_at`'s
/// 404 case -- e.g. the file was deleted/moved in the narrow race
/// between the listing call and this fetch) is dropped rather than
/// erroring the whole walk; any other error still propagates and fails
/// the whole fetch.
#[allow(dead_code)] // reserved for copy-detect Step 4/5 wiring, not called from the scan pipeline yet
pub(crate) fn fetch_tree_file_contents(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    commit: &str,
    paths: Vec<String>,
    pool: &ThreadPool,
) -> Result<Vec<(String, String)>> {
    let (tx, rx) = mpsc::channel();

    for path in paths {
        let client = client.clone();
        let workspace = workspace.to_string();
        let repo = repo.to_string();
        let commit = commit.to_string();
        let tx = tx.clone();
        pool.execute(move || {
            let result = client.fetch_file_content_at(&workspace, &repo, &commit, &path);
            let _ = tx.send((path, result));
        });
    }
    drop(tx);

    let mut contents = Vec::new();
    for (path, result) in rx {
        if let Some(text) = result? {
            contents.push((path, text));
        }
    }
    // Same determinism rationale as `walk_repo_tree`'s sort -- fetch
    // completion order across pool workers is otherwise unspecified.
    contents.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(contents)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use mockito::Server;

    fn no_excludes() -> ExcludeMatcher {
        ExcludeMatcher::new(&[]).unwrap()
    }

    #[test]
    fn walk_repo_tree_recurses_into_nested_directories() {
        let mut server = Server::new();
        server
            .mock("GET", "/repositories/ws/repo/src/abc123/")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"type": "commit_directory", "path": "aeva"},
                    {"type": "commit_file", "path": "README.md"}
                ]}"#,
            )
            .create();
        server
            .mock("GET", "/repositories/ws/repo/src/abc123/aeva/")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"type": "commit_directory", "path": "aeva/math"},
                    {"type": "commit_file", "path": "aeva/mod.rs"}
                ]}"#,
            )
            .create();
        server
            .mock("GET", "/repositories/ws/repo/src/abc123/aeva/math/")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(r#"{"values": [{"type": "commit_file", "path": "aeva/math/vec3.rs"}]}"#)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let outcome =
            walk_repo_tree(&client, "ws", "repo", "abc123", &no_excludes(), 100).unwrap();

        assert_eq!(
            outcome,
            TreeWalkOutcome::Paths(vec![
                "README.md".to_string(),
                "aeva/math/vec3.rs".to_string(),
                "aeva/mod.rs".to_string(),
            ])
        );
    }

    #[test]
    fn walk_repo_tree_never_fetches_excluded_directories() {
        let mut server = Server::new();
        server
            .mock("GET", "/repositories/ws/repo/src/abc123/")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"type": "commit_directory", "path": "vendor"},
                    {"type": "commit_file", "path": "README.md"}
                ]}"#,
            )
            .create();
        // Asserted via `.expect(0)`: if the walk ever recurses into an
        // excluded directory, this mock being hit fails the test.
        let vendor_mock = server
            .mock("GET", "/repositories/ws/repo/src/abc123/vendor/")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(r#"{"values": []}"#)
            .expect(0)
            .create();

        let exclude = ExcludeMatcher::new(&["vendor".to_string()]).unwrap();
        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let outcome = walk_repo_tree(&client, "ws", "repo", "abc123", &exclude, 100).unwrap();

        vendor_mock.assert();
        assert_eq!(
            outcome,
            TreeWalkOutcome::Paths(vec!["README.md".to_string()])
        );
    }

    #[test]
    fn walk_repo_tree_returns_limit_exceeded_without_finishing_the_walk() {
        let mut server = Server::new();
        server
            .mock("GET", "/repositories/ws/repo/src/abc123/")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"type": "commit_file", "path": "a.rs"},
                    {"type": "commit_file", "path": "b.rs"},
                    {"type": "commit_file", "path": "c.rs"}
                ]}"#,
            )
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let outcome = walk_repo_tree(&client, "ws", "repo", "abc123", &no_excludes(), 2).unwrap();

        assert_eq!(outcome, TreeWalkOutcome::LimitExceeded);
    }

    #[test]
    fn walk_repo_tree_skips_binary_files() {
        let mut server = Server::new();
        server
            .mock("GET", "/repositories/ws/repo/src/abc123/")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"type": "commit_file", "path": "logo.png", "attributes": ["binary"]},
                    {"type": "commit_file", "path": "README.md"}
                ]}"#,
            )
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let outcome =
            walk_repo_tree(&client, "ws", "repo", "abc123", &no_excludes(), 100).unwrap();

        assert_eq!(
            outcome,
            TreeWalkOutcome::Paths(vec!["README.md".to_string()])
        );
    }

    #[test]
    fn fetch_tree_file_contents_fetches_every_surviving_path_concurrently() {
        let mut server = Server::new();
        server
            .mock("GET", "/repositories/ws/repo/src/abc123/a.rs")
            .with_status(200)
            .with_body("fn a() {}")
            .create();
        server
            .mock("GET", "/repositories/ws/repo/src/abc123/b.rs")
            .with_status(200)
            .with_body("fn b() {}")
            .create();
        server
            .mock("GET", "/repositories/ws/repo/src/abc123/gone.rs")
            .with_status(404)
            .with_body(r#"{"error": {"message": "not found"}}"#)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let pool = ThreadPool::new(4);
        let paths = vec![
            "a.rs".to_string(),
            "b.rs".to_string(),
            "gone.rs".to_string(),
        ];
        let contents =
            fetch_tree_file_contents(&client, "ws", "repo", "abc123", paths, &pool).unwrap();

        assert_eq!(
            contents,
            vec![
                ("a.rs".to_string(), "fn a() {}".to_string()),
                ("b.rs".to_string(), "fn b() {}".to_string()),
            ]
        );
    }
}
