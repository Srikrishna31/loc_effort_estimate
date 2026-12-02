use crate::bitbucket::DiffstatFile;
#[cfg(test)]
use crate::comments::LineCounts;
use crate::comments::LineStatsFile;
use crate::weighted_loc::{RepoTreeIndex, WeightedLocSummary};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};

mod sqlite;
pub(crate) use sqlite::ScanCheckpoint;

/// On-disk cache entry. Stores the *raw* (unfiltered) per-file diffstat
/// entries rather than a pre-summed total, so changing `exclude_patterns`
/// or `--exclude` between runs never requires a cache wipe: filtering and
/// summarizing happen on every load, after the cache read. `line_stats` is
/// populated independently (only when --line-stats is used) and is absent
/// from entries written by a run that didn't request it.
///
/// `source_commit_hash`/`dest_commit_hash` record the PR's commit hashes
/// as of when `files`/`line_stats` were fetched. A merged/closed PR's
/// hashes never change once merged, so this never invalidates those; an
/// *open* PR can get new commits between scans (a force-push, or just a
/// fresh push) while keeping the same `pr_id`, which `files`/`line_stats`
/// alone have no way to detect. `cached_files`/`cached_line_stats` treat
/// a hash mismatch -- or an absent hash, i.e. an entry written before
/// this field existed -- as a plain cache miss, never a silently-reused
/// stale diffstat. `weighted_loc` doesn't need its own copy of these: its
/// `WeightedLocCacheEntry::summary.provenance.comparison` already carries
/// the exact hash pair it was scored against (`cached_weighted_loc`
/// checks that directly).
///
/// `weighted_loc` is populated independently too (only when
/// `--weighted-loc` is used), but unlike `files`/`line_stats` its
/// presence alone is **not** sufficient for a cache hit: a stored
/// `WeightedLocCacheEntry`'s `config_fingerprint`/`algorithm_version`
/// must also match the current run's (see `cached_weighted_loc`), since a
/// weighted-loc score can go stale from a config edit or an algorithm
/// version bump, not just from `--exclude`-style filtering (which
/// `files`/`line_stats` re-derive on every load regardless).
///
/// `Legacy` matches the old v1 format (`[added, removed]`) produced by
/// earlier versions of this tool; entries in that shape are treated as a
/// cache miss (see `cached_files`) rather than an error, so an old cache
/// file upgrades itself one PR at a time instead of needing to be deleted.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CacheEntry {
    V2 {
        v: u8,
        files: Vec<DiffstatFile>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        line_stats: Option<Vec<LineStatsFile>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        weighted_loc: Option<Box<WeightedLocCacheEntry>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_commit_hash: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dest_commit_hash: Option<String>,
    },
    /// Copy-detect's Step 4 index (`COPY_FROM_UNTOUCHED_CODE_DETECTION_PLAN.md`),
    /// keyed separately from a PR's own `cache_key` -- see
    /// `tree_index_cache_key` -- since a `RepoTreeIndex` is scoped to a
    /// `(workspace, repo, commit)`, not to one PR. Its JSON shape (an
    /// object with `v`/`index`, no `files`) never structurally matches
    /// `V2` (which requires `files`), so adding this variant can't
    /// change how an existing `V2`/`Legacy` entry round-trips.
    TreeIndex {
        v: u8,
        index: RepoTreeIndex,
    },
    CopyTreePaths {
        copy_paths: Vec<String>,
    },
    CopyMergeBase {
        copy_base: String,
    },
    Legacy(i64, i64),
}

/// `--weighted-loc`'s cached scoring result, alongside the exact
/// `config_fingerprint`/`algorithm_version` it was computed against --
/// see `CacheEntry`'s own doc comment for why this pair (not just key
/// presence) gates a cache hit. Duplicates `summary`'s own
/// `config_fingerprint`/`algorithm_version` fields deliberately, so
/// `cached_weighted_loc` can reject a stale entry without needing any
/// other context about "what the current run's effective config is"
/// beyond the two values it's already given.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct WeightedLocCacheEntry {
    pub(crate) summary: WeightedLocSummary,
    pub(crate) config_fingerprint: u64,
    pub(crate) algorithm_version: u32,
}

pub type Cache = HashMap<String, CacheEntry>;

