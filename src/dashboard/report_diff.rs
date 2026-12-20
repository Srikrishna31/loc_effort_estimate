//! Persist presentation-only diff metadata separately from rescore inputs.
//! A verified diff can be reused across weights and report publications.
use crate::bitbucket::BitbucketClient;
use crate::emit::evidence::{
    ReviewInput,
    source::{FileDiff, parse_metadata},
};
use crate::weighted_loc::diff_fingerprint;
use anyhow::{Context, Result};
use sqlx::SqlitePool;
use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use tokio::sync::Mutex;

pub(super) type Files = BTreeMap<String, FileDiff>;

pub(super) fn metadata_fingerprint(diff_fingerprint: &str) -> String {
    format!("inline-comments-v1:{diff_fingerprint}")
}

#[derive(Default)]
pub(super) struct Cache {
    // Bound the lock table and coalesce concurrent misses for one PR.
    locks: [Mutex<()>; 32],
}

impl Cache {
    pub(super) async fn files(
        &self,
        pool: &SqlitePool,
        client: &BitbucketClient,
        workspace: &str,
        input: ReviewInput,
    ) -> Result<Option<Files>> {
        let mut hash = DefaultHasher::new();
        (workspace, &input.repo, input.pr_id).hash(&mut hash);
        let index = (hash.finish() % self.locks.len() as u64) as usize;
        let _guard = self.locks[index].lock().await;
        let pr_id = i64::try_from(input.pr_id).context("invalid report PR number")?;
        // Old metadata lacks the inline-comment token split. Keep input
        // verification on the raw diff fingerprint, not this cache key.
        let metadata_fingerprint = metadata_fingerprint(&input.fingerprint);
        let cached: Option<String> = sqlx::query_scalar(
            "SELECT files_json FROM report_diff_cache \
             WHERE workspace = ? AND repo = ? AND pr_id = ? AND fingerprint = ?",
        )
        .bind(workspace)
        .bind(&input.repo)
        .bind(pr_id)
        .bind(&metadata_fingerprint)
        .fetch_optional(pool)
        .await
        .context("reading report diff cache")?;

        let mut files: Files = if let Some(json) = cached {
            serde_json::from_str(&json).context("decoding report diff cache")?
        } else {
            let cached_diff = super::raw_hunk_cache::get_cached(
                pool,
                workspace,
                &input.repo,
                pr_id,
                &input.source_commit_hash,
                &input.dest_commit_hash,
            )
            .await?
            .map(|hunk| hunk.diff_text);
            let client = client.clone();
            let workspace_owned = workspace.to_owned();
            let repo = input.repo.clone();
            let id = input.pr_id;
            let fingerprint = input.fingerprint.clone();
            let files = tokio::task::spawn_blocking(move || -> Result<Option<Files>> {
                if let Some(diff) = cached_diff
                    && diff_fingerprint(&diff) == fingerprint
                {
                    return Ok(Some(parse_metadata(&diff)));
                }
                let diff = client.fetch_pr_diff(&workspace_owned, &repo, id)?;
                Ok((diff_fingerprint(&diff) == fingerprint).then(|| parse_metadata(&diff)))
            })
            .await
            .context("loading the report diff")??;
            let Some(files) = files else {
                return Ok(None);
            };
            sqlx::query(
                "INSERT INTO report_diff_cache (workspace, repo, pr_id, fingerprint, files_json) \
                 VALUES (?, ?, ?, ?, ?) ON CONFLICT (workspace, repo, pr_id) DO UPDATE SET \
                 fingerprint = excluded.fingerprint, files_json = excluded.files_json",
            )
            .bind(workspace)
            .bind(&input.repo)
            .bind(pr_id)
            .bind(&metadata_fingerprint)
            .bind(serde_json::to_string(&files)?)
            .execute(pool)
            .await
            .context("writing report diff cache")?;
            files
        };
        files.retain(|path, file| {
            if let Some(test) = input.files.get(path) {
                file.is_test = *test;
                true
            } else {
                false
            }
        });
        Ok(Some(files))
    }
}
