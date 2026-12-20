//! Candidate discovery (paths and MinHash) is not evidence. Only matching
//! content read from a different, unchanged path at the PR's historical
//! merge base earns a discount. Adjustments never enter the PR score cache.
use crate::bitbucket::{BitbucketClient, TreeEntryKind};
use crate::cache::{Cache, CacheEntry, cached_repo_tree_index, store_repo_tree_index};
use crate::dateutil::parse_bb_ts;
use crate::filters::ExcludeMatcher;
use crate::stats::PrDetail;
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::mpsc;
use threadpool::ThreadPool;

use super::types::{CopyKind, CopySource};
use super::{
    Bucket, ChangeEvidence, CopyDetectParams, EffortWeights, Lang, RawContentRatio,
    RawContentSplit, SpanOrigin, Token, TokenKind, UnresolvedSpan, WeightedLocSummary,
    lang_for_path, tokenize,
};

pub(super) mod adapt;
pub(super) mod correct;
mod verify;
use verify::{VerifiedRanges, lines, verify};

#[cfg(test)]
pub(super) fn apply_test_copy(
    summary: &mut WeightedLocSummary,
    span: &UnresolvedSpan,
    weights: &EffortWeights,
) -> bool {
    let mut ranges = VerifiedRanges::new();
    verify(
        &span.tokens,
        &span.tokens,
        lang_for_path(&span.file_path),
        "shared/helpers.c",
        "base",
        0,
        &mut ranges,
    );
    apply_verified(summary, span, ranges, None, weights)
}

fn apply_verified(
    summary: &mut WeightedLocSummary,
    span: &UnresolvedSpan,
    ranges: VerifiedRanges,
    edits: Option<&[adapt::Edit]>,
    weights: &EffortWeights,
) -> bool {
    let ratio = summary
        .metadata
        .block_content_ratios
        .iter()
        .find(|r| r.file_path == span.file_path && r.new_range == span.line_range)
        .cloned();
    !ranges.is_empty()
        && ratio.is_some_and(|ratio| correct::apply(summary, span, ranges, edits, weights, &ratio))
}

const MAX_TREE_DIRECTORIES: usize = 128;
const MAX_INDEX_FILES: usize = 64;
const MAX_SOURCE_LOOKUPS: usize = 384;
const MAX_CANDIDATES_PER_SPAN: usize = 12;
pub(crate) const COPY_INCOMPLETE: &str = "Copy detection incomplete";

/// Outcome of `walk_repo_tree`: every surviving file path (binary-
/// attributed and `ExcludeMatcher`-matched entries already dropped), or
/// a `LimitExceeded` marker the moment the surviving count would exceed
/// the configured cap -- the per-repo analogue of `SpanOutcome::
/// MatchingLimited`'s precedent (`move_detect.rs`): a budget-exhausted
/// outcome stays visible rather than being silently truncated.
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
/// Stops at the directory or file budget. The caller then falls back to
/// nearby path candidates instead of treating a partial catalog as complete.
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
    let mut directories = 0;

    while let Some(dir_path) = pending.pop_front() {
        directories += 1;
        if directories > MAX_TREE_DIRECTORIES {
            return Ok(TreeWalkOutcome::LimitExceeded);
        }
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

const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Plain FNV-1a over raw bytes -- deliberately not Rust's default
/// per-process-randomized `HashMap` hasher (see module doc: a
/// `RepoTreeIndex`'s shingle/signature values must be reproducible
/// across runs/processes to be meaningfully cached).
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = FNV_OFFSET_BASIS;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// Same "ignore pure structure" filter `move_detect.rs`'s own
/// fingerprinting substrate applies: a `Structural` token (preprocessor
/// line, Python `INDENT`/`DEDENT`/`NEWLINE`) carries no comparable
/// lexical content, so it never contributes to a shingle.
fn is_substantive(token: &Token) -> bool {
    token.kind != TokenKind::Structural
}

/// Deduplicated hashed `shingle_size`-token shingle set over `tokens`'
/// substantive-only text stream. Shorter than one shingle means nothing
/// is indexable (an empty set, not an error) -- `build_repo_tree_index`
/// drops such files entirely rather than indexing a signature with no
/// real content behind it.
fn shingle_hashes(tokens: &[Token], shingle_size: usize) -> HashSet<u64> {
    let texts: Vec<&str> = tokens
        .iter()
        .filter(|token| is_substantive(token))
        .map(|token| token.text.as_str())
        .collect();
    let mut shingles = HashSet::new();
    if shingle_size == 0 || texts.len() < shingle_size {
        return shingles;
    }
    for window in texts.windows(shingle_size) {
        // `\u{1}` is not a legal token character in any of this crate's
        // tokenizers, so it is a safe join separator: two different
        // windows can never collide onto the same joined string.
        let joined = window.join("\u{1}");
        shingles.insert(fnv1a(joined.as_bytes()));
    }
    shingles
}

/// Derives the `i`-th MinHash permutation's (multiplier, addend) pair
/// via one splitmix64 step seeded by `i` itself -- "cheap multiplicative
/// hashes rather than true random permutations" (plan sub-decision C),
/// reproducible across runs/processes with no seed table to store or
/// load.
fn permutation_constants(i: usize) -> (u64, u64) {
    let mut z = (i as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    let multiplier = (z ^ (z >> 31)) | 1; // force odd for a better mix
    let addend = z.rotate_left(17);
    (multiplier, addend)
}

fn minhash_permute(shingle: u64, i: usize) -> u64 {
    let (multiplier, addend) = permutation_constants(i);
    shingle.wrapping_mul(multiplier).wrapping_add(addend)
}

/// MinHash signature of length `count` over `shingles`: index `i`'s
/// value is the minimum of permutation `i` applied to every shingle in
/// the set. An empty `shingles` set signatures to all-`u64::MAX`, but
/// `build_repo_tree_index` never calls this on one (see
/// `shingle_hashes`'s doc comment).
fn minhash_signature(shingles: &HashSet<u64>, count: usize) -> Vec<u64> {
    (0..count)
        .map(|i| {
            shingles
                .iter()
                .map(|&shingle| minhash_permute(shingle, i))
                .min()
                .unwrap_or(u64::MAX)
        })
        .collect()
}

/// Combines one LSH band's index and its `rows`-wide slice of the
/// MinHash signature into a single bucket key (FNV-1a over the band
/// index followed by each row value, formatted as a string) -- lets
/// `RepoTreeIndex::lsh_buckets` stay a `BTreeMap<String, _>` rather than
/// needing a tuple key. A `u64` key would be the more natural choice,
/// but `CacheEntry` is `#[serde(untagged)]` (`cache.rs`): serde's
/// untagged-enum deserialization buffers each candidate variant through
/// an intermediate `Content` representation that has already turned a
/// JSON object's keys into `String`s, and a `BTreeMap<u64, _>` can't
/// deserialize a `String` key back out of that buffer (confirmed with a
/// standalone repro -- plain, non-untagged structs deserialize a
/// `BTreeMap<u64, _>` from the same JSON shape without issue; only the
/// untagged-enum path breaks). A `String` key sidesteps it entirely. A
/// same-value collision across two different band indexes is possible
/// in theory but harmless: it only ever produces one extra candidate for
/// Step 5's Jaccard-verification to reject, never a false accept.
fn lsh_bucket_keys(signature: &[u64], bands: usize, rows: usize) -> Vec<String> {
    let mut keys = Vec::with_capacity(bands);
    for band in 0..bands {
        let start = band * rows;
        let end = (start + rows).min(signature.len());
        let mut hash = FNV_OFFSET_BASIS;
        hash ^= band as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
        for &value in &signature[start..end] {
            hash ^= value;
            hash = hash.wrapping_mul(FNV_PRIME);
        }
        keys.push(hash.to_string());
    }
    keys
}

/// Fraction of `a`/`b`'s matching signature positions -- the standard
/// MinHash Jaccard estimator. Not actually called by `find_copy_candidates`
/// (its LSH bucket lookup is pre-filter enough at that candidate volume,
/// and this estimator's own sampling variance -- see
/// `estimate_jaccard_from_signatures_matches_true_jaccard_within_tolerance`'s
/// 0.15 tolerance -- makes it unsafe as a second accept/reject gate: it
/// could underestimate a true match's similarity below
/// `copy_detect_match_threshold` and silently drop it). Kept as a
/// general-purpose utility for validating/calibrating the MinHash
/// signature itself against the real shingle-set Jaccard it is meant to
/// approximate. `a`/`b` are expected to be the same length (both built
/// from the same `copy_detect_minhash_count`); a length mismatch is
/// treated as no overlap rather than a panic.
#[allow(dead_code)] // general-purpose signature-accuracy utility, exercised only by its own unit tests today
pub(crate) fn estimate_jaccard_from_signatures(a: &[u64], b: &[u64]) -> f64 {
    if a.is_empty() || a.len() != b.len() {
        return 0.0;
    }
    let matches = a.iter().zip(b.iter()).filter(|(x, y)| x == y).count();
    matches as f64 / a.len() as f64
}

/// One file's near-duplicate fingerprint: its deduplicated hashed
/// shingle set (the Jaccard-verification substrate, Step 5) plus the
/// MinHash signature banded into `RepoTreeIndex::lsh_buckets` (the
/// sub-linear candidate-retrieval substrate).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FileFingerprint {
    pub(crate) path: String,
    pub(crate) shingles: HashSet<u64>,
    pub(crate) signature: Vec<u64>,
}

/// Per-repo-tree near-duplicate index (the plan's `RepoTreeIndex`
/// architecture sketch): one `FileFingerprint` per indexed file plus an
/// LSH bucket map from `lsh_bucket_keys`' combined key to every
/// fingerprint index sharing that bucket. Built once per
/// `(workspace, repo, commit)` by `build_repo_tree_index`, and meant to
/// round-trip through `CacheEntry::TreeIndex` (`cache.rs`) so a second
/// run against an unchanged branch tip can skip rebuilding it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RepoTreeIndex {
    pub(crate) fingerprints: Vec<FileFingerprint>,
    pub(crate) lsh_buckets: BTreeMap<String, Vec<usize>>,
}