/// Append to the config's full name so `report.yml` and `report.yaml`
/// do not share a cache. Resolve the actual config file first so callers
/// can use relative, absolute, or symlinked paths to it.
pub(crate) fn paths_for_config(config: &Path) -> Result<(PathBuf, PathBuf)> {
    let mut path = config
        .canonicalize()
        .with_context(|| format!("locating config '{}'", config.display()))?
        .into_os_string();
    let mut legacy = path.clone();
    legacy.push(".cache.json");
    path.push(".cache.sqlite");
    Ok((PathBuf::from(path), PathBuf::from(legacy)))
}

/// Do not let an output file overwrite the automatically reserved cache.
pub(crate) fn reject_output_path(cache_path: &Path, output: &Path) -> Result<()> {
    fn resolve(path: &Path) -> io::Result<PathBuf> {
        path.canonicalize().or_else(|_| {
            let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
            parent
                .unwrap_or_else(|| Path::new("."))
                .canonicalize()
                .map(|p| p.join(path.file_name().unwrap_or_default()))
        })
    }
    if let (Ok(cache_path), Ok(output_path)) = (resolve(cache_path), resolve(output)) {
        let same_path = if cfg!(windows) {
            output_path
                .as_os_str()
                .eq_ignore_ascii_case(cache_path.as_os_str())
        } else {
            output_path == cache_path
        };
        anyhow::ensure!(
            !same_path,
            "output path '{}' is reserved for the automatic cache",
            output.display()
        );
    }
    Ok(())
}

pub(crate) fn load_legacy_cache(path: &Path) -> Result<Cache> {
    match fs::File::open(path) {
        Ok(file) => serde_json::from_reader(BufReader::new(file)).with_context(|| {
            format!(
                "reading legacy cache '{}' (move it aside to skip import)",
                path.display()
            )
        }),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Cache::new()),
        Err(err) => Err(err).with_context(|| format!("opening cache '{}'", path.display())),
    }
}

/// Returns the raw per-file diffstat entries for `cache_key` if present in
/// the current (v2) cache format *and* still fresh against `pr`'s current
/// `source_commit_hash`/`dest_commit_hash` -- a mismatch on either (or an
/// entry from before these fields existed) is a cache miss, same as an
/// absent key or a legacy v1 entry, so the caller re-fetches instead of
/// serving a diffstat computed against different commits (see
/// `CacheEntry`'s own doc comment).
pub fn cached_files(
    cache: &Cache,
    cache_key: &str,
    source_commit_hash: &str,
    dest_commit_hash: &str,
) -> Option<Vec<DiffstatFile>> {
    match cache.get(cache_key) {
        Some(CacheEntry::V2 {
            v: 2,
            files,
            source_commit_hash: Some(cached_source),
            dest_commit_hash: Some(cached_dest),
            ..
        }) if cached_source == source_commit_hash && cached_dest == dest_commit_hash => {
            Some(files.clone())
        }
        _ => None,
    }
}

/// Stores `files` for `cache_key` against `source_commit_hash`/
/// `dest_commit_hash`. An existing entry's `line_stats`/`weighted_loc`
/// carry forward only if they were cached against the *same* commit pair
/// -- a hash change (an open PR got new commits since it was last
/// fetched) drops them instead of silently keeping data scored off a
/// different diff.
pub fn store_cache_files(
    cache: &mut Cache,
    cache_key: String,
    files: Vec<DiffstatFile>,
    source_commit_hash: String,
    dest_commit_hash: String,
) {
    let (line_stats, weighted_loc) = match cache.get(&cache_key) {
        Some(CacheEntry::V2 {
            line_stats,
            weighted_loc,
            source_commit_hash: cached_source,
            dest_commit_hash: cached_dest,
            ..
        }) if cached_source.as_deref() == Some(source_commit_hash.as_str())
            && cached_dest.as_deref() == Some(dest_commit_hash.as_str()) =>
        {
            (line_stats.clone(), weighted_loc.clone())
        }
        _ => (None, None),
    };
    cache.insert(
        cache_key,
        CacheEntry::V2 {
            v: 2,
            files,
            line_stats,
            weighted_loc,
            source_commit_hash: Some(source_commit_hash),
            dest_commit_hash: Some(dest_commit_hash),
        },
    );
}

/// Returns the cached per-file comment/source/blank line stats for
/// `cache_key` if still fresh against `source_commit_hash`/
/// `dest_commit_hash`, else `None` (key absent, present without a
/// `line_stats` entry yet, a hash mismatch/missing hash, or a legacy v1
/// entry) -- mirrors `cached_files`'s own invalidation rule.
pub fn cached_line_stats(
    cache: &Cache,
    cache_key: &str,
    source_commit_hash: &str,
    dest_commit_hash: &str,
) -> Option<Vec<LineStatsFile>> {
    match cache.get(cache_key) {
        Some(CacheEntry::V2 {
            v: 2,
            line_stats: Some(ls),
            source_commit_hash: Some(cached_source),
            dest_commit_hash: Some(cached_dest),
            ..
        }) if cached_source == source_commit_hash && cached_dest == dest_commit_hash => {
            Some(ls.clone())
        }
        _ => None,
    }
}

