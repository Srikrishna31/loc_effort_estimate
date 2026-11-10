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
//!    totals, so `Production + Test + Comment + Doc == added_points`
//!    by construction -- see `score_content_factors`'s doc comment and
//!    `docs/ideation_production_test_from_added_points.md`'s "Resolved
//!    direction". `removed_points` is never split this way (Option A):
//!    it stays one flat, undifferentiated scalar.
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
//!   Test lines get an implicit weight of `1.0` with no independent
//!   `factor_production`/`factor_test` multiplier any more.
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
#![allow(dead_code)]

use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

use crate::comments::{CommentStyle, CommentStyleTable};
use crate::filters::ExcludeMatcher;

use super::{
    classify_c_style_span, collect_leftover_spans, content_factor, detect_moves,
    diff_tag_occurrences, lang_for_path, parse_replace_blocks, resolve_relocated, score_block,
    score_complexity, tokenize, ArtifactCategory, ArtifactTotals, BaselineScope, Bucket,
    CategoryTotals, ChangeEvidence, CompiledTagPatterns, ComparisonIdentity, ComplexityStyleTable,
    DiffAnalysisInput, EffortWeights, ExcludedCounts, FileBaseline, LeftoverSpan, MoveConfidence,
    MovePairing, PureRenameFile, RawCounts, ReplaceBlock, ScoredFileBlock, SpanOrigin, SpanOutcome,
    TokenKind, TraceabilityAction, WeightedLocError, WeightedLocSummary, ALGORITHM_VERSION,
    MODEL_ID,
};

