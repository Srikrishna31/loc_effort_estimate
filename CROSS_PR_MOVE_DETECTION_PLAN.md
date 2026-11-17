# Cross-PR Move Detection — Design & Implementation Plan

Status: **design confirmed, implementation not started.** All 5 open
questions below are resolved (see "Decisions"). Work proceeds step by step
on branch `ka/cross_repo_move_detection` (already created, based on `main`
post-data-structure-refactor), with explicit go-ahead before each step —
same working agreement as `DATA_STRUCTURE_REFACTOR_PLAN.md`.

(Formerly "Cross-Repo Move Detection" — broadened after investigating a real
PR, see "Motivating example" below: the same gap shows up *within a single
repo* whenever a deletion and its matching re-addition land in different
PRs, which turned out to be the more common case, not an edge case of the
cross-repo one.)

## Goal

Extend `--weighted-loc`'s move detection (today: PR-local only) to also
recognize a block of code deleted in one PR and re-added, near-verbatim, in
a *different* PR — in the **same repo** or a **different repo**, anywhere
within the same workspace scan — and charge it once (`Bucket::Move`)
instead of twice (full `removed_content_weight` on one side, full
`bucket_new` on the other). Same-repo and cross-repo pairs are handled by
the same pass; repo identity is carried as metadata, not used as a match
filter.

## Motivating example: PR 19128 (`aevainc/eve`)

Real case that prompted broadening this plan beyond literal cross-repo.

- Bitbucket diffstat for this PR: 31 files `added`, 2 `modified`, **0
  `removed`** (`bb_loc_report.json` cache entry `aevainc/eve/19128`).
  Cached `WeightedLocSummary`: `added_points: 32933.98`,
  `removed_points: 0.0`, `moved_lines: 0`, `by_category: {New}` only — the
  entire PR scores as brand-new authorship.
- Checked the real `eve` history directly (`/home/krishnachaa/eve`): the
  added paths (`aeva/safe/lib/math/*`, `aeva/safe/lib/core/*`) are part of a
  recurring restructuring of `aeva/math`/`aeva/core` that has been moved,
  removed, and re-added across *separate* commits/PRs over time, e.g.:
  - `8c17a7f1c15` "Move files from aeva/math to aeva/safe/lib/math" (pure
    rename, 0 insertions/deletions, same blob hash both sides)
  - `8c74f1a18d6` "Remove aeva/safe/lib/math for future ASPICE compliance"
  - `7ac4b9d1417` "remove aeva/core files from aeva/safe/lib dir"
  - `52be33061ce` / `8207cdbe90c` "Move files from aeva/core to
    aeva/safe/lib/core"
- Conclusion (original, since corrected below): PR 19128's content
  previously existed and was deleted in an earlier, separate PR in the
  same repo, then re-added here. There is no deletion inside PR 19128's
  own diff for Stage 2 to pair against — this is structurally invisible
  to PR-local matching, exactly like the cross-repo case, except both
  sides are in `eve`, not two different repos.
- Implication for the design below: the global pool must **not** filter or
  deprioritize same-repo pairs — if anything, same-repo cross-PR moves
  (same codebase, same team, same module) are *more* likely to be genuine
  moves than literal cross-repo matches, not less (see new open question 5).

### Correction (found once Steps 1-5 were built and run against real data)

The "deleted in an earlier PR" conclusion above was **wrong**. Checked
`aeva/math/Angle.h` directly: it still exists at `HEAD`, unchanged by any
later diff — it was converted into a 25-line compatibility shim
(`#include`s and re-exports from `aeva/safe/lib/math/Angle.h`) rather than
removed. The user confirmed: the content was **copied** from
`aeva/math`/`aeva/core` into `aeva/safe/lib/math`/`aeva/safe/lib/core` and
then improved — the source was never deleted by any PR.

This means PR 19128 is **not** an instance of this plan's target case
(delete in PR A, re-add in PR B) and is **not fixed** by Steps 1-5 or by
widening the scan window — a `UnresolvedSpan` only exists for content that
appears as removed in *some* PR's own diff; content that is copied while
the source stays in place never produces one, in any PR, regardless of
scan scope. Verified against the real cache (`bb_loc_report.json`,
`aevainc/eve/19128`): all 29 `unresolved_spans` are `New`-origin; no PR in
the 76-PR scanned corpus has a matching `Old`-origin span of comparable
size for these files.