/// Attach line_stats to an existing v2 cache entry for `cache_key`
/// (creating a bare one first if diffstat hasn't been cached for it yet)
/// -- only reuses the existing entry when its stored hashes already
/// match `source_commit_hash`/`dest_commit_hash` (always true in
/// practice: diffstat is always fetched/stored for a PR before its line
/// stats are); a mismatch starts a fresh bare entry instead, same as a
/// missing key.
pub fn store_cache_line_stats(
    cache: &mut Cache,
    cache_key: String,
    line_stats: Vec<LineStatsFile>,
    source_commit_hash: String,
    dest_commit_hash: String,
) {
    match cache.get_mut(&cache_key) {
        Some(CacheEntry::V2 {
            line_stats: existing,
            source_commit_hash: cached_source,
            dest_commit_hash: cached_dest,
            ..
        }) if cached_source.as_deref() == Some(source_commit_hash.as_str())
            && cached_dest.as_deref() == Some(dest_commit_hash.as_str()) =>
        {
            *existing = Some(line_stats);
        }
        _ => {
            cache.insert(
                cache_key,
                CacheEntry::V2 {
                    v: 2,
                    files: Vec::new(),
                    line_stats: Some(line_stats),
                    weighted_loc: None,
                    source_commit_hash: Some(source_commit_hash),
                    dest_commit_hash: Some(dest_commit_hash),
                },
            );
        }
    }
}

/// Returns the cached `--weighted-loc` summary for `cache_key` if present
/// *and* still fresh against the current run's `config_fingerprint`/
/// `ALGORITHM_VERSION` *and* `source_commit_hash`/`dest_commit_hash` -- a
/// mismatch on any of the four (a config edit, an algorithm version
/// bump, the PR's commits having moved since it was scored, or a legacy/
/// absent entry) is a cache miss, per `CacheEntry`'s own doc comment,
/// never a silently-reused stale score. The commit-hash pair is read off
/// the cached summary's own `provenance.comparison` (already recorded by
/// `score_pr_diff`) rather than a separate stored field -- see
/// `CacheEntry`'s doc comment for why `weighted_loc` doesn't need its own
/// copy.
pub(crate) fn cached_weighted_loc(
    cache: &Cache,
    cache_key: &str,
    config_fingerprint: u64,
    source_commit_hash: &str,
    dest_commit_hash: &str,
) -> Option<WeightedLocSummary> {
    match cache.get(cache_key) {
        Some(CacheEntry::V2 {
            v: 2,
            weighted_loc: Some(entry),
            ..
        }) if entry.config_fingerprint == config_fingerprint
            && entry.algorithm_version == crate::weighted_loc::ALGORITHM_VERSION
            && entry.summary.provenance.comparison.source_commit_hash == source_commit_hash
            && entry.summary.provenance.comparison.dest_commit_hash == dest_commit_hash =>
        {
            Some(entry.summary.clone())
        }
        _ => None,
    }
}

/// Attach a `--weighted-loc` summary to an existing v2 cache entry for
/// `cache_key`, creating a bare one first if diffstat hasn't been cached
/// for it yet -- mirrors `store_cache_line_stats`. The bare-entry path
/// leaves `source_commit_hash`/`dest_commit_hash` unset: `weighted_loc`'s
/// own freshness is gated independently via its summary's
/// `provenance.comparison` (see `cached_weighted_loc`), not these two
/// top-level fields, which only gate `files`/`line_stats`.
pub(crate) fn store_cache_weighted_loc(
    cache: &mut Cache,
    cache_key: String,
    summary: WeightedLocSummary,
    config_fingerprint: u64,
) {
    let entry = WeightedLocCacheEntry {
        summary,
        config_fingerprint,
        algorithm_version: crate::weighted_loc::ALGORITHM_VERSION,
    };
    match cache.get_mut(&cache_key) {
        Some(CacheEntry::V2 { weighted_loc, .. }) => {
            *weighted_loc = Some(Box::new(entry));
        }
        _ => {
            cache.insert(
                cache_key,
                CacheEntry::V2 {
                    v: 2,
                    files: Vec::new(),
                    line_stats: None,
                    weighted_loc: Some(Box::new(entry)),
                    source_commit_hash: None,
                    dest_commit_hash: None,
                },
            );
        }
    }
}