/// Score one PR's whole diff per the Phase 8 pipeline -- see the module
/// doc. Pure/synchronous, no I/O: `input` already carries everything
/// needed.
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

    let parsed = parse_replace_blocks(&input.diff_text, comment_styles, &input.original_snapshots);
    let mut excluded_counts = parsed.excluded;
    // Every pure (no-hunk) rename gets a synthetic `FileBaseline` too, so
    // `fold_baseline_counts` below folds it into the original/final line
    // totals and failed/unknown-fetch tracking exactly like any other
    // non-new, non-deleted file -- no separate bookkeeping needed here.
    let mut files = parsed.files;
    files.extend(parsed.pure_renames.iter().map(|r| FileBaseline {
        path: r.new_path.clone(),
        old_path: Some(r.old_path.clone()),
        is_new: false,
        is_deleted: false,
    }));

    let mut excluded_file_paths: HashSet<&str> = parsed
        .blocks
        .iter()
        .map(|b| b.file_path.as_str())
        .filter(|p| exclude_matcher.is_excluded(p))
        .collect();
    excluded_file_paths.extend(
        parsed
            .pure_renames
            .iter()
            .map(|r| r.new_path.as_str())
            .filter(|p| exclude_matcher.is_excluded(p)),
    );
    excluded_counts.generated_or_vendored_files = excluded_file_paths.len() as u64;
    drop(excluded_file_paths);

    let pure_renames: Vec<PureRenameFile> = parsed
        .pure_renames
        .into_iter()
        .filter(|r| !exclude_matcher.is_excluded(&r.new_path))
        .collect();

    let scored_blocks: Vec<ReplaceBlock> = parsed
        .blocks
        .into_iter()
        .filter(|b| !exclude_matcher.is_excluded(&b.file_path))
        .collect();

    let scored_file_blocks: Vec<ScoredFileBlock> = scored_blocks
        .iter()
        .map(|block| {
            let lang = lang_for_path(&block.file_path);
            ScoredFileBlock {
                file_path: block.file_path.clone(),
                scored: score_block(block, lang, weights),
            }
        })
        .collect();

    let spans = collect_leftover_spans(&scored_file_blocks);
    let outcomes = detect_moves(&spans, weights);

    let mut by_category: HashMap<Bucket, CategoryTotals> = HashMap::new();
    let mut evidence: Vec<ChangeEvidence> = Vec::new();
    let mut added_points = 0.0f64;
    let mut removed_points = 0.0f64;
    let mut matching_limited = 0u64;
    // Raw (unweighted) move-magnitude figures -- see `types.rs`'s
    // `moved_lines`/`pr_touched_lines` doc. Populated in Step B (the
    // reused share of a matched pure<->pure move, prorated against any
    // residual), Step D (a pure rename's whole-file line count), and
    // Step D2 (a renamed-with-edit file's untouched majority);
    // `pr_touched_lines` is also populated in Step C, which already
    // visits every scored block exactly once on the same
    // new_text-else-old_text basis.
    let mut moved_lines = 0u64;
    let mut pr_touched_lines = 0u64;
    // Per-block Added Points, keyed by index into `scored_blocks` --
    // Step C (content-type scoring) reads this to route a block's
    // Production/Test Pts as a share of its *already-computed* bucket
    // points, instead of an independent `factor_production`/
    // `factor_test` weight. Deliberately excludes any block's
    // `removed_points` contribution (Option A: Removed Points stays
    // unsplit, never routed into Production/Test either) -- a block
    // with no entry here (e.g. a pure deletion, or the old-origin side
    // of a pure<->pure move already priced via its new-side
    // counterpart) routes 0.0 to Production/Test, same as it already
    // contributes 0.0 to Added Points.
    let mut block_added_points: HashMap<usize, f64> = HashMap::new();

    // Mixed blocks' pairing to a leftover span Stage 2 matched is
    // informational only (see the module doc) -- collected up front so
    // Step A below can attach it to the mixed block's own evidence row.
    let mut mixed_block_pairing: HashMap<usize, MovePairing> = HashMap::new();
    for (i, outcome) in outcomes.iter().enumerate() {
        if let SpanOutcome::Matched {
            other_index,
            confidence,
            ..
        } = outcome
        {
            let block_id = spans[i].block_id;
            if scored_file_blocks[block_id].scored.unit.category.is_some() {
                mixed_block_pairing
                    .entry(block_id)
                    .or_insert_with(|| MovePairing {
                        other_path: spans[*other_index].file_path.clone(),
                        confidence: *confidence,
                    });
            }
        }
    }

    // Step A: mixed (in-place edit) blocks -- Stage 1 already produced a
    // category/edit_fraction; apply Stage 3 complexity and fold.
    for (block_id, (block, sfb)) in scored_blocks.iter().zip(scored_file_blocks.iter()).enumerate() {
        let unit = &sfb.scored.unit;
        let Some(bucket) = unit.category else {
            continue;
        };
        let lang = lang_for_path(&block.file_path);
        let rules = complexity_styles.shape_for_path(&block.file_path);
        let complexity = score_complexity(
            &block.old_text,
            &block.new_text,
            lang,
            rules,
            block.needs_context,
            weights,
        );
        let points = unit.size_units * bucket_weight(bucket, weights) * complexity.multiplier;
        added_points += points;
        *block_added_points.entry(block_id).or_insert(0.0) += points;
        {
            let totals = by_category.entry(bucket).or_default();
            totals.points += points;
            totals.unit_count += 1;
        }
        evidence.push(ChangeEvidence {
            path: block.file_path.clone(),
            line_range: (u64::from(block.new_range.0), u64::from(block.new_range.1)),
            bucket,
            size_units: unit.size_units,
            edit_fraction: unit.edit_fraction,
            complexity_multiplier: complexity.multiplier,
            move_pairing: mixed_block_pairing.get(&block_id).cloned(),
        });
    }

    // Step B: pure (insert-only/delete-only) blocks' leftover spans --
    // Stage 2's matched/unmatched/too-small/matching-limited outcome
    // decides whether this is a Move, a brand-new addition, an
    // independently-removed deletion, or (a span matched to a mixed
    // block's leftover) already priced in Step A.
    //
    // A pure<->pure move pairing is emitted exactly once, from the
    // New-origin side (`pure_move_new_to_old` records that mapping for
    // the traceability pass below).
    let mut pure_move_new_to_old: HashMap<usize, usize> = HashMap::new();

    for (i, span) in spans.iter().enumerate() {
        let block_id = span.block_id;
        if scored_file_blocks[block_id].scored.unit.category.is_some() {
            // Mixed block's leftover: already priced (and its pairing
            // already attached) in Step A.
            continue;
        }
        let block = &scored_blocks[block_id];

        match &outcomes[i] {
            SpanOutcome::Matched {
                other_index,
                confidence,
                edit_fraction,
                reused_size_units,
                residual,
            } => {
                let other_block_id = spans[*other_index].block_id;
                let other_is_pure =
                    scored_file_blocks[other_block_id].scored.unit.category.is_none();
                if !other_is_pure {
                    // Matched to a mixed block's leftover: priced once
                    // via that mixed block's own evidence (Step A).
                    // Scoring this pure side again as a Move would
                    // double-count it, so fall back to ordinary
                    // unmatched-span scoring instead.
                    score_unmatched_pure_span(
                        span,
                        block,
                        complexity_styles,
                        weights,
                        &mut added_points,
                        &mut removed_points,
                        &mut by_category,
                        &mut block_added_points,
                        &mut evidence,
                    );
                    continue;
                }
                if span.origin == SpanOrigin::Old {
                    // Emitted once, from the New-origin side below.
                    continue;
                }

                let old_span = &spans[*other_index];
                let old_block = &scored_blocks[old_span.block_id];
                let new_block = block;
                pure_move_new_to_old.insert(block_id, old_span.block_id);

                let lang = lang_for_path(&new_block.file_path);
                let rules = complexity_styles.shape_for_path(&new_block.file_path);
                let needs_ctx = old_block.needs_context || new_block.needs_context;
                let complexity = score_complexity(
                    &old_block.old_text,
                    &new_block.new_text,
                    lang,
                    rules,
                    needs_ctx,
                    weights,
                );

                let move_points = reused_size_units * weights.bucket_move * complexity.multiplier;
                added_points += move_points;
                *block_added_points.entry(block_id).or_insert(0.0) += move_points;
                {
                    let totals = by_category.entry(Bucket::Move).or_default();
                    totals.points += move_points;
                    totals.unit_count += 1;
                }
                {
                    // `span` (the New-origin side) covers reused +
                    // residual together; prorate its raw line count by
                    // the reused share of the pair's substantive tokens
                    // so an adapted move's edited remainder isn't
                    // counted as "moved" here either -- same split the
                    // points above already make.
                    let residual_units = residual.as_ref().map_or(0.0, |r| r.size_units);
                    let total_units = reused_size_units + residual_units;
                    let span_lines = span_line_count(&span.tokens) as f64;
                    let reused_lines = if total_units > 0.0 {
                        span_lines * (reused_size_units / total_units)
                    } else {
                        span_lines
                    };
                    moved_lines += reused_lines.round() as u64;
                }
                evidence.push(ChangeEvidence {
                    path: new_block.file_path.clone(),
                    line_range: (
                        u64::from(new_block.new_range.0),
                        u64::from(new_block.new_range.1),
                    ),
                    bucket: Bucket::Move,
                    size_units: *reused_size_units,
                    edit_fraction: Some(*edit_fraction),
                    complexity_multiplier: complexity.multiplier,
                    move_pairing: Some(MovePairing {
                        other_path: old_block.file_path.clone(),
                        confidence: *confidence,
                    }),
                });

                if let Some(residual) = residual {
                    let residual_bucket = residual.category.unwrap_or(Bucket::Low);
                    let residual_points = residual.size_units
                        * bucket_weight(residual_bucket, weights)
                        * complexity.multiplier;
                    added_points += residual_points;
                    *block_added_points.entry(block_id).or_insert(0.0) += residual_points;
                    {
                        let totals = by_category.entry(residual_bucket).or_default();
                        totals.points += residual_points;
                        totals.unit_count += 1;
                    }
                    evidence.push(ChangeEvidence {
                        path: new_block.file_path.clone(),
                        line_range: (
                            u64::from(new_block.new_range.0),
                            u64::from(new_block.new_range.1),
                        ),
                        bucket: residual_bucket,
                        size_units: residual.size_units,
                        edit_fraction: residual.edit_fraction,
                        complexity_multiplier: complexity.multiplier,
                        move_pairing: Some(MovePairing {
                            other_path: old_block.file_path.clone(),
                            confidence: *confidence,
                        }),
                    });
                }
            }
            SpanOutcome::TooSmall | SpanOutcome::Unmatched => {
                score_unmatched_pure_span(
                    span,
                    block,
                    complexity_styles,
                    weights,
                    &mut added_points,
                    &mut removed_points,
                    &mut by_category,
                    &mut block_added_points,
                    &mut evidence,
                );
            }
            SpanOutcome::MatchingLimited => {
                matching_limited += 1;
                score_unmatched_pure_span(
                    span,
                    block,
                    complexity_styles,
                    weights,
                    &mut added_points,
                    &mut removed_points,
                    &mut by_category,
                    &mut block_added_points,
                    &mut evidence,
                );
            }
        }
    }

    // Step C: content-type (by_artifact) and traceability, over the
    // same blocks. Traceability is still an independent add-on
    // (`by_artifact.traceability`, folded into neither `added_points`
    // nor the four content-type totals). Production/Test/Comment/Doc
    // are *not* independent, though: each block routes its own share
    // of `block_added_points` (Step A/B/D/D2's already-computed
    // bucket-weighted points) into these four totals, so they strictly
    // partition `added_points` -- see `score_content_factors`'s doc
    // comment and the module doc's "Content-factor line scoring" and
    // "Traceability/comment double-charge" notes.
    let mut by_artifact = ArtifactTotals::default();
    let scan_traceability = !tag_patterns.is_empty();

    for (block_id, block) in scored_blocks.iter().enumerate() {
        let is_test = test_matcher.is_test_file(&block.file_path);
        let lang = lang_for_path(&block.file_path);
        let style = comment_styles
            .style_for_path(&block.file_path)
            .cloned()
            .unwrap_or_else(empty_comment_style);

        let mut new_excluded_lines: HashSet<usize> = HashSet::new();
        let mut old_excluded_lines: HashSet<usize> = HashSet::new();

        if scan_traceability {
            let occurrences =
                diff_tag_occurrences(&block.file_path, &block.old_text, &block.new_text, tag_patterns);
            for occ in occurrences {
                let moved_with_unchanged_value = occ.action == TraceabilityAction::Added
                    && pure_move_new_to_old.get(&block_id).is_some_and(|&old_block_id| {
                        let old_text = &scored_blocks[old_block_id].old_text;
                        occ.new_value.as_deref().is_some_and(|v| old_text.contains(v))
                    });
                let occ = resolve_relocated(occ, moved_with_unchanged_value);
                match occ.action {
                    TraceabilityAction::Added | TraceabilityAction::Updated => {
                        new_excluded_lines.insert(occ.line);
                        by_artifact.traceability += weights.traceability_weight;
                    }
                    TraceabilityAction::Removed => {
                        old_excluded_lines.insert(occ.line);
                        by_artifact.traceability += weights.traceability_weight;
                    }
                    TraceabilityAction::Relocated => {
                        new_excluded_lines.insert(occ.line);
                        by_artifact.traceability += weights.bucket_move;
                    }
                }
            }
        }

        // Routed from `block_added_points`, not re-derived -- see
        // `score_content_factors`'s doc comment. A pure-deletion block
        // (empty `new_text`, scored into `removed_points` only, never
        // `block_added_points`) naturally resolves to `0.0` here, so it
        // contributes nothing to Production/Test/Comment/Doc Pts either
        // (Option A: Removed Points stays unsplit).
        let block_points = block_added_points.get(&block_id).copied().unwrap_or(0.0);

        if !block.new_text.is_empty() {
            score_content_factors(
                &block.new_text,
                lang,
                &style,
                is_test,
                weights,
                &new_excluded_lines,
                block_points,
                &mut by_artifact,
            );
            pr_touched_lines += block.new_text.lines().count() as u64;
        } else if !block.old_text.is_empty() {
            score_content_factors(
                &block.old_text,
                lang,
                &style,
                is_test,
                weights,
                &old_excluded_lines,
                block_points,
                &mut by_artifact,
            );
            pr_touched_lines += block.old_text.lines().count() as u64;
        }
    }

    // Step D: pure (no-hunk) renames -- a `git mv` with byte-identical
    // content never produces a `ReplaceBlock` (nothing for Git/
    // Bitbucket to show), so Steps A-C above never see these files at
    // all. The rename header alone already proves the move with
    // certainty (unlike Step B's heuristic token-overlap matching), so
    // each one scores directly as a single whole-file `Bucket::Move`
    // once its pre-PR snapshot is available -- skipped (not zero-filled)
    // when the snapshot is missing/failed, consistent with
    // `fold_baseline_counts`'s "unknown is distinct from zero" rule;
    // `files` above already folds that same file into
    // `baseline_scope`/`completeness` regardless.
    for rename in &pure_renames {
        let Some(Some(text)) = input.original_snapshots.get(&rename.old_path) else {
            continue;
        };
        if text.is_empty() {
            continue;
        }

        let lang = lang_for_path(&rename.new_path);
        let rules = complexity_styles.shape_for_path(&rename.new_path);
        // The whole file is available and unchanged end to end, so
        // there is no partial-hunk ambiguity here -- `needs_context` is
        // always `false`, unlike a `ReplaceBlock` built from a diff hunk.
        let complexity = score_complexity(text, text, lang, rules, false, weights);
        let size_units = substantive_count(&tokenize(text, lang)) / weights.tokens_per_unit;
        let move_points = size_units * weights.bucket_move * complexity.multiplier;
        added_points += move_points;
        {
            let totals = by_category.entry(Bucket::Move).or_default();
            totals.points += move_points;
            totals.unit_count += 1;
        }
        let rename_lines = text.lines().count() as u64;
        moved_lines += rename_lines;
        pr_touched_lines += rename_lines;
        evidence.push(ChangeEvidence {
            path: rename.new_path.clone(),
            line_range: (1, text.lines().count() as u64),
            bucket: Bucket::Move,
            size_units,
            edit_fraction: Some(0.0),
            complexity_multiplier: complexity.multiplier,
            move_pairing: Some(MovePairing {
                other_path: rename.old_path.clone(),
                confidence: MoveConfidence::Exact,
            }),
        });

        // Content-type axis: scored once over the unchanged text, same
        // as any other pure (insert-only) block in Step C -- no
        // traceability-tag exclusion pass here, since a byte-identical
        // old/new text can never register an Added/Updated/Removed
        // occurrence (there is nothing to diff it against); its tags
        // (if any) fall through to ordinary content-type scoring like
        // the rest of the file, a deliberate V1 scope boundary rather
        // than the richer "Relocated" treatment Step C gives a
        // tag that actually crosses two different diff blocks.
        let is_test = test_matcher.is_test_file(&rename.new_path);
        let style = comment_styles
            .style_for_path(&rename.new_path)
            .cloned()
            .unwrap_or_else(empty_comment_style);
        score_content_factors(
            text,
            lang,
            &style,
            is_test,
            weights,
            &HashSet::new(),
            move_points,
            &mut by_artifact,
        );
    }

    // Step D2: renamed files that *also* carry at least one hunk -- a
    // migration's typical shape (`git mv` plus a local touch-up, e.g. an
    // updated import path or package declaration, to match the new
    // location). `old_path != path` on a `FileBaseline` already proves
    // file identity with certainty, the same as Step D's rename header
    // -- so unlike Step B's heuristic token-overlap matching, there is
    // no ambiguity to resolve here. Without this step the portion of
    // the file no `ReplaceBlock` touched (often nearly the whole file)
    // is invisible to every move-aware figure, weighted and raw alike:
    // Step D's whole-file credit only fires for a *pure* (no-hunk)
    // rename, and Step B only pairs spans across two distinct files'
    // blocks, not a single file's old/new path pair.
    let mut blocks_by_file: HashMap<&str, Vec<&ReplaceBlock>> = HashMap::new();
    for block in &scored_blocks {
        blocks_by_file
            .entry(block.file_path.as_str())
            .or_default()
            .push(block);
    }
    for file in &files {
        if file.is_new || file.is_deleted {
            continue;
        }
        let Some(old_path) = file.old_path.as_deref() else {
            continue;
        };
        if old_path == file.path {
            continue; // not a rename
        }
        // No hunks at all: already handled as a `PureRenameFile` in Step D.
        let Some(file_blocks) = blocks_by_file.get(file.path.as_str()) else {
            continue;
        };
        let Some(Some(text)) = input.original_snapshots.get(old_path) else {
            continue;
        };
        if text.is_empty() {
            continue;
        }

        let old_lines: Vec<&str> = text.lines().collect();
        let mut covered = vec![false; old_lines.len()];
        for block in file_blocks {
            if block.old_text.is_empty() {
                continue; // pure insertion: nothing on the old side to subtract
            }
            let (start, end) = block.old_range;
            for line_no in start..=end {
                if let Some(idx) = (line_no as usize)
                    .checked_sub(1)
                    .and_then(|idx| covered.get_mut(idx))
                {
                    *idx = true;
                }
            }
        }
        let untouched_text = old_lines
            .iter()
            .zip(covered.iter())
            .filter(|&(_, &is_covered)| !is_covered)
            .map(|(line, _)| *line)
            .collect::<Vec<_>>()
            .join("\n");
        if untouched_text.is_empty() {
            continue;
        }

        let lang = lang_for_path(&file.path);
        let rules = complexity_styles.shape_for_path(&file.path);
        // Stitched together from possibly-non-adjacent lines (the gaps
        // between this file's edited hunks) -- unlike Step D's genuinely
        // contiguous whole file, bracket/comment nesting across a seam
        // can't be trusted, hence `needs_context: true` here (Step D
        // uses `false`).
        let complexity =
            score_complexity(&untouched_text, &untouched_text, lang, rules, true, weights);
        let size_units = substantive_count(&tokenize(&untouched_text, lang)) / weights.tokens_per_unit;
        let move_points = size_units * weights.bucket_move * complexity.multiplier;
        added_points += move_points;
        {
            let totals = by_category.entry(Bucket::Move).or_default();
            totals.points += move_points;
            totals.unit_count += 1;
        }
        let untouched_lines = untouched_text.lines().count() as u64;
        moved_lines += untouched_lines;
        pr_touched_lines += untouched_lines;
        evidence.push(ChangeEvidence {
            path: file.path.clone(),
            line_range: (1, old_lines.len() as u64),
            bucket: Bucket::Move,
            size_units,
            edit_fraction: Some(0.0),
            complexity_multiplier: complexity.multiplier,
            move_pairing: Some(MovePairing {
                other_path: old_path.to_string(),
                confidence: MoveConfidence::Exact,
            }),
        });

        // Content-type axis, same treatment as Step D's pure rename --
        // scored once over the untouched text; the edited hunk(s) are
        // already covered by Step C over the same file's blocks.
        let is_test = test_matcher.is_test_file(&file.path);
        let style = comment_styles
            .style_for_path(&file.path)
            .cloned()
            .unwrap_or_else(empty_comment_style);
        score_content_factors(
            &untouched_text,
            lang,
            &style,
            is_test,
            weights,
            &HashSet::new(),
            move_points,
            &mut by_artifact,
        );
    }

    let mut limitations = Vec::new();
    if matching_limited > 0 {
        limitations.push(format!(
            "move matching limited: candidate budget exhausted before {matching_limited} span(s) could be resolved either way"
        ));
    }
    excluded_counts.matching_limited_units = matching_limited;

    let (raw_counts, baseline_scope, newly_failed_snapshot_paths) =
        fold_baseline_counts(&files, &input.original_snapshots, exclude_matcher);
    let mut completeness = input.completeness.clone();
    completeness
        .snapshot_fetch_failed_paths
        .extend(newly_failed_snapshot_paths);

    Ok(WeightedLocSummary {
        added_points,
        removed_points,
        by_category,
        by_artifact,
        raw_counts,
        moved_lines,
        pr_touched_lines,
        evidence,
        baseline_scope,
        completeness,
        excluded_counts,
        limitations,
        comparison: ComparisonIdentity {
            source_commit_hash: input.source_commit_hash.clone(),
            dest_commit_hash: input.dest_commit_hash.clone(),
            mode: input.comparison_mode,
        },
        model_id: MODEL_ID,
        algorithm_version: ALGORITHM_VERSION,
        config_fingerprint: hash_weights(weights),
    })
}