/// Builds a `RepoTreeIndex` over `contents` (one `(path, text)` pair per
/// surviving file, `fetch_tree_file_contents`'s own output shape).
/// Tokenizes each file per `lang_for_path`, shingles its substantive
/// tokens at `params.copy_detect_shingle_size`, MinHashes the shingle
/// set at `params.copy_detect_minhash_count`, and bands the signature
/// into `params.copy_detect_lsh_bands` buckets of `params.
/// copy_detect_lsh_rows` rows each. A file whose shingle set is empty
/// (fewer substantive tokens than one shingle) is skipped entirely --
/// see `shingle_hashes`'s doc comment.
pub(crate) fn build_repo_tree_index(
    contents: Vec<(String, String)>,
    params: &CopyDetectParams,
) -> RepoTreeIndex {
    let mut fingerprints = Vec::new();
    for (path, text) in contents {
        let lang = lang_for_path(&path);
        let tokens = tokenize(&text, lang);
        let shingles = shingle_hashes(&tokens, params.copy_detect_shingle_size);
        if shingles.is_empty() {
            continue;
        }
        let signature = minhash_signature(&shingles, params.copy_detect_minhash_count);
        fingerprints.push(FileFingerprint {
            path,
            shingles,
            signature,
        });
    }

    let mut lsh_buckets: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (idx, fingerprint) in fingerprints.iter().enumerate() {
        for key in lsh_bucket_keys(
            &fingerprint.signature,
            params.copy_detect_lsh_bands,
            params.copy_detect_lsh_rows,
        ) {
            lsh_buckets.entry(key).or_default().push(idx);
        }
    }

    RepoTreeIndex {
        fingerprints,
        lsh_buckets,
    }
}

/// Real (not MinHash-estimated) shingle-set Jaccard similarity --
/// `find_copy_candidates`'s acceptance test, run only against the small
/// number of survivors an LSH bucket lookup returns, never pairwise
/// against every indexed file.
fn jaccard_similarity(a: &HashSet<u64>, b: &HashSet<u64>) -> f64 {
    let union = a.union(b).count();
    if union == 0 {
        return 0.0;
    }
    a.intersection(b).count() as f64 / union as f64
}

/// One candidate copy match: an indexed tree file whose real Jaccard
/// similarity to a span's own shingle set met `params.
/// copy_detect_match_threshold`. `jaccard` is retained (not just the
/// path) so a later scoring pass (Step 6) can prefer the single best
/// match when a span collides with more than one tree file.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CopyMatch {
    pub(crate) path: String,
    pub(crate) jaccard: f64,
}