/// `(workspace, repo, commit)` cache key for a `RepoTreeIndex` --
/// distinct from (and can never collide with) an ordinary PR `cache_key`
/// (`"{workspace}/{repo}/{pr_id}"`, `pr_id` always numeric) since this
/// one carries a `tree-index::` prefix.
fn tree_index_cache_key(workspace: &str, repo: &str, commit: &str) -> String {
    format!("tree-index::{workspace}/{repo}/{commit}")
}

/// Returns the cached copy-detect `RepoTreeIndex` for `(workspace, repo,
/// commit)` if present, else `None` -- a cache miss means the caller
/// must rebuild it (`build_repo_tree_index`) from a fresh tree walk.
/// Unlike `cached_weighted_loc`, there is no config-fingerprint
/// invalidation check here: the key already includes the exact commit,
/// so a stale entry can only happen if the branch tip moved, which
/// changes the key itself.
pub(crate) fn cached_repo_tree_index(
    cache: &Cache,
    workspace: &str,
    repo: &str,
    commit: &str,
) -> Option<RepoTreeIndex> {
    let key = tree_index_cache_key(workspace, repo, commit);
    match cache.get(&key) {
        Some(CacheEntry::TreeIndex { v: 1, index }) => Some(index.clone()),
        _ => None,
    }
}