/// Fold Phase 3's per-file identities (`FileBaseline`) into Phase 9's
/// baseline-count aggregate, using whatever pre-PR snapshots the caller
/// supplied in `original_snapshots`. Files matching `exclude_matcher` are
/// dropped first, mirroring the exact same generated/vendored exclusion
/// `parsed.blocks` already goes through above -- a baseline count must
/// never silently include content the rest of the summary excludes from
/// scoring.
///
/// `original_lines`/`final_lines` are partial sums over only the files
/// with a *known* contribution (new file -> 0 original; deleted file ->
/// 0 final; snapshot fetched -> its line count), `None` only when zero
/// files contributed anything known -- never a silently-wrong zero.
/// `BaselineScope` separately records how many files did/didn't resolve,
/// so a partial sum is never mistaken for a complete one.
///
/// Returns the newly-discovered failed-fetch paths separately (rather
/// than writing into `completeness` itself) so the caller folds them into
/// `input.completeness.clone()` instead of this function silently owning
/// that decision.
fn fold_baseline_counts(
    files: &[FileBaseline],
    snapshots: &HashMap<String, Option<String>>,
    exclude_matcher: &ExcludeMatcher,
) -> (RawCounts, BaselineScope, Vec<String>) {
    let mut original_sum: u64 = 0;
    let mut known_original = 0u64;
    let mut unknown_original = 0u64;
    let mut deleted_count = 0u64;
    let mut failed_paths = Vec::new();

    for file in files {
        if exclude_matcher.is_excluded(&file.path) {
            continue;
        }

        if file.is_new {
            // Nothing to fetch -- a brand-new file's original is 0 by
            // construction, mirroring `churn_stats.rs`'s `Some(0)`-on-404
            // convention for the same case.
            known_original += 1;
        } else {
            match file.old_path.as_deref().and_then(|p| snapshots.get(p)) {
                Some(Some(text)) => {
                    original_sum += text.lines().count() as u64;
                    known_original += 1;
                }
                Some(None) => {
                    // Fetch was attempted and genuinely failed -- distinct
                    // from "never asked" below.
                    unknown_original += 1;
                    if let Some(old_path) = &file.old_path {
                        failed_paths.push(old_path.clone());
                    }
                }
                None => {
                    // No map entry at all: this run never attempted a
                    // fetch for this path. Unknown, but not a recorded
                    // failure -- nothing actually went wrong.
                    unknown_original += 1;
                }
            }
        }

        if file.is_deleted {
            deleted_count += 1;
        }
    }

    let raw_counts = RawCounts {
        original_lines: (known_original > 0).then_some(original_sum),
        // Every deleted file's final count is 0 by construction (no
        // fetch needed); a surviving file's true final count is Phase
        // 10's job (needs new-side content, which Phase 9 never fetches).
        final_lines: (deleted_count > 0).then_some(0),
        added: 0,
        removed: 0,
    };
    let baseline_scope = BaselineScope {
        files_with_known_original: known_original,
        files_with_unknown_original: unknown_original,
    };
    (raw_counts, baseline_scope, failed_paths)
}