**Decision (this session):** ship this plan as originally scoped — it is
still correct and valuable for genuine delete-in-PR-A/re-add-in-PR-B cases,
which do occur independently of PR 19128. Detecting "new content
near-verbatim copied from still-existing, untouched repo content" is a
different problem (requires indexing the repo tree's untouched files, not
pooling PR-diff leftovers) and is being scoped as a **separate follow-on
feature/plan**, not folded into this one. PR 19128 remains an open,
unfixed case until that follow-on exists.

## Decisions (confirmed)

Answers to the 5 open questions originally posed at the end of this doc —
kept here as the resolution record; the questions themselves are removed
below (no longer open).

1. **Approach**: adjust totals (global post-scan pass, corrected scores
   never cached), **plus** a new report column distinguishing an in-PR move
   from a cross-PR/cross-repo move (not just a silent total adjustment) —
   see "New row-level column: move scope" below.
2. **Match threshold default**: reuse the in-PR default, `0.3` — not a
   stricter separate default.
3. **Time window**: bounded, `cross_pr_move_max_days` defaults to `180`.
4. **Sequencing**: proceed now. `DATA_STRUCTURE_REFACTOR_PLAN.md`'s work is
   merged into `main` (confirmed: `main`'s tip is `d483662`, the refactor's
   last commit). Branch `ka/cross_repo_move_detection` already exists,
   checked out, based on `main` — this is where implementation commits land.
5. **Same-repo vs cross-repo confidence**: no split. One
   `CrossPrMoveDetectParams`, defaulted to the in-PR `MoveDetectParams`
   values across the board (`0.3` threshold, `10`/`3` min tokens/distinct
   tokens) — current priority is same-repo cross-PR detection (PR 19128's
   case); cross-repo pairs flow through the identical mechanism and
   defaults rather than a separate stricter config, since that split is not
   the current need. Revisit later if cross-repo false positives show up in
   practice.

These resolve/replace the "Weighting/risk" section's stricter-default
proposal and open question 5 below — left in place with a note, not
deleted, since the reasoning (same-repo more trustworthy than cross-repo)
is still relevant context even though it didn't change the shipped default.

## Current architecture (facts this plan is built on)

- Move detection (`src/weighted_loc/move_detect.rs`) is Stage 2 of
  `score_pr_diff` (`src/weighted_loc/summary.rs`): `collect_leftover_spans`/
  `detect_moves` are called once per PR, over that PR's own
  `Vec<ScoredFileBlock>` only (`summary/stages/mod.rs:125-126`,
  `prepare_scored_blocks`). No cross-PR state exists anywhere in the
  scoring path today — not cross-repo, and not cross-PR-same-repo either.
- A span Stage 2 leaves `TooSmall`/`Unmatched`/`MatchingLimited` is priced
  and then **discarded** — `score_unmatched_pure_span`
  (`summary/stages/edits.rs:281-337`) computes `added_points`/
  `removed_points` inline and keeps no record of the span itself past that
  call. This is the main thing that has to change: today's code has nothing
  left over, after one PR finishes scoring, for a later pass to match
  against.
- `score_pr_diff` is pure/synchronous, no I/O (`summary.rs:130-133`) —
  genuinely one-PR-at-a-time by design.
- Orchestration: `scan_repo`/`fetch_weighted_loc` run per repo
  (`scan.rs:90-186`), possibly several repos concurrently
  (`run_repo_scans`, `repo_concurrency`), each repo's PRs scored and cached
  as its diffs are fetched. `main.rs:160-182` calls `scan_all_repos` once
  for every repo in `config.scope.repos` (one workspace), filling
  `pr_details: HashMap<uuid, HashMap<repo, Vec<PrDetail>>>`
  (`PrDetail.weighted_loc: Option<WeightedLocSummary>`, `stats.rs:47-77`).
  By `main.rs:182` (right after `scan_all_repos` returns, before
  `build_rows` at `main.rs:198`), every repo's every PR's `WeightedLocSummary`
  already exists in memory — this is the one point in the pipeline where a
  global, all-repos, all-PRs view is available cheaply, with no extra I/O.
  This naturally includes same-repo/different-PR pairs — there is no extra
  work needed to cover that case once the global pool exists.