/// Step 5's matching pass: finds every `index`-ed tree file that is a
/// near-verbatim copy source for `span`'s own tokens. Shingles and
/// MinHashes `span` the identical way `build_repo_tree_index` indexed
/// every tree file, probes `index.lsh_buckets` for the (sub-linear)
/// candidate set instead of comparing against every indexed file
/// pairwise, then Jaccard-verifies each survivor against its real
/// shingle set (not the MinHash estimate -- LSH banding only bounds the
/// *candidate* set, it is not itself the acceptance test). Returns an
/// empty `Vec`, not an error, for a span with fewer than `params.
/// copy_detect_min_tokens` substantive tokens or whose shingle set is
/// empty outright (shorter than one shingle) -- both "too small to
/// safely call a copy", mirroring `move_detect.rs`'s own
/// `move_min_tokens` floor. Matches are sorted by descending Jaccard,
/// then by path, so a span with several surviving candidates has a
/// deterministic best-match order for Step 6 to consume.
pub(crate) fn find_copy_candidates(
    span: &UnresolvedSpan,
    index: &RepoTreeIndex,
    params: &CopyDetectParams,
) -> Vec<CopyMatch> {
    let substantive_count = span
        .tokens
        .iter()
        .filter(|token| is_substantive(token))
        .count();
    if substantive_count < params.copy_detect_min_tokens {
        return Vec::new();
    }

    let span_shingles = shingle_hashes(&span.tokens, params.copy_detect_shingle_size);
    if span_shingles.is_empty() {
        return Vec::new();
    }
    let span_signature = minhash_signature(&span_shingles, params.copy_detect_minhash_count);

    let mut candidate_indexes: BTreeSet<usize> = BTreeSet::new();
    for key in lsh_bucket_keys(
        &span_signature,
        params.copy_detect_lsh_bands,
        params.copy_detect_lsh_rows,
    ) {
        if let Some(members) = index.lsh_buckets.get(&key) {
            candidate_indexes.extend(members.iter().copied());
        }
    }

    let mut matches: Vec<CopyMatch> = candidate_indexes
        .into_iter()
        .filter_map(|idx| {
            let fingerprint = index.fingerprints.get(idx)?;
            let jaccard = jaccard_similarity(&span_shingles, &fingerprint.shingles);
            if jaccard >= params.copy_detect_match_threshold {
                Some(CopyMatch {
                    path: fingerprint.path.clone(),
                    jaccard,
                })
            } else {
                None
            }
        })
        .collect();

    matches.sort_by(|a, b| {
        b.jaccard
            .partial_cmp(&a.jaccard)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.path.cmp(&b.path))
    });
    matches
}

/// Substantive (non-`Structural`) token count, as `f64` -- duplicated
/// from `summary/stages/mod.rs`'s own `substantive_count`
/// (`cross_pr_move.rs` carries its own copy for the same reason) rather
/// than plumbing a new cross-module export for one call site.
fn substantive_count(tokens: &[Token]) -> f64 {
    tokens
        .iter()
        .filter(|t| t.kind != TokenKind::Structural)
        .count() as f64
}

/// Picks each scanned repo's tree-index commit: the `dest_commit_hash`
/// of the chronologically-latest (`merged_on`) PR seen for that repo
/// across every author this run scanned (plan sub-decision B -- "branch
/// tip at scan time" is approximated this way rather than a dedicated
/// API call, since every scanned PR's `dest_commit_hash` already is a
/// point on that branch). A PR with an empty `dest_commit_hash` or an
/// unparseable `merged_on` is skipped for this purpose (same "fails
/// closed" spirit as `cross_pr_move.rs`'s own `merged_on` handling) --
/// it just never wins the latest-commit comparison, it does not abort
/// the repo's inclusion outright (another PR for the same repo can
/// still supply a usable commit).
fn pick_repo_tree_commits(
    pr_details: &HashMap<String, HashMap<String, Vec<PrDetail>>>,
) -> HashMap<String, String> {
    let mut latest: HashMap<String, (String, DateTime<Utc>)> = HashMap::new();
    for by_repo in pr_details.values() {
        for (repo, prs) in by_repo {
            for pr in prs {
                if pr.dest_commit_hash.is_empty() {
                    continue;
                }
                let Ok(merged) = parse_bb_ts(&pr.merged_on) else {
                    continue;
                };
                match latest.get_mut(repo) {
                    Some(existing)
                        if (merged, &pr.dest_commit_hash) > (existing.1, &existing.0) =>
                    {
                        *existing = (pr.dest_commit_hash.clone(), merged);
                    }
                    Some(_) => {}
                    None => {
                        latest.insert(repo.clone(), (pr.dest_commit_hash.clone(), merged));
                    }
                }
            }
        }
    }
    latest
        .into_iter()
        .map(|(repo, (commit, _))| (repo, commit))
        .collect()
}

#[derive(Default)]
struct Discovery {
    paths_by_name: HashMap<String, Vec<String>>,
    index: Option<RepoTreeIndex>,
    limited: bool,
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn discover(
    client: &BitbucketClient,
    workspace: &str,
    repo: &str,
    reference: &str,
    exclude: &ExcludeMatcher,
    params: &CopyDetectParams,
    pool: &ThreadPool,
    cache: &mut Cache,
) -> Result<Discovery> {
    let key = format!(
        "copy-paths::{workspace}/{repo}/{reference}/{}",
        exclude.fingerprint()
    );
    let paths = match cache.get(&key) {
        Some(CacheEntry::CopyTreePaths { copy_paths })
            if copy_paths.len() as u64 <= params.copy_detect_max_tree_files =>
        {
            copy_paths.clone()
        }
        _ => match walk_repo_tree(
            client,
            workspace,
            repo,
            reference,
            exclude,
            params.copy_detect_max_tree_files,
        )? {
            TreeWalkOutcome::LimitExceeded => {
                return Ok(Discovery {
                    limited: true,
                    ..Discovery::default()
                });
            }
            TreeWalkOutcome::Paths(paths) => {
                cache.insert(
                    key,
                    CacheEntry::CopyTreePaths {
                        copy_paths: paths.clone(),
                    },
                );
                paths
            }
        },
    };
    // Fingerprints are hints only. For cold runs only build an index for
    // small trees; never download an entire large repo to discount a span.
    let index_ref = format!(
        "{reference}:{}:{}:{}:{}:{}",
        exclude.fingerprint(),
        params.copy_detect_shingle_size,
        params.copy_detect_minhash_count,
        params.copy_detect_lsh_bands,
        params.copy_detect_lsh_rows
    );
    let mut index = cached_repo_tree_index(cache, workspace, repo, &index_ref);
    if index.is_none() && paths.len() <= MAX_INDEX_FILES {
        let contents =
            fetch_tree_file_contents(client, workspace, repo, reference, paths.clone(), pool)?;
        let built = build_repo_tree_index(contents, params);
        store_repo_tree_index(cache, workspace, repo, &index_ref, built.clone());
        index = Some(built);
    }
    let mut discovery = Discovery {
        limited: index.is_none(),
        index,
        ..Discovery::default()
    };
    for path in paths {
        discovery
            .paths_by_name
            .entry(basename(&path).to_owned())
            .or_default()
            .push(path);
    }
    Ok(discovery)
}

/// Try the same filename with one contiguous directory insertion undone.
/// This covers relocations such as `aeva/safe/lib/math/detail` back to
/// `aeva/math/detail` even when the older path is absent in the hint tree.
fn nearby_paths(path: &str) -> impl Iterator<Item = String> + '_ {
    let parts: Vec<_> = path.split('/').collect();
    let dirs = parts.len().saturating_sub(1);
    let paths = (1..=dirs).flat_map({
        move |len| {
            let parts = parts.clone();
            (0..=dirs - len).map(move |start| {
                parts[..start]
                    .iter()
                    .chain(&parts[start + len..])
                    .copied()
                    .collect::<Vec<_>>()
                    .join("/")
            })
        }
    });
    paths.flat_map(|path| {
        let alias = alternate_test_path(&path);
        std::iter::once(path).chain(alias)
    })
}

