#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::dashboard::store::{connect, migrate};

async fn test_pool() -> SqlitePool {
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    pool
}

fn hunk(diff: &str) -> CachedHunk {
    let mut original_snapshots = HashMap::new();
    original_snapshots.insert("f.c".to_string(), Some("int a;\n".to_string()));
    CachedHunk {
        diff_text: diff.to_string(),
        original_snapshots,
    }
}

#[tokio::test]
async fn miss_when_never_cached() {
    let pool = test_pool().await;
    let found = get_cached(&pool, "ws", "repo", 1, "src", "dest")
        .await
        .unwrap();
    assert!(found.is_none());
}

#[tokio::test]
async fn hit_round_trips_diff_text_and_snapshots() {
    let pool = test_pool().await;
    store(&pool, "ws", "repo", 1, "src", "dest", &hunk("diff --git a/f.c b/f.c"))
        .await
        .unwrap();

    let found = get_cached(&pool, "ws", "repo", 1, "src", "dest")
        .await
        .unwrap()
        .expect("should be a cache hit");
    assert_eq!(found.diff_text, "diff --git a/f.c b/f.c");
    assert_eq!(
        found.original_snapshots.get("f.c"),
        Some(&Some("int a;\n".to_string()))
    );
}

#[tokio::test]
async fn stale_commit_hashes_are_a_miss_not_an_error() {
    let pool = test_pool().await;
    store(&pool, "ws", "repo", 1, "src", "dest", &hunk("diff --git a/f.c b/f.c"))
        .await
        .unwrap();

    // Same PR, but the PR's commits moved on (force-push/new base merge)
    // since this was cached.
    let found = get_cached(&pool, "ws", "repo", 1, "src-new", "dest")
        .await
        .unwrap();
    assert!(found.is_none());
}

#[tokio::test]
async fn store_overwrites_a_previous_entry_for_the_same_pr() {
    let pool = test_pool().await;
    store(&pool, "ws", "repo", 1, "src", "dest", &hunk("old diff"))
        .await
        .unwrap();
    store(&pool, "ws", "repo", 1, "src2", "dest2", &hunk("new diff"))
        .await
        .unwrap();

    assert!(
        get_cached(&pool, "ws", "repo", 1, "src", "dest")
            .await
            .unwrap()
            .is_none(),
        "the old commit-hash pair must no longer hit"
    );
    let found = get_cached(&pool, "ws", "repo", 1, "src2", "dest2")
        .await
        .unwrap()
        .expect("new commit-hash pair should hit");
    assert_eq!(found.diff_text, "new diff");
}