- Caching: `cache::cached_weighted_loc` (`cache.rs:161-178`) keys a cached
  `WeightedLocSummary` on `config_fingerprint` + `ALGORITHM_VERSION` only —
  deliberately PR-local and scan-scope-independent. A cross-PR-adjusted
  score is **not** reproducible from one PR's cache entry alone (it depends
  on which other PRs were in the same run), so it must never be written
  into this cache as-is (see "Cache semantics" below).
- `ScopeConfig.workspace: String` is singular (`config.rs:22-23`) — this
  plan covers moves across PRs *within one workspace scan* (any repo pair
  in that workspace, including a repo paired with itself), not across
  workspaces.

## Design

### Chosen approach: a global pass after `scan_all_repos`, reusing Stage 2's matcher

1. **Per-PR scoring is unchanged** (Stage 1/2 stay PR-local, stay cacheable
   exactly as today — no behavior change without the new flag).
2. `score_pure_block_spans`/`score_unmatched_pure_span` additionally
   **retain** each still-unmatched span's identity, token content, origin,
   and the points it was charged under — rather than letting that
   information disappear once scored. Surfaced from `score_pr_diff` as a new
   `WeightedLocSummary` field (see below), not discarded.
3. A new module, `src/weighted_loc/cross_pr_move.rs`, pools **every PR in
   the scan's** unmatched spans once all repos have been scanned, tagged
   with `(repo, pr_id, file_path, block_id)` instead of today's PR-local
   `(file_path, block_id)`, and runs the **same** exact-hash index +
   fingerprint-bucketed approximate match + budgeted candidate search
   `move_detect.rs` already implements (reused as a generic function over
   span identity, not reimplemented). **Repo identity is carried, never
   filtered on** — two spans from the same repo are eligible to match each
   other exactly like two spans from different repos; `repo` is metadata
   for labeling/confidence weighting downstream, not a match precondition.
4. A **correction pass** walks the matches and, per matched PR, subtracts
   the already-applied `New`/`Removed` points for that span and adds
   `Move`-bucket points (+ residual, same "adapted-move residual
   accounting" rule `move_detect.rs`'s module doc already states for the
   in-PR case) — mutating that PR's already-built `WeightedLocSummary` in
   `pr_details` in place, at `main.rs:182`, before `build_rows` runs.

This reuses nearly all of Stage 2's existing logic and vocabulary
(`LeftoverSpan`, `exact_match_key`, `bucket_key`, `diff_pair`,
`MoveConfidence`, `Bucket::Move`, candidate budgeting) — the new work is
plumbing span identity/content through to a global pool, and writing the
correction step, not a new matching algorithm.

### New/changed types

