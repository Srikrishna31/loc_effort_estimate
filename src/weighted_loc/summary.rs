//! Phase 8 aggregation/provenance assembly
//! (`WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 8): the one entry point,
//! [`score_pr_diff`], that wires Phases 3-7 together over a PR's whole
//! diff and folds the result into a [`WeightedLocSummary`].
//!
//! Pipeline, per the plan's sketch:
//! 1. Parse replace blocks (Phase 3), then drop any block whose file
//!    path matches `exclude_matcher` (generated/vendored), counting the
//!    distinct dropped files into `excluded_counts.generated_or_vendored_files`.
//!    Scope note: only files that produced at least one `ReplaceBlock`
//!    are countable here -- a renamed-with-no-content-change file never
//!    reaches this list at all (Phase 3 doesn't surface it), a named V1
//!    gap, not a silent miscount of what Phase 3 *does* see.
//! 2. Stage 1 (Phase 4) scores every remaining block.
//! 3. Stage 2 (Phase 5) runs whole-PR move detection over every block's
//!    leftover spans.
//! 4. Every `ChangeUnit` (mixed-block, move, move-residual, new,
//!    removed) gets Stage 3's complexity multiplier (Phase 6) before its
//!    points are folded into `added_points`/`removed_points`/`by_category`.
//! 5. Content-type (by_artifact) and traceability scoring (Phase 7) run
//!    over the same blocks. Traceability (`by_artifact.traceability`) is
//!    still a parallel add-on, not folded into `added_points`/
//!    `removed_points`. Production/Test/Comment/Doc are **not**
//!    independent of step 4, though (ALGORITHM_VERSION 4 onward): each
//!    block routes its own already-computed bucket-weighted points
//!    (step 4's contribution to `added_points`) across these four
//!    totals -- see `score_content_factors`'s doc comment and
//!    `docs/ideation_production_test_from_added_points.md`'s "Resolved
//!    direction". At `ContentFactors`'s default weights,
//!    `Production + Test + Comment + Doc == added_points` by
//!    construction; `factor_production`/`factor_test` (ALGORITHM_VERSION
//!    9 onward, see `version.rs`'s bump note) are a live multiplier on
//!    top of that routing, so away from the `1.0` default the sum no
//!    longer holds exactly -- a deliberate, user-opted-into tradeoff, not
//!    a bug. `removed_points` is never split this way (Option A): it
//!    stays one flat, undifferentiated scalar.
//! 6. Fold everything into `WeightedLocSummary`, including a
//!    `config_fingerprint` hash of the effective `EffortWeights`.
//!
//! Composition design this module resolves (the plan describes the
//! pieces, not how they combine -- settled by this phase's plan-mode
//! review, not re-litigated per call site):
//! - **Mixed (in-place edit) `ChangeUnit`s**: points = `size_units *
//!   bucket_weight(category) * complexity.multiplier`. `size_units`
//!   already divides by `tokens_per_unit` (Phase 4); complexity and
//!   bucket weight are independent multiplicative axes per the design
//!   doc.
//! - **Pure (insert/delete-only) blocks**: Phase 4 deliberately leaves
//!   `size_units` at `0.0` for these (`edit_score.rs`) -- Stage 2/8 size
//!   them instead. A span Stage 2 *matched* (`SpanOutcome::Matched`)
//!   already carries Stage 2's own substantive-token-based
//!   `reused_size_units`/residual sizing; a span Stage 2 left
//!   `TooSmall`/`Unmatched`/`MatchingLimited` is sized here the same way
//!   (substantive token count / `tokens_per_unit`), so a never-matched
//!   span's size stays directly comparable to a matched one's.
//! - **Complexity for pure/move spans**: a pure (insert-only or
//!   delete-only) `ReplaceBlock`'s single leftover span always covers
//!   the *entire* block (Phase 4 marks the whole opposite side as
//!   leftover for an empty-pair block, and `contiguous_runs` of a full
//!   `0..len` range is exactly one run) -- so `score_complexity` can
//!   safely take the whole block's `old_text`/`new_text` rather than
//!   needing span-level text reconstruction. Mixed blocks' leftovers
//!   (a `Replace` op's residual, Phase 5's informational move-pairing
//!   only) never reach this complexity call site a second time --
//!   they're already priced once as part of the mixed block itself.
//! - **A pure span matched to a *mixed* block's leftover**: that
//!   content is priced exactly once, via the mixed block's own Stage 1
//!   evidence (which keeps the pairing as informational
//!   `move_pairing`); the pure side is *not* re-scored as a `Move` here
//!   (would double-count) and instead falls back to ordinary
//!   unmatched-span scoring (`Bucket::New`/`removed_content_weight`).
//! - **Content-factor (`by_artifact`) line scoring**: runs over a
//!   block's `new_text` (mixed or pure-insertion) or `old_text`
//!   (pure-deletion only, when `new_text` is empty) -- never both sides
//!   of a mixed block, which would double the same edit's content under
//!   two separate line sets. A pure-deletion block's `block_points` is
//!   always `0.0` (it has no `added_points` contribution, only
//!   `removed_points`), so this call is a no-op for it; the `old_text`
//!   branch exists only to keep the two branches symmetric, not because
//!   removed content gets its own Production/Test/Comment/Doc share
//!   (Option A). Per-line substantive token counts come from tokenizing
//!   the whole side once and grouping by `Token::line_offset`, mirroring
//!   `size_units`'s own tokens-per-unit convention. `factor_comment`/
//!   `factor_doc` are *relative* split-weights over the block's own
//!   bucket-weighted points (not an absolute per-line score); Production/
//!   Test lines' own share is then scaled by `factor_production`/
//!   `factor_test` (`ALGORITHM_VERSION` 9 onward -- a live multiplier,
//!   `1.0` by default, see `version.rs`'s bump note and
//!   `apply_content_split`'s own doc), so they are no longer guaranteed
//!   to sum back to `added_points` alongside Comment/Doc away from that
//!   default.
//! - **Traceability/comment double-charge** (plan: "carve the tag span
//!   out of the comment's score before it's scored"): this module's V1
//!   is line-granularity, not byte-span: a physical line carrying a
//!   recorded traceability occurrence is excluded from that same pass's
//!   Comment/Doc scoring (it scored under `by_artifact.traceability`
//!   instead), rather than subtracting the matched substring's own
//!   token span from an otherwise-still-scored comment/doc line. A
//!   named V1 simplification, not a silent gap -- the conservation
//!   property (every token accounted for exactly once) still holds,
//!   just at line rather than token granularity for this one
//!   interaction. Excluding the line is scoped to Comment/Doc only,
//!   though, not to the whole `by_artifact` partition: the line's share
//!   of `block_points` still falls through to Production/Test like
//!   ordinary code (there being no comment/doc content left to carve it
//!   out of), so `Production + Test + Comment + Doc == added_points`
//!   keeps holding even for a block whose only changed line is a
//!   traceability-tagged comment. An earlier revision excluded such
//!   lines from `total_weighted` too, which shrank or zeroed the
//!   denominator and dropped `block_points` on the floor instead --
//!   fixed; see `traceability_only_block_still_reconciles_to_added_points`.
//! - **Relocated traceability occurrences**: scored at `bucket_move`
//!   (the move weight), not full `traceability_weight` -- "scored via
//!   bucket_move, not as a fresh Added" per the plan. `Added`/`Updated`/
//!   `Removed` all score at `traceability_weight`.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use super::{
    ALGORITHM_VERSION, ArtifactTotals, BaselineScope, ComparisonIdentity, CompiledTagPatterns,
    ComplexityStyleTable, DiffAnalysisInput, EffortWeights, ExcludedCounts, RawCounts,
    ScoringMetadata, ScoringProvenance, ScoringResult, WeightedLocError, WeightedLocSummary,
};
use crate::comments::CommentStyleTable;
use crate::filters::ExcludeMatcher;

