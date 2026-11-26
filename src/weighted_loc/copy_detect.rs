//! Copy-from-untouched-code detection
//! (`COPY_FROM_UNTOUCHED_CODE_DETECTION_PLAN.md`): finds a PR's near-
//! verbatim copies of content that already exists elsewhere in the repo
//! tree and was never touched by any PR's diff, so `cross_pr_move.rs`'s
//! delete-then-readd matching (which can only ever see content *some*
//! PR's diff touched) structurally cannot catch it. Only runs when
//! `--copy-detect` is passed (`CopyDetectParams`, `types.rs`); not yet
//! wired into the CLI/scan pipeline.
//!
//! This module implements the plan's Step 3 ("tree-walk + fetch") and
//! Step 4 ("shingle/MinHash/LSH index build"): `walk_repo_tree`
//! recursively lists a repo's tree at one commit via
//! `BitbucketClient::fetch_tree_entries`, applying the same
//! `ExcludeMatcher` used for diffstat filtering and enforcing
//! `CopyDetectParams::copy_detect_max_tree_files` as a per-repo hard cap
//! (plan sub-decision E: log + skip the whole repo over the cap, not a
//! partial index or a hard failure -- see `TreeWalkOutcome::
//! LimitExceeded`); `fetch_tree_file_contents` then fetches every
//! surviving file's content concurrently on the shared worker pool, the
//! same shape as `fetch.rs`'s `fetch_diffstats`/`fetch_line_stats`.
//!
//! `build_repo_tree_index` turns that `(path, text)` output into a
//! `RepoTreeIndex`: one `FileFingerprint` per file (its deduplicated
//! k-token shingle set, hashed to `u64`s, plus a `copy_detect_minhash_count`-
//! long MinHash signature over that set), banded into
//! `copy_detect_lsh_bands` LSH buckets of `copy_detect_lsh_rows` rows
//! each.
//!
//! `find_copy_candidates` (Step 5, the matching pass) takes it from
//! there: shingles/MinHashes a `New`-origin `UnresolvedSpan`'s own
//! tokens the identical way, probes `RepoTreeIndex::lsh_buckets` for a
//! sub-linear candidate set instead of a pairwise scan of every indexed
//! file, then Jaccard-verifies each survivor against its real shingle
//! set (not the MinHash estimate) before accepting a copy.
//!
//! `apply_copy_detect_corrections`/`correct_span_to_copy` (Step 6, the
//! scoring correction) consume `find_copy_candidates`'s `CopyMatch`
//! results: a matched `New`-origin span is reclassified to the new
//! `Bucket::Copy`/`bucket_copy` weight (`types.rs`), mirroring
//! `cross_pr_move.rs`'s own "adjust totals in place" correction, scoped
//! to one `WeightedLocSummary` at a time since a copy's source stays put
//! (no second PR/side to also correct, unlike a move). Still not wired
//! into the scan pipeline -- no caller outside this module's own tests
//! yet; Step 7 adds the `--copy-detect` CLI flag and the `main.rs` pass
//! that calls both functions per repo/PR. All hashing here is a plain,
//! explicitly-specified FNV-1a/splitmix64 mix -- deliberately not
//! Rust's default `HashMap` hasher (randomized per-process), since a
//! `RepoTreeIndex` is meant to round-trip through `CacheEntry::TreeIndex`
//! (`cache.rs`) and be reused by a later run without rebuilding.
use crate::bitbucket::{BitbucketClient, TreeEntryKind};
use crate::cache::{Cache, cached_repo_tree_index, store_repo_tree_index};
use crate::dateutil::parse_bb_ts;
use crate::filters::ExcludeMatcher;
use crate::stats::PrDetail;
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::mpsc;
use threadpool::ThreadPool;

use super::{
    Bucket, ChangeEvidence, CopyDetectParams, EffortWeights, RawContentRatio, SpanOrigin, Token,
    TokenKind, UnresolvedSpan, WeightedLocSummary, lang_for_path, tokenize,
};
// Only the test module below constructs a `RawContentSplit` literal directly
// (production code only reads/writes through `summary.result.raw_grid`'s
// existing entries); a plain `use` above would warn as unused in a non-test
// build.
#[cfg(test)]
use super::RawContentSplit;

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
/// Stops the moment the surviving file count would exceed `max_files`,
/// without walking any further subdirectories (plan sub-decision E: the
/// caller logs this as a documented limitation and skips copy-detection
/// for the whole repo, rather than indexing a silently-partial tree).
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
    let substantive_count = span.tokens.iter().filter(|token| is_substantive(token)).count();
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