/// Stores `index` for `(workspace, repo, commit)`, overwriting any
/// previous entry for that exact key.
pub(crate) fn store_repo_tree_index(
    cache: &mut Cache,
    workspace: &str,
    repo: &str,
    commit: &str,
    index: RepoTreeIndex,
) {
    let key = tree_index_cache_key(workspace, repo, commit);
    cache.insert(key, CacheEntry::TreeIndex { v: 1, index });
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::weighted_loc::{
        BaselineScope, ComparisonIdentity, ComparisonMode, ExcludedCounts, InputCompleteness,
        RawCounts, ScoringMetadata, ScoringProvenance, ScoringResult,
    };

    const SRC: &str = "src123";
    const DST: &str = "dst456";

    fn sample_weighted_loc_summary(config_fingerprint: u64) -> WeightedLocSummary {
        WeightedLocSummary {
            result: ScoringResult {
                added_points: 10.0,
                removed_points: 0.0,
                by_category: HashMap::new(),
                by_artifact: Default::default(),
                raw_grid: HashMap::new(),
                raw_grid_by_shape: HashMap::new(),
                neutral_content_grid: HashMap::new(),
                per_file: HashMap::new(),
            },
            provenance: ScoringProvenance {
                evidence: Vec::new(),
                diff_fingerprint: None,
                comparison: ComparisonIdentity {
                    source_commit_hash: SRC.to_string(),
                    dest_commit_hash: DST.to_string(),
                    mode: ComparisonMode::DirectDiff,
                },
                algorithm_version: 1,
                config_fingerprint,
            },
            metadata: ScoringMetadata {
                raw_counts: RawCounts::default(),
                moved_lines: 0,
                moved_lines_cross_pr: 0,
                copied_lines: 0,
                pr_touched_lines: 0,
                baseline_scope: BaselineScope::default(),
                completeness: InputCompleteness::default(),
                excluded_counts: ExcludedCounts::default(),
                limitations: Vec::new(),
                unresolved_spans: Vec::new(),
                block_content_ratios: Vec::new(),
            },
        }
    }

    fn file(path: &str) -> DiffstatFile {
        DiffstatFile {
            path: path.to_string(),
            status: "modified".to_string(),
            lines_added: 5,
            lines_removed: 1,
            old_path: None,
            pre_pr_lines: None,
        }
    }

    fn store_files(cache: &mut Cache, key: &str, files: Vec<DiffstatFile>) {
        store_cache_files(cache, key.to_string(), files, SRC.to_string(), DST.to_string());
    }

    #[test]
    fn load_with_nonexistent_path_returns_empty_cache() {
        let cache = load_legacy_cache(Path::new("/nonexistent/bb_loc_report_cache.json")).unwrap();
        assert!(cache.is_empty());
    }

    #[test]
    fn cache_path_uses_the_full_config_name_and_the_config_directory() {
        let config = Path::new(env!("CARGO_MANIFEST_DIR")).join("report_settings.yaml");
        let (path, legacy_path) = paths_for_config(&config).unwrap();
        assert_eq!(path.parent(), config.canonicalize().unwrap().parent());
        assert_eq!(
            path.file_name().unwrap(),
            "report_settings.yaml.cache.sqlite"
        );
        assert_eq!(
            legacy_path.file_name().unwrap(),
            "report_settings.yaml.cache.json"
        );
        assert!(
            reject_output_path(
                &path,
                &config.with_file_name("report_settings.yaml.cache.sqlite")
            )
            .is_err()
        );
        assert!(reject_output_path(&path, &config.with_file_name("report.json")).is_ok());
    }

    #[test]
    fn sqlite_checkpoint_survives_reopen_and_preserves_other_scans() {
        let path = std::env::temp_dir().join(format!(
            "bb_loc_report_cache_test_{}.sqlite",
            std::process::id()
        ));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let pool = crate::database::connect(crate::database::path_options(&path))
                .await
                .unwrap();
            crate::database::migrate(&pool).await.unwrap();
            let (mut first, mut cache) = ScanCheckpoint::load(pool.clone(), "ws").await.unwrap();
            let (mut second, mut other) = ScanCheckpoint::load(pool.clone(), "ws").await.unwrap();
            store_files(&mut cache, "ws/repo/1", vec![file("a.rs")]);
            store_files(&mut other, "ws/repo/2", vec![file("b.rs")]);
            first.save(&cache).await.unwrap();
            second.save(&other).await.unwrap();
            store_repo_tree_index(&mut cache, "ws", "repo", "abc123", sample_repo_tree_index());
            first.save(&cache).await.unwrap();
            pool.close().await;

            let pool = crate::database::connect(crate::database::path_options(&path))
                .await
                .unwrap();
            let (_, loaded) = ScanCheckpoint::load(pool.clone(), "ws").await.unwrap();
            let (_, unrelated) = ScanCheckpoint::load(pool.clone(), "different-ws")
                .await
                .unwrap();
            assert!(unrelated.is_empty());
            assert_eq!(
                cached_files(&loaded, "ws/repo/1", SRC, DST).unwrap(),
                vec![file("a.rs")]
            );
            assert_eq!(
                cached_files(&loaded, "ws/repo/2", SRC, DST).unwrap(),
                vec![file("b.rs")]
            );
            assert_eq!(
                cached_repo_tree_index(&loaded, "ws", "repo", "abc123"),
                Some(sample_repo_tree_index())
            );
            pool.close().await;
        });

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn sqlite_imports_only_the_current_workspaces_legacy_entries() {
        let path = std::env::temp_dir().join(format!(
            "bb_loc_report_legacy_import_{}.json",
            std::process::id()
        ));
        let mut legacy = Cache::new();
        store_files(&mut legacy, "ws/repo/1", vec![file("a.rs")]);
        store_files(&mut legacy, "ws2/repo/2", vec![file("b.rs")]);
        fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let options = crate::database::options("sqlite::memory:").unwrap();
            let pool = crate::database::connect(options).await.unwrap();
            crate::database::migrate(&pool).await.unwrap();
            let (_, loaded) = ScanCheckpoint::load_with_import(pool.clone(), "ws", &path)
                .await
                .unwrap();
            assert_eq!(loaded.len(), 1);
            assert_eq!(
                cached_files(&loaded, "ws/repo/1", SRC, DST).unwrap(),
                vec![file("a.rs")]
            );
            assert!(path.exists());
            let (_, persisted) = ScanCheckpoint::load(pool, "ws").await.unwrap();
            assert!(persisted.contains_key("ws/repo/1"));
        });
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn cached_files_is_none_for_missing_key() {
        let cache = Cache::new();
        assert!(cached_files(&cache, "missing", SRC, DST).is_none());
    }

    #[test]
    fn cached_files_is_none_on_commit_hash_mismatch() {
        let mut cache = Cache::new();
        store_files(&mut cache, "ws/repo/1", vec![file("a.rs")]);
        assert!(
            cached_files(&cache, "ws/repo/1", "different-src", DST).is_none(),
            "an open PR whose source commit moved since caching must be a cache miss"
        );
        assert!(
            cached_files(&cache, "ws/repo/1", SRC, "different-dst").is_none(),
            "a dest commit mismatch must also be a cache miss"
        );
    }

    #[test]
    fn legacy_entry_with_no_stored_hash_is_treated_as_a_cache_miss() {
        // Simulates an entry written before source_commit_hash/
        // dest_commit_hash existed: both fields absent (serde `default`
        // fills `None`), which must never be treated as "matches
        // anything".
        let text = r#"{"ws/repo/9": {"v": 2, "files": [{"path": "a.rs", "status": "modified", "lines_added": 1, "lines_removed": 0, "old_path": null, "pre_pr_lines": null}]}}"#;
        let cache: Cache = serde_json::from_str(text).unwrap();
        assert!(cached_files(&cache, "ws/repo/9", SRC, DST).is_none());
    }

    fn line_stats_file(path: &str) -> LineStatsFile {
        LineStatsFile {
            path: path.to_string(),
            counts: LineCounts {
                comment_added: 2,
                comment_removed: 0,
                source_added: 5,
                source_removed: 1,
                blank_added: 1,
                blank_removed: 0,
            },
        }
    }

    fn store_line_stats(cache: &mut Cache, key: &str, line_stats: Vec<LineStatsFile>) {
        store_cache_line_stats(
            cache,
            key.to_string(),
            line_stats,
            SRC.to_string(),
            DST.to_string(),
        );
    }

    #[test]
    fn cached_line_stats_is_none_when_absent() {
        let mut cache = Cache::new();
        store_files(&mut cache, "ws/repo/1", vec![file("a.rs")]);
        assert!(cached_line_stats(&cache, "ws/repo/1", SRC, DST).is_none());
    }

    #[test]
    fn cached_line_stats_is_none_on_commit_hash_mismatch() {
        let mut cache = Cache::new();
        store_files(&mut cache, "ws/repo/1", vec![file("a.rs")]);
        store_line_stats(&mut cache, "ws/repo/1", vec![line_stats_file("a.rs")]);
        assert!(cached_line_stats(&cache, "ws/repo/1", "different-src", DST).is_none());
    }

    #[test]
    fn store_then_read_line_stats_round_trips() {
        let mut cache = Cache::new();
        store_files(&mut cache, "ws/repo/1", vec![file("a.rs")]);
        store_line_stats(&mut cache, "ws/repo/1", vec![line_stats_file("a.rs")]);

        let ls = cached_line_stats(&cache, "ws/repo/1", SRC, DST).unwrap();
        assert_eq!(ls.len(), 1);
        assert_eq!(ls[0].path, "a.rs");
        assert_eq!(ls[0].counts.comment_added, 2);

        // diffstat files must still be intact after attaching line_stats
        let files = cached_files(&cache, "ws/repo/1", SRC, DST).unwrap();
        assert_eq!(files.len(), 1);
    }

    #[test]
    fn line_stats_file_json_shape_is_flat_not_nested_under_counts() {
        // LineStatsFile.counts is #[serde(flatten)]ed specifically so the
        // on-disk cache format doesn't change shape just because the Rust
        // struct gained an internal LineCounts sub-struct.
        let json = serde_json::to_string(&line_stats_file("a.rs")).unwrap();
        assert!(json.contains("\"comment_added\":2"), "{json}");
        assert!(!json.contains("\"counts\""), "{json}");
    }

    #[test]
    fn store_line_stats_before_diffstat_creates_bare_entry() {
        let mut cache = Cache::new();
        store_line_stats(&mut cache, "ws/repo/2", vec![line_stats_file("b.rs")]);
        let ls = cached_line_stats(&cache, "ws/repo/2", SRC, DST).unwrap();
        assert_eq!(ls.len(), 1);
        assert!(cached_files(&cache, "ws/repo/2", SRC, DST).unwrap().is_empty());
    }

    #[test]
    fn store_cache_files_preserves_existing_line_stats() {
        let mut cache = Cache::new();
        store_line_stats(&mut cache, "ws/repo/3", vec![line_stats_file("c.rs")]);
        store_files(&mut cache, "ws/repo/3", vec![file("c.rs")]);
        assert!(cached_line_stats(&cache, "ws/repo/3", SRC, DST).is_some());
        assert_eq!(cached_files(&cache, "ws/repo/3", SRC, DST).unwrap().len(), 1);
    }

    #[test]
    fn store_cache_files_drops_line_stats_on_commit_hash_change() {
        let mut cache = Cache::new();
        store_files(&mut cache, "ws/repo/4", vec![file("d.rs")]);
        store_line_stats(&mut cache, "ws/repo/4", vec![line_stats_file("d.rs")]);
        assert!(cached_line_stats(&cache, "ws/repo/4", SRC, DST).is_some());

        // A fresh diffstat fetch against new commits (an open PR that got
        // a new push) must drop the old commits' line_stats rather than
        // silently carrying it forward under the new hash.
        store_cache_files(
            &mut cache,
            "ws/repo/4".to_string(),
            vec![file("d.rs")],
            "new-src".to_string(),
            "new-dst".to_string(),
        );
        assert!(cached_line_stats(&cache, "ws/repo/4", "new-src", "new-dst").is_none());
    }

    #[test]
    fn legacy_v1_entry_is_treated_as_cache_miss() {
        // Simulates a cache file written by the old [added, removed] format.
        let text = r#"{"aevainc/eve/55": [120, 40]}"#;
        let cache: Cache = serde_json::from_str(text).unwrap();
        assert!(cached_files(&cache, "aevainc/eve/55", SRC, DST).is_none());
    }

    #[test]
    fn cached_weighted_loc_misses_on_fingerprint_mismatch() {
        let mut cache = Cache::new();
        store_cache_weighted_loc(
            &mut cache,
            "ws/repo/1".to_string(),
            sample_weighted_loc_summary(42),
            42,
        );
        assert!(
            cached_weighted_loc(&cache, "ws/repo/1", 43, SRC, DST).is_none(),
            "a config_fingerprint mismatch (weights edited since caching) must be a cache miss"
        );
    }

    #[test]
    fn cached_weighted_loc_misses_on_commit_hash_mismatch() {
        let mut cache = Cache::new();
        store_cache_weighted_loc(
            &mut cache,
            "ws/repo/1".to_string(),
            sample_weighted_loc_summary(42),
            42,
        );
        assert!(
            cached_weighted_loc(&cache, "ws/repo/1", 42, "different-src", DST).is_none(),
            "a PR whose commits moved since it was scored must be a cache miss"
        );
    }

    #[test]
    fn cached_weighted_loc_misses_on_algorithm_version_mismatch() {
        let mut cache = Cache::new();
        store_files(&mut cache, "ws/repo/2", vec![file("a.rs")]);
        let stale_entry = WeightedLocCacheEntry {
            summary: sample_weighted_loc_summary(42),
            config_fingerprint: 42,
            algorithm_version: crate::weighted_loc::ALGORITHM_VERSION + 1,
        };
        match cache.get_mut("ws/repo/2").unwrap() {
            CacheEntry::V2 { weighted_loc, .. } => {
                *weighted_loc = Some(Box::new(stale_entry));
            }
            _ => {
                unreachable!("store_cache_files always writes v2")
            }
        }
        assert!(
            cached_weighted_loc(&cache, "ws/repo/2", 42, SRC, DST).is_none(),
            "an algorithm_version bump since caching must also be a cache miss, \
             even with a matching config_fingerprint"
        );
    }

    /// Regression guard for the bug that shipped `ScoringResult::raw_grid`
    /// with `#[serde(default)]` (so a pre-existing cache entry still
    /// deserializes) without also bumping `ALGORITHM_VERSION` -- a stale
    /// entry computed before `raw_grid` existed would otherwise still
    /// match the current `ALGORITHM_VERSION`, returning a cache "hit"
    /// whose `raw_grid` is an empty map (deserialized from nothing, per
    /// `#[serde(default)]`) even though its `by_category`/`by_artifact`
    /// baked points are genuinely non-zero. The dynamic-weights panel
    /// (`Score.elm`'s `applyLiveWeights`) unconditionally recomputes
    /// every bucket Pts column from `raw_grid` on every load, so this
    /// silently zeroed those columns in the rendered report even though
    /// the PR's score was never actually zero -- `ALGORITHM_VERSION`
    /// being bumped to 6 for this field is what makes such an entry a
    /// cache miss instead, forcing a rescore that populates `raw_grid`.
    #[test]
    fn cached_weighted_loc_misses_on_pre_raw_grid_entry_despite_matching_fingerprint() {
        let mut cache = Cache::new();
        store_files(&mut cache, "ws/repo/5", vec![file("a.rs")]);
        let pre_raw_grid_entry = WeightedLocCacheEntry {
            // Mirrors a real pre-Tier-1 cache file: `raw_grid` is empty
            // (as `#[serde(default)]` would produce), `added_points`
            // non-zero (this PR was genuinely scored, just before
            // `raw_grid` existed).
            summary: sample_weighted_loc_summary(42),
            config_fingerprint: 42,
            algorithm_version: 5,
        };
        match cache.get_mut("ws/repo/5").unwrap() {
            CacheEntry::V2 { weighted_loc, .. } => {
                *weighted_loc = Some(Box::new(pre_raw_grid_entry));
            }
            _ => {
                unreachable!("store_cache_files always writes v2")
            }
        }
        assert!(
            cached_weighted_loc(&cache, "ws/repo/5", 42, SRC, DST).is_none(),
            "a pre-raw_grid (algorithm_version 5) cache entry must miss under the \
             current ALGORITHM_VERSION, not be silently reused with an empty raw_grid"
        );
    }

    #[test]
    fn cached_weighted_loc_hits_on_matching_fingerprint_version_and_commits() {
        let mut cache = Cache::new();
        store_cache_weighted_loc(
            &mut cache,
            "ws/repo/3".to_string(),
            sample_weighted_loc_summary(42),
            42,
        );
        let hit = cached_weighted_loc(&cache, "ws/repo/3", 42, SRC, DST);
        assert!(hit.is_some());
        assert_eq!(hit.unwrap().provenance.config_fingerprint, 42);
    }

    /// `CROSS_PR_MOVE_DETECTION_PLAN.md`'s testing plan: `cached_weighted_loc`
    /// round-trips must stay unaffected by the optional cross-PR
    /// correction pass. `main.rs` caches each PR's summary inside
    /// `scan_all_repos`, strictly *before* `apply_cross_pr_corrections`
    /// (gated on `--cross-pr-move-detect`) ever runs over the live,
    /// in-memory `pr_details` map -- see `cross_pr_move.rs`'s module doc.
    /// `store_cache_weighted_loc` takes `summary` by value (a clone of
    /// what's live at cache-write time, not a shared reference), so a
    /// later in-place mutation of that same live summary -- exactly what
    /// `apply_cross_pr_corrections` does to a matched PR's totals -- can
    /// never leak backward into the cached copy. This test proves that
    /// invariant directly rather than assuming it from the call order.
    #[test]
    fn cached_weighted_loc_is_unaffected_by_later_mutation_of_the_live_summary() {
        let mut cache = Cache::new();
        let mut live_summary = sample_weighted_loc_summary(42);
        store_cache_weighted_loc(
            &mut cache,
            "ws/repo/4".to_string(),
            live_summary.clone(),
            42,
        );

        // Simulate what `apply_cross_pr_corrections` does to a PR the
        // cross-PR pass matched: zero out `removed_points` and bump
        // `moved_lines_cross_pr`, same two fields that test asserts on.
        live_summary.result.removed_points = 5.0;
        live_summary.metadata.moved_lines_cross_pr = 999;

        let cached = cached_weighted_loc(&cache, "ws/repo/4", 42, SRC, DST).unwrap();
        assert_eq!(
            cached.result.removed_points, 0.0,
            "cache must keep the pre-correction removed_points, not the live mutation"
        );
        assert_eq!(
            cached.metadata.moved_lines_cross_pr, 0,
            "cache must keep the pre-correction moved_lines_cross_pr, not the live mutation"
        );
    }

    fn sample_repo_tree_index() -> RepoTreeIndex {
        RepoTreeIndex {
            fingerprints: vec![crate::weighted_loc::FileFingerprint {
                path: "src/a.rs".to_string(),
                shingles: [1u64, 2, 3].into_iter().collect(),
                signature: vec![10, 20, 30],
            }],
            lsh_buckets: [("42".to_string(), vec![0usize])].into_iter().collect(),
        }
    }

    #[test]
    fn repo_tree_index_round_trips_through_cache_key() {
        let mut cache = Cache::new();
        store_repo_tree_index(&mut cache, "ws", "repo", "abc123", sample_repo_tree_index());

        let hit = cached_repo_tree_index(&cache, "ws", "repo", "abc123");
        assert_eq!(hit, Some(sample_repo_tree_index()));
    }

    #[test]
    fn repo_tree_index_cache_key_never_collides_with_a_pr_cache_key() {
        let mut cache = Cache::new();
        store_files(&mut cache, "ws/repo/123", vec![file("a.rs")]);
        store_repo_tree_index(&mut cache, "ws", "repo", "123", sample_repo_tree_index());

        assert!(cached_files(&cache, "ws/repo/123", SRC, DST).is_some());
        assert!(cached_repo_tree_index(&cache, "ws", "repo", "123").is_some());
        assert_eq!(
            cache.len(),
            2,
            "the two keys must land as distinct cache entries"
        );
    }

    #[test]
    fn repo_tree_index_cache_miss_on_a_different_commit() {
        let mut cache = Cache::new();
        store_repo_tree_index(&mut cache, "ws", "repo", "abc123", sample_repo_tree_index());

        assert!(cached_repo_tree_index(&cache, "ws", "repo", "def456").is_none());
    }
}