/// Score a pure block's leftover span that Stage 2 left `TooSmall`/
/// `Unmatched`/`MatchingLimited`, or that matched a mixed block's
/// leftover (priced once already -- see the module doc). `New`-origin
/// scores under `bucket_new`/`ArtifactTotals`-independent `added_points`,
/// and also feeds `block_added_points` (Step C reads this to route
/// Production/Test Pts); `Old`-origin scores under
/// `removed_content_weight` into `removed_points` only -- per
/// `types.rs`'s design, there is no `Bucket::Removed` and no
/// `ChangeEvidence` row for independently removed content, just the
/// standalone rollup, and (Option A) it never feeds `block_added_points`
/// either, so this content routes 0.0 to Production/Test just as it
/// already contributes 0.0 to Added Points.
#[allow(clippy::too_many_arguments)]
fn score_unmatched_pure_span(
    span: &LeftoverSpan,
    block: &ReplaceBlock,
    complexity_styles: &ComplexityStyleTable,
    weights: &EffortWeights,
    added_points: &mut f64,
    removed_points: &mut f64,
    by_category: &mut HashMap<Bucket, CategoryTotals>,
    block_added_points: &mut HashMap<usize, f64>,
    evidence: &mut Vec<ChangeEvidence>,
) {
    let size_units = substantive_count(&span.tokens) / weights.tokens_per_unit;
    let lang = lang_for_path(&block.file_path);
    let rules = complexity_styles.shape_for_path(&block.file_path);

    match span.origin {
        SpanOrigin::New => {
            let complexity =
                score_complexity("", &block.new_text, lang, rules, block.needs_context, weights);
            let points = size_units * weights.bucket_new * complexity.multiplier;
            *added_points += points;
            *block_added_points.entry(span.block_id).or_insert(0.0) += points;
            {
                let totals = by_category.entry(Bucket::New).or_default();
                totals.points += points;
                totals.unit_count += 1;
            }
            evidence.push(ChangeEvidence {
                path: block.file_path.clone(),
                line_range: (u64::from(block.new_range.0), u64::from(block.new_range.1)),
                bucket: Bucket::New,
                size_units,
                edit_fraction: None,
                complexity_multiplier: complexity.multiplier,
                move_pairing: None,
            });
        }
        SpanOrigin::Old => {
            let complexity =
                score_complexity(&block.old_text, "", lang, rules, block.needs_context, weights);
            *removed_points += size_units * weights.removed_content_weight * complexity.multiplier;
        }
    }
}

/// Classify every line of `text` (one side of a block -- see the module
/// doc's "Content-factor line scoring" note) and split `block_points`
/// (that block's *already-computed* bucket-weighted Added Points, from
/// `block_added_points` -- see the module doc's "Resolved direction" in
/// `docs/ideation_production_test_from_added_points.md`) across
/// `by_artifact`'s four categories. A line index in `excluded_lines`
/// (already scored under `by_artifact.traceability` instead) is
/// skipped only for Comment/Doc classification, so it can't be double-
/// charged there too; its own share of `block_points` still lands in
/// Production/Test like ordinary code rather than being dropped from
/// the partition entirely.
///
/// This is a strict partition, not four independent measurements:
/// `factor_comment`/`factor_doc` are *relative* split-weights over the
/// line's raw substantive token count (a bigger `factor_comment` claims
/// a bigger share of `block_points` for Comment, leaving less for
/// Production/Test), not an absolute per-line score the way they used
/// to be. Production/Test lines carry an implicit weight of `1.0` each
/// -- there is deliberately no `factor_production`/`factor_test`
/// multiplier any more (routing, not re-weighting, is the whole point:
/// a moved file's content now inherits `bucket_move`'s discount here
/// too). By construction this guarantees `Production Pts + Test Pts +
/// Comment Pts + Doc Pts == block_points` for every block (modulo float
/// epsilon), hence `== Added Points` in aggregate.
#[allow(clippy::too_many_arguments)]
fn score_content_factors(
    text: &str,
    lang: super::Lang,
    style: &CommentStyle,
    is_test: bool,
    weights: &EffortWeights,
    excluded_lines: &HashSet<usize>,
    block_points: f64,
    by_artifact: &mut ArtifactTotals,
) {
    if block_points == 0.0 {
        return;
    }
    let lines: Vec<&str> = text.lines().collect();
    // `entry`: `None` (run both comment-entry hypotheses, see
    // `classify_c_style_span`) when this block's lexical start state
    // genuinely isn't known (`ReplaceBlock::needs_context`); `Some(false)`
    // otherwise, matching `diff_blocks.rs`'s own default assumption at
    // every point it considers confident (file start, or a
    // hunk-contiguous continuation).
    let entry = None::<bool>;
    let classifications = classify_c_style_span(&lines, style, entry);

    let tokens = tokenize(text, lang);
    let mut tokens_by_line: HashMap<usize, f64> = HashMap::new();
    for token in &tokens {
        if token.significant {
            *tokens_by_line.entry(token.line_offset).or_insert(0.0) += 1.0;
        }
    }

    let mut comment_weighted = 0.0;
    let mut doc_weighted = 0.0;
    let mut code_weighted = 0.0;

    for (line_idx, classification) in classifications.iter().enumerate() {
        let line_tokens = tokens_by_line.get(&line_idx).copied().unwrap_or(0.0);
        if excluded_lines.contains(&line_idx) {
            // Already scored under `by_artifact.traceability` separately
            // (a flat add-on, never drawn from `block_points`) -- excluded
            // here only so a tagged comment line isn't *also* double-
            // charged as Comment/Doc Pts. Its share of `block_points`
            // still needs a home in the partition, so it falls through to
            // Production/Test like ordinary code, rather than being
            // dropped from every category (and from `total_weighted`,
            // which would shrink the denominator and over-weight the
            // block's other lines instead of just reallocating this
            // line's own share).
            code_weighted += line_tokens;
            continue;
        }
        let (factor, category) = content_factor(classification.kind, is_test, weights);
        let Some(category) = category else { continue };
        match category {
            ArtifactCategory::Comment => comment_weighted += factor * line_tokens,
            ArtifactCategory::Doc => doc_weighted += factor * line_tokens,
            ArtifactCategory::Production | ArtifactCategory::Test => code_weighted += line_tokens,
        }
    }

    let total_weighted = comment_weighted + doc_weighted + code_weighted;
    // When no line in this block carried any significant token at all
    // (e.g. a blank-only change, or every line was excluded above and
    // had zero tokens besides), there's nothing to split by -- the whole
    // block's points fall through to Production/Test as code (comment_
    // points/doc_points both 0) rather than being silently dropped from
    // every category, which would break this function's own guarantee
    // that these four fields always reconcile to `block_points`.
    let (comment_points, doc_points) = if total_weighted > 0.0 {
        (
            block_points * (comment_weighted / total_weighted),
            block_points * (doc_weighted / total_weighted),
        )
    } else {
        (0.0, 0.0)
    };
    // Remainder, not a third `block_points * (code_weighted /
    // total_weighted)` term, so the three points sum back to
    // `block_points` exactly rather than drifting by float rounding.
    let code_points = block_points - comment_points - doc_points;

    by_artifact.comment += comment_points;
    by_artifact.doc += doc_points;
    if is_test {
        by_artifact.test += code_points;
    } else {
        by_artifact.production += code_points;
    }
}

