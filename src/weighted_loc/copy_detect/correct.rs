use super::adapt::Edit;
use super::{
    BTreeMap, BTreeSet, Bucket, ChangeEvidence, EffortWeights, RawContentRatio, RawContentSplit,
    Token, UnresolvedSpan, VerifiedRanges, WeightedLocSummary, is_substantive, lines,
    substantive_count,
};
use crate::weighted_loc::types::VERIFIED_MOVE_SCALE;
use crate::weighted_loc::{MoveConfidence, MovePairing};

pub(super) fn apply(
    summary: &mut WeightedLocSummary,
    span: &UnresolvedSpan,
    matches: VerifiedRanges,
    edits: Option<&[Edit]>,
    weights: &EffortWeights,
    ratio: &RawContentRatio,
) -> bool {
    apply_reuse(summary, span, matches, edits, weights, ratio, Reuse::Copy)
}

pub(in crate::weighted_loc) enum Reuse<'a> {
    Copy,
    Relocation(&'a str),
}

pub(in crate::weighted_loc) fn apply_reuse(
    summary: &mut WeightedLocSummary,
    span: &UnresolvedSpan,
    mut matches: VerifiedRanges,
    edits: Option<&[Edit]>,
    weights: &EffortWeights,
    ratio: &RawContentRatio,
    reuse: Reuse<'_>,
) -> bool {
    if ratio.copy_attribution.is_none() {
        return false;
    }
    // Validate before touching evidence or totals. Clamping a stale
    // alignment would assign the discount to different tokens.
    let token_count = span.tokens.len();
    if matches.keys().any(|&(start, end)| start >= end || end > token_count)
        || edits.is_some_and(|edits| {
            edits.iter().any(|edit| {
                edit.destination.start > edit.destination.end || edit.destination.end > token_count
            })
        })
    {
        return false;
    }
    let Some(idx) = summary.provenance.evidence.iter().position(|e| {
        e.path == span.file_path && e.line_range == span.line_range && e.bucket == Bucket::New
    }) else {
        return false;
    };
    if let Some(exact) = matches.remove(&(0, span.tokens.len())) {
        matches = BTreeMap::from([((0, span.tokens.len()), exact)]);
    }

    let original = summary.provenance.evidence.remove(idx);
    let mut reused_lines = BTreeSet::new();
    let (reuse_bucket, reuse_scale, pairing) = match &reuse {
        Reuse::Copy => (Bucket::Copy, 1.0, None),
        Reuse::Relocation(source) => (
            Bucket::Move,
            VERIFIED_MOVE_SCALE,
            Some(MovePairing {
                other_path: (*source).to_owned(),
                confidence: MoveConfidence::VerifiedRelocation,
                other_repo: None,
                other_pr_id: None,
            }),
        ),
    };
    let mut contributions = BTreeMap::<Bucket, (f64, u64)>::new();
    let mut next = 0;
    let mut emit = |tokens: &[Token], bucket, token_count, copy_sources| {
        let size_units = token_count / weights.complexity.tokens_per_unit;
        if size_units == 0.0 {
            return;
        }
        let (units, count) = contributions.entry(bucket).or_default();
        *units += size_units
            * if bucket == reuse_bucket {
                reuse_scale
            } else {
                1.0
            };
        *count += 1;
        if bucket == reuse_bucket {
            reused_lines.extend(
                tokens
                    .iter()
                    .filter(|t| is_substantive(t))
                    .map(|t| t.line_offset),
            );
        }
        summary.provenance.evidence.push(ChangeEvidence {
            line_range: lines(tokens, span.line_range.0),
            bucket,
            size_units,
            move_pairing: if bucket == reuse_bucket {
                pairing.clone()
            } else {
                None
            },
            copy_sources,
            ..original.clone()
        });
    };
    for ((start, end), mut sources) in matches {
        if start < next {
            continue;
        }
        sources.sort();
        sources.dedup();
        if edits.is_none() {
            let gap = &span.tokens[next..start];
            emit(gap, Bucket::New, substantive_count(gap), Vec::new());
        }
        let reused = &span.tokens[start..end];
        if matches!(reuse, Reuse::Relocation(_)) {
            sources.clear();
        }
        emit(reused, reuse_bucket, substantive_count(reused), sources);
        next = end;
    }
    let mut removed_points = 0.0;
    if let Some(edits) = edits {
        for edit in edits {
            if edit.added_tokens > 0 {
                emit(
                    &span.tokens[edit.destination.clone()],
                    if edit.replaced {
                        Bucket::High
                    } else {
                        Bucket::New
                    },
                    edit.added_tokens as f64,
                    Vec::new(),
                );
            }
            removed_points += edit.removed_tokens as f64 / weights.complexity.tokens_per_unit
                * weights.content.removed_content_weight
                * original.complexity_multiplier;
        }
    } else {
        let gap = &span.tokens[next..];
        emit(gap, Bucket::New, substantive_count(gap), Vec::new());
    }

    reclassify_new_points(
        summary,
        span,
        original.complexity_multiplier,
        &contributions,
        Some(ratio),
        weights,
    );
    let file = summary
        .result
        .per_file
        .entry(span.file_path.clone())
        .or_default();
    summary.result.removed_points += removed_points;
    file.removed_points += removed_points;
    let reused_lines = reused_lines.len() as u64;
    match reuse {
        Reuse::Copy => {
            summary.metadata.copied_lines += reused_lines;
            file.copied_lines += reused_lines;
        }
        Reuse::Relocation(_) => {
            summary.metadata.moved_lines += reused_lines;
            file.moved_lines += reused_lines;
        }
    }
    true
}

