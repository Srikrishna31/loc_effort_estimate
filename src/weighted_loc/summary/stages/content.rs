//! Step C (content-type/traceability scoring), Step D (pure, no-hunk
//! renames) and Step D2 (renamed-with-edits files' untouched majority)
//! of [`super::super::score_pr_diff`]'s pipeline -- see the grandparent
//! module doc for the full design rationale.

use std::collections::{HashMap, HashSet};

use super::{
    ArtifactCategory, ArtifactTotals, Bucket, ChangeEvidence, CommentStyle, CommentStyleTable,
    CompiledTagPatterns, ComplexityStyleTable, DiffAnalysisInput, EffortWeights, ExcludeMatcher,
    FileBaseline, Lang, MoveConfidence, MovePairing, PureRenameFile, ReplaceBlock,
    ScoringAccumulator, TraceabilityAction, classify_span, content_factor, diff_tag_occurrences,
    lang_for_path, resolve_relocated, score_complexity, substantive_count, tokenize,
};

/// Step C: content-type (by_artifact) and traceability, over the same
/// blocks. Traceability is still an independent add-on
/// (`by_artifact.traceability`, folded into neither `added_points` nor
/// the four content-type totals). Production/Test/Comment/Doc are
/// *not* independent, though: each block routes its own share of
/// `block_added_points` (Steps A/B/D/D2's already-computed
/// bucket-weighted points) into these four totals, so they strictly
/// partition `added_points` -- see `score_content_factors`'s doc
/// comment and the grandparent module doc's "Content-factor line
/// scoring" and "Traceability/comment double-charge" notes.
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
                match occ.action {
                    TraceabilityAction::Added | TraceabilityAction::Updated => {
                        new_excluded_lines.insert(occ.line);
                        acc.artifact.by_artifact.traceability +=
                            weights.traceability.traceability_weight;
                    }
                    TraceabilityAction::Removed => {
                        old_excluded_lines.insert(occ.line);
                        acc.artifact.by_artifact.traceability +=
                            weights.traceability.traceability_weight;
                    }
                    TraceabilityAction::Relocated => {
                        new_excluded_lines.insert(occ.line);
                        acc.artifact.by_artifact.traceability += weights.buckets.bucket_move;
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

        if !block.new_text.is_empty() {
            score_content_factors(
                &block.new_text,
                lang,
                &style,
                is_test,
                weights,
                &new_excluded_lines,
                block_points,
                &mut acc.artifact.by_artifact,
            );
            acc.diag.pr_touched_lines += block.new_text.lines().count() as u64;
        } else if !block.old_text.is_empty() {
            score_content_factors(
                &block.old_text,
                lang,
                &style,
                is_test,
                weights,
                &old_excluded_lines,
                block_points,
                &mut acc.artifact.by_artifact,
            );
            acc.diag.pr_touched_lines += block.old_text.lines().count() as u64;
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
        let move_points = size_units * weights.buckets.bucket_move * complexity.multiplier;
        acc.totals.added_points += move_points;
        {
            let totals = acc.totals.by_category.entry(Bucket::Move).or_default();
            totals.points += move_points;
            totals.unit_count += 1;
        }
        let rename_lines = text.lines().count() as u64;
        acc.diag.moved_lines += rename_lines;
        acc.diag.pr_touched_lines += rename_lines;
        acc.totals.evidence.push(ChangeEvidence {
            path: rename.new_path.clone(),
            line_range: (1, text.lines().count() as u64),
            bucket: Bucket::Move,
            size_units,
            edit_fraction: Some(0.0),
            complexity_multiplier: complexity.multiplier,
            move_pairing: Some(MovePairing {
                other_path: rename.old_path.clone(),
                confidence: MoveConfidence::Exact,
                other_repo: None,
                other_pr_id: None,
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
            &mut acc.artifact.by_artifact,
        );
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
        let move_points = size_units * weights.buckets.bucket_move * complexity.multiplier;
        acc.totals.added_points += move_points;
        {
            let totals = acc.totals.by_category.entry(Bucket::Move).or_default();
            totals.points += move_points;
            totals.unit_count += 1;
        }
        let untouched_lines = untouched_text.lines().count() as u64;
        acc.diag.moved_lines += untouched_lines;
        acc.diag.pr_touched_lines += untouched_lines;
        acc.totals.evidence.push(ChangeEvidence {
            path: file.path.clone(),
            line_range: (1, old_lines.len() as u64),
            bucket: Bucket::Move,
            size_units,
            edit_fraction: Some(0.0),
            complexity_multiplier: complexity.multiplier,
            move_pairing: Some(MovePairing {
                other_path: old_path.to_string(),
                confidence: MoveConfidence::Exact,
                other_repo: None,
                other_pr_id: None,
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
            &mut acc.artifact.by_artifact,
        );
    }
}

/// Classify every line of `text` (one side of a block -- see the
/// grandparent module doc's "Content-factor line scoring" note) and
/// split `block_points` (that block's *already-computed*
/// bucket-weighted Added Points, from `block_added_points` -- see the
/// grandparent module doc's "Resolved direction" in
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
// Params are the line text/lang/style, the test-path and already-
// excluded-lines inputs, and the weights/output-accumulator pair this
// partition is computed over -- each one independently necessary, not
// accidental bloat.
#[allow(clippy::too_many_arguments)]
fn score_content_factors(
    text: &str,
    lang: Lang,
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

fn empty_comment_style() -> CommentStyle {
    CommentStyle {
        line_prefixes: Vec::new(),
        block_start: None,
        block_end: None,
    }
}
