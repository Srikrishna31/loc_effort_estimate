use super::{
    BTreeMap, BTreeSet, Bucket, ChangeEvidence, EffortWeights, RawContentRatio, RawContentSplit,
    Token, UnresolvedSpan, VerifiedRanges, WeightedLocSummary, is_substantive, lines,
    substantive_count,
};

pub(super) fn apply(
    summary: &mut WeightedLocSummary,
    span: &UnresolvedSpan,
    mut matches: VerifiedRanges,
    weights: &EffortWeights,
    ratio: &RawContentRatio,
) -> bool {
    let Some(attribution) = ratio.copy_attribution else {
        return false;
    };
    let Some(idx) = summary.provenance.evidence.iter().position(|e| {
        e.path == span.file_path && e.line_range == span.line_range && e.bucket == Bucket::New
    }) else {
        return false;
    };
    if let Some(exact) = matches.remove(&(0, span.tokens.len())) {
        matches = BTreeMap::from([((0, span.tokens.len()), exact)]);
    }

    let original = summary.provenance.evidence.remove(idx);
    let mut copied_lines = BTreeSet::new();
    let mut copied_units = 0.0;
    let mut next = 0;
    let mut counts = [0_u64; 2];
    let mut emit = |tokens: &[Token], bucket, copy_sources| {
        let size_units = substantive_count(tokens) / weights.complexity.tokens_per_unit;
        if size_units == 0.0 {
            return;
        }
        counts[usize::from(bucket == Bucket::Copy)] += 1;
        if bucket == Bucket::Copy {
            copied_units += size_units;
            copied_lines.extend(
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
        emit(&span.tokens[next..start], Bucket::New, Vec::new());
        emit(&span.tokens[start..end], Bucket::Copy, sources);
        next = end;
    }
    emit(&span.tokens[next..], Bucket::New, Vec::new());
    let effect = copied_units * original.complexity_multiplier;
    let removed = effect * weights.buckets.bucket_new;
    let replacement = effect * weights.buckets.bucket_copy;
    let delta = replacement - removed;
    let file = summary
        .result
        .per_file
        .entry(span.file_path.clone())
        .or_default();
    summary.result.added_points += delta;
    file.added_points += delta;
    for categories in [&mut summary.result.by_category, &mut file.by_category] {
        let new = categories.entry(Bucket::New).or_default();
        new.points = (new.points - removed).max(0.0);
        new.unit_count = new.unit_count.saturating_sub(1) + counts[0];
        let copy = categories.entry(Bucket::Copy).or_default();
        copy.points += replacement;
        copy.unit_count += counts[1];
    }
    let copied_lines = copied_lines.len() as u64;
    summary.metadata.copied_lines += copied_lines;
    file.copied_lines += copied_lines;

    // Keep the original scorer's block-level content mix for both shares.
    // Reclassification changes novelty, not shape or artifact attribution.
    let adjust = |cell: &mut RawContentSplit, units: f64| {
        cell.comment = (cell.comment + units * ratio.comment_frac).max(0.0);
        cell.doc = (cell.doc + units * ratio.doc_frac).max(0.0);
        cell.production = (cell.production + units * ratio.production_frac).max(0.0);
        cell.test = (cell.test + units * ratio.test_frac).max(0.0);
    };
    for (bucket, units) in [(Bucket::New, -copied_units), (Bucket::Copy, copied_units)] {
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
    for artifact in [&mut summary.result.by_artifact, &mut file.by_artifact] {
        artifact.comment += delta * ratio.comment_frac;
        artifact.doc += delta * ratio.doc_frac;
        artifact.production += delta * ratio.production_frac * weights.content.factor_production;
        artifact.test += delta * ratio.test_frac * weights.content.factor_test;
    }
    true
}