mod justifications;
mod stages;
#[cfg(test)]
mod tests;

use stages::{
    ScoringAccumulator, build_mixed_block_pairing, fold_baseline_counts, prepare_scored_blocks,
    score_content_type_and_traceability, score_mixed_blocks, score_pure_block_spans,
    score_pure_renames, score_renamed_with_edits,
};

/// Score one PR's whole diff per the Phase 8 pipeline -- see the module
/// doc. Pure/synchronous, no I/O: `input` already carries everything
/// needed.
// Each parameter is a distinct, independently-constructed collaborator
// (parsed diff, 4 config tables, 2 matchers) -- not accidental bloat;
// bundling them would just move the fields into one struct callers
// still have to assemble piecewise.
#[allow(clippy::too_many_arguments)]
pub(crate) fn score_pr_diff(
    input: &DiffAnalysisInput,
    comment_styles: &CommentStyleTable,
    complexity_styles: &ComplexityStyleTable,
    tag_patterns: &CompiledTagPatterns,
    test_matcher: &ExcludeMatcher,
    exclude_matcher: &ExcludeMatcher,
    weights: &EffortWeights,
) -> Result<WeightedLocSummary, WeightedLocError> {
    if input.diff_text.trim().is_empty() {
        return Ok(empty_summary(input, weights));
    }
    if !input.diff_text.contains("diff --git ") {
        return Err(WeightedLocError::UnparsableDiff {
            reason: "no 'diff --git' file header found in non-empty diff text".to_string(),
        });
    }

    let prepared = prepare_scored_blocks(input, comment_styles, exclude_matcher, weights);
    let mut excluded_counts = prepared.parsed.excluded_counts;
    let mut acc = ScoringAccumulator::default();
    for (path, &[polyspace_lines, ctc_lines]) in &prepared.justifications {
        let polyspace_points = polyspace_lines as f64 * weights.traceability.polyspace_justification_weight;
        let ctc_points = ctc_lines as f64 * weights.traceability.ctc_justification_weight;
        for totals in [
            &mut acc.artifact.by_artifact.justifications,
            &mut acc.per_file.entry(path.clone()).or_default().by_artifact.justifications,
        ] {
            totals.polyspace_lines += polyspace_lines;
            totals.ctc_lines += ctc_lines;
            totals.polyspace_points += polyspace_points;
            totals.ctc_points += ctc_points;
        }
    }

    let mixed_block_pairing = build_mixed_block_pairing(
        &prepared.stage2.spans,
        &prepared.stage2.outcomes,
        &prepared.stage1.scored_file_blocks,
    );

    score_mixed_blocks(
        &prepared.parsed.scored_blocks,
        &prepared.stage1.scored_file_blocks,
        complexity_styles,
        weights,
        &mixed_block_pairing,
        &mut acc,
    );

    let pure_move_new_to_old = score_pure_block_spans(
        &prepared.parsed.scored_blocks,
        &prepared.stage1.scored_file_blocks,
        &prepared.stage2.spans,
        &prepared.stage2.outcomes,
        complexity_styles,
        weights,
        &mut acc,
    );

    score_content_type_and_traceability(
        &prepared.parsed.scored_blocks,
        comment_styles,
        tag_patterns,
        test_matcher,
        weights,
        &pure_move_new_to_old,
        &mut acc,
    );
    // Scoring a different partition of the same diff must not change its
    // touched-line denominator (e.g. by dropping a trailing blank line).
    for (path, &lines) in &prepared.extraction_touched_lines {
        let file = acc.per_file.entry(path.clone()).or_default();
        acc.diag.pr_touched_lines -= file.pr_touched_lines;
        acc.diag.pr_touched_lines += lines;
        file.pr_touched_lines = lines;
    }

    score_pure_renames(
        &prepared.parsed.pure_renames,
        input,
        complexity_styles,
        comment_styles,
        test_matcher,
        weights,
        &mut acc,
    );

    score_renamed_with_edits(
        &prepared.parsed.scored_blocks,
        &prepared.parsed.files,
        input,
        complexity_styles,
        comment_styles,
        test_matcher,
        weights,
        &mut acc,
    );

    let mut limitations = Vec::new();
    if acc.diag.matching_limited > 0 {
        let matching_limited = acc.diag.matching_limited;
        limitations.push(format!(
            "move matching limited: candidate budget exhausted before {matching_limited} span(s) could be resolved either way"
        ));
    }
    excluded_counts.matching_limited_units = acc.diag.matching_limited;

    let (raw_counts, baseline_scope, newly_failed_snapshot_paths) = fold_baseline_counts(
        &prepared.parsed.files,
        &input.original_snapshots,
        exclude_matcher,
    );
    let mut completeness = input.completeness.clone();
    completeness
        .snapshot_fetch_failed_paths
        .extend(newly_failed_snapshot_paths);

    let mut summary = WeightedLocSummary {
        result: ScoringResult {
            added_points: acc.totals.added_points,
            removed_points: acc.totals.removed_points,
            by_category: acc.totals.by_category,
            by_artifact: acc.artifact.by_artifact,
            raw_grid: acc.artifact.raw_grid,
            raw_grid_by_shape: acc.artifact.raw_grid_by_shape,
            neutral_content_grid: acc.artifact.neutral_content_grid,
            per_file: acc.per_file,
        },
        provenance: ScoringProvenance {
            evidence: acc.totals.evidence,
            diff_fingerprint: Some(super::diff_fingerprint(&input.diff_text)),
            comparison: ComparisonIdentity {
                source_commit_hash: input.source_commit_hash.clone(),
                dest_commit_hash: input.dest_commit_hash.clone(),
                mode: input.comparison_mode,
            },
            algorithm_version: ALGORITHM_VERSION,
            config_fingerprint: hash_weights(weights),
        },
        metadata: ScoringMetadata {
            raw_counts,
            moved_lines: acc.diag.moved_lines,
            // In-PR (Stage 2) scoring never attributes any of its own
            // moved_lines to the cross-PR pass -- only
            // `apply_cross_pr_corrections` does that, after this summary
            // already exists (see `cross_pr_move.rs`).
            moved_lines_cross_pr: 0,
            // Same reasoning as `moved_lines_cross_pr` above: only
            // `apply_copy_detect_corrections` ever attributes anything
            // here, after this summary already exists.
            copied_lines: 0,
            pr_touched_lines: acc.diag.pr_touched_lines,
            baseline_scope,
            completeness,
            excluded_counts,
            limitations,
            unresolved_spans: acc.totals.unresolved_spans,
            block_content_ratios: acc.artifact.block_content_ratios,
        },
    };
    for pair in prepared.relocations {
        pair.score(&mut summary, weights);
    }
    Ok(summary)
}