fn alternate_test_path(path: &str) -> Option<String> {
    let (parent, name) = path.rsplit_once('/')?;
    let (stem, ext) = name.rsplit_once('.')?;
    if let Some(name) = stem.strip_prefix("test_") {
        Some(format!("{parent}/{name}_test.{ext}"))
    } else {
        let name = stem.strip_suffix("_test")?;
        Some(format!("{parent}/test_{name}.{ext}"))
    }
}

/// Generalize only across a common directory suffix, e.g.
/// `aeva/safe/lib/math/detail` and `aeva/math/detail` imply a prefix move.
/// The mapping is a candidate hint; every subsequent file is verified.
fn learn_mapping(destination: &str, source: &str, mappings: &mut Vec<(String, String)>) {
    let (Some((mut to, _)), Some((mut from, _))) =
        (destination.rsplit_once('/'), source.rsplit_once('/'))
    else {
        return;
    };
    while let (Some((to_parent, to_name)), Some((from_parent, from_name))) =
        (to.rsplit_once('/'), from.rsplit_once('/'))
    {
        if to_name != from_name {
            break;
        }
        to = to_parent;
        from = from_parent;
    }
    let mapping = (format!("{to}/"), format!("{from}/"));
    if to != from && !mappings.contains(&mapping) {
        mappings.push(mapping);
    }
}

fn warn_incomplete(summary: &mut WeightedLocSummary, reason: &str) {
    let warning = format!("{COPY_INCOMPLETE}: {reason}");
    if !summary.metadata.limitations.contains(&warning) {
        summary.metadata.limitations.push(warning);
    }
}