/// Physical line count a token span covers -- duplicated from
/// `summary/stages/edits.rs`'s own `span_line_count` for the same
/// module-boundary reason as `substantive_count` above.
fn span_line_count(tokens: &[Token]) -> u64 {
    tokens
        .iter()
        .map(|t| t.line_offset)
        .collect::<HashSet<_>>()
        .len() as u64
}

/// One accepted copy match for one of this PR's own `New`-origin
/// `UnresolvedSpan`s -- pairs the span back with `find_copy_candidates`'s
/// own best (highest-Jaccard, ties broken by path) survivor, so
/// `apply_copy_detect_corrections` knows which span to reclassify.
/// `best_match` is retained for traceability/future reporting use (Step
/// 8) even though today's correction logic only needs `span`'s own
/// charged-points/token data to compute the `Bucket::Copy` replacement
/// charge -- see `correct_span_to_copy`'s own doc for why no per-match
/// detail (path, Jaccard) is folded into scoring itself.
pub(crate) struct CopyCorrection<'a> {
    pub span: &'a UnresolvedSpan,
    #[allow(dead_code)] // retained for Step 8's traceability/reporting use, see doc comment above
    pub best_match: &'a CopyMatch,
}

/// Apply every accepted copy match against a single PR's own already-
/// built `WeightedLocSummary`, mutating it in place -- the "adjust
/// totals" approach `cross_pr_move.rs`'s `apply_cross_pr_corrections`
/// uses, scoped to one side only: unlike a move, a copy's source stays
/// in place and untouched (it is not "relocated"), so there is no second
/// PR/side to also correct here -- no `correct_old_side` analog needed.
pub(crate) fn apply_copy_detect_corrections(
    summary: &mut WeightedLocSummary,
    corrections: &[CopyCorrection],
    weights: &EffortWeights,
) {
    // Built once per call, not per correction, and *owned* (cloned out of
    // `summary.metadata` up front) rather than borrowed: the loop below
    // needs `&mut summary` on every iteration, which a lookup still
    // borrowing from `summary` would conflict with. Keyed by the same
    // `(file_path, new_range)` convention `RawContentRatio` and
    // `UnresolvedSpan::line_range` both use for a `SpanOrigin::New` span
    // -- see `RawContentRatio`'s own doc. `summary.metadata` itself stays
    // a flat `Vec` (JSON-serializable); this index is purely in-memory/
    // ephemeral for this one pass.
    let ratio_lookup: HashMap<(String, (u64, u64)), RawContentRatio> = summary
        .metadata
        .block_content_ratios
        .iter()
        .map(|r| ((r.file_path.clone(), r.new_range), r.clone()))
        .collect();
    for correction in corrections {
        let ratio = ratio_lookup.get(&(
            correction.span.file_path.clone(),
            correction.span.line_range,
        ));
        correct_span_to_copy(summary, correction.span, weights, ratio);
    }
}

