//! Step A (mixed, in-place-edit blocks) and Step B (pure
//! insert-only/delete-only blocks' leftover spans) of
//! [`super::super::score_pr_diff`]'s pipeline -- see the grandparent
//! module doc for the full design rationale.

use std::collections::{HashMap, HashSet};

use super::{
    Bucket, CategoryTotals, ChangeEvidence, ComplexityShape, ComplexityStyleTable, EffortWeights,
    FileScoringTotals, LeftoverSpan, MovePairing, ReplaceBlock, ScoredFileBlock,
    ScoringAccumulator, SpanOrigin, SpanOutcome, Token, UnresolvedSpan, credit_file_added_points,
    credit_file_removed_points, lang_for_path, score_complexity, substantive_count,
};

/// Step A: mixed (in-place edit) blocks -- Stage 1 already produced a
/// category/edit_fraction; apply Stage 3 complexity and fold.
pub(crate) fn score_mixed_blocks(
    scored_blocks: &[ReplaceBlock],
    scored_file_blocks: &[ScoredFileBlock],
    complexity_styles: &ComplexityStyleTable,
    weights: &EffortWeights,
    mixed_block_pairing: &HashMap<usize, MovePairing>,
    acc: &mut ScoringAccumulator,
) {
    for (block_id, (block, sfb)) in scored_blocks
        .iter()
        .zip(scored_file_blocks.iter())
        .enumerate()
    {
        let unit = &sfb.scored.unit;
        let Some(bucket) = unit.score.category else {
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
        let points = unit.score.size_units * weights.buckets.weight(bucket) * complexity.multiplier;
        acc.totals.added_points += points;
        *acc.totals.block_added_points.entry(block_id).or_insert(0.0) += points;
        *acc.totals
            .block_bucket_raw_units
            .entry((block_id, bucket))
            .or_insert(0.0) += unit.score.size_units;
        acc.totals.block_shape.insert(block_id, complexity.shape);
        {
            let totals = acc.totals.by_category.entry(bucket).or_default();
            totals.points += points;
            totals.unit_count += 1;
        }
        credit_file_added_points(&mut acc.per_file, &block.file_path, bucket, points);
        acc.totals.evidence.push(ChangeEvidence {
            path: block.file_path.clone(),
            line_range: (u64::from(block.new_range.0), u64::from(block.new_range.1)),
            bucket,
            size_units: unit.score.size_units,
            edit_fraction: unit.score.edit_fraction,
            complexity_multiplier: complexity.multiplier,
            move_pairing: mixed_block_pairing.get(&block_id).cloned(),
            copy_sources: Vec::new(),
        });
    }
}

/// Step B: pure (insert-only/delete-only) blocks' leftover spans --
/// Stage 2's matched/unmatched/too-small/matching-limited outcome
/// decides whether this is a Move, a brand-new addition, an
/// independently-removed deletion, or (a span matched to a mixed
/// block's leftover) already priced in Step A.
///
/// A pure<->pure move pairing is emitted exactly once, from the
/// New-origin side -- returns that mapping (`pure_move_new_to_old`) for
/// Step C to consume for its own traceability pass.
// Params are the pipeline's shared read-only tables (blocks/spans/
// outcomes/styles/weights) plus the one mutable accumulator -- splitting
// them into a struct would just relocate the parameter count, not
// reduce it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn score_pure_block_spans(
    scored_blocks: &[ReplaceBlock],
    scored_file_blocks: &[ScoredFileBlock],
    spans: &[LeftoverSpan],
    outcomes: &[SpanOutcome],
    complexity_styles: &ComplexityStyleTable,
    weights: &EffortWeights,
    acc: &mut ScoringAccumulator,
) -> HashMap<usize, usize> {
    let mut pure_move_new_to_old: HashMap<usize, usize> = HashMap::new();

    for (i, span) in spans.iter().enumerate() {
        let block_id = span.block_id;
        if scored_file_blocks[block_id]
            .scored
            .unit
            .score
            .category
            .is_some()
        {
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
                let other_is_pure = scored_file_blocks[other_block_id]
                    .scored
                    .unit
                    .score
                    .category
                    .is_none();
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
                        &mut acc.totals.added_points,
                        &mut acc.totals.removed_points,
                        &mut acc.totals.by_category,
                        &mut acc.totals.block_added_points,
                        &mut acc.totals.block_bucket_raw_units,
                        &mut acc.totals.block_shape,
                        &mut acc.totals.evidence,
                        &mut acc.totals.unresolved_spans,
                        &mut acc.per_file,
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

                let move_points =
                    reused_size_units * weights.buckets.bucket_move * complexity.multiplier;
                acc.totals.added_points += move_points;
                *acc.totals.block_added_points.entry(block_id).or_insert(0.0) += move_points;
                *acc.totals
                    .block_bucket_raw_units
                    .entry((block_id, Bucket::Move))
                    .or_insert(0.0) += *reused_size_units;
                acc.totals.block_shape.insert(block_id, complexity.shape);
                {
                    let totals = acc.totals.by_category.entry(Bucket::Move).or_default();
                    totals.points += move_points;
                    totals.unit_count += 1;
                }
                credit_file_added_points(
                    &mut acc.per_file,
                    &new_block.file_path,
                    Bucket::Move,
                    move_points,
                );
                {
                    // `span` (the New-origin side) covers reused +
                    // residual together; prorate its raw line count by
                    // the reused share of the pair's substantive tokens
                    // so an adapted move's edited remainder isn't
                    // counted as "moved" here either -- same split the
                    // points above already make.
                    let residual_units = residual.as_ref().map_or(0.0, |r| r.score.size_units);
                    let total_units = reused_size_units + residual_units;
                    let span_lines = span_line_count(&span.tokens) as f64;
                    let reused_lines = if total_units > 0.0 {
                        span_lines * (reused_size_units / total_units)
                    } else {
                        span_lines
                    };
                    acc.diag.moved_lines += reused_lines.round() as u64;
                    acc.per_file
                        .entry(new_block.file_path.clone())
                        .or_default()
                        .moved_lines += reused_lines.round() as u64;
                }
                acc.totals.evidence.push(ChangeEvidence {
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
                        other_repo: None,
                        other_pr_id: None,
                    }),
                    copy_sources: Vec::new(),
                });

                if let Some(residual) = residual {
                    let residual_bucket = residual.score.category.unwrap_or(Bucket::Low);
                    let residual_points = residual.score.size_units
                        * weights.buckets.weight(residual_bucket)
                        * complexity.multiplier;
                    acc.totals.added_points += residual_points;
                    *acc.totals.block_added_points.entry(block_id).or_insert(0.0) +=
                        residual_points;
                    *acc.totals
                        .block_bucket_raw_units
                        .entry((block_id, residual_bucket))
                        .or_insert(0.0) += residual.score.size_units;
                    {
                        let totals = acc.totals.by_category.entry(residual_bucket).or_default();
                        totals.points += residual_points;
                        totals.unit_count += 1;
                    }
                    credit_file_added_points(
                        &mut acc.per_file,
                        &new_block.file_path,
                        residual_bucket,
                        residual_points,
                    );
                    acc.totals.evidence.push(ChangeEvidence {
                        path: new_block.file_path.clone(),
                        line_range: (
                            u64::from(new_block.new_range.0),
                            u64::from(new_block.new_range.1),
                        ),
                        bucket: residual_bucket,
                        size_units: residual.score.size_units,
                        edit_fraction: residual.score.edit_fraction,
                        complexity_multiplier: complexity.multiplier,
                        move_pairing: Some(MovePairing {
                            other_path: old_block.file_path.clone(),
                            confidence: *confidence,
                            other_repo: None,
                            other_pr_id: None,
                        }),
                        copy_sources: Vec::new(),
                    });
                }
            }
            SpanOutcome::TooSmall | SpanOutcome::Unmatched => {
                score_unmatched_pure_span(
                    span,
                    block,
                    complexity_styles,
                    weights,
                    &mut acc.totals.added_points,
                    &mut acc.totals.removed_points,
                    &mut acc.totals.by_category,
                    &mut acc.totals.block_added_points,
                    &mut acc.totals.block_bucket_raw_units,
                    &mut acc.totals.block_shape,
                    &mut acc.totals.evidence,
                    &mut acc.totals.unresolved_spans,
                    &mut acc.per_file,
                );
            }
            SpanOutcome::MatchingLimited => {
                acc.diag.matching_limited += 1;
                score_unmatched_pure_span(
                    span,
                    block,
                    complexity_styles,
                    weights,
                    &mut acc.totals.added_points,
                    &mut acc.totals.removed_points,
                    &mut acc.totals.by_category,
                    &mut acc.totals.block_added_points,
                    &mut acc.totals.block_bucket_raw_units,
                    &mut acc.totals.block_shape,
                    &mut acc.totals.evidence,
                    &mut acc.totals.unresolved_spans,
                    &mut acc.per_file,
                );
            }
        }
    }

    pure_move_new_to_old
}