fn bucket_weight(bucket: Bucket, weights: &EffortWeights) -> f64 {
    match bucket {
        Bucket::Formatting => weights.bucket_formatting,
        Bucket::Low => weights.bucket_low,
        Bucket::MediumLow => weights.bucket_medium_low,
        Bucket::MediumHigh => weights.bucket_medium_high,
        Bucket::High => weights.bucket_high,
        Bucket::Move => weights.bucket_move,
        Bucket::New => weights.bucket_new,
    }
}

/// Substantive (non-`Structural`) token count -- mirrors
/// `move_detect.rs`'s own `is_substantive` filter, so a never-matched
/// span's size stays on the same substantive-token basis Stage 2 uses
/// for a matched span's `reused_size_units`/residual sizing.
fn substantive_count(tokens: &[super::Token]) -> f64 {
    tokens.iter().filter(|t| t.kind != TokenKind::Structural).count() as f64
}

/// Physical line count a token span covers -- the distinct
/// `line_offset` values among its tokens (including `Structural` ones,
/// unlike `substantive_count`: a blank/structural-only line is still a
/// real line in the raw move-magnitude figures this feeds, see
/// `types.rs`'s `moved_lines` doc).
fn span_line_count(tokens: &[super::Token]) -> u64 {
    tokens.iter().map(|t| t.line_offset).collect::<HashSet<_>>().len() as u64
}

fn empty_comment_style() -> CommentStyle {
    CommentStyle {
        line_prefixes: Vec::new(),
        block_start: None,
        block_end: None,
    }
}

