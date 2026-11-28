//! Durable storage for the existing in-memory scan cache. Checkpoints are
//! transactional and only write entries changed by this run; a checkpoint
//! never replaces another scan's unrelated entries.
use super::{Cache, CacheEntry};
use anyhow::{Context, Result};
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug)]
pub(crate) struct ScanCheckpoint {
    pool: SqlitePool,
    workspace: String,
    saved: HashMap<String, String>,
}

impl ScanCheckpoint {
    pub(crate) async fn load_with_import(
        pool: SqlitePool,
        workspace: &str,
        legacy_path: &Path,
    ) -> Result<(Self, Cache)> {
        let (mut checkpoint, mut cache) = Self::load(pool, workspace).await?;
        if cache.is_empty() {
            let prefix = format!("{workspace}/");
            cache = super::load_legacy_cache(legacy_path)?;
            cache.retain(|key, _| key.starts_with(&prefix));
            checkpoint.save(&cache).await?;
        }
        Ok((checkpoint, cache))
    }

    pub(crate) async fn load(pool: SqlitePool, workspace: &str) -> Result<(Self, Cache)> {
        let rows: Vec<(String, String)> =
            sqlx::query_as("SELECT cache_key, entry_json FROM scan_cache WHERE workspace = ?")
                .bind(workspace)
                .fetch_all(&pool)
                .await
                .with_context(|| format!("reading scan checkpoint for '{workspace}'"))?;
        let mut entries = Cache::new();
        let mut saved = HashMap::new();
        for (key, json) in rows {
            let entry: CacheEntry = serde_json::from_str(&json)
                .with_context(|| format!("decoding scan-cache entry '{key}'"))?;
            // Compare subsequent serializations against the in-memory
            // form, rather than relying on map order in JSON from disk.
            saved.insert(key.clone(), serde_json::to_string(&entry)?);
            entries.insert(key, entry);
        }
        Ok((
            Self {
                pool,
                workspace: workspace.to_owned(),
                saved,
            },
            entries,
        ))
    }

    pub(crate) async fn save(&mut self, cache: &Cache) -> Result<()> {
        let mut changed = Vec::new();
        for (key, entry) in cache {
            let json = serde_json::to_string(entry)
                .with_context(|| format!("encoding scan-cache entry '{key}'"))?;
            if self.saved.get(key) != Some(&json) {
                changed.push((key, json));
            }
        }
        if changed.is_empty() {
            return Ok(());
        }

        let mut tx = self
            .pool
            .begin()
            .await
            .context("starting scan checkpoint")?;
        for (key, json) in &changed {
            sqlx::query(
                "INSERT INTO scan_cache (workspace, cache_key, entry_json) VALUES (?, ?, ?) \
                 ON CONFLICT (workspace, cache_key) DO UPDATE SET entry_json = excluded.entry_json",
            )
            .bind(&self.workspace)
            .bind(*key)
            .bind(json)
            .execute(&mut *tx)
            .await
            .with_context(|| format!("writing scan-cache entry '{key}'"))?;
        }
        tx.commit().await.context("committing scan checkpoint")?;
        self.saved
            .extend(changed.into_iter().map(|(key, json)| (key.clone(), json)));
        Ok(())
    }
}