/// Standalone and dashboard scans share this pass. Its output affects only
/// this publication, not an ordinary PR score cache hit.
pub(crate) fn run_copy_detect(
    client: &BitbucketClient,
    workspace: &str,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    exclude: &ExcludeMatcher,
    weights: &EffortWeights,
    pool: &ThreadPool,
    cache: &mut Cache,
    resolved_by_cross_pr_move: &HashSet<(String, String, usize, usize)>,
) {
    let params = &weights.copy_detect;
    let repo_commits = pick_repo_tree_commits(pr_details);
    let mut discoveries = HashMap::new();
    let mut lookups = MAX_SOURCE_LOOKUPS;
    let mut jobs: Vec<_> = pr_details
        .iter_mut()
        .flat_map(|(author, repos)| {
            repos.iter_mut().flat_map(move |(repo, prs)| {
                prs.iter_mut()
                    .enumerate()
                    .map(move |(index, pr)| (author, repo, index, pr))
            })
        })
        .collect();
    // Spend the bounded lookup budget first on changes whose score can be
    // most distorted by treating migrated files as entirely new.
    let priority = |pr: &PrDetail| {
        pr.weighted_loc
            .as_ref()
            .and_then(|summary| {
                summary
                    .metadata
                    .unresolved_spans
                    .iter()
                    .filter(|span| span.origin == SpanOrigin::New)
                    .map(|span| span.tokens.len())
                    .max()
            })
            .unwrap_or_default()
    };
    jobs.sort_by_cached_key(|(author, repo, _, pr)| {
        std::cmp::Reverse((priority(pr), pr.merged_on.clone(), pr.id, *repo, *author))
    });
    for (author, repo, pr_index, pr) in jobs {
        let Some(summary) = pr.weighted_loc.as_mut() else {
            continue;
        };
        let mut spans: Vec<_> = summary
            .metadata
            .unresolved_spans
            .iter()
            .enumerate()
            .filter(|(index, span)| {
                span.origin == SpanOrigin::New
                    && span.tokens.iter().filter(|t| is_substantive(t)).count()
                        >= params.copy_detect_min_tokens
                    && !resolved_by_cross_pr_move.contains(&(
                        author.clone(),
                        repo.clone(),
                        pr_index,
                        *index,
                    ))
            })
            .collect();
        if spans.is_empty() {
            continue;
        }
        if lookups == 0 {
            warn_incomplete(summary, "historical lookup budget exhausted");
            continue;
        }
        if pr.source_commit_hash.is_empty() || pr.dest_commit_hash.is_empty() {
            warn_incomplete(summary, "missing historical PR commit refs");
            continue;
        }
        let key = format!(
            "copy-base::{workspace}/{repo}/{}..{}",
            pr.source_commit_hash, pr.dest_commit_hash
        );
        let base = match cache.get(&key) {
            Some(CacheEntry::CopyMergeBase { copy_base }) => copy_base.clone(),
            _ => {
                lookups -= 1;
                let result = client.fetch_merge_base(
                    workspace,
                    repo,
                    &pr.source_commit_hash,
                    &pr.dest_commit_hash,
                );
                let Ok(base) = result else {
                    warn_incomplete(summary, "historical merge base could not be resolved");
                    continue;
                };
                cache.insert(
                    key,
                    CacheEntry::CopyMergeBase {
                        copy_base: base.clone(),
                    },
                );
                base
            }
        };
        let discovery = discoveries.entry(repo.clone()).or_insert_with(|| {
            let reference = repo_commits.get(repo).unwrap_or(&base);
            discover(
                client, workspace, repo, reference, exclude, params, pool, cache,
            )
            .unwrap_or_else(|_| Discovery {
                limited: true,
                ..Discovery::default()
            })
        });
        let changed: HashSet<&str> = pr
            .files
            .iter()
            .flat_map(|file| [Some(file.path.as_str()), file.old_path.as_deref()])
            .flatten()
            .collect();
        let added_files: HashSet<_> = pr
            .files
            .iter()
            .filter(|file| file.status == "added")
            .filter_map(|file| {
                u64::try_from(file.lines_added)
                    .ok()
                    .map(|count| (file.path.as_str(), count))
            })
            .collect();
        spans.sort_by_key(|(_, span)| std::cmp::Reverse(span.tokens.len()));
        let mut verified = Vec::new();
        let mut contents = HashMap::new();
        let mut path_mappings = Vec::<(String, String)>::new();
        let mut limited = discovery.limited;
        let mut fetch_failed = false;
        'spans: for (index, span) in spans {
            let lang = lang_for_path(&span.file_path);
            let whole_added_file = added_files
                .contains(&(span.file_path.as_str(), span.line_range.1))
                && span.line_range.0 == 1;
            let mut candidates = Vec::new();
            for (to, from) in &path_mappings {
                if let Some(suffix) = span.file_path.strip_prefix(to) {
                    let path = format!("{from}{suffix}");
                    candidates.push(path.clone());
                    candidates.extend(alternate_test_path(&path));
                }
            }
            if let Some(paths) = discovery.paths_by_name.get(basename(&span.file_path)) {
                candidates.extend(paths.iter().cloned());
            }
            if let Some(alias) = alternate_test_path(&span.file_path)
                && let Some(paths) = discovery.paths_by_name.get(basename(&alias))
            {
                candidates.extend(paths.iter().cloned());
            }
            if let Some(tree) = discovery.index.as_ref() {
                candidates.extend(
                    find_copy_candidates(span, tree, params)
                        .into_iter()
                        .map(|m| m.path),
                );
            }
            let eligible = |p: &str| {
                p != &span.file_path
                    && !changed.contains(p)
                    && !exclude.is_excluded(p)
                    && lang_for_path(p) == lang
            };
            let mut seen = HashSet::new();
            candidates.retain(|p| eligible(p) && seen.insert(p.clone()));
            let primary = candidates.len();
            candidates.extend(
                nearby_paths(&span.file_path).filter(|p| eligible(p) && seen.insert(p.clone())),
            );
            let mut matches = VerifiedRanges::new();
            let mut best_adaptation: Option<adapt::Adaptation> = None;
            let mut exhausted = false;
            for (candidate, path) in candidates.into_iter().enumerate() {
                if candidate >= primary && (!matches.is_empty() || best_adaptation.is_some()) {
                    break;
                }
                if candidate >= MAX_CANDIDATES_PER_SPAN {
                    limited = true;
                    break;
                }
                if !contents.contains_key(&path) {
                    if lookups == 0 {
                        exhausted = true;
                        break;
                    }
                    lookups -= 1;
                    let result = client.fetch_file_content_at(workspace, repo, &base, &path);
                    contents.insert(
                        path.clone(),
                        match result {
                            Ok(text) => text.map(|text| tokenize(&text, lang)),
                            Err(_) => {
                                fetch_failed = true;
                                None
                            }
                        },
                    );
                }
                if let Some(Some(tokens)) = contents.get(&path) {
                    let mut direct = VerifiedRanges::new();
                    verify(
                        &span.tokens,
                        tokens,
                        lang,
                        &path,
                        &base,
                        params.copy_detect_min_tokens,
                        &mut direct,
                    );
                    if direct.is_empty() && whole_added_file {
                        match adapt::align(&span.tokens, tokens, &path, &base, params) {
                            Ok(Some(aligned)) => match &mut best_adaptation {
                                Some(best)
                                    if best.reused == aligned.reused
                                        && best.edits == aligned.edits
                                        && best.copied.keys().eq(aligned.copied.keys()) =>
                                {
                                    for (range, sources) in aligned.copied {
                                        best.copied.entry(range).or_default().extend(sources);
                                    }
                                }
                                Some(best) if best.reused >= aligned.reused => {}
                                _ => best_adaptation = Some(aligned),
                            },
                            Ok(None) => {}
                            Err(adapt::AlignmentLimited) => limited = true,
                        }
                    } else {
                        for (range, sources) in direct {
                            matches.entry(range).or_default().extend(sources);
                        }
                    }
                }
            }
            let mut edits = None;
            if matches.is_empty()
                && let Some(aligned) = best_adaptation
            {
                matches = aligned.copied;
                edits = Some(aligned.edits);
            }
            if !matches.is_empty() {
                if let Some(source) = matches.values().flatten().next() {
                    learn_mapping(&span.file_path, &source.path, &mut path_mappings);
                }
                verified.push((index, matches, edits));
            }
            if exhausted {
                break 'spans;
            }
        }
        if fetch_failed {
            warn_incomplete(summary, "some historical source files could not be fetched");
        }
        if lookups == 0 {
            warn_incomplete(summary, "historical lookup budget exhausted");
        }
        if limited {
            warn_incomplete(
                summary,
                "candidate search was bounded; only verified matches are discounted",
            );
        }
        for (index, matches, edits) in verified {
            let span = summary.metadata.unresolved_spans[index].clone();
            if !apply_verified(summary, &span, matches, edits.as_deref(), weights) {
                warn_incomplete(
                    summary,
                    "missing original score attribution for a matched span",
                );
            }
        }
    }
    let incomplete = pr_details
        .values()
        .flat_map(|repos| repos.values().flatten())
        .filter_map(|pr| pr.weighted_loc.as_ref())
        .filter(|summary| {
            summary
                .metadata
                .limitations
                .iter()
                .any(|message| message.starts_with(COPY_INCOMPLETE))
        })
        .count();
    if incomplete > 0 {
        eprintln!(
            "{COPY_INCOMPLETE} for {incomplete} PR(s); only verified historical matches were discounted."
        );
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::super::{
        BaselineScope, CategoryTotals, ComparisonIdentity, ComparisonMode, ExcludedCounts,
        InputCompleteness, Lang, RawCounts, ScoringMetadata, ScoringProvenance, ScoringResult,
        SpanOrigin,
    };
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
        let outcome = walk_repo_tree(&client, "ws", "repo", "abc123", &no_excludes(), 100).unwrap();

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
        let outcome = walk_repo_tree(&client, "ws", "repo", "abc123", &no_excludes(), 100).unwrap();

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

    fn small_params() -> CopyDetectParams {
        CopyDetectParams {
            copy_detect_shingle_size: 3,
            copy_detect_minhash_count: 16,
            copy_detect_lsh_bands: 4,
            copy_detect_lsh_rows: 4,
            ..CopyDetectParams::default()
        }
    }

    #[test]
    fn shingle_hashes_is_empty_when_shorter_than_one_shingle() {
        let tokens = tokenize("alpha beta", Lang::Other);
        assert!(shingle_hashes(&tokens, 8).is_empty());
    }

    #[test]
    fn shingle_hashes_of_identical_token_streams_match() {
        let a = tokenize("alpha beta gamma delta epsilon", Lang::Other);
        let b = tokenize("alpha beta gamma delta epsilon", Lang::Other);
        assert_eq!(shingle_hashes(&a, 3), shingle_hashes(&b, 3));
    }

    #[test]
    fn shingle_hashes_ignores_structural_tokens() {
        // A C preprocessor directive line is tokenized as one
        // `Structural` token -- interleaving one must not change the
        // shingle set computed from the surrounding substantive tokens.
        let plain = tokenize("alpha beta gamma delta epsilon", Lang::C);
        let with_directive = tokenize("alpha beta gamma\n#define X 1\ndelta epsilon", Lang::C);
        assert_eq!(
            shingle_hashes(&plain, 3),
            shingle_hashes(&with_directive, 3)
        );
    }

    #[test]
    fn minhash_signature_length_matches_requested_count() {
        let shingles: HashSet<u64> = [1, 2, 3, 4, 5].into_iter().collect();
        assert_eq!(minhash_signature(&shingles, 16).len(), 16);
        assert_eq!(minhash_signature(&shingles, 256).len(), 256);
    }

    #[test]
    fn lsh_bucket_keys_returns_one_key_per_band() {
        let signature: Vec<u64> = (0..16).collect();
        assert_eq!(lsh_bucket_keys(&signature, 4, 4).len(), 4);
    }

    #[test]
    fn estimate_jaccard_from_signatures_matches_true_jaccard_within_tolerance() {
        let a: HashSet<u64> = (1..=100).collect();
        let b: HashSet<u64> = (51..=150).collect();
        let true_jaccard = a.intersection(&b).count() as f64 / a.union(&b).count() as f64;

        let sig_a = minhash_signature(&a, 256);
        let sig_b = minhash_signature(&b, 256);
        let estimated = estimate_jaccard_from_signatures(&sig_a, &sig_b);

        assert!(
            (estimated - true_jaccard).abs() < 0.15,
            "estimated {estimated} too far from true Jaccard {true_jaccard}"
        );
    }

    #[test]
    fn estimate_jaccard_from_signatures_is_zero_on_length_mismatch() {
        assert_eq!(estimate_jaccard_from_signatures(&[1, 2], &[1, 2, 3]), 0.0);
    }

    #[test]
    fn build_repo_tree_index_skips_files_shorter_than_one_shingle() {
        // `small_params()` uses `copy_detect_shingle_size: 3`; "a b"
        // tokenizes to exactly 2 substantive tokens, one short of a
        // whole shingle.
        let contents = vec![("tiny.rs".to_string(), "a b".to_string())];
        let index = build_repo_tree_index(contents, &small_params());
        assert!(index.fingerprints.is_empty());
        assert!(index.lsh_buckets.is_empty());
    }

    #[test]
    fn build_repo_tree_index_near_duplicate_files_share_an_lsh_bucket() {
        let base = "fn process(values: Vec<i32>) -> i32 { \
            let mut total = 0; for value in values.iter() { \
            total = total + value; if total > 100 { break; } } \
            return total; }";
        // Change a single occurrence only, so most of the file's
        // 3-token shingle windows stay byte-identical between the two
        // files -- a `.replace` (every occurrence) would change too
        // large a fraction of the shingle set for this to exercise
        // "near-duplicate", not "dissimilar".
        let near_duplicate = base.replacen("total", "sum", 1);

        let contents = vec![
            ("a.rs".to_string(), base.to_string()),
            ("b.rs".to_string(), near_duplicate),
        ];
        let index = build_repo_tree_index(contents, &small_params());
        assert_eq!(index.fingerprints.len(), 2);

        let shares_a_bucket = index
            .lsh_buckets
            .values()
            .any(|members| members.contains(&0) && members.contains(&1));
        assert!(
            shares_a_bucket,
            "near-identical files should collide in at least one LSH bucket, buckets: {:?}",
            index.lsh_buckets
        );
    }

    #[test]
    fn build_repo_tree_index_dissimilar_files_share_no_lsh_bucket() {
        let contents = vec![
            (
                "a.rs".to_string(),
                "alpha beta gamma delta epsilon zeta eta theta iota kappa \
                 lambda mu nu xi omicron pi rho sigma tau upsilon"
                    .to_string(),
            ),
            (
                "b.rs".to_string(),
                "quokka narwhal platypus axolotl pangolin okapi tapir \
                 capybara wombat dugong manatee gecko iguana chameleon \
                 salamander"
                    .to_string(),
            ),
        ];
        let index = build_repo_tree_index(contents, &small_params());
        assert_eq!(index.fingerprints.len(), 2);

        let shares_a_bucket = index
            .lsh_buckets
            .values()
            .any(|members| members.contains(&0) && members.contains(&1));
        assert!(
            !shares_a_bucket,
            "completely unrelated files must not collide in any LSH bucket, buckets: {:?}",
            index.lsh_buckets
        );
    }

    const BASE_TEXT: &str = "alpha beta gamma delta epsilon zeta eta theta iota kappa \
        lambda mu nu xi omicron pi rho sigma tau upsilon";
    const DISSIMILAR_TEXT: &str = "quokka narwhal platypus axolotl pangolin okapi tapir \
        capybara wombat dugong manatee gecko iguana chameleon salamander";

    /// Same `small_params()` LSH shape, but with a low enough
    /// `copy_detect_min_tokens` for these short synthetic texts to clear
    /// the floor -- `small_params()` alone still carries the production
    /// default of 40.
    fn matching_params() -> CopyDetectParams {
        CopyDetectParams {
            copy_detect_min_tokens: 5,
            ..small_params()
        }
    }

    fn new_span(text: &str) -> UnresolvedSpan {
        UnresolvedSpan {
            file_path: "span.rs".to_string(),
            line_range: (1, 1),
            origin: SpanOrigin::New,
            tokens: tokenize(text, Lang::Other),
            charged_points: 0.0,
            bucket: None,
        }
    }

    #[test]
    fn find_copy_candidates_returns_empty_below_the_token_floor() {
        let index = build_repo_tree_index(
            vec![("a.rs".to_string(), BASE_TEXT.to_string())],
            &matching_params(),
        );
        let params = CopyDetectParams {
            copy_detect_min_tokens: 1000,
            ..matching_params()
        };
        let span = new_span(BASE_TEXT);
        assert!(find_copy_candidates(&span, &index, &params).is_empty());
    }

    #[test]
    fn find_copy_candidates_returns_empty_when_span_shingle_set_is_empty() {
        let index = build_repo_tree_index(
            vec![("a.rs".to_string(), BASE_TEXT.to_string())],
            &matching_params(),
        );
        let params = CopyDetectParams {
            copy_detect_min_tokens: 0,
            ..matching_params()
        };
        // 2 substantive tokens, one short of `small_params()`'s
        // `copy_detect_shingle_size: 3` -- clears the (disabled) token
        // floor but produces no shingles at all.
        let span = new_span("alpha beta");
        assert!(find_copy_candidates(&span, &index, &params).is_empty());
    }

    #[test]
    fn find_copy_candidates_finds_a_near_duplicate_file_above_threshold() {
        let near_duplicate = BASE_TEXT.replacen("gamma", "GAMMA2", 1);
        let index = build_repo_tree_index(
            vec![
                ("a.rs".to_string(), BASE_TEXT.to_string()),
                ("b.rs".to_string(), DISSIMILAR_TEXT.to_string()),
            ],
            &matching_params(),
        );
        let span = new_span(&near_duplicate);
        let matches = find_copy_candidates(&span, &index, &matching_params());

        assert_eq!(matches.len(), 1, "matches: {matches:?}");
        assert_eq!(matches[0].path, "a.rs");
        assert!(matches[0].jaccard >= matching_params().copy_detect_match_threshold);
    }

    #[test]
    fn find_copy_candidates_excludes_dissimilar_files_below_threshold() {
        let index = build_repo_tree_index(
            vec![("b.rs".to_string(), DISSIMILAR_TEXT.to_string())],
            &matching_params(),
        );
        let span = new_span(BASE_TEXT);
        assert!(find_copy_candidates(&span, &index, &matching_params()).is_empty());
    }

    #[test]
    fn find_copy_candidates_sorts_by_descending_jaccard_then_path() {
        let near_duplicate = BASE_TEXT.replacen("gamma", "GAMMA2", 1);
        let index = build_repo_tree_index(
            vec![
                ("exact.rs".to_string(), BASE_TEXT.to_string()),
                ("near.rs".to_string(), near_duplicate),
            ],
            &matching_params(),
        );
        let span = new_span(BASE_TEXT);
        let matches = find_copy_candidates(&span, &index, &matching_params());

        assert_eq!(matches.len(), 2, "matches: {matches:?}");
        assert_eq!(matches[0].path, "exact.rs");
        assert_eq!(matches[0].jaccard, 1.0);
        assert_eq!(matches[1].path, "near.rs");
        assert!(matches[0].jaccard > matches[1].jaccard);
    }

    fn bare_summary() -> WeightedLocSummary {
        WeightedLocSummary {
            result: ScoringResult::default(),
            provenance: ScoringProvenance {
                evidence: Vec::new(),
                diff_fingerprint: None,
                comparison: ComparisonIdentity {
                    source_commit_hash: "src".into(),
                    dest_commit_hash: "dst".into(),
                    mode: ComparisonMode::DirectDiff,
                },
                algorithm_version: 1,
                config_fingerprint: 0,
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

    /// A `New`-origin span already scored into its own fresh
    /// `bare_summary()` at `charged_points` -- mirrors
    /// `cross_pr_move.rs`'s own `pr_with_unresolved_span`'s
    /// `SpanOrigin::New` branch, minus the `PrDetail` wrapper (`copy_detect`'s
    /// corrections operate directly on a `WeightedLocSummary`, not a whole PR).
    fn new_span_with_summary(charged_points: f64) -> (UnresolvedSpan, WeightedLocSummary) {
        let tokens = tokenize(BASE_TEXT, Lang::Other);
        let line_range = (1, tokens.len() as u64);
        let mut summary = bare_summary();
        summary.result.added_points = charged_points;
        summary.result.by_category.insert(
            Bucket::New,
            CategoryTotals {
                points: charged_points,
                unit_count: 1,
            },
        );
        summary.provenance.evidence.push(ChangeEvidence {
            path: "src/widget.rs".into(),
            line_range,
            bucket: Bucket::New,
            size_units: tokens.len() as f64 / 10.0,
            edit_fraction: None,
            complexity_multiplier: 1.0,
            move_pairing: None,
            copy_sources: Vec::new(),
        });
        let span = UnresolvedSpan {
            file_path: "src/widget.rs".into(),
            line_range,
            origin: SpanOrigin::New,
            tokens,
            charged_points,
            bucket: Some(Bucket::New),
        };
        (span, summary)
    }

    #[test]
    fn correct_span_to_copy_reclassifies_new_to_bucket_copy() {
        let weights = EffortWeights::default();
        let tokens = tokenize(BASE_TEXT, Lang::Other);
        let size_units = tokens.len() as f64 / weights.complexity.tokens_per_unit;
        // `complexity_multiplier` back-derives to exactly 1.0 by
        // construction, same trick `cross_pr_move.rs`'s own correction
        // tests use: charge the span at `size_units * bucket_new`.
        let charged = size_units * weights.buckets.bucket_new;
        let (span, mut summary) = new_span_with_summary(charged);

        assert!(correct::apply(
            &mut summary,
            &span,
            sample_match(0, span.tokens.len()),
            None,
            &weights,
            &sample_ratio(&span, 0.0, 0.0)
        ));

        let new_totals = summary
            .result
            .by_category
            .get(&Bucket::New)
            .copied()
            .unwrap_or_default();
        assert_eq!(new_totals.unit_count, 0);
        assert_eq!(new_totals.points, 0.0);

        let copy_totals = summary
            .result
            .by_category
            .get(&Bucket::Copy)
            .copied()
            .expect("Bucket::Copy totals must exist after a correction");
        assert_eq!(copy_totals.unit_count, 1);
        let expected_copy_points = size_units * weights.buckets.bucket_copy;
        assert!((copy_totals.points - expected_copy_points).abs() < 1e-9);
        assert!((summary.result.added_points - expected_copy_points).abs() < 1e-9);

        assert!(
            summary
                .provenance
                .evidence
                .iter()
                .all(|e| e.bucket != Bucket::New),
            "the New-bucket evidence row must be removed, not left stale"
        );
        let copy_evidence = summary
            .provenance
            .evidence
            .iter()
            .find(|e| e.bucket == Bucket::Copy)
            .expect("a Bucket::Copy evidence row must be pushed");
        assert_eq!(copy_evidence.path, span.file_path);
        assert_eq!(copy_evidence.line_range, (1, 1));
        assert!(copy_evidence.move_pairing.is_none());

        assert_eq!(summary.metadata.copied_lines, 1);
    }

    fn sample_match(start: usize, end: usize) -> VerifiedRanges {
        BTreeMap::from([(
            (start, end),
            vec![CopySource {
                path: "tree/a.rs".into(),
                commit: "base".into(),
                line_range: (2, 2),
                kind: CopyKind::ExactTokens,
            }],
        )])
    }

    fn sample_ratio(span: &UnresolvedSpan, comment: f64, doc: f64) -> RawContentRatio {
        let code = 1.0 - comment - doc;
        RawContentRatio {
            file_path: span.file_path.clone(),
            new_range: span.line_range,
            comment_frac: comment,
            doc_frac: doc,
            production_frac: code,
            test_frac: 0.0,
            copy_attribution: Some(super::super::types::CopyAttribution {
                shape: super::super::ComplexityShape::Branch,
                neutral: super::super::NeutralContentSplit { comment, doc, code },
            }),
        }
    }

    #[test]
    fn out_of_bounds_reuse_leaves_score_and_evidence_unchanged() {
        let weights = EffortWeights::default();
        let (span, mut summary) = new_span_with_summary(2.0);
        let before = serde_json::to_value(&summary).unwrap();
        assert!(!correct::apply(
            &mut summary,
            &span,
            sample_match(0, span.tokens.len() + 1),
            None,
            &weights,
            &sample_ratio(&span, 0.0, 0.0),
        ));
        assert_eq!(serde_json::to_value(&summary).unwrap(), before);
    }

    #[test]
    fn partial_copy_moves_units_in_every_scoring_grid() {
        let weights = EffortWeights::default();
        let tokens = tokenize(BASE_TEXT, Lang::Other);
        let size_units = tokens.len() as f64 / weights.complexity.tokens_per_unit;
        let charged = size_units * weights.buckets.bucket_new;
        let (span, mut summary) = new_span_with_summary(charged);

        let initial = RawContentSplit {
            production: size_units * 0.7,
            test: 0.0,
            comment: size_units * 0.2,
            doc: size_units * 0.1,
        };
        summary.result.raw_grid.insert(Bucket::New, initial);
        summary
            .result
            .raw_grid_by_shape
            .entry(Bucket::New)
            .or_default()
            .branch = initial;
        summary.result.neutral_content_grid.insert(
            Bucket::New,
            super::super::NeutralContentSplit {
                code: initial.production,
                comment: initial.comment,
                doc: initial.doc,
            },
        );
        summary.result.by_artifact.production = charged * 0.7;
        summary.result.by_artifact.comment = charged * 0.2;
        summary.result.by_artifact.doc = charged * 0.1;
        assert!(correct::apply(
            &mut summary,
            &span,
            sample_match(5, 15),
            None,
            &weights,
            &sample_ratio(&span, 0.2, 0.1)
        ));
        for bucket in [Bucket::New, Bucket::Copy] {
            assert!((summary.result.raw_grid[&bucket].production - 0.7).abs() < 1e-9);
            assert!(
                (summary.result.raw_grid_by_shape[&bucket].branch.production - 0.7).abs() < 1e-9
            );
            assert!((summary.result.neutral_content_grid[&bucket].code - 0.7).abs() < 1e-9);
        }
        assert!((summary.result.added_points - 1.0).abs() < 1e-9);
        assert!((summary.result.by_artifact.production - 0.7).abs() < 1e-9);
        assert_eq!(summary.provenance.evidence.len(), 3);
    }

    #[test]
    fn adapted_copy_reports_zero_point_reuse_and_charges_the_edit() {
        let weights = EffortWeights::default();
        let (span, mut summary) = new_span_with_summary(2.0);
        summary.result.per_file.insert(
            span.file_path.clone(),
            super::super::FileScoringTotals {
                added_points: summary.result.added_points,
                by_category: summary.result.by_category.clone(),
                ..Default::default()
            },
        );
        let mut old = span.tokens.clone();
        old[10].text = "prior_value".into();
        let alignment = adapt::align(&span.tokens, &old, "tree/a.rs", "base", &matching_params())
            .expect("small input fits the alignment budget")
            .expect("one changed token should preserve the copy match");
        let ratio = sample_ratio(&span, 0.0, 0.0);
        assert!(correct::apply(
            &mut summary,
            &span,
            alignment.copied,
            Some(&alignment.edits),
            &weights,
            &ratio,
        ));
        assert!((summary.result.added_points - 0.1).abs() < 1e-9);
        assert_eq!(summary.result.by_category[&Bucket::Copy].points, 0.0);
        assert_eq!(summary.result.by_category[&Bucket::High].points, 0.1);
        assert_eq!(summary.metadata.copied_lines, 1);
        let file = &summary.result.per_file[&span.file_path];
        assert_eq!(file.added_points, summary.result.added_points);
        assert_eq!(file.by_category[&Bucket::High].points, 0.1);
        assert_eq!(file.copied_lines, 1);
        assert!(summary.provenance.evidence.iter().any(|e| {
            e.copy_sources
                .iter()
                .any(|source| source.path == "tree/a.rs" && source.kind == CopyKind::AlignedTokens)
        }));
    }

    #[test]
    fn a_verified_path_mapping_suggests_renamed_sibling_tests() {
        let mut mappings = Vec::new();
        learn_mapping(
            "repo/safe/lib/math/detail/data.cc",
            "repo/math/detail/data.cc",
            &mut mappings,
        );
        assert_eq!(mappings, vec![("repo/safe/lib/".into(), "repo/".into())]);
        let mapped = "repo/math/test/test_fixed.cc";
        assert_eq!(
            alternate_test_path(mapped).as_deref(),
            Some("repo/math/test/fixed_test.cc")
        );
    }
}
