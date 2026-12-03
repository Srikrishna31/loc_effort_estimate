# Copy-from-Untouched-Code Detection — Design & Implementation Plan

Status: **implemented with historical verification.** The sections below
record the original design. The current detector uses the reference tree only
to discover candidates; it verifies a different, unchanged path at the PR's
merge base before applying a discount. For a substantially matching added
file, it aligns the source and destination and scores the residual edits.
Verified reused tokens default to zero effort points and retain provenance.
Named hexadecimal `std::array` payloads can also match across uniform
`U`-suffix rewrites. Standalone CLI usage remains
opt-in, while dashboard Refresh runs verification by default. See the README
for usage and reporting.

## Goal

Detect new content in a PR's diff that is a near-verbatim **copy** of
content that already exists elsewhere in the repo tree and was **never
touched** by any PR's diff (so `CROSS_PR_MOVE_DETECTION_PLAN.md`'s
delete-in-PR-A/re-add-in-PR-B matching structurally cannot see it — no
`UnresolvedSpan` of `Old` origin is ever produced for untouched content).
Charge the copied portion at a reduced, configurable rate instead of full
`bucket_new`, reflecting that copying and adapting existing code is real
but lesser effort than organic new authorship — **not** zero, unlike
`Bucket::Move` (the source here is not being relocated; it stays in place
and in active use, so "charge once" doesn't apply the same way).

## Motivating example

Restated briefly from `CROSS_PR_MOVE_DETECTION_PLAN.md:26-83` (full
writeup there): PR 19128 added ~32,934 points of brand-new-looking content
under `aeva/safe/lib/math/*` and `aeva/safe/lib/core/*`. The equivalent
code was not deleted from `aeva/math`/`aeva/core` by any PR — it still
exists at `HEAD`, now wrapped in thin compatibility shims. The content was
copied while the source stayed in place, then improved. No amount of
cross-PR move matching between PR diffs can ever catch this, because the
source was never anyone's diff to match against — it has to be found by
looking at the *tree*, not the *history of changes*.

## Decisions (confirmed this session)

1. **Tree indexing source**: full Bitbucket Cloud API tree listing +
   fetch — list and fetch every file in the repo tree via the existing
   `BitbucketClient`, once per repo per run, cached on disk by
   `(workspace, repo, commit)` across runs so an unchanged branch never
   re-fetches. (Rejected: a local git clone per repo — no new runtime
   dependency on a git binary/disk-managed checkouts; rejected: lazy/
   targeted fetch — simplest mental model preferred over chasing
   candidate-file heuristics that could silently miss matches.)
2. **Matching approach**: a dedicated near-duplicate index — k-shingling
   over token streams + MinHash signatures + LSH banding for sub-linear
   candidate retrieval — built once per indexed repo tree. (Rejected:
   reusing `move_detect.rs`/`cross_pr_move.rs`'s existing exact-match/
   fingerprint/budgeted-approximate machinery verbatim — that machinery's
   candidate pool today is "every other scanned PR's leftover spans",
   bounded by PR count; here the candidate pool is "every file in the
   repo tree", which can be orders of magnitude larger and needs
   near-constant-time lookup, not pairwise comparison.)
3. **Cost control / trigger**: a new opt-in CLI flag (`--copy-detect`,
   working name — confirm final name in Step 1), `requires =
   "weighted_loc"` exactly like `--cross-pr-move-detect` (`cli.rs:271`),
   and only evaluates `New`-origin `UnresolvedSpan`s at or above a minimum
   size floor (open sub-decision C below) to bound cost on repos with many
   small, unremarkable additions.

## Decisions (confirmed this session, continued)

### A. Scoring treatment for a detected copy — resolved: new dedicated column

A new `Bucket::Copy` (alongside today's `Bucket::Move`/`Bucket::New` in
`src/weighted_loc/types.rs:897-905`) with its own `bucket_copy` weight in
`BucketWeights` (`types.rs:26-46`), positioned **between** `bucket_move`
(cheapest — pure relocation) and `bucket_low`/`bucket_new` — copying still
requires finding the source, adapting it, and wiring it into a new
location. Report-level treatment: a **new, dedicated** `copied_lines`
field on `ScoringMetadata`/`WeightedLocBreakdown` (mirroring
`moved_lines_cross_pr`'s precedent from `CROSS_PR_MOVE_DETECTION_PLAN.md`
step 6/7), its own XLSX/HTML/legend column — not folded into the existing
"Moved Lines" column, since move and copy are distinct effort semantics
and conflating them in one number would be a regression in auditability.

### B. Which commit is "the tree" — resolved: branch tip at scan time

Index each repo's tree at the **chronologically-latest `dest_commit_hash`**
seen across that repo's scanned PRs in the current run (one tree snapshot
per repo per run, cached by `(workspace, repo, commit)`). Accepted
tradeoff: a theoretical false-positive window if an old PR is compared
against tree content added after it merged — documented as a known
limitation (`ScoringMetadata.limitations`), not blocking.