| Change | Where | What |
|---|---|---|
| `LeftoverSpan` gains repo/PR identity | `move_detect.rs` | Add `repo: String`, `pr_id: u64` (or wrap in a new `CrossPrSpan { repo, pr_id, span: LeftoverSpan }` instead of widening the PR-local type — **prefer the wrapper**, so Stage 2's existing PR-local call sites are untouched) |
| Unmatched spans survive past scoring | `types.rs` (`WeightedLocSummary`/`ScoringMetadata`) | New field, e.g. `pub(crate) unresolved_spans: Vec<UnresolvedSpan>` where `UnresolvedSpan { file_path, block_id, origin, tokens: Vec<Token>, charged_points: f64, bucket: Bucket }` — enough for the correction pass to (a) match it and (b) know exactly what to undo |
| Global matcher | new `cross_pr_move.rs` | `collect_cross_pr_spans(&HashMap<repo, Vec<PrDetail>>) -> Vec<CrossPrSpan>`, `detect_cross_pr_moves(&[CrossPrSpan], &CrossPrMoveDetectParams) -> Vec<SpanOutcome>` (reusing `move_detect`'s internals, generalized over the new identity; no repo-equality filter anywhere in this path) |
| Correction application | new `cross_pr_move.rs` | `apply_cross_pr_corrections(&mut HashMap<uuid, HashMap<repo, Vec<PrDetail>>>, outcomes)` — mutates each matched PR's `WeightedLocSummary.result`/`by_category`/`evidence`/`metadata.moved_lines` in place |
| Pairing evidence | `types.rs` (`MovePairing`) | Add `other_repo: Option<String>`, `other_pr_id: Option<u64>` (both `None` for today's in-PR moves; `other_pr_id: Some(..)` marks "found by the new global pass" — `other_repo` is `Some(..)` in that case too, equal to the current PR's own repo for a same-repo match, or a different repo for a literal cross-repo match. Consumers distinguish "in-PR" vs "cross-PR" via `other_pr_id`, and specifically "cross-repo" vs "same-repo cross-PR" by comparing `other_repo` to the PR's own repo.) |
| Config | `types.rs`, alongside `MoveDetectParams` | New sibling sub-struct `CrossPrMoveDetectParams { cross_pr_move_match_threshold, cross_pr_move_min_tokens, cross_pr_move_min_distinct_tokens, cross_pr_move_candidate_budget, cross_pr_move_max_days }` — **separate knobs from `MoveDetectParams`**, not shared (see "Weighting/risk" below for why) |

### New row-level column: move scope

Per decision 1, totals are adjusted *and* the report must show, per PR row,
how much of its `moved_lines` came from an in-PR match versus a cross-PR
(same-repo or cross-repo) match — a reader looking at a PR's Move Pts can't
otherwise tell a `git mv`-style in-PR rename apart from a PR 19128-style
re-add of someone else's earlier deletion.

- `rows.rs`'s existing `moved_lines`/`pr_touched_lines` pair
  (`rows.rs:390`, rendered at XLSX col 10 / `emit/xlsx/mod.rs:1813` and
  `emit/html.rs:773`) stays as the total (backward-compatible: unchanged
  meaning, unchanged value when the new flag is off).
- Add a sibling `moved_lines_cross_pr: u64` next to it (naming mirrors the
  existing field), with `moved_lines_in_pr` implied as
  `moved_lines - moved_lines_cross_pr` (not stored separately, to avoid a
  redundant invariant to maintain) — `0` whenever
  `--cross-pr-move-detect` is off, matching the "zero default behavior
  change" requirement.
- Same split lands in `WeightedLocSummary.metadata`: the existing
  `moved_lines` field keeps accumulating both; a new
  `metadata.moved_lines_cross_pr: u64` is incremented only by the
  correction pass (`apply_cross_pr_corrections`), never by Stage 2.
- Surfaced as one new XLSX column ("Cross-PR Moved Lines", placed next to
  today's "Moved Lines"/"% PR Moved" columns) and the equivalent HTML
  column, with a legend entry alongside the existing "Moved Lines"/"% PR
  Moved" ones in `emit/legend.rs`.
- Per-evidence detail (which other PR/repo a given match came from) is
  still carried by `MovePairing.other_repo`/`other_pr_id` (already planned
  above) for anyone drilling into the evidence table — the new row-level
  column is the at-a-glance summary, the evidence fields are the detail.

### New config/CLI surface

- `--cross-pr-move-detect` — opt-in CLI flag, only meaningful alongside
  `--weighted-loc` (reject at arg-parsing time if given without it, same
  pattern as the existing `weighted_loc_detail` requires-`weighted_loc`
  check in `main.rs:207-209`).
- `effort_weights.cross_pr_move_detect.*` — YAML override block, mirroring
  `effort_weights.move_detect.*`'s existing `Option<T>`-per-field pattern in
  `EffortWeightsOverride`.
- `cross_pr_move_max_days` (new, no in-PR equivalent) — bounds matching to
  PR pairs within N days of each other (by `merged_on`); both a search-space
  bound and a plausibility bound (a match between code years apart is
  almost certainly coincidence, not a move) — applies the same way whether
  the pair is same-repo or cross-repo. **Default: 180 days** (decision 3).

### Cache semantics — must not break today's invariant

`cached_weighted_loc` returns a PR's `WeightedLocSummary` from its own cache
entry alone, independent of what else was in the scan (`cache.rs:161-178`).
A cross-PR-corrected summary violates that (it depends on the whole run's
PR set). Resolution: **never cache the corrected summary.** Cache only the
pre-correction, PR-local `WeightedLocSummary` (today's behavior, unchanged);
apply cross-PR correction freshly every run as a cheap, pure, in-memory
step over already-cached/fetched data. Correction cost is arithmetic over
already-computed spans, not re-fetching or re-parsing diffs, so recomputing
it every run is cheap enough not to need caching at all.

### Weighting/risk: cross-PR matches are not as trustworthy as in-PR ones — but same-repo ones are more trustworthy than cross-repo ones

Within one PR, two leftover spans matching is already corroborated by
"same author, same change, same sitting." Once spans come from different
PRs, that corroboration is gone — but the *degree* to which it's gone
depends on whether the pair shares a repo:

- **Same-repo, cross-PR** (PR 19128's case): still the same codebase, same
  build system, same team/ownership boundaries — a near-verbatim content
  match across two PRs in `eve` is plausibly a genuine, deliberate
  restructuring (as directly confirmed by that PR's own git history).
- **Cross-repo**: far more likely to be coincidental reuse (shared
  boilerplate, generated client stubs, a common license header, a
  copy-pasted utility nobody intentionally "moved"). Treating that
  identically to an in-PR move would under-credit real new work.

**Resolved (decision 5): no stricter-by-default split shipped.** The
mitigations below were the original proposal when this was still an open
question; the actual shipped default is `CrossPrMoveDetectParams` mirroring
`MoveDetectParams` exactly (`0.3` threshold, `10`/`3` min tokens/distinct
tokens) for both same-repo and cross-repo pairs, since same-repo cross-PR
detection (PR 19128's case) is the current priority and a split isn't
needed for that. Kept here as the reasoning trail in case cross-repo false
positives surface later and the split gets revisited:

- A stricter `cross_pr_move_match_threshold` than in-PR's `0.3` (e.g.
  exact-hash-only) would reduce cross-repo false positives at the cost of
  under-detecting — not adopted for V1.
- A higher `cross_pr_move_min_tokens`/`min_distinct_tokens` floor than the
  in-PR defaults (10/3) would also guard against small, common snippets
  matching across unrelated repos — not adopted for V1.
- `cross_pr_move_max_days` window (no in-PR equivalent needed, since an
  in-PR match is already same-commit-range by construction) — **this one
  is adopted**, defaulting to 180 days (decision 3), since it's a useful
  bound regardless of the threshold question.
- Evidence/report surfaces must still visibly label a cross-PR move as such
  (`other_repo`/`other_pr_id` populated, plus the new row-level
  `moved_lines_cross_pr` column) — never silently indistinguishable from an
  in-PR move in the XLSX/HTML/dashboard output. This part is adopted
  regardless of the threshold decision.

## Implementation plan (ordered steps)

1. **Surface unmatched spans out of `score_pr_diff`** instead of discarding
   them in `score_unmatched_pure_span` — add `UnresolvedSpan`/
   `ScoringMetadata.unresolved_spans`, thread it through
   `summary/stages/edits.rs` → `summary.rs`'s final `WeightedLocSummary`
   construction. No behavior change yet (existing points/evidence
   untouched) — purely additive, verifiable with existing tests plus a new
   one asserting `unresolved_spans` is populated/empty as expected.
2. **Generalize the matcher** in `move_detect.rs` (or a thin new wrapper)
   so its exact-match/fingerprint/budgeted-approximate logic operates over
   a generic span identity, not hardcoded to `(file_path, block_id)` — used
   by both the existing PR-local call site (no behavior change) and the new
   cross-PR one (same-repo and cross-repo pairs both flow through this,
   unfiltered by repo).
3. **New `cross_pr_move.rs`**: `collect_cross_pr_spans`,
   `detect_cross_pr_moves`, `apply_cross_pr_corrections`, each unit
   tested in isolation (synthetic `PrDetail`/`WeightedLocSummary` fixtures,
   no real Bitbucket I/O needed) — include a same-repo-pair test case
   mirroring PR 19128's shape (two PRs, same repo, one deletes, a later one
   re-adds near-verbatim) alongside the cross-repo cases.
4. **Config plumbing**: `CrossPrMoveDetectParams` in `types.rs` (+
   `EffortWeightsOverride` mirror, `+validate()`, `+hash_weights` fold-in so
   `config_fingerprint` still changes when these knobs change), CLI flag in
   `cli.rs`, YAML wiring in `config.rs`.
5. **Wire the pass into `main.rs`**, gated on the new flag, immediately
   after `scan_all_repos` (`main.rs:182`) and before `build_rows`
   (`main.rs:198`) — the point confirmed above where every repo's
   `pr_details` already exists in memory.
6. **Evidence/report surfacing**: extend `MovePairing` with
   `other_repo`/`other_pr_id`; add `metadata.moved_lines_cross_pr` and
   `rows.rs`'s sibling `moved_lines_cross_pr` field (see "New row-level
   column: move scope" above); update `emit/xlsx/mod.rs`, `emit/html.rs`,
   and `emit/legend.rs` to render the new column next to the existing
   "Moved Lines"/"% PR Moved" ones, and to show the cross-PR case in
   per-evidence detail tables — labeling same-repo vs cross-repo distinctly
   — stating the heuristic's weaker-confidence caveat there (same spirit as
   the existing "not calibrated effort-hours" legend caveat,
   `weighted_loc/mod.rs:1-10`).
7. **`WEIGHTED_LOC_PLAN_UPDATED.md`/`WEIGHTED_LOC_IMPLEMENTATION_PLAN.md`
   updates** — record this as a new, explicitly-opt-in extension to the
   binding design doc, same way past extensions were documented there.

Each step: implement, `cargo build` + `cargo test` + `cargo clippy -- -D
warnings` + `rustfmt --check` on touched files, stop for review before the
next step. No `git add -A`; explicit file lists only; no commit without
go-ahead — this repo's established working agreement.

## Testing/verification plan

- Unit tests for `detect_cross_pr_moves` mirroring `move_detect.rs`'s
  existing test shape: exact match within the same repo (PR 19128 shape),
  exact match across two different repos, approximate match within
  threshold, no-match below threshold, budget-exhausted
  (`MatchingLimited`-equivalent) case, and the `cross_pr_move_max_days`
  window boundary.
- An end-to-end test building two `PrDetail`s (same `repo`, different
  `pr_id`, one with a deleted block, one with the same content added)
  through `score_pr_diff` + the correction pass, asserting both sides land
  on `Bucket::Move` and `added_points`/`removed_points` move by the
  expected delta — plus a second variant with different `repo` values to
  confirm the cross-repo path still works identically.
- A regression test asserting the new pass is a no-op end-to-end when
  `--cross-pr-move-detect` is not passed (byte-identical output to today),
  to guard the "opt-in, zero default behavior change" requirement.
- Confirm `cached_weighted_loc` round-trips are unaffected (cache still
  stores only the pre-correction summary) with a targeted `cache.rs` test.

## Risks / cross-cutting concerns

- **False positives at scale**: `CrossPrMoveDetectParams` ships with in-PR
  defaults (decision 5, no stricter cross-repo split) — revisit thresholds
  (and reconsider the same-repo-vs-cross-repo split) once real data from an
  opted-in run is available.
- **Performance**: global pool size is the sum of every scanned PR's
  leftover spans; exact-match stays a hashmap lookup (cheap at any scale),
  approximate matching stays bucketed by fingerprint (cost scales with
  within-bucket collision size, not total N²) — but `cross_pr_move_
  candidate_budget` needs its own (likely larger) default than the per-PR
  `move_candidate_budget` (50,000), and its own "limited" diagnostic,
  separate from the existing per-PR one, surfaced in `limitations`.
- **`repo_concurrency` interaction**: none — the new pass runs strictly
  after `scan_all_repos` returns, so it is unaffected by how many repos ran
  concurrently during the scan itself.
- **Determinism**: the existing per-PR pipeline's `MoveConfidence::Ambiguous`
  is unreachable today because of a genuine total order on tie-breaks
  (`move_detect.rs:296-304`); the cross-PR tie-break key needs the same
  property (e.g. `(edit_fraction, repo, pr_id, file_path, block_id, origin
  index)`) — confirm this before step 3, not after.

## Open questions for user sign-off

**All 5 resolved — see "Decisions (confirmed)" near the top of this doc.**
No open questions remain; next step is to begin implementation step 1 on
`ka/cross_repo_move_detection`, with explicit go-ahead before each step per
the working agreement above.