fn empty_summary(input: &DiffAnalysisInput, weights: &EffortWeights) -> WeightedLocSummary {
    WeightedLocSummary {
        added_points: 0.0,
        removed_points: 0.0,
        by_category: HashMap::new(),
        by_artifact: ArtifactTotals::default(),
        raw_counts: RawCounts::default(),
        moved_lines: 0,
        pr_touched_lines: 0,
        evidence: Vec::new(),
        baseline_scope: BaselineScope::default(),
        completeness: input.completeness.clone(),
        excluded_counts: ExcludedCounts::default(),
        limitations: Vec::new(),
        comparison: ComparisonIdentity {
            source_commit_hash: input.source_commit_hash.clone(),
            dest_commit_hash: input.dest_commit_hash.clone(),
            mode: input.comparison_mode,
        },
        model_id: MODEL_ID,
        algorithm_version: ALGORITHM_VERSION,
        config_fingerprint: hash_weights(weights),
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
        weights.bucket_formatting,
        weights.bucket_low,
        weights.bucket_medium_low,
        weights.bucket_medium_high,
        weights.bucket_high,
        weights.bucket_move,
        weights.bucket_new,
        weights.threshold_low,
        weights.threshold_medium_low,
        weights.threshold_medium_high,
        weights.move_match_threshold,
        weights.complexity_plain,
        weights.complexity_branch,
        weights.complexity_nested,
        weights.complexity_cap,
        weights.tokens_per_unit,
        weights.factor_production,
        weights.factor_test,
        weights.factor_comment,
        weights.factor_doc,
        weights.factor_blank,
        weights.removed_content_weight,
        weights.traceability_weight,
    ];
    for value in floats {
        value.to_bits().hash(&mut hasher);
    }
    weights.move_min_tokens.hash(&mut hasher);
    weights.move_min_distinct_tokens.hash(&mut hasher);
    weights.move_candidate_budget.hash(&mut hasher);
    weights.traceability_tag_patterns.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::weighted_loc::ComparisonMode;
    use std::collections::HashMap as StdHashMap;

    fn diff(lines: &[&str]) -> String {
        let mut s = lines.join("\n");
        s.push('\n');
        s
    }

    fn input(diff_text: &str) -> DiffAnalysisInput {
        DiffAnalysisInput {
            diff_text: diff_text.to_string(),
            workspace: "ws".to_string(),
            repo: "repo".to_string(),
            pr_id: 1,
            source_commit_hash: "abc123".to_string(),
            dest_commit_hash: "def456".to_string(),
            comparison_mode: ComparisonMode::DirectDiff,
            original_snapshots: StdHashMap::new(),
            completeness: super::super::InputCompleteness::default(),
        }
    }

    fn fixtures() -> (
        CommentStyleTable,
        ComplexityStyleTable,
        CompiledTagPatterns,
        ExcludeMatcher,
        ExcludeMatcher,
        EffortWeights,
    ) {
        (
            CommentStyleTable::built_in(),
            ComplexityStyleTable::built_in(),
            CompiledTagPatterns::new(&[]).unwrap(),
            ExcludeMatcher::new(&[]).unwrap(),
            ExcludeMatcher::new(&[]).unwrap(),
            EffortWeights::default(),
        )
    }

    #[test]
    fn empty_diff_text_returns_empty_summary_not_error() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let summary = score_pr_diff(&input(""), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.added_points, 0.0);
        assert_eq!(summary.removed_points, 0.0);
        assert!(summary.by_category.is_empty());
        assert!(summary.evidence.is_empty());
    }

    #[test]
    fn diff_without_git_header_is_unparsable() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let err = score_pr_diff(
            &input("not a real diff\n"),
            &cs,
            &cx,
            &tags,
            &test_m,
            &excl_m,
            &weights,
        )
        .unwrap_err();
        assert!(matches!(err, WeightedLocError::UnparsableDiff { .. }));
    }

    #[test]
    fn excluded_file_is_dropped_and_counted_not_scored() {
        let (cs, cx, tags, test_m, weights) = (
            CommentStyleTable::built_in(),
            ComplexityStyleTable::built_in(),
            CompiledTagPatterns::new(&[]).unwrap(),
            ExcludeMatcher::new(&[]).unwrap(),
            EffortWeights::default(),
        );
        let excl_m = ExcludeMatcher::new(&["vendor/**".to_string()]).unwrap();
        let d = diff(&[
            "diff --git a/vendor/lib.c b/vendor/lib.c",
            "--- a/vendor/lib.c",
            "+++ b/vendor/lib.c",
            "@@ -1,2 +1,2 @@",
            "-int a = 1;",
            "+int a = 22222;",
            " int b;",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.excluded_counts.generated_or_vendored_files, 1);
        assert_eq!(summary.added_points, 0.0);
        assert!(summary.evidence.is_empty());
    }

    #[test]
    fn mixed_edit_block_scores_into_a_bucket_with_evidence() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,2 +1,2 @@",
            "-int a = 1;",
            "+int a = 222222222;",
            " int b;",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.evidence.len(), 1);
        assert!(summary.added_points > 0.0);
        assert_eq!(summary.removed_points, 0.0);
        assert!(summary.by_category.contains_key(&summary.evidence[0].bucket));
    }

    #[test]
    fn pure_insertion_scores_as_new_bucket_with_evidence() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,1 +1,2 @@",
            " int b;",
            "+int totally_new_function_body_marker = 99;",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.evidence.len(), 1);
        assert_eq!(summary.evidence[0].bucket, Bucket::New);
        assert!(summary.added_points > 0.0);
        assert_eq!(summary.removed_points, 0.0);
    }

    #[test]
    fn pure_deletion_scores_as_removed_points_with_no_evidence_row() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,2 +1,1 @@",
            "-int totally_removed_function_body_marker = 99;",
            " int b;",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert!(summary.evidence.is_empty());
        assert_eq!(summary.added_points, 0.0);
        assert!(summary.removed_points > 0.0);
    }

    #[test]
    fn pure_to_pure_exact_move_scores_bucket_move_with_pairing() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        // A 12+-distinct-token function body, deleted from a.c and
        // inserted verbatim into b.c -- clears move_min_tokens/
        // move_min_distinct_tokens and matches exactly.
        let d = diff(&[
            "diff --git a/a.c b/a.c",
            "--- a/a.c",
            "+++ a/a.c",
            "@@ -1,2 +1,1 @@",
            "-int compute(int alpha, int beta) { return alpha + beta; }",
            " int unrelated_anchor_line;",
            "diff --git a/b.c b/b.c",
            "--- a/b.c",
            "+++ a/b.c",
            "@@ -1,1 +1,2 @@",
            " int another_unrelated_anchor;",
            "+int compute(int alpha, int beta) { return alpha + beta; }",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        let move_rows: Vec<_> = summary
            .evidence
            .iter()
            .filter(|e| e.bucket == Bucket::Move)
            .collect();
        assert_eq!(move_rows.len(), 1);
        let pairing = move_rows[0].move_pairing.as_ref().expect("move has pairing");
        assert_eq!(pairing.other_path, "a.c");
        assert_eq!(move_rows[0].path, "b.c");
        assert!(summary.removed_points == 0.0 || summary.removed_points < summary.added_points);
        // Raw magnitude: one line matched/reused (the moved function
        // body on its new-side span); pr_touched_lines counts both the
        // a.c deletion and the b.c insertion -- see `types.rs`'s
        // `moved_lines`/`pr_touched_lines` doc.
        assert_eq!(summary.moved_lines, 1);
        assert_eq!(summary.pr_touched_lines, 2);
    }

    #[test]
    fn traceability_added_tag_counts_once_into_by_artifact() {
        let (cs, cx, test_m, excl_m, weights) = (
            CommentStyleTable::built_in(),
            ComplexityStyleTable::built_in(),
            ExcludeMatcher::new(&[]).unwrap(),
            ExcludeMatcher::new(&[]).unwrap(),
            EffortWeights::default(),
        );
        let tags = CompiledTagPatterns::new(&["REQ-\\d+".to_string()]).unwrap();
        let d = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,1 +1,2 @@",
            " int b;",
            "+// REQ-42 implements the thing",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.by_artifact.traceability, weights.traceability_weight);
    }

    #[test]
    fn config_fingerprint_changes_when_weights_change() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,1 +1,2 @@",
            " int b;",
            "+int x = 1;",
        ]);
        let summary_a = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        let mut other_weights = weights.clone();
        other_weights.bucket_new = 0.5;
        let summary_b =
            score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &other_weights).unwrap();
        assert_ne!(summary_a.config_fingerprint, summary_b.config_fingerprint);
    }

    #[test]
    fn matching_limited_budget_surfaces_in_limitations_and_excluded_counts() {
        let (cs, cx, tags, test_m, excl_m, _) = fixtures();
        let weights = EffortWeights {
            move_candidate_budget: 1,
            ..EffortWeights::default()
        };
        // Two old/new pairs, both eligible for approximate matching but
        // distinct enough to force at least one comparison beyond a
        // budget of 1.
        let d = diff(&[
            "diff --git a/a.c b/a.c",
            "--- a/a.c",
            "+++ a/a.c",
            "@@ -1,1 +1,0 @@",
            "-int compute_alpha(int x, int y) { return x - y; }",
            "diff --git a/b.c b/b.c",
            "--- a/b.c",
            "+++ a/b.c",
            "@@ -1,0 +1,1 @@",
            "+int compute_beta(int x, int y) { return x + y; }",
            "diff --git a/c.c b/c.c",
            "--- a/c.c",
            "+++ a/c.c",
            "@@ -1,0 +1,1 @@",
            "+int compute_gamma(int x, int y) { return x * y; }",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        if summary.excluded_counts.matching_limited_units > 0 {
            assert!(!summary.limitations.is_empty());
        }
    }

    #[test]
    fn new_file_contributes_a_known_zero_original_count() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/f.py b/f.py",
            "new file mode 100644",
            "--- /dev/null",
            "+++ b/f.py",
            "@@ -0,0 +1,2 @@",
            "+def foo():",
            "+    return 1",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.raw_counts.original_lines, Some(0));
        assert_eq!(summary.baseline_scope.files_with_known_original, 1);
        assert_eq!(summary.baseline_scope.files_with_unknown_original, 0);
    }

    #[test]
    fn deleted_file_contributes_a_known_zero_final_count() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/f.py b/f.py",
            "deleted file mode 100644",
            "--- a/f.py",
            "+++ /dev/null",
            "@@ -1,2 +0,0 @@",
            "-def foo():",
            "-    return 1",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.raw_counts.final_lines, Some(0));
    }

    #[test]
    fn modified_file_without_a_snapshot_has_unknown_original() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,2 +1,2 @@",
            "-int a = 1;",
            "+int a = 2;",
            " int b;",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.raw_counts.original_lines, None);
        assert_eq!(summary.baseline_scope.files_with_known_original, 0);
        assert_eq!(summary.baseline_scope.files_with_unknown_original, 1);
        // No fetch was ever attempted for this test input -- "unknown" is
        // not the same thing as "a recorded failure".
        assert!(summary.completeness.snapshot_fetch_failed_paths.is_empty());
    }

    #[test]
    fn modified_file_with_a_snapshot_sums_into_original_lines() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,2 +1,2 @@",
            "-int a = 1;",
            "+int a = 2;",
            " int b;",
        ]);
        let mut in_ = input(&d);
        in_.original_snapshots.insert(
            "f.c".to_string(),
            Some("line1\nline2\nline3\n".to_string()),
        );
        let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.raw_counts.original_lines, Some(3));
        assert_eq!(summary.baseline_scope.files_with_known_original, 1);
        assert_eq!(summary.baseline_scope.files_with_unknown_original, 0);
    }

    #[test]
    fn pure_rename_with_known_snapshot_scores_as_bucket_move() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/old.c b/new.c",
            "similarity index 100%",
            "rename from old.c",
            "rename to new.c",
        ]);
        let mut in_ = input(&d);
        in_.original_snapshots.insert(
            "old.c".to_string(),
            Some("int compute(int alpha, int beta) { return alpha + beta; }\n".to_string()),
        );
        let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        let move_rows: Vec<_> = summary
            .evidence
            .iter()
            .filter(|e| e.bucket == Bucket::Move)
            .collect();
        assert_eq!(move_rows.len(), 1);
        assert_eq!(move_rows[0].path, "new.c");
        let pairing = move_rows[0].move_pairing.as_ref().expect("move has pairing");
        assert_eq!(pairing.other_path, "old.c");
        assert_eq!(pairing.confidence, MoveConfidence::Exact);
        assert!(summary.added_points > 0.0);
        assert!(summary.by_category.contains_key(&Bucket::Move));
        // Also folded into baseline counts, same as any other non-new/
        // non-deleted file (see the `files.extend` comment in
        // `score_pr_diff`).
        assert_eq!(summary.baseline_scope.files_with_known_original, 1);
        // Whole-file raw line count (one line of text, no trailing blank
        // beyond the final "\n") -- see `types.rs`'s `moved_lines` doc.
        assert_eq!(summary.moved_lines, 1);
        assert_eq!(summary.pr_touched_lines, 1);
    }

    #[test]
    fn rename_with_a_trivial_edit_credits_the_untouched_majority_as_move() {
        // A real-world "migration" rename is rarely byte-identical -- it
        // typically also updates something file-local like an import
        // path or package declaration to match the new location. The
        // instant a rename carries *any* hunk, git emits `--- `/`+++ `
        // lines and `diff_blocks.rs` routes it through the ordinary
        // `FileBaseline`/`ReplaceBlock` path instead of `PureRenameFile`
        // (see its own doc comment, ~line 276), so Step D's whole-file
        // credit never fires, and Step B's cross-file move-matching
        // doesn't either (this is a *single* file with one old/new path
        // pair, not two separate files' spans to pair up). Step D2
        // covers exactly this case: `old_path != path` on the
        // `FileBaseline` is itself proof of identity, so the 19
        // untouched lines (never part of any `ReplaceBlock`) are
        // credited as `Bucket::Move`, leaving the one literally-changed
        // import line to ordinary edit scoring.
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let old_lines: Vec<String> = (1..=20)
            .map(|i| {
                if i == 1 {
                    "#include \"old/pkg/util.h\"".to_string()
                } else {
                    format!("int line_{i};")
                }
            })
            .collect();
        let mut new_lines = old_lines.clone();
        new_lines[0] = "#include \"new/pkg/util.h\"".to_string();
        let original_text = format!("{}\n", old_lines.join("\n"));

        let mut diff_lines = vec![
            "diff --git a/old/pkg/mod.c b/new/pkg/mod.c".to_string(),
            "rename from old/pkg/mod.c".to_string(),
            "rename to new/pkg/mod.c".to_string(),
            "--- a/old/pkg/mod.c".to_string(),
            "+++ b/new/pkg/mod.c".to_string(),
            "@@ -1,20 +1,20 @@".to_string(),
            format!("-{}", old_lines[0]),
            format!("+{}", new_lines[0]),
        ];
        diff_lines.extend(old_lines[1..].iter().map(|l| format!(" {l}")));
        let d = diff(&diff_lines.iter().map(String::as_str).collect::<Vec<_>>());

        let mut in_ = input(&d);
        in_.original_snapshots
            .insert("old/pkg/mod.c".to_string(), Some(original_text));
        let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

        // 19 lines moved (untouched majority, Step D2) + the 1 edited
        // import line (Step C) = all 20 lines of the file accounted for.
        assert_eq!(summary.moved_lines, 19);
        assert_eq!(summary.pr_touched_lines, 20);
        assert!(summary.by_category.contains_key(&Bucket::Move));
    }

    #[test]
    fn pure_rename_without_snapshot_scores_zero_but_counts_as_unknown_baseline() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/old.c b/new.c",
            "similarity index 100%",
            "rename from old.c",
            "rename to new.c",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.added_points, 0.0);
        assert!(summary.evidence.is_empty());
        assert_eq!(summary.baseline_scope.files_with_unknown_original, 1);
    }

    #[test]
    fn pure_rename_matching_exclude_pattern_is_dropped_and_counted() {
        let (cs, cx, tags, test_m, weights) = (
            CommentStyleTable::built_in(),
            ComplexityStyleTable::built_in(),
            CompiledTagPatterns::new(&[]).unwrap(),
            ExcludeMatcher::new(&[]).unwrap(),
            EffortWeights::default(),
        );
        let excl_m = ExcludeMatcher::new(&["vendor/**".to_string()]).unwrap();
        let d = diff(&[
            "diff --git a/old.c b/vendor/new.c",
            "similarity index 100%",
            "rename from old.c",
            "rename to vendor/new.c",
        ]);
        let mut in_ = input(&d);
        in_.original_snapshots
            .insert("old.c".to_string(), Some("int a = 1;\n".to_string()));
        let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.added_points, 0.0);
        assert!(summary.evidence.is_empty());
        assert_eq!(summary.excluded_counts.generated_or_vendored_files, 1);
    }

    #[test]
    fn renamed_file_snapshot_is_looked_up_by_old_path() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/old.c b/new.c",
            "--- a/old.c",
            "+++ b/new.c",
            "@@ -1,1 +1,1 @@",
            "-int a = 1;",
            "+int a = 2;",
        ]);
        let mut in_ = input(&d);
        in_.original_snapshots
            .insert("old.c".to_string(), Some("x\ny\n".to_string()));
        let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.raw_counts.original_lines, Some(2));
        assert_eq!(summary.baseline_scope.files_with_known_original, 1);
    }

    #[test]
    fn a_failed_snapshot_fetch_is_recorded_in_completeness() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,2 +1,2 @@",
            "-int a = 1;",
            "+int a = 2;",
            " int b;",
        ]);
        let mut in_ = input(&d);
        in_.original_snapshots.insert("f.c".to_string(), None);
        let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.baseline_scope.files_with_unknown_original, 1);
        assert_eq!(
            summary.completeness.snapshot_fetch_failed_paths,
            vec!["f.c".to_string()]
        );
    }

    #[test]
    fn excluded_file_never_counted_in_baseline_scope() {
        let (cs, cx, tags, test_m, weights) = (
            CommentStyleTable::built_in(),
            ComplexityStyleTable::built_in(),
            CompiledTagPatterns::new(&[]).unwrap(),
            ExcludeMatcher::new(&[]).unwrap(),
            EffortWeights::default(),
        );
        let excl_m = ExcludeMatcher::new(&["vendor/**".to_string()]).unwrap();
        let d = diff(&[
            "diff --git a/vendor/lib.c b/vendor/lib.c",
            "--- a/vendor/lib.c",
            "+++ b/vendor/lib.c",
            "@@ -1,2 +1,2 @@",
            "-int a = 1;",
            "+int a = 22222;",
            " int b;",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.baseline_scope.files_with_known_original, 0);
        assert_eq!(summary.baseline_scope.files_with_unknown_original, 0);
    }

    /// Confirms the token-level classification from
    /// `tokenize/c_family.rs`'s
    /// `type_suffix_is_a_single_identifier_token_change` carries through
    /// the full `score_pr_diff` pipeline: a type-suffix rename (`uint32`
    /// -> `uint32_t`) inside an otherwise-unchanged function signature is
    /// a single-token replace against a long unchanged token stream, so
    /// its `edit_fraction` lands in the cheapest nonzero bucket, not
    /// `High`/`New`. This only proves the low-bucket classification --
    /// it is not itself an effort estimate; the legend's "not an effort
    /// estimate" disclaimer (tested separately in `src/emit/legend.rs`)
    /// is what prevents this low-bucket score from being read as "low
    /// effort".
    #[test]
    fn type_suffix_edit_scores_as_low_change_end_to_end() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,2 +1,2 @@",
            "-uint32 compute(uint32 a, uint32 b) { return a + b; }",
            "+uint32_t compute(uint32 a, uint32 b) { return a + b; }",
            " int unrelated_anchor;",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.evidence.len(), 1);
        let bucket = summary.evidence[0].bucket;
        assert_ne!(bucket, Bucket::High);
        assert_ne!(bucket, Bucket::New);
        assert_eq!(bucket, Bucket::Low);
        assert!(summary.added_points > 0.0);
    }

    /// `removed_content_weight` is the only weight that scales a pure
    /// deletion's `removed_points` contribution (see
    /// `score_unmatched_pure_span`'s `SpanOrigin::Old` arm) -- doubling
    /// it on an otherwise-identical diff and weight set must double
    /// `removed_points`, holding every other weight (and thus the
    /// complexity multiplier) fixed.
    #[test]
    fn removed_points_scales_with_removed_content_weight() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,2 +1,1 @@",
            "-int totally_removed_function_body_marker = 99;",
            " int b;",
        ]);
        let base = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert!(base.removed_points > 0.0);

        let mut doubled = weights.clone();
        doubled.removed_content_weight = weights.removed_content_weight * 2.0;
        let scaled = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &doubled).unwrap();

        assert!((scaled.removed_points - 2.0 * base.removed_points).abs() < 1e-9);
    }

    /// The module doc's "Traceability/comment double-charge" note: a
    /// line carrying a recorded traceability occurrence is excluded from
    /// that same pass's Comment/Doc scoring, so it must not also land in
    /// `by_artifact.comment`/`.doc` on top of its own flat
    /// `traceability_weight` -- the other half of this invariant, that
    /// the tag itself counts exactly once into `by_artifact.traceability`,
    /// is `traceability_added_tag_counts_once_into_by_artifact` above.
    /// Its share of the block's points is *not* dropped, though: with no
    /// comment/doc content left to carve out of this single-line block,
    /// it falls through to Production/Test like ordinary code, so this
    /// block's own Production + Test + Comment + Doc still reconciles to
    /// its Added Points exactly (see
    /// `traceability_only_block_still_reconciles_to_added_points` below
    /// for a case where that reconciliation used to break).
    #[test]
    fn traceability_line_is_not_also_charged_as_comment_or_doc() {
        let (cs, cx, test_m, excl_m, weights) = (
            CommentStyleTable::built_in(),
            ComplexityStyleTable::built_in(),
            ExcludeMatcher::new(&[]).unwrap(),
            ExcludeMatcher::new(&[]).unwrap(),
            EffortWeights::default(),
        );
        let tags = CompiledTagPatterns::new(&["REQ-\\d+".to_string()]).unwrap();
        let d = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,1 +1,2 @@",
            " int b;",
            "+// REQ-42 implements the thing",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert_eq!(summary.by_artifact.traceability, weights.traceability_weight);
        assert_eq!(summary.by_artifact.comment, 0.0);
        assert_eq!(summary.by_artifact.doc, 0.0);
        assert!(
            (summary.by_artifact.production - summary.added_points).abs() < 1e-9,
            "the tagged line's own share of block_points has nowhere else to go but \
             Production (no comment/doc content left in this single-line block), so it \
             must equal this block's Added Points exactly, not 0.0"
        );
    }

    /// `by_category`'s per-bucket `points` are already the fully-weighted
    /// contribution folded into `added_points` (every `added_points +=
    /// points` site in `score_pr_diff`'s Step A/B updates the matching
    /// `by_category` entry with that exact same `points` value), so
    /// summing `by_category` across a PR touching several distinct
    /// buckets must reproduce `added_points` exactly.
    #[test]
    fn by_category_rollup_reproduces_added_points_total() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/a.c b/a.c",
            "--- a/a.c",
            "+++ a/a.c",
            "@@ -1,2 +1,2 @@",
            "-int a = 1;",
            "+int a = 222222222;",
            " int unrelated_anchor_one;",
            "diff --git a/b.c b/b.c",
            "--- a/b.c",
            "+++ b/b.c",
            "@@ -1,1 +1,2 @@",
            " int unrelated_anchor_two;",
            "+int totally_new_function_body_marker = 99;",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert!(summary.by_category.len() >= 2);
        let category_sum: f64 = summary.by_category.values().map(|t| t.points).sum();
        assert!((category_sum - summary.added_points).abs() < 1e-9);
    }

    /// Two files scored in one PR: the test-path file's content lands
    /// under `by_artifact.test`, the production-path file's content
    /// lands under `by_artifact.production`, and scoring them together
    /// reproduces exactly the same per-artifact totals and the same
    /// summed `added_points` as scoring each file alone -- no
    /// cross-file double-counting from scoring them in one pass.
    #[test]
    fn mixed_test_and_production_files_score_independently_with_no_double_count() {
        let (cs, cx, tags, excl_m, weights) = (
            CommentStyleTable::built_in(),
            ComplexityStyleTable::built_in(),
            CompiledTagPatterns::new(&[]).unwrap(),
            ExcludeMatcher::new(&[]).unwrap(),
            EffortWeights::default(),
        );
        let test_m = ExcludeMatcher::new(&["*_test.*".to_string()]).unwrap();

        let prod_lines = [
            "diff --git a/src/calc.c b/src/calc.c",
            "--- a/src/calc.c",
            "+++ b/src/calc.c",
            "@@ -1,2 +1,2 @@",
            "-int x = 1;",
            "+int x = 222222222;",
            " int unrelated_anchor_one;",
        ];
        let test_lines = [
            "diff --git a/src/calc_test.c b/src/calc_test.c",
            "--- a/src/calc_test.c",
            "+++ b/src/calc_test.c",
            "@@ -1,2 +1,2 @@",
            "-int y = 5;",
            "+int y = 5555555555;",
            " int unrelated_anchor_two;",
        ];
        let mut combined_lines: Vec<&str> = prod_lines.to_vec();
        combined_lines.extend_from_slice(&test_lines);

        let d_prod = diff(&prod_lines);
        let d_test = diff(&test_lines);
        let d_combined = diff(&combined_lines);

        let prod_only =
            score_pr_diff(&input(&d_prod), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        let test_only =
            score_pr_diff(&input(&d_test), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        let combined =
            score_pr_diff(&input(&d_combined), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

        assert!(combined.by_artifact.production > 0.0);
        assert!(combined.by_artifact.test > 0.0);
        assert_eq!(combined.by_artifact.production, prod_only.by_artifact.production);
        assert_eq!(combined.by_artifact.test, test_only.by_artifact.test);
        assert!(
            (combined.added_points - (prod_only.added_points + test_only.added_points)).abs()
                < 1e-9
        );
    }

    /// `ALGORITHM_VERSION` 4's core invariant: Production/Test/Comment/
    /// Doc Pts strictly partition Added Points, across every scoring
    /// path (ordinary mixed edits, pure insertions, pure renames, and
    /// rename+edit's Step D2), not just the simple single-bucket case.
    #[test]
    fn production_test_comment_doc_pts_sum_to_added_points() {
        let (cs, cx, tags, excl_m, weights) = (
            CommentStyleTable::built_in(),
            ComplexityStyleTable::built_in(),
            CompiledTagPatterns::new(&[]).unwrap(),
            ExcludeMatcher::new(&[]).unwrap(),
            EffortWeights::default(),
        );
        let test_m = ExcludeMatcher::new(&["*_test.*".to_string()]).unwrap();

        let d = diff(&[
            "diff --git a/src/calc.c b/src/calc.c",
            "--- a/src/calc.c",
            "+++ b/src/calc.c",
            "@@ -1,2 +1,3 @@",
            "-int x = 1;",
            "+// what this does\n+int x = 222222222;",
            " int unrelated_anchor_one;",
            "diff --git a/src/calc_test.c b/src/calc_test.c",
            "--- a/src/calc_test.c",
            "+++ b/src/calc_test.c",
            "@@ -1,1 +1,2 @@",
            " int y = 5;",
            "+int z = 9;",
            "diff --git a/src/new_file.c b/src/new_file.c",
            "new file mode 100644",
            "--- /dev/null",
            "+++ b/src/new_file.c",
            "@@ -0,0 +1,2 @@",
            "+/// Doc comment.",
            "+int brand_new = 1;",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

        let by_artifact_total = summary.by_artifact.production
            + summary.by_artifact.test
            + summary.by_artifact.comment
            + summary.by_artifact.doc;
        assert!(
            (by_artifact_total - summary.added_points).abs() < 1e-9,
            "Production {} + Test {} + Comment {} + Doc {} = {} should equal Added Points {}",
            summary.by_artifact.production,
            summary.by_artifact.test,
            summary.by_artifact.comment,
            summary.by_artifact.doc,
            by_artifact_total,
            summary.added_points,
        );
        assert!(summary.by_artifact.production > 0.0);
        assert!(summary.by_artifact.test > 0.0);
    }

    /// The original motivating complaint: a moved production/test file's
    /// content used to score Production/Test Pts at full price (flat
    /// `factor_production`/`factor_test`, no bucket/complexity discount)
    /// even though the identical content's Added Points were already
    /// discounted to `bucket_move`. As of `ALGORITHM_VERSION` 4,
    /// Production/Test Pts are routed from the same discounted points,
    /// so a pure rename's whole-file Move Pts equal its Production Pts
    /// exactly (single-category file, nothing carved out for Comment/
    /// Doc), and that figure must be cheaper per raw line than an
    /// ordinary (non-moved) edit of equivalent size -- not just on Added
    /// Points, but on Production Pts too.
    #[test]
    fn moved_production_file_shows_discounted_production_pts() {
        let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
        let d = diff(&[
            "diff --git a/old.c b/new.c",
            "similarity index 100%",
            "rename from old.c",
            "rename to new.c",
        ]);
        let mut in_ = input(&d);
        in_.original_snapshots.insert(
            "old.c".to_string(),
            Some("int compute(int alpha, int beta) { return alpha + beta; }\n".to_string()),
        );
        let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

        // No comments/docs in this file, so Production Pts should equal
        // Added Points (and both equal the single Move Pts evidence row)
        // exactly -- the whole point of the routing.
        assert!(summary.by_artifact.production > 0.0);
        assert_eq!(summary.by_artifact.test, 0.0);
        assert_eq!(summary.by_artifact.comment, 0.0);
        assert_eq!(summary.by_artifact.doc, 0.0);
        assert!((summary.by_artifact.production - summary.added_points).abs() < 1e-9);

        // Cross-check against an ordinary (non-moved) edit of equivalent
        // raw size: per-token, the moved file's Production Pts must be
        // strictly cheaper, since it inherits `bucket_move` (0.1,
        // strictly below every edit-fraction bucket) instead of an
        // edit/new bucket weight.
        let edit_d = diff(&[
            "diff --git a/other.c b/other.c",
            "--- a/other.c",
            "+++ b/other.c",
            "@@ -0,0 +1,1 @@",
            "+int compute(int alpha, int beta) { return alpha + beta; }",
        ]);
        let edit_summary =
            score_pr_diff(&input(&edit_d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
        assert!(edit_summary.by_artifact.production > summary.by_artifact.production);
    }

    /// REPRO: a block whose only changed line is a traceability
    /// occurrence must still show up in Production/Test/Comment/Doc Pts
    /// -- `score_content_factors` must not drop `block_points` on the
    /// floor just because every line in the block was excluded
    /// (traceability-tagged) and so contributed nothing to the
    /// weighting denominator.
    #[test]
    fn traceability_only_block_still_reconciles_to_added_points() {
        let (cs, cx, test_m, excl_m, weights) = (
            CommentStyleTable::built_in(),
            ComplexityStyleTable::built_in(),
            ExcludeMatcher::new(&[]).unwrap(),
            ExcludeMatcher::new(&[]).unwrap(),
            EffortWeights::default(),
        );
        let tags = CompiledTagPatterns::new(&["REQ-\\d+".to_string()]).unwrap();
        let d = diff(&[
            "diff --git a/f.c b/f.c",
            "new file mode 100644",
            "--- /dev/null",
            "+++ b/f.c",
            "@@ -0,0 +1,1 @@",
            "+// REQ-42",
        ]);
        let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

        assert!(summary.added_points > 0.0, "a brand-new line must score Added Points");
        let by_artifact_total = summary.by_artifact.production
            + summary.by_artifact.test
            + summary.by_artifact.comment
            + summary.by_artifact.doc;
        assert!(
            (by_artifact_total - summary.added_points).abs() < 1e-9,
            "Production {} + Test {} + Comment {} + Doc {} = {} should equal Added Points {} \
             even when the block's only line was excluded as a traceability occurrence",
            summary.by_artifact.production,
            summary.by_artifact.test,
            summary.by_artifact.comment,
            summary.by_artifact.doc,
            by_artifact_total,
            summary.added_points,
        );
    }
}