/// Replace one New span's contribution in the PR and file totals.
/// All reuse passes keep the original scorer's block-level attribution.
pub(in crate::weighted_loc) fn reclassify_new_points(
    summary: &mut WeightedLocSummary,
    span: &UnresolvedSpan,
    complexity_multiplier: f64,
    contributions: &BTreeMap<Bucket, (f64, u64)>,
    ratio: Option<&RawContentRatio>,
    weights: &EffortWeights,
) {
    let file = summary
        .result
        .per_file
        .entry(span.file_path.clone())
        .or_default();
    let points_for = |bucket, units| units * weights.buckets.weight(bucket) * complexity_multiplier;
    let replacement_points = contributions
        .iter()
        .map(|(&bucket, &(units, _))| points_for(bucket, units))
        .sum::<f64>();
    for categories in [&mut summary.result.by_category, &mut file.by_category] {
        let original_new = categories.entry(Bucket::New).or_default();
        original_new.points = (original_new.points - span.charged_points).max(0.0);
        original_new.unit_count = original_new.unit_count.saturating_sub(1);
        for (&bucket, &(units, count)) in contributions {
            let totals = categories.entry(bucket).or_default();
            totals.points += points_for(bucket, units);
            totals.unit_count += count;
        }
    }
    for total in [&mut summary.result.added_points, &mut file.added_points] {
        *total = (*total - span.charged_points).max(0.0) + replacement_points;
    }

    let Some(ratio) = ratio else { return };
    let delta = replacement_points - span.charged_points;
    for artifact in [&mut summary.result.by_artifact, &mut file.by_artifact] {
        artifact.comment += delta * ratio.comment_frac;
        artifact.doc += delta * ratio.doc_frac;
        artifact.production += delta * ratio.production_frac * weights.content.factor_production;
        artifact.test += delta * ratio.test_frac * weights.content.factor_test;
    }
    let Some(attribution) = ratio.copy_attribution else {
        return;
    };
    let adjust = |cell: &mut RawContentSplit, units: f64| {
        cell.comment = (cell.comment + units * ratio.comment_frac).max(0.0);
        cell.doc = (cell.doc + units * ratio.doc_frac).max(0.0);
        cell.production = (cell.production + units * ratio.production_frac).max(0.0);
        cell.test = (cell.test + units * ratio.test_frac).max(0.0);
    };
    let original_units = substantive_count(&span.tokens) / weights.complexity.tokens_per_unit;
    let raw_deltas = std::iter::once((Bucket::New, -original_units)).chain(
        contributions
            .iter()
            .map(|(&bucket, &(units, _))| (bucket, units)),
    );
    for (bucket, units) in raw_deltas {
        adjust(summary.result.raw_grid.entry(bucket).or_default(), units);
        adjust(file.raw_grid.entry(bucket).or_default(), units);
        adjust(
            summary
                .result
                .raw_grid_by_shape
                .entry(bucket)
                .or_default()
                .cell_mut(attribution.shape),
            units,
        );
        adjust(
            file.raw_grid_by_shape
                .entry(bucket)
                .or_default()
                .cell_mut(attribution.shape),
            units,
        );
        for grid in [
            &mut summary.result.neutral_content_grid,
            &mut file.neutral_content_grid,
        ] {
            let neutral = grid.entry(bucket).or_default();
            neutral.comment = (neutral.comment + units * attribution.neutral.comment).max(0.0);
            neutral.doc = (neutral.doc + units * attribution.neutral.doc).max(0.0);
            neutral.code = (neutral.code + units * attribution.neutral.code).max(0.0);
        }
    }
}
