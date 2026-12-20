//! Model/algorithm identifiers recorded in every `WeightedLocSummary` and
//! used as part of the cache-invalidation fingerprint (see
//! `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 10's cache-key design).
//!
//! `ALGORITHM_VERSION` must be bumped any time scoring semantics change in
//! a way that makes an old cached score non-comparable to a freshly
//! computed one (e.g. a change to the bidirectional edit-fraction
//! formula, bucket thresholds, move-matching rules, or complexity
//! heuristics) -- never silently reuse a stale score across a semantics
//! change.

/// Stable identifier for this scoring model, distinct from its version
/// number, so a future unrelated model could coexist without ambiguity.
pub(crate) const MODEL_ID: &str = "weighted_change_v1";

/// Bump on any scoring-semantics change (see module docs). Starts at 1 for
/// the initial implementation described in `WEIGHTED_LOC_PLAN_UPDATED.md`.
/// Bumped to 2: pure (`git mv`, no-hunk) renames now score as `Bucket::Move`
/// instead of silently scoring 0 (`summary.rs`'s Step D), and
/// `WeightedLocSummary` gained `moved_lines`/`pr_touched_lines` (raw,
/// unweighted move-volume figures behind the "Moved Lines"/"% of PR is
/// Move" breakdown columns).
/// Bumped to 3: a renamed file that *also* carries a hunk (e.g. a
/// migration-style rename plus a local import-path touch-up) now credits
/// its untouched majority as `Bucket::Move` too (`summary.rs`'s Step D2),
/// instead of that content being invisible to every move-aware figure.
/// Bumped to 4: Production/Test/Comment/Doc Pts (`by_artifact`) are no
/// longer an independent `content_factor * line_units` measurement --
/// each block now routes its own share of its already-computed
/// bucket-weighted points (the same number folded into `added_points`,
/// so `bucket_move` and every other bucket/complexity discount now
/// applies here too) across the four categories, strictly partitioning
/// `added_points` (`Production + Test + Comment + Doc == Added Points`,
/// modulo float epsilon). `removed_points` is unaffected (Option A:
/// stays one flat, unsplit scalar). See `summary.rs`'s module doc and
/// `docs/ideation_production_test_from_added_points.md`'s "Resolved
/// direction".
/// Bumped to 5: fixes a bug in version 4's own partition guarantee --
/// `score_content_factors` dropped a block's entire
/// `block_added_points` share from Production/Test/Comment/Doc whenever
/// every changed line in that block was excluded as a traceability
/// occurrence (the exclusion also zeroed `total_weighted`, the split's
/// denominator, triggering an early return with nothing folded into
/// `by_artifact` at all). Excluded lines are now still counted toward
/// Production/Test like ordinary code -- only Comment/Doc exclusion is
/// preserved, since that's what prevents a tagged comment line from
/// being double-charged. A version-4-stamped cache entry computed
/// before this fix reports Production + Test + Comment + Doc short of
/// Added Points on any PR with such a block; the version bump forces
/// those entries to be recomputed instead of silently reused.
/// Bumped to 6: `ScoringResult` gained `raw_grid` (the per-bucket x
/// content-type joint size-unit grid behind the dynamic-weights/Tier-1
/// feature's client-side `points = Σ grid × weight` recompute --
/// `Score.elm`). `raw_grid` is `#[serde(default)]` so a pre-6 cache entry
/// still *deserializes* (as an empty map) rather than becoming an
/// unreadable cache file, but an empty `raw_grid` is not an equivalent
/// score: every bucket Pts column the dynamic-weights panel recomputes
/// client-side would silently come back zero for such a PR (even though
/// its server-baked `by_category`/`by_artifact` points, computed before
/// this field existed, are genuinely non-zero), since the panel
/// unconditionally re-derives those columns from `raw_grid` on every
/// load, not just after a slider edit. The version bump forces a pre-6
/// entry to be rescored instead of silently reused with a lossy
/// `raw_grid`.
/// Bumped to 7: `ArtifactTotals` (and its wire mirror,
/// `ArtifactBucketPoints`) gained `traceability_added_removed_count`/
/// `traceability_relocated_count` -- raw occurrence counts behind
/// `traceability`/`traceability_points`, for the dynamic-weights panel's
/// new Traceability slider (`Score.elm`'s
/// `traceability_added_removed_count * live_traceability_weight +
/// traceability_relocated_count * live_bucket_move` recompute). Both are
/// `#[serde(default)]`-free plain `f64` fields that default to `0.0` via
/// `ArtifactTotals`/`ArtifactBucketPoints`'s own `#[derive(Default)]`, so
/// a pre-7 cache entry still deserializes -- but, same reasoning as the
/// version-6 bump above, with these two counts silently zero even though
/// the already-weighted `traceability` sum they're computed alongside is
/// genuinely non-zero. The version bump forces a pre-7 entry to be
/// rescored instead of leaving the new slider inert for it.
/// Bumped to 8: `ScoringResult` gained `raw_grid_by_shape` (`raw_grid`'s
/// own cells, further split by `ComplexityShape`, behind the
/// dynamic-weights panel's new Complexity sliders --
/// `complexity_plain`/`complexity_branch`/`complexity_nested`/
/// `complexity_cap`) and `neutral_content_grid` (a pre-`factor_comment`/
/// `factor_doc` content-type split pooled per bucket, behind the new
/// Content-Type Factor sliders). Both are `#[serde(default)]`, so a
/// pre-8 cache entry still deserializes as empty maps -- but, same
/// reasoning as the version-6/7 bumps above, every Complexity/
/// Content-Type-Factor Pts column the dynamic-weights panel recomputes
/// client-side would silently come back zero (or, for Content-Type
/// Factor, fall back to the already-weighted `by_artifact` figure with
/// no live-recompute headroom) for such a PR even though its
/// server-baked totals are genuinely non-zero. The version bump forces
/// a pre-8 entry to be rescored instead of leaving the new sliders
/// inert for it.
/// Bumped to 9: `factor_production`/`factor_test` (`ContentFactors`) are
/// reinstated as a live multiplier, reversing their version-4 "dead
/// config" status -- `apply_content_split` now scales Production Pts/Test
/// Pts by these two weights *after* Comment/Doc are carved out of a
/// block's routed points, instead of ignoring them. At the `1.0` default
/// this is a no-op and every pre-9 score stays numerically identical, but
/// a config with a non-default `factor_production`/`factor_test` now
/// produces a different (and, by design, no longer
/// `Production + Test + Comment + Doc == added_points`-exact) score than
/// a pre-9 entry computed under the same config silently ignored them
/// under. The version bump forces such an entry to be rescored instead of
/// reusing a stale score that never actually applied the configured
/// factor. See `ContentFactors`'s own doc and
/// `summary/stages/content.rs`'s `apply_content_split` doc for the exact
/// mechanics.
/// Bumped to 10: cached scores must include the new per-file breakdown
/// even if their PR-level totals are still valid.
/// Bumped to 11: retain the shape and neutral fractions needed to
/// reclassify verified Copy ranges consistently in all scoring views.
/// Bumped to 12: verified relocations use the lower move rate and
/// split forwarding stubs from relocated implementations.
/// Bumped to 13: invalidate cached zeros from empty merged PR comparisons
/// and mark cross-PR move breakdowns with their corrected attribution.
/// Bumped to 14: verified cross-file subranges are carved out before
/// scoring C-family file splits.
/// Bumped to 15: tool justification lines are charged separately.
/// Bumped to 16: verify relocation indexes on the same token stream used
/// to score destinations with tool justifications.
pub(crate) const ALGORITHM_VERSION: u32 = 16;