### C. Shingle/MinHash parameters

Starting defaults (same spirit as `CrossPrMoveDetectParams`'s own
defaults — concrete numbers now, explicitly open to recalibration against
real data once this runs against `aevainc/eve`):

| Parameter | Proposed default | Notes |
|---|---|---|
| Shingle size `k` (tokens) | 8 | Reuses the existing `tokenize` module's per-language `Token` stream (`src/weighted_loc/tokenize/{c_family,python,other}.rs`) as the substrate, same as `move_detect.rs` already does. |
| MinHash signature size | 128 permutations | Standard starting point for Jaccard estimation accuracy; cheap to compute with a family of multiplicative hashes rather than true random permutations. |
| LSH bands × rows | 32 bands × 4 rows | Tuned so a true ≥0.3-similar pair collides in at least one band with high probability (banding math to be verified in Step 2, not assumed correct from this table alone). |
| Minimum New-span size to evaluate | 40 tokens (vs. `MoveDetectParams`'s in-PR `move_min_tokens: 10`) | Deliberately higher floor than in-PR/cross-PR move detection: whole-tree-scale candidate volume makes small spans both noisier (more incidental false positives) and costlier (more candidates survive LSH banding) to evaluate. |
| Jaccard acceptance threshold | 0.5 (vs. `cross_pr_move_match_threshold: 0.3`) | Stricter than the other two plans' `0.3` default for the same reason — whole-tree candidate volume needs a higher bar before calling something a copy. |

### D. File-type/path scope — resolved: reuse `--exclude` as-is

Reuse the existing `ExcludeMatcher` (`src/filters.rs`, already used to
filter diffstats and test-vs-production classification) to skip vendored/
generated/binary paths during the tree walk — same `--exclude` patterns
as diffstat filtering, no second parallel exclusion mechanism.

### E. Per-run cost ceiling — resolved: log + skip over cap

A hard cap mirroring `cross_pr_move_candidate_budget`'s `MatchingLimited`
precedent (`src/weighted_loc/types.rs:168-193`, `cross_pr_move.rs`) — a
configurable max file count per repo tree. A repo whose tree exceeds the
cap gets copy-detection **skipped for that repo**, logged as a documented
limitation (`ScoringMetadata.limitations`) — the run continues and still
produces a result, rather than hard-failing or aborting.

## Architecture sketch

- **New module** `src/weighted_loc/copy_detect.rs` (or a new top-level
  `src/tree_index.rs` if the Bitbucket-fetch half grows large enough to
  deserve separation from the matching half — decide in Step 1):
  - `RepoTreeIndex`: built once per `(workspace, repo, commit)`, holds
    per-file MinHash signatures banded into LSH buckets.
  - `build_repo_tree_index(client, workspace, repo, commit, exclude, pool)
    -> Result<RepoTreeIndex>`: walks the tree (explicit per-directory
    recursion following `commit_directory` `self` links, not the API's
    own `max_depth` — that parameter risks a `555` timeout on large repos
    per Bitbucket's own docs), fetches every surviving file's content
    concurrently on the shared `ThreadPool`, tokenizes, shingles, and
    MinHashes it.
  - `find_copy_candidates(span: &UnresolvedSpan, index: &RepoTreeIndex,
    params: &CopyDetectParams) -> Vec<CopyMatch>`: LSH bucket lookup for
    the span's own MinHash signature, Jaccard-verify survivors against the
    threshold.
- **New Bitbucket client method(s)** in `src/bitbucket/prs.rs`:
  `fetch_tree_entries(workspace, repo, commit, path) -> Result<Vec<TreeEntry>>`
  (one paginated directory listing call) plus reuse of the existing
  `fetch_file_content_at` for leaf fetches.
- **New cache entry** in `src/cache.rs`, parallel to `WeightedLocCacheEntry`:
  a `RepoTreeIndexCacheEntry` keyed by `(workspace, repo, commit)` (coarser
  than today's per-PR cache key), storing the serialized MinHash index so
  a second run against the same branch tip skips the fetch+index entirely.
- **New types** in `src/weighted_loc/types.rs`: `CopyDetectParams`
  (mirrors `CrossPrMoveDetectParams`'s shape — shingle size, MinHash
  count, band/row split, threshold, min span size, file-count cap) plus
  its `*Override`/merge plumbing, following the existing
  `EffortWeightsOverride` pattern exactly.
- **CLI**: new `--copy-detect` flag in `src/cli.rs`, `requires =
  "weighted_loc"`, wired into `main.rs` as a further pass — **after**
  `scan_all_repos` and the existing `--cross-pr-move-detect` correction
  (so a span already resolved as a cross-PR move is never
  double-evaluated for copy-detection too), **before** `build_rows`.

## Step-by-step implementation plan

1. Confirm final CLI flag name (`--copy-detect` working name) and whether
   this needs its own branch or extends `ka/cross_repo_move_detection`
   after that branch merges — **next go-ahead needed before work starts.**
2. `CopyDetectParams` + override/merge plumbing in `types.rs`, validated
   the same way `CrossPrMoveDetectParams::validate` is.
3. Tree-walk + fetch: `fetch_tree_entries`, recursive walk helper, content
   fetch reusing `fetch_file_content_at`, all pool-parallelized.
4. Shingle/MinHash/LSH index build + `RepoTreeIndexCacheEntry` persistence
   in `cache.rs`.
5. Matching pass: `find_copy_candidates`, wired per-repo (once) then
   per-PR's `New`-origin unresolved spans above the size floor.
6. Scoring correction: new `Bucket::Copy`/`bucket_copy` weight, apply to
   `ScoringResult`/`by_category` the same way `apply_cross_pr_corrections`
   adjusts totals today — new correction function, not a reuse of that
   one (different bucket, different not-fully-offset charge).
7. CLI wiring (`cli.rs`, `main.rs`), gated `requires = "weighted_loc"`.
8. Report rendering: new column(s) per sub-decision A, XLSX/HTML/legend,
   mirroring this session's `moved_lines_cross_pr` rendering work.

## Testing plan (draft)

- Shingle/MinHash/LSH unit tests: known-similar token streams land in the
  same LSH bucket; known-dissimilar ones don't; Jaccard estimate accuracy
  within a tolerance of the true Jaccard for a synthetic token stream pair.
- Tree-walk tests: paginated directory listing merges correctly across
  pages; `commit_directory` recursion terminates and covers nested
  subdirectories; `ExcludeMatcher`-excluded paths never fetched.
- Cache round-trip: a second run against an unchanged `(workspace, repo,
  commit)` never re-fetches the tree or re-runs the index build.
- File-count cap / `MatchingLimited`-style budget test: exceeding the cap
  logs a limitation and still produces a (partial, documented) result
  rather than failing the whole repo scan.
- End-to-end: a PR whose New content is a near-verbatim copy of untouched
  tree content scores at `bucket_copy`, not `bucket_new`; a PR whose New
  content has no tree match scores unaffected, byte-identical to today.
- `--copy-detect` absent: byte-identical output regression, same shape as
  this session's `--cross-pr-move-detect` opt-out test
  (`src/scan/tests.rs::cross_pr_move_detect_flag_off_is_byte_identical_flag_on_resolves_the_move`).