fn empty_summary(input: &DiffAnalysisInput, weights: &EffortWeights) -> WeightedLocSummary {
    WeightedLocSummary {
        result: ScoringResult {
            added_points: 0.0,
            removed_points: 0.0,
            by_category: HashMap::new(),
            by_artifact: ArtifactTotals::default(),
            raw_grid: HashMap::new(),
            raw_grid_by_shape: HashMap::new(),
            neutral_content_grid: HashMap::new(),
            per_file: HashMap::new(),
        },
        provenance: ScoringProvenance {
            evidence: Vec::new(),
            diff_fingerprint: Some(super::diff_fingerprint(&input.diff_text)),
            comparison: ComparisonIdentity {
                source_commit_hash: input.source_commit_hash.clone(),
                dest_commit_hash: input.dest_commit_hash.clone(),
                mode: input.comparison_mode,
            },
            algorithm_version: ALGORITHM_VERSION,
            config_fingerprint: hash_weights(weights),
        },
        metadata: ScoringMetadata {
            raw_counts: RawCounts::default(),
            moved_lines: 0,
            moved_lines_cross_pr: 0,
            copied_lines: 0,
            pr_touched_lines: 0,
            baseline_scope: BaselineScope::default(),
            completeness: input.completeness.clone(),
            excluded_counts: ExcludedCounts::default(),
            limitations: Vec::new(),
            unresolved_spans: Vec::new(),
            block_content_ratios: Vec::new(),
        },
    }
}

