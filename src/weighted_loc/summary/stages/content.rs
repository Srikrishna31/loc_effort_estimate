//! Step C (content-type/traceability scoring), Step D (pure, no-hunk
//! renames) and Step D2 (renamed-with-edits files' untouched majority)
//! of [`super::super::score_pr_diff`]'s pipeline -- see the grandparent
//! module doc for the full design rationale.

use std::collections::{HashMap, HashSet};

use super::{
    ArtifactCategory, ArtifactTotals, Bucket, ByShapeRawSplit, ChangeEvidence, CommentStyle,
    CommentStyleTable, CompiledTagPatterns, ComplexityShape, ComplexityStyleTable,
    DiffAnalysisInput, EffortWeights, ExcludeMatcher, FileBaseline, Lang, MoveConfidence,
    MovePairing, NeutralContentSplit, PureRenameFile, RawContentRatio, RawContentSplit,
    ReplaceBlock, ScoringAccumulator, TraceabilityAction, classify_span, content_factor,
    credit_file_added_points, diff_tag_occurrences, lang_for_path, resolve_relocated,
    score_complexity, substantive_count, tokenize,
};

/// Step C: content-type (by_artifact) and traceability, over the same
/// blocks. Traceability is still an independent add-on
/// (`by_artifact.traceability`, folded into neither `added_points` nor
/// the four content-type totals). Production/Test/Comment/Doc are
/// *not* independent, though: each block routes its own share of
/// `block_added_points` (Steps A/B/D/D2's already-computed
/// bucket-weighted points) into these four totals -- Comment/Doc land
/// exactly (so Comment + Doc always stays an exact carve-out of that
/// share), but Production/Test are then further scaled by
/// `weights.content.factor_production`/`factor_test` (a live multiplier,
/// `1.0` by default), so the four totals only strictly partition
/// `added_points` at that default -- see `apply_content_split`'s own doc
/// and the grandparent module doc's "Content-factor line scoring" and
/// "Traceability/comment double-charge" notes.
// Params are the pipeline's shared read-only config tables/matchers
// plus the one mutable accumulator -- a struct wrapper would just
// relocate the count, not remove it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn score_content_type_and_traceability(
    scored_blocks: &[ReplaceBlock],
    comment_styles: &CommentStyleTable,
    tag_patterns: &CompiledTagPatterns,
    test_matcher: &ExcludeMatcher,
    weights: &EffortWeights,
    pure_move_new_to_old: &HashMap<usize, usize>,
    acc: &mut ScoringAccumulator,
) {
    let scan_traceability = !tag_patterns.is_empty();

    // Grouped once up front (not re-scanned per block) so each block
    // only pays for its own entries: a block usually routes to a single
    // bucket, but Step B's matched-span-plus-residual arm can route to
    // two (see `block_bucket_raw_units`'s own doc in `stages/mod.rs`).
    let mut raw_units_by_block: HashMap<usize, Vec<(Bucket, f64)>> = HashMap::new();
    for (&(block_id, bucket), &units) in &acc.totals.block_bucket_raw_units {
        raw_units_by_block
            .entry(block_id)
            .or_default()
            .push((bucket, units));
    }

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
            let occurrences = diff_tag_occurrences(
                &block.file_path,
                &block.old_text,
                &block.new_text,
                tag_patterns,
            );
            for occ in occurrences {
                let moved_with_unchanged_value = occ.action == TraceabilityAction::Added
                    && pure_move_new_to_old
                        .get(&block_id)
                        .is_some_and(|&old_block_id| {
                            let old_text = &scored_blocks[old_block_id].old_text;
                            occ.new_value
                                .as_deref()
                                .is_some_and(|v| old_text.contains(v))
                        });
                let occ = resolve_relocated(occ, moved_with_unchanged_value);
                let file = acc.per_file.entry(block.file_path.clone()).or_default();
                match occ.action {
                    TraceabilityAction::Added | TraceabilityAction::Updated => {
                        new_excluded_lines.insert(occ.line);
                        acc.artifact.by_artifact.traceability +=
                            weights.traceability.traceability_weight;
                        acc.artifact.by_artifact.traceability_added_removed_count += 1.0;
                        file.by_artifact.traceability += weights.traceability.traceability_weight;
                        file.by_artifact.traceability_added_removed_count += 1.0;
                    }
                    TraceabilityAction::Removed => {
                        old_excluded_lines.insert(occ.line);
                        acc.artifact.by_artifact.traceability +=
                            weights.traceability.traceability_weight;
                        acc.artifact.by_artifact.traceability_added_removed_count += 1.0;
                        file.by_artifact.traceability += weights.traceability.traceability_weight;
                        file.by_artifact.traceability_added_removed_count += 1.0;
                    }
                    TraceabilityAction::Relocated => {
                        new_excluded_lines.insert(occ.line);
                        acc.artifact.by_artifact.traceability += weights.buckets.bucket_move;
                        acc.artifact.by_artifact.traceability_relocated_count += 1.0;
                        file.by_artifact.traceability += weights.buckets.bucket_move;
                        file.by_artifact.traceability_relocated_count += 1.0;
                    }
                }
            }
        }

        // Routed from `acc.totals.block_added_points`, not re-derived --
        // see `score_content_factors`'s doc comment. A pure-deletion block
        // (empty `new_text`, scored into `acc.totals.removed_points` only,
        // never `acc.totals.block_added_points`) naturally resolves to
        // `0.0` here, so it contributes nothing to Production/Test/
        // Comment/Doc Pts either (Option A: Removed Points stays
        // unsplit).
        let block_points = acc
            .totals
            .block_added_points
            .get(&block_id)
            .copied()
            .unwrap_or(0.0);
        // Looked up regardless of `block_points`: a zero-weight bucket
        // (e.g. `bucket_formatting`'s default of `0.0`) still carries
        // non-zero raw size-units that `raw_grid` must capture, even
        // though the weighted `block_points` for that same block is
        // exactly `0.0` -- see `RawContentSplit`'s own doc.
        let raw_entries = raw_units_by_block.get(&block_id);

        // Looked up once, regardless of branch: Step B's matched-span-
        // plus-residual arm can route this block's raw units to two
        // buckets, but (per `ScoreTotals::block_shape`'s own doc) they
        // always share one shape. Defaults to `Plain` only in the
        // (should-never-happen) case of a block with raw entries but no
        // recorded shape, rather than panicking on a lookup miss.
        let shape = acc
            .totals
            .block_shape
            .get(&block_id)
            .copied()
            .unwrap_or(ComplexityShape::Plain);

        if !block.new_text.is_empty() {
            if block_points != 0.0 || raw_entries.is_some() {
                let ratio = content_ratio(&block.new_text, lang, &style, weights, &new_excluded_lines);
                apply_content_split(&ratio, is_test, block_points, weights, &mut acc.artifact.by_artifact);
                let file = acc.per_file.entry(block.file_path.clone()).or_default();
                apply_content_split(&ratio, is_test, block_points, weights, &mut file.by_artifact);
                if let Some(entries) = raw_entries {
                    for &(bucket, units) in entries {
                        apply_content_split_raw(
                            &ratio,
                            is_test,
                            units,
                            acc.artifact.raw_grid.entry(bucket).or_default(),
                        );
                        apply_content_split_raw_shape(
                            &ratio,
                            is_test,
                            units,
                            shape,
                            acc.artifact.raw_grid_by_shape.entry(bucket).or_default(),
                        );
                        apply_neutral_content_split(
                            &ratio,
                            units,
                            acc.artifact.neutral_content_grid.entry(bucket).or_default(),
                        );
                        let file = acc.per_file.entry(block.file_path.clone()).or_default();
                        apply_content_split_raw(
                            &ratio,
                            is_test,
                            units,
                            file.raw_grid.entry(bucket).or_default(),
                        );
                        apply_content_split_raw_shape(
                            &ratio,
                            is_test,
                            units,
                            shape,
                            file.raw_grid_by_shape.entry(bucket).or_default(),
                        );
                        apply_neutral_content_split(
                            &ratio,
                            units,
                            file.neutral_content_grid.entry(bucket).or_default(),
                        );
                    }
                }
                // Retained regardless of which bucket(s) this block's raw
                // units actually landed in -- a correction pass (today,
                // only copy-detect's `Bucket::New -> Bucket::Copy`) looks
                // this up by `(file_path, new_range)` without knowing in
                // advance which bucket it'll need. See `RawContentRatio`'s
                // own doc.
                let (comment_frac, doc_frac, code_frac) = ratio.split(1.0);
                let (production_frac, test_frac) = if is_test {
                    (0.0, code_frac)
                } else {
                    (code_frac, 0.0)
                };
                acc.artifact.block_content_ratios.push(RawContentRatio {
                    file_path: block.file_path.clone(),
                    new_range: (u64::from(block.new_range.0), u64::from(block.new_range.1)),
                    comment_frac,
                    doc_frac,
                    production_frac,
                    test_frac,
                    copy_attribution: {
                        let (comment, doc, code) = ratio.split_neutral(1.0);
                        Some(crate::weighted_loc::types::CopyAttribution {
                            shape,
                            neutral: NeutralContentSplit { comment, doc, code },
                        })
                    },
                });
            }
            acc.diag.pr_touched_lines += block.new_text.lines().count() as u64;
            acc.per_file
                .entry(block.file_path.clone())
                .or_default()
                .pr_touched_lines += block.new_text.lines().count() as u64;
        } else if !block.old_text.is_empty() {
            // Old-origin content never populates `block_added_points` or
            // `block_bucket_raw_units` (Option A, see
            // `score_unmatched_pure_span`'s doc) -- `block_points` is
            // always `0.0` and `raw_entries` is always `None` here, so
            // this branch is a no-op in practice. Kept symmetric with the
            // `new_text` branch above (and the `pr_touched_lines` tally
            // below) rather than special-cased away.
            if block_points != 0.0 || raw_entries.is_some() {
                let ratio = content_ratio(&block.old_text, lang, &style, weights, &old_excluded_lines);
                apply_content_split(&ratio, is_test, block_points, weights, &mut acc.artifact.by_artifact);
                let file = acc.per_file.entry(block.file_path.clone()).or_default();
                apply_content_split(&ratio, is_test, block_points, weights, &mut file.by_artifact);
                if let Some(entries) = raw_entries {
                    for &(bucket, units) in entries {
                        apply_content_split_raw(
                            &ratio,
                            is_test,
                            units,
                            acc.artifact.raw_grid.entry(bucket).or_default(),
                        );
                        apply_content_split_raw_shape(
                            &ratio,
                            is_test,
                            units,
                            shape,
                            acc.artifact.raw_grid_by_shape.entry(bucket).or_default(),
                        );
                        apply_neutral_content_split(
                            &ratio,
                            units,
                            acc.artifact.neutral_content_grid.entry(bucket).or_default(),
                        );
                        let file = acc.per_file.entry(block.file_path.clone()).or_default();
                        apply_content_split_raw(
                            &ratio,
                            is_test,
                            units,
                            file.raw_grid.entry(bucket).or_default(),
                        );
                        apply_content_split_raw_shape(
                            &ratio,
                            is_test,
                            units,
                            shape,
                            file.raw_grid_by_shape.entry(bucket).or_default(),
                        );
                        apply_neutral_content_split(
                            &ratio,
                            units,
                            file.neutral_content_grid.entry(bucket).or_default(),
                        );
                    }
                }
            }
            acc.diag.pr_touched_lines += block.old_text.lines().count() as u64;
            acc.per_file
                .entry(block.file_path.clone())
                .or_default()
                .pr_touched_lines += block.old_text.lines().count() as u64;
        }
    }
}