/// Score a pure block's leftover span that Stage 2 left `TooSmall`/
/// `Unmatched`/`MatchingLimited`, or that matched a mixed block's
/// leftover (priced once already -- see the grandparent module doc).
/// `New`-origin scores under `bucket_new`/`ArtifactTotals`-independent
/// `added_points`, and also feeds `block_added_points` (Step C reads
/// this to route Production/Test Pts); `Old`-origin scores under
/// `removed_content_weight` into `removed_points` only -- per
/// `types.rs`'s design, there is no `Bucket::Removed` and no
/// `ChangeEvidence` row for independently removed content, just the
/// standalone rollup, and (Option A) it never feeds `block_added_points`
/// either, so this content routes 0.0 to Production/Test just as it
/// already contributes 0.0 to Added Points.
// The 9 trailing `&mut` outputs are individual `ScoringAccumulator`
// fields rather than the whole accumulator, keeping this leaf scorer's
// effect on each field explicit at its one call site -- not accidental
// parameter bloat.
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
    block_bucket_raw_units: &mut HashMap<(usize, Bucket), f64>,
    block_shape: &mut HashMap<usize, ComplexityShape>,
    evidence: &mut Vec<ChangeEvidence>,
    unresolved_spans: &mut Vec<UnresolvedSpan>,
    per_file: &mut HashMap<String, FileScoringTotals>,
) {
    let size_units = substantive_count(&span.tokens) / weights.complexity.tokens_per_unit;
    let lang = lang_for_path(&block.file_path);
    let rules = complexity_styles.shape_for_path(&block.file_path);

    match span.origin {
        SpanOrigin::New => {
            let complexity = score_complexity(
                "",
                &block.new_text,
                lang,
                rules,
                block.needs_context,
                weights,
            );
            let points = size_units * weights.buckets.bucket_new * complexity.multiplier;
            *added_points += points;
            *block_added_points.entry(span.block_id).or_insert(0.0) += points;
            *block_bucket_raw_units
                .entry((span.block_id, Bucket::New))
                .or_insert(0.0) += size_units;
            block_shape.insert(span.block_id, complexity.shape);
            {
                let totals = by_category.entry(Bucket::New).or_default();
                totals.points += points;
                totals.unit_count += 1;
            }
            credit_file_added_points(per_file, &block.file_path, Bucket::New, points);
            evidence.push(ChangeEvidence {
                path: block.file_path.clone(),
                line_range: (u64::from(block.new_range.0), u64::from(block.new_range.1)),
                bucket: Bucket::New,
                size_units,
                edit_fraction: None,
                complexity_multiplier: complexity.multiplier,
                move_pairing: None,
                copy_sources: Vec::new(),
            });
            unresolved_spans.push(UnresolvedSpan {
                file_path: block.file_path.clone(),
                line_range: (u64::from(block.new_range.0), u64::from(block.new_range.1)),
                origin: SpanOrigin::New,
                tokens: span.tokens.clone(),
                charged_points: points,
                bucket: Some(Bucket::New),
            });
        }
        SpanOrigin::Old => {
            let complexity = score_complexity(
                &block.old_text,
                "",
                lang,
                rules,
                block.needs_context,
                weights,
            );
            let points =
                size_units * weights.content.removed_content_weight * complexity.multiplier;
            *removed_points += points;
            credit_file_removed_points(per_file, &block.file_path, points);
            unresolved_spans.push(UnresolvedSpan {
                file_path: block.file_path.clone(),
                line_range: (u64::from(block.old_range.0), u64::from(block.old_range.1)),
                origin: SpanOrigin::Old,
                tokens: span.tokens.clone(),
                charged_points: points,
                bucket: None,
            });
        }
    }
}

/// Physical line count a token span covers -- the distinct
/// `line_offset` values among its tokens (including `Structural` ones,
/// unlike `substantive_count`: a blank/structural-only line is still a
/// real line in the raw move-magnitude figures this feeds, see
/// `types.rs`'s `moved_lines` doc).
fn span_line_count(tokens: &[Token]) -> u64 {
    tokens
        .iter()
        .map(|t| t.line_offset)
        .collect::<HashSet<_>>()
        .len() as u64
}