/// Hash of the effective `EffortWeights` (Phase 10's cache-fingerprint
/// consumer, per `version.rs`'s doc) -- every field folded in so any
/// config change invalidates a cached summary even if the diff didn't.
/// `pub(crate)` so `WeightedLocConfig::new` (`mod.rs`) can precompute
/// this once per run instead of per PR.
pub(crate) fn hash_weights(weights: &EffortWeights) -> u64 {
    let mut hasher = DefaultHasher::new();
    let floats = [
        weights.buckets.bucket_formatting,
        weights.buckets.bucket_low,
        weights.buckets.bucket_medium_low,
        weights.buckets.bucket_medium_high,
        weights.buckets.bucket_high,
        weights.buckets.bucket_move,
        weights.buckets.bucket_new,
        weights.buckets.threshold_low,
        weights.buckets.threshold_medium_low,
        weights.buckets.threshold_medium_high,
        weights.move_detect.move_match_threshold,
        weights.cross_pr_move.cross_pr_move_match_threshold,
        weights.copy_detect.copy_detect_match_threshold,
        weights.complexity.complexity_plain,
        weights.complexity.complexity_branch,
        weights.complexity.complexity_nested,
        weights.complexity.complexity_cap,
        weights.complexity.tokens_per_unit,
        weights.content.factor_production,
        weights.content.factor_test,
        weights.content.factor_comment,
        weights.content.factor_doc,
        weights.content.factor_blank,
        weights.content.removed_content_weight,
        weights.traceability.traceability_weight,
        weights.traceability.polyspace_justification_weight,
        weights.traceability.ctc_justification_weight,
    ];
    for value in floats {
        value.to_bits().hash(&mut hasher);
    }
    weights.move_detect.move_min_tokens.hash(&mut hasher);
    weights
        .move_detect
        .move_min_distinct_tokens
        .hash(&mut hasher);
    weights.move_detect.move_candidate_budget.hash(&mut hasher);
    weights
        .cross_pr_move
        .cross_pr_move_min_tokens
        .hash(&mut hasher);
    weights
        .cross_pr_move
        .cross_pr_move_min_distinct_tokens
        .hash(&mut hasher);
    weights
        .cross_pr_move
        .cross_pr_move_candidate_budget
        .hash(&mut hasher);
    weights
        .cross_pr_move
        .cross_pr_move_max_days
        .hash(&mut hasher);
    weights
        .copy_detect
        .copy_detect_shingle_size
        .hash(&mut hasher);
    weights
        .copy_detect
        .copy_detect_minhash_count
        .hash(&mut hasher);
    weights.copy_detect.copy_detect_lsh_bands.hash(&mut hasher);
    weights.copy_detect.copy_detect_lsh_rows.hash(&mut hasher);
    weights.copy_detect.copy_detect_min_tokens.hash(&mut hasher);
    weights
        .copy_detect
        .copy_detect_max_tree_files
        .hash(&mut hasher);
    weights
        .traceability
        .traceability_tag_patterns
        .hash(&mut hasher);
    hasher.finish()
}