/// Step D: pure (no-hunk) renames -- a `git mv` with byte-identical
/// content never produces a `ReplaceBlock` (nothing for Git/
/// Bitbucket to show), so Steps A-C above never see these files at
/// all. The rename header alone already proves the move with
/// certainty (unlike Step B's heuristic token-overlap matching), so
/// each one scores directly as a single whole-file `Bucket::Move`
/// once its pre-PR snapshot is available -- skipped (not zero-filled)
/// when the snapshot is missing/failed, consistent with
/// `fold_baseline_counts`'s "unknown is distinct from zero" rule;
/// the caller's `files` list already folds that same file into
/// `baseline_scope`/`completeness` regardless.
// Params are the pipeline's shared read-only tables/matchers plus the
// one mutable accumulator -- a struct wrapper would just relocate the
// count, not remove it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn score_pure_renames(
    pure_renames: &[PureRenameFile],
    input: &DiffAnalysisInput,
    complexity_styles: &ComplexityStyleTable,
    comment_styles: &CommentStyleTable,
    test_matcher: &ExcludeMatcher,
    weights: &EffortWeights,
    acc: &mut ScoringAccumulator,
) {
    for rename in pure_renames {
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
        let size_units =
            substantive_count(&tokenize(text, lang)) / weights.complexity.tokens_per_unit;
        let weighted_units = size_units * crate::weighted_loc::types::VERIFIED_MOVE_SCALE;
        let move_points = weighted_units * weights.buckets.bucket_move * complexity.multiplier;
        acc.totals.added_points += move_points;
        {
            let totals = acc.totals.by_category.entry(Bucket::Move).or_default();
            totals.points += move_points;
            totals.unit_count += 1;
        }
        credit_file_added_points(&mut acc.per_file, &rename.new_path, Bucket::Move, move_points);
        let rename_lines = text.lines().count() as u64;
        acc.diag.moved_lines += rename_lines;
        acc.diag.pr_touched_lines += rename_lines;
        {
            let file = acc.per_file.entry(rename.new_path.clone()).or_default();
            file.moved_lines += rename_lines;
            file.pr_touched_lines += rename_lines;
        }
        acc.totals.evidence.push(ChangeEvidence {
            path: rename.new_path.clone(),
            line_range: (1, text.lines().count() as u64),
            bucket: Bucket::Move,
            size_units,
            edit_fraction: Some(0.0),
            complexity_multiplier: complexity.multiplier,
            move_pairing: Some(MovePairing {
                other_path: rename.old_path.clone(),
                confidence: MoveConfidence::VerifiedRelocation,
                other_repo: None,
                other_pr_id: None,
            }),
            copy_sources: Vec::new(),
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
        let ratio = content_ratio(text, lang, &style, weights, &HashSet::new());
        apply_content_split(
            &ratio,
            is_test,
            move_points,
            weights,
            &mut acc.artifact.by_artifact,
        );
        apply_content_split_raw(
            &ratio,
            is_test,
            weighted_units,
            acc.artifact.raw_grid.entry(Bucket::Move).or_default(),
        );
        apply_content_split_raw_shape(
            &ratio,
            is_test,
            weighted_units,
            complexity.shape,
            acc.artifact
                .raw_grid_by_shape
                .entry(Bucket::Move)
                .or_default(),
        );
        apply_neutral_content_split(
            &ratio,
            weighted_units,
            acc.artifact
                .neutral_content_grid
                .entry(Bucket::Move)
                .or_default(),
        );
        {
            let file = acc.per_file.entry(rename.new_path.clone()).or_default();
            apply_content_split(&ratio, is_test, move_points, weights, &mut file.by_artifact);
            apply_content_split_raw(
                &ratio,
                is_test,
                weighted_units,
                file.raw_grid.entry(Bucket::Move).or_default(),
            );
            apply_content_split_raw_shape(
                &ratio,
                is_test,
                weighted_units,
                complexity.shape,
                file.raw_grid_by_shape.entry(Bucket::Move).or_default(),
            );
            apply_neutral_content_split(
                &ratio,
                weighted_units,
                file.neutral_content_grid.entry(Bucket::Move).or_default(),
            );
        }
    }
}

/// Step D2: renamed files that *also* carry at least one hunk -- a
/// migration's typical shape (`git mv` plus a local touch-up, e.g. an
/// updated import path or package declaration, to match the new
/// location). `old_path != path` on a `FileBaseline` already proves
/// file identity with certainty, the same as Step D's rename header
/// -- so unlike Step B's heuristic token-overlap matching, there is
/// no ambiguity to resolve here. Without this step the portion of
/// the file no `ReplaceBlock` touched (often nearly the whole file)
/// is invisible to every move-aware figure, weighted and raw alike:
/// Step D's whole-file credit only fires for a *pure* (no-hunk)
/// rename, and Step B only pairs spans across two distinct files'
/// blocks, not a single file's old/new path pair.
// Params are the pipeline's shared read-only tables/matchers plus the
// one mutable accumulator -- a struct wrapper would just relocate the
// count, not remove it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn score_renamed_with_edits(
    scored_blocks: &[ReplaceBlock],
    files: &[FileBaseline],
    input: &DiffAnalysisInput,
    complexity_styles: &ComplexityStyleTable,
    comment_styles: &CommentStyleTable,
    test_matcher: &ExcludeMatcher,
    weights: &EffortWeights,
    acc: &mut ScoringAccumulator,
) {
    let mut blocks_by_file: HashMap<&str, Vec<&ReplaceBlock>> = HashMap::new();
    for block in scored_blocks {
        blocks_by_file
            .entry(block.file_path.as_str())
            .or_default()
            .push(block);
    }
    for file in files {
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
        let size_units = substantive_count(&tokenize(&untouched_text, lang))
            / weights.complexity.tokens_per_unit;
        let weighted_units = size_units * crate::weighted_loc::types::VERIFIED_MOVE_SCALE;
        let move_points = weighted_units * weights.buckets.bucket_move * complexity.multiplier;
        acc.totals.added_points += move_points;
        {
            let totals = acc.totals.by_category.entry(Bucket::Move).or_default();
            totals.points += move_points;
            totals.unit_count += 1;
        }
        credit_file_added_points(&mut acc.per_file, &file.path, Bucket::Move, move_points);
        let untouched_lines = untouched_text.lines().count() as u64;
        acc.diag.moved_lines += untouched_lines;
        acc.diag.pr_touched_lines += untouched_lines;
        {
            let file_totals = acc.per_file.entry(file.path.clone()).or_default();
            file_totals.moved_lines += untouched_lines;
            file_totals.pr_touched_lines += untouched_lines;
        }
        acc.totals.evidence.push(ChangeEvidence {
            path: file.path.clone(),
            line_range: (1, old_lines.len() as u64),
            bucket: Bucket::Move,
            size_units,
            edit_fraction: Some(0.0),
            complexity_multiplier: complexity.multiplier,
            move_pairing: Some(MovePairing {
                other_path: old_path.to_string(),
                confidence: MoveConfidence::VerifiedRelocation,
                other_repo: None,
                other_pr_id: None,
            }),
            copy_sources: Vec::new(),
        });

        // Content-type axis, same treatment as Step D's pure rename --
        // scored once over the untouched text; the edited hunk(s) are
        // already covered by Step C over the same file's blocks.
        let is_test = test_matcher.is_test_file(&file.path);
        let style = comment_styles
            .style_for_path(&file.path)
            .cloned()
            .unwrap_or_else(empty_comment_style);
        let ratio = content_ratio(&untouched_text, lang, &style, weights, &HashSet::new());
        apply_content_split(
            &ratio,
            is_test,
            move_points,
            weights,
            &mut acc.artifact.by_artifact,
        );
        apply_content_split_raw(
            &ratio,
            is_test,
            weighted_units,
            acc.artifact.raw_grid.entry(Bucket::Move).or_default(),
        );
        apply_content_split_raw_shape(
            &ratio,
            is_test,
            weighted_units,
            complexity.shape,
            acc.artifact
                .raw_grid_by_shape
                .entry(Bucket::Move)
                .or_default(),
        );
        apply_neutral_content_split(
            &ratio,
            weighted_units,
            acc.artifact
                .neutral_content_grid
                .entry(Bucket::Move)
                .or_default(),
        );
        {
            let file_totals = acc.per_file.entry(file.path.clone()).or_default();
            apply_content_split(&ratio, is_test, move_points, weights, &mut file_totals.by_artifact);
            apply_content_split_raw(
                &ratio,
                is_test,
                weighted_units,
                file_totals.raw_grid.entry(Bucket::Move).or_default(),
            );
            apply_content_split_raw_shape(
                &ratio,
                is_test,
                weighted_units,
                complexity.shape,
                file_totals.raw_grid_by_shape.entry(Bucket::Move).or_default(),
            );
            apply_neutral_content_split(
                &ratio,
                weighted_units,
                file_totals.neutral_content_grid.entry(Bucket::Move).or_default(),
            );
        }
    }
}

/// The per-line content-type split behind `apply_content_split`'s
/// partition, factored out so it can be computed *once* per block/file
/// and applied to more than one amount: the already-bucket-weighted
/// `block_points`/`move_points` (`ArtifactTotals`, unchanged behavior)
/// and, new in this struct's own addition, each bucket's raw
/// (pre-weight) size-units share of the same text (`RawContentSplit`,
/// `ScoringResult::raw_grid`). `is_test` is deliberately *not* part of
/// this ratio: `content_factor`'s Production/Test split shares one
/// `code_weighted` bucket identically regardless of it (see
/// `ContentRatio::split`'s doc), so it only matters at the final
/// production-vs-test routing step, not the ratio itself.
struct ContentRatio {
    comment_weighted: f64,
    doc_weighted: f64,
    total_weighted: f64,
    /// `comment_weighted`/`doc_weighted`'s unweighted (`factor_comment`/
    /// `factor_doc` pinned to `1.0`) counterparts -- `code_weighted`
    /// below needs no unweighted twin of its own since no factor is
    /// ever applied to it in the first place (see the loop in
    /// `content_ratio` below). Backs `split_neutral`, which
    /// `NeutralContentSplit`'s own doc explains the purpose of.
    comment_tokens: f64,
    doc_tokens: f64,
    /// Retained alongside `total_weighted` (rather than re-derived from
    /// it) purely so `split_neutral`'s denominator doesn't have to
    /// subtract `comment_weighted`/`doc_weighted` back out of it.
    code_weighted: f64,
}

/// Classify every line of `text` (one side of a block -- see the
/// grandparent module doc's "Content-factor line scoring" note).
/// `excluded_lines` (already scored under `by_artifact.traceability`
/// instead) is skipped only for Comment/Doc classification, so it can't
/// be double-charged there too -- its own share still lands in
/// Production/Test like ordinary code, via `code_weighted`, rather than
/// being dropped from the ratio entirely.
fn content_ratio(
    text: &str,
    lang: Lang,
    style: &CommentStyle,
    weights: &EffortWeights,
    excluded_lines: &HashSet<usize>,
) -> ContentRatio {
    let lines: Vec<&str> = text.lines().collect();
    // `entry`: `None` (run both comment-entry hypotheses, see
    // `classify_c_style_span`) when this block's lexical start state
    // genuinely isn't known (`ReplaceBlock::needs_context`); `Some(false)`
    // otherwise, matching `diff_blocks.rs`'s own default assumption at
    // every point it considers confident (file start, or a
    // hunk-contiguous continuation).
    let entry = None::<bool>;
    let classifications = classify_span(&lines, style, entry, lang, text);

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
    let mut comment_tokens = 0.0;
    let mut doc_tokens = 0.0;

    for (line_idx, classification) in classifications.iter().enumerate() {
        let line_tokens = tokens_by_line.get(&line_idx).copied().unwrap_or(0.0);
        if excluded_lines.contains(&line_idx) {
            code_weighted += line_tokens;
            continue;
        }
        // `is_test_path` fixed at `false`: the ratio is identical either
        // way (see `ContentRatio`'s own doc), and passing a real value
        // here would just be misleading about what actually varies.
        let (factor, category) = content_factor(classification.kind, false, weights);
        let Some(category) = category else { continue };
        match category {
            ArtifactCategory::Comment => {
                comment_weighted += factor * line_tokens;
                comment_tokens += line_tokens;
            }
            ArtifactCategory::Doc => {
                doc_weighted += factor * line_tokens;
                doc_tokens += line_tokens;
            }
            ArtifactCategory::Production | ArtifactCategory::Test => code_weighted += line_tokens,
        }
    }

    ContentRatio {
        comment_weighted,
        doc_weighted,
        total_weighted: comment_weighted + doc_weighted + code_weighted,
        comment_tokens,
        doc_tokens,
        code_weighted,
    }
}

impl ContentRatio {
    /// Split `amount` into (comment, doc, code) shares -- `code` is the
    /// remainder, not an independent product, so the three always sum
    /// back to `amount` exactly (mod float epsilon), the same guarantee
    /// this partition always made for `block_points`. When no
    /// line in this block carried any significant token at all (e.g. a
    /// blank-only change), there's nothing to split by -- `amount` falls
    /// through to `code` entirely rather than being silently dropped
    /// from every category.
    fn split(&self, amount: f64) -> (f64, f64, f64) {
        if self.total_weighted > 0.0 {
            let comment = amount * (self.comment_weighted / self.total_weighted);
            let doc = amount * (self.doc_weighted / self.total_weighted);
            let code = amount - comment - doc;
            (comment, doc, code)
        } else {
            (0.0, 0.0, amount)
        }
    }

    /// `split`'s pre-`factor_comment`/`factor_doc` counterpart -- same
    /// (comment, doc, code) partition of `amount`, but by each
    /// category's unweighted token share rather than its
    /// `factor_comment`/`factor_doc`-weighted one. Backs
    /// `NeutralContentSplit`; see its own doc.
    fn split_neutral(&self, amount: f64) -> (f64, f64, f64) {
        let total_tokens = self.comment_tokens + self.doc_tokens + self.code_weighted;
        if total_tokens > 0.0 {
            let comment = amount * (self.comment_tokens / total_tokens);
            let doc = amount * (self.doc_tokens / total_tokens);
            let code = amount - comment - doc;
            (comment, doc, code)
        } else {
            (0.0, 0.0, amount)
        }
    }
}

/// Split `block_points` (that block's *already-computed* bucket-weighted
/// Added Points, from `block_added_points` -- see the grandparent module
/// doc's "Resolved direction" in
/// `docs/ideation_production_test_from_added_points.md`) across
/// `by_artifact`'s four categories, using `ratio`. Comment Pts/Doc Pts are
/// `ratio`'s exact partition of `amount`, same as ever. Production Pts/
/// Test Pts are **not** anymore: `code_points` (the remainder after
/// Comment/Doc are carved out) is scaled by `weights.content
/// .factor_production`/`factor_test` -- a live, user-tunable multiplier
/// reinstated from its `ALGORITHM_VERSION` 4-8 dead-config state (see
/// `ContentFactors`'s own doc) -- *before* landing in `by_artifact`. At
/// the `1.0` default this is a no-op and `Production Pts + Test Pts +
/// Comment Pts + Doc Pts == block_points` still holds exactly, same as
/// before this change; away from `1.0` it deliberately does not anymore
/// -- the whole point of a multiplier over a partition. See
/// `ALGORITHM_VERSION`'s own bump note for the full rationale.
fn apply_content_split(
    ratio: &ContentRatio,
    is_test: bool,
    amount: f64,
    weights: &EffortWeights,
    by_artifact: &mut ArtifactTotals,
) {
    let (comment_points, doc_points, code_points) = ratio.split(amount);
    by_artifact.comment += comment_points;
    by_artifact.doc += doc_points;
    if is_test {
        by_artifact.test += code_points * weights.content.factor_test;
    } else {
        by_artifact.production += code_points * weights.content.factor_production;
    }
}

/// `apply_content_split`'s raw-grid analog: splits one bucket's raw
/// (pre-weight) size-units share of this same text across `cell`'s four
/// categories using the same `ratio`, so `RawContentSplit`'s per-bucket
/// cells partition the same way `ArtifactTotals` does, just pre-weight.
fn apply_content_split_raw(
    ratio: &ContentRatio,
    is_test: bool,
    amount: f64,
    cell: &mut RawContentSplit,
) {
    let (comment, doc, code) = ratio.split(amount);
    cell.comment += comment;
    cell.doc += doc;
    if is_test {
        cell.test += code;
    } else {
        cell.production += code;
    }
}

/// `apply_content_split_raw`'s shape-routed sibling: the same
/// `(bucket, units)` contribution `raw_grid` gets, routed instead into
/// `raw_grid_by_shape`'s matching bucket-then-shape cell -- see
/// `ByShapeRawSplit`'s own doc.
fn apply_content_split_raw_shape(
    ratio: &ContentRatio,
    is_test: bool,
    amount: f64,
    shape: ComplexityShape,
    cell: &mut ByShapeRawSplit,
) {
    apply_content_split_raw(ratio, is_test, amount, cell.cell_mut(shape));
}

/// `apply_content_split_raw`'s neutral (pre-`factor_comment`/
/// `factor_doc`) analog -- splits one bucket's raw size-units share of
/// this text into `NeutralContentSplit`'s three categories using
/// `ratio.split_neutral` instead of `ratio.split`. See
/// `NeutralContentSplit`'s own doc for why Production/Test aren't split
/// out here the way `RawContentSplit`'s four fields are.
fn apply_neutral_content_split(ratio: &ContentRatio, amount: f64, cell: &mut NeutralContentSplit) {
    let (comment, doc, code) = ratio.split_neutral(amount);
    cell.comment += comment;
    cell.doc += doc;
    cell.code += code;
}

fn empty_comment_style() -> CommentStyle {
    CommentStyle {
        line_prefixes: Vec::new(),
        block_start: None,
        block_end: None,
    }
}