/// Subtract a matched `New`-origin span's already-charged `New`-bucket
/// points from `summary`, then add the `Copy`-bucket replacement --
/// mirrors `cross_pr_move.rs`'s `correct_new_side` move-side half
/// exactly, including its algebraic back-derivation of
/// `complexity_multiplier` from `charged_points` (see that function's own
/// doc for the full rationale: `size_units` is independently
/// reproducible from `span.tokens`, so `complexity_multiplier` falls out
/// without needing the span's original raw source text, which
/// `UnresolvedSpan` never retained). Simpler than `correct_new_side` in
/// one respect: a copy has no "residual" concept (`find_copy_candidates`
/// verifies the whole span's shingle set against one tree file, not a
/// partial match), so there is nothing to additionally charge beyond the
/// single `Bucket::Copy` replacement.
///
/// Known, deliberate limitations:
/// - the pushed `ChangeEvidence` row's `move_pairing` stays `None`.
///   `MovePairing`'s shape (confidence tiers, another PR's id) is
///   specific to a move's "other side" and does not fit a copy's
///   untouched-tree source; adding a parallel pairing type is deferred
///   rather than forcing an awkward reuse.
/// - `by_artifact` is never corrected here (pre-existing gap, not
///   introduced by this function -- see this module's own doc). `ratio`
///   (`None` for a span whose originating block predates
///   `RawContentRatio` existing, e.g. an older cache entry) fixes up
///   `raw_grid` specifically: `raw_grid[Bucket::New]`'s four fields lose
///   exactly this span's own `size_units`-worth share, and
///   `raw_grid[Bucket::Copy]` gains the identical split -- the content-
///   type *composition* of a span's text cannot change just because its
///   bucket did. When `ratio` is `None`, `raw_grid` is left as-is for
///   this span (degraded fidelity, not a panic).
/// - `raw_grid_by_shape`/`neutral_content_grid` (Stage 3/Slice 2's own
///   per-bucket grids) are never corrected here either, in the same
///   pre-existing-gap spirit as `by_artifact` above: `RawContentRatio`
///   retains only the four content-type fractions this function needs
///   for `raw_grid`, not this span's `ComplexityShape` or its unweighted
///   comment/doc token split, so there is no stored data to move
///   `Bucket::New`'s share of either grid into `Bucket::Copy` with. Left
///   as `Bucket::New`-attributed in both grids for a copy-detected span
///   (degraded fidelity, not a panic) -- same scope boundary `ratio ==
///   None` already draws for `raw_grid` itself, just unconditional here
///   rather than cache-age-dependent.
fn correct_span_to_copy(
    summary: &mut WeightedLocSummary,
    span: &UnresolvedSpan,
    weights: &EffortWeights,
    ratio: Option<&RawContentRatio>,
) {
    let charged = span.charged_points;
    let size_units = substantive_count(&span.tokens) / weights.complexity.tokens_per_unit;
    let denom = size_units * weights.buckets.bucket_new;
    let complexity_multiplier = if denom > 0.0 { charged / denom } else { 1.0 };

    summary.result.added_points = (summary.result.added_points - charged).max(0.0);
    {
        let totals = summary.result.by_category.entry(Bucket::New).or_default();
        totals.points = (totals.points - charged).max(0.0);
        totals.unit_count = totals.unit_count.saturating_sub(1);
    }
    if let Some(file) = summary.result.per_file.get_mut(&span.file_path) {
        file.added_points = (file.added_points - charged).max(0.0);
        let totals = file.by_category.entry(Bucket::New).or_default();
        totals.points = (totals.points - charged).max(0.0);
        totals.unit_count = totals.unit_count.saturating_sub(1);
    }
    if let Some(idx) = summary.provenance.evidence.iter().position(|e| {
        e.path == span.file_path && e.line_range == span.line_range && e.bucket == Bucket::New
    }) {
        summary.provenance.evidence.remove(idx);
    }

    let copy_points = size_units * weights.buckets.bucket_copy * complexity_multiplier;
    summary.result.added_points += copy_points;
    {
        let totals = summary.result.by_category.entry(Bucket::Copy).or_default();
        totals.points += copy_points;
        totals.unit_count += 1;
    }
    {
        let file = summary.result.per_file.entry(span.file_path.clone()).or_default();
        file.added_points += copy_points;
        let totals = file.by_category.entry(Bucket::Copy).or_default();
        totals.points += copy_points;
        totals.unit_count += 1;
    }
    summary.provenance.evidence.push(ChangeEvidence {
        path: span.file_path.clone(),
        line_range: span.line_range,
        bucket: Bucket::Copy,
        size_units,
        edit_fraction: None,
        complexity_multiplier,
        move_pairing: None,
    });

    if let Some(ratio) = ratio {
        let comment = size_units * ratio.comment_frac;
        let doc = size_units * ratio.doc_frac;
        let production = size_units * ratio.production_frac;
        let test = size_units * ratio.test_frac;

        let new_cell = summary.result.raw_grid.entry(Bucket::New).or_default();
        new_cell.comment = (new_cell.comment - comment).max(0.0);
        new_cell.doc = (new_cell.doc - doc).max(0.0);
        new_cell.production = (new_cell.production - production).max(0.0);
        new_cell.test = (new_cell.test - test).max(0.0);

        let copy_cell = summary.result.raw_grid.entry(Bucket::Copy).or_default();
        copy_cell.comment += comment;
        copy_cell.doc += doc;
        copy_cell.production += production;
        copy_cell.test += test;

        if let Some(file) = summary.result.per_file.get_mut(&span.file_path) {
            let new_cell = file.raw_grid.entry(Bucket::New).or_default();
            new_cell.comment = (new_cell.comment - comment).max(0.0);
            new_cell.doc = (new_cell.doc - doc).max(0.0);
            new_cell.production = (new_cell.production - production).max(0.0);
            new_cell.test = (new_cell.test - test).max(0.0);

            let copy_cell = file.raw_grid.entry(Bucket::Copy).or_default();
            copy_cell.comment += comment;
            copy_cell.doc += doc;
            copy_cell.production += production;
            copy_cell.test += test;
        }
    }

    let copied_lines = span_line_count(&span.tokens);
    summary.metadata.copied_lines += copied_lines;
    if let Some(file) = summary.result.per_file.get_mut(&span.file_path) {
        file.copied_lines += copied_lines;
    }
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
                    Some(existing) if merged > existing.1 => {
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
    latest.into_iter().map(|(repo, (commit, _))| (repo, commit)).collect()
}

/// Builds (or reuses, via `CacheEntry::TreeIndex`) every repo's own
/// `RepoTreeIndex` at `pick_repo_tree_commits`' chosen commit. A repo
/// whose tree walk reports `TreeWalkOutcome::LimitExceeded` (plan
/// sub-decision E) is left out of the returned map entirely and its
/// name added to `limited_repos` instead, so `run_copy_detect`'s caller
/// can log the documented limitation on every one of that repo's PRs
/// rather than silently skipping them.
fn build_or_load_indexes(
    client: &BitbucketClient,
    workspace: &str,
    repo_commits: &HashMap<String, String>,
    exclude: &ExcludeMatcher,
    params: &CopyDetectParams,
    pool: &ThreadPool,
    cache: &mut Cache,
    limited_repos: &mut HashSet<String>,
) -> Result<HashMap<String, RepoTreeIndex>> {
    let mut indexes = HashMap::new();
    for (repo, commit) in repo_commits {
        if let Some(cached) = cached_repo_tree_index(cache, workspace, repo, commit) {
            indexes.insert(repo.clone(), cached);
            continue;
        }
        let paths = match walk_repo_tree(
            client,
            workspace,
            repo,
            commit,
            exclude,
            params.copy_detect_max_tree_files,
        )? {
            TreeWalkOutcome::LimitExceeded => {
                limited_repos.insert(repo.clone());
                continue;
            }
            TreeWalkOutcome::Paths(paths) => paths,
        };
        let contents = fetch_tree_file_contents(client, workspace, repo, commit, paths, pool)?;
        let index = build_repo_tree_index(contents, params);
        store_repo_tree_index(cache, workspace, repo, commit, index.clone());
        indexes.insert(repo.clone(), index);
    }
    Ok(indexes)
}

/// Step 7's scan-pipeline orchestration, called from `main.rs` only when
/// `--copy-detect` was passed: picks each scanned repo's tree commit,
/// builds/reuses its `RepoTreeIndex`, then matches and corrects every
/// PR's own `New`-origin `UnresolvedSpan`s against it -- skipping any
/// span whose `(author_uuid, repo, pr_index, span_index)` locator
/// already appears in `resolved_by_cross_pr_move`
/// (`resolved_new_span_locators`, `cross_pr_move.rs`), so a span already
/// resolved as a cross-PR move is never double-evaluated for
/// copy-detection too (plan's architecture sketch). A repo whose tree
/// walk hit `copy_detect_max_tree_files` gets a documented limitation
/// pushed onto every one of its PRs' `ScoringMetadata.limitations`
/// instead of a match attempt (plan sub-decision E).
///
/// Matches are collected into an owned `Vec` per PR before that PR's
/// `WeightedLocSummary` is borrowed mutably for
/// `apply_copy_detect_corrections` -- the same two-phase shape
/// `cross_pr_move.rs`'s `collect_cross_pr_spans`/
/// `apply_cross_pr_corrections` split achieves, just scoped to one PR's
/// inner loop instead of the whole run, since a copy's "other side" is
/// always the *same* PR's own summary (never a second PR to also look
/// up).
pub(crate) fn run_copy_detect(
    client: &BitbucketClient,
    workspace: &str,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    exclude: &ExcludeMatcher,
    weights: &EffortWeights,
    pool: &ThreadPool,
    cache: &mut Cache,
    resolved_by_cross_pr_move: &HashSet<(String, String, usize, usize)>,
) -> Result<()> {
    let repo_commits = pick_repo_tree_commits(pr_details);
    let mut limited_repos: HashSet<String> = HashSet::new();
    let indexes = build_or_load_indexes(
        client,
        workspace,
        &repo_commits,
        exclude,
        &weights.copy_detect,
        pool,
        cache,
        &mut limited_repos,
    )?;

    for (author_uuid, by_repo) in pr_details.iter_mut() {
        for (repo, prs) in by_repo.iter_mut() {
            if limited_repos.contains(repo) {
                for pr in prs.iter_mut() {
                    if let Some(summary) = pr.weighted_loc.as_mut() {
                        summary.metadata.limitations.push(format!(
                            "copy-detect skipped: {repo}'s tree exceeds the {}-file cap",
                            weights.copy_detect.copy_detect_max_tree_files
                        ));
                    }
                }
                continue;
            }
            let Some(index) = indexes.get(repo) else {
                continue;
            };
            for (pr_index, pr) in prs.iter_mut().enumerate() {
                let Some(summary) = pr.weighted_loc.as_mut() else {
                    continue;
                };
                let mut owned: Vec<(UnresolvedSpan, CopyMatch)> = Vec::new();
                for (span_index, span) in summary.metadata.unresolved_spans.iter().enumerate() {
                    if span.origin != SpanOrigin::New {
                        continue;
                    }
                    let key = (author_uuid.clone(), repo.clone(), pr_index, span_index);
                    if resolved_by_cross_pr_move.contains(&key) {
                        continue;
                    }
                    if let Some(best) =
                        find_copy_candidates(span, index, &weights.copy_detect).into_iter().next()
                    {
                        owned.push((span.clone(), best));
                    }
                }
                if owned.is_empty() {
                    continue;
                }
                let corrections: Vec<CopyCorrection> = owned
                    .iter()
                    .map(|(span, best_match)| CopyCorrection { span, best_match })
                    .collect();
                apply_copy_detect_corrections(summary, &corrections, weights);
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use super::super::{
        BaselineScope, CategoryTotals, ComparisonIdentity, ComparisonMode, ExcludedCounts,
        InputCompleteness, Lang, RawCounts, ScoringMetadata, ScoringProvenance, ScoringResult,
        SpanOrigin,
    };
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
        let with_directive =
            tokenize("alpha beta gamma\n#define X 1\ndelta epsilon", Lang::C);
        assert_eq!(shingle_hashes(&plain, 3), shingle_hashes(&with_directive, 3));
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
        let true_jaccard =
            a.intersection(&b).count() as f64 / a.union(&b).count() as f64;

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
        let index =
            build_repo_tree_index(vec![("a.rs".to_string(), BASE_TEXT.to_string())], &matching_params());
        let params = CopyDetectParams {
            copy_detect_min_tokens: 1000,
            ..matching_params()
        };
        let span = new_span(BASE_TEXT);
        assert!(find_copy_candidates(&span, &index, &params).is_empty());
    }

    #[test]
    fn find_copy_candidates_returns_empty_when_span_shingle_set_is_empty() {
        let index =
            build_repo_tree_index(vec![("a.rs".to_string(), BASE_TEXT.to_string())], &matching_params());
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
        summary
            .result
            .by_category
            .insert(Bucket::New, CategoryTotals { points: charged_points, unit_count: 1 });
        summary.provenance.evidence.push(ChangeEvidence {
            path: "src/widget.rs".into(),
            line_range,
            bucket: Bucket::New,
            size_units: tokens.len() as f64 / 10.0,
            edit_fraction: None,
            complexity_multiplier: 1.0,
            move_pairing: None,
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

        correct_span_to_copy(&mut summary, &span, &weights, None);

        let new_totals = summary.result.by_category.get(&Bucket::New).copied().unwrap_or_default();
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
            summary.provenance.evidence.iter().all(|e| e.bucket != Bucket::New),
            "the New-bucket evidence row must be removed, not left stale"
        );
        let copy_evidence = summary
            .provenance
            .evidence
            .iter()
            .find(|e| e.bucket == Bucket::Copy)
            .expect("a Bucket::Copy evidence row must be pushed");
        assert_eq!(copy_evidence.path, span.file_path);
        assert_eq!(copy_evidence.line_range, span.line_range);
        assert!(copy_evidence.move_pairing.is_none());

        assert_eq!(summary.metadata.copied_lines, span_line_count(&span.tokens));
    }

    #[test]
    fn apply_copy_detect_corrections_applies_every_correction() {
        let weights = EffortWeights::default();
        let tokens = tokenize(BASE_TEXT, Lang::Other);
        let size_units = tokens.len() as f64 / weights.complexity.tokens_per_unit;
        let charged = size_units * weights.buckets.bucket_new;
        let (span, mut summary) = new_span_with_summary(charged);
        let best_match = CopyMatch { path: "tree/a.rs".to_string(), jaccard: 0.95 };
        let corrections = vec![CopyCorrection { span: &span, best_match: &best_match }];

        apply_copy_detect_corrections(&mut summary, &corrections, &weights);

        assert_eq!(summary.result.by_category.get(&Bucket::New).copied().unwrap_or_default().unit_count, 0);
        assert_eq!(summary.result.by_category.get(&Bucket::Copy).copied().unwrap_or_default().unit_count, 1);
        assert!(summary.metadata.copied_lines > 0);
    }

    #[test]
    fn apply_copy_detect_corrections_moves_raw_grid_units_using_the_ratio_side_table() {
        let weights = EffortWeights::default();
        let tokens = tokenize(BASE_TEXT, Lang::Other);
        let size_units = tokens.len() as f64 / weights.complexity.tokens_per_unit;
        let charged = size_units * weights.buckets.bucket_new;
        let (span, mut summary) = new_span_with_summary(charged);

        summary.result.raw_grid.insert(
            Bucket::New,
            RawContentSplit { production: size_units * 0.7, test: 0.0, comment: size_units * 0.2, doc: size_units * 0.1 },
        );
        summary.metadata.block_content_ratios.push(RawContentRatio {
            file_path: span.file_path.clone(),
            new_range: span.line_range,
            comment_frac: 0.2,
            doc_frac: 0.1,
            production_frac: 0.7,
            test_frac: 0.0,
        });

        let best_match = CopyMatch { path: "tree/a.rs".to_string(), jaccard: 0.95 };
        let corrections = vec![CopyCorrection { span: &span, best_match: &best_match }];

        apply_copy_detect_corrections(&mut summary, &corrections, &weights);

        let new_cell = summary.result.raw_grid.get(&Bucket::New).copied().unwrap_or_default();
        assert!(new_cell.production.abs() < 1e-9);
        assert!(new_cell.comment.abs() < 1e-9);
        assert!(new_cell.doc.abs() < 1e-9);

        let copy_cell = summary
            .result
            .raw_grid
            .get(&Bucket::Copy)
            .copied()
            .expect("Bucket::Copy raw_grid cell must exist after a ratio-driven correction");
        assert!((copy_cell.production - size_units * 0.7).abs() < 1e-9);
        assert!((copy_cell.comment - size_units * 0.2).abs() < 1e-9);
        assert!((copy_cell.doc - size_units * 0.1).abs() < 1e-9);
        assert_eq!(copy_cell.test, 0.0);
    }

    #[test]
    fn apply_copy_detect_corrections_is_a_noop_on_an_empty_slice() {
        let weights = EffortWeights::default();
        let (_span, mut summary) = new_span_with_summary(1.0);
        let before_points = summary.result.added_points;

        apply_copy_detect_corrections(&mut summary, &[], &weights);

        assert_eq!(summary.result.added_points, before_points);
        assert_eq!(summary.result.by_category.get(&Bucket::New).unwrap().unit_count, 1);
        assert_eq!(summary.metadata.copied_lines, 0);
    }
}
