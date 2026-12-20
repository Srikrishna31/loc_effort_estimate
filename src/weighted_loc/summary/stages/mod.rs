//! Stage functions for [`super::score_pr_diff`]'s pipeline (Steps A-D2
//! in the parent module's doc comment), plus the shared
//! [`ScoringAccumulator`]/[`PreparedBlocks`] state they thread through.
//! Split by stage group across this file, [`edits`] and [`content`] to
//! stay under the repo's ~1000-line-per-file budget; see the parent
//! module doc for the full pipeline/design rationale this just
//! implements. Pure refactor of the pre-split `score_pr_diff` body --
//! no behavior change.

use std::collections::{HashMap, HashSet};

pub(super) use super::super::{
    ArtifactCategory, ArtifactTotals, BaselineScope, Bucket, ByShapeRawSplit, CategoryTotals,
    ChangeEvidence, CompiledTagPatterns, ComplexityShape, ComplexityStyleTable, DiffAnalysisInput,
    EffortWeights, ExcludedCounts, FileBaseline, FileScoringTotals, Lang, LeftoverSpan,
    MoveConfidence, MovePairing, NeutralContentSplit, PureRenameFile, RawContentRatio,
    RawContentSplit, RawCounts, ReplaceBlock, ScoredFileBlock, SpanOrigin, SpanOutcome, Token,
    TokenKind, TraceabilityAction, UnresolvedSpan, classify_span, collect_leftover_spans,
    content_factor, detect_moves, diff_tag_occurrences, lang_for_path, parse_replace_blocks,
    resolve_relocated, score_block, score_complexity, tokenize,
};
pub(super) use crate::comments::{CommentStyle, CommentStyleTable};
pub(super) use crate::filters::ExcludeMatcher;

mod content;
mod edits;
mod extractions;

pub(super) use content::{
    score_content_type_and_traceability, score_pure_renames, score_renamed_with_edits,
};
pub(super) use edits::{score_mixed_blocks, score_pure_block_spans};

/// Phase 3's parsed/filtered diff blocks -- every file this PR's diff
/// touches, plus the parser's own generated/vendored exclusion tally.
pub(super) struct ParsedInput {
    pub(super) files: Vec<FileBaseline>,
    pub(super) pure_renames: Vec<PureRenameFile>,
    pub(super) scored_blocks: Vec<ReplaceBlock>,
    pub(super) excluded_counts: ExcludedCounts,
}

/// Phase 4's per-block Stage 1 score, attached to each of
/// [`ParsedInput::scored_blocks`] by file path.
pub(super) struct Stage1Blocks {
    pub(super) scored_file_blocks: Vec<ScoredFileBlock>,
}

/// Phase 5's leftover (pure insert-only/delete-only) spans and their
/// Stage 2 move-detection outcomes.
pub(super) struct Stage2Spans {
    pub(super) spans: Vec<LeftoverSpan>,
    pub(super) outcomes: Vec<SpanOutcome>,
}

/// Everything [`prepare_scored_blocks`] produces for the rest of the
/// pipeline to consume -- Phase 3's parsed/filtered blocks plus Phase
/// 4's per-block Stage 1 score and Phase 5's leftover-span move
/// outcomes.
pub(super) struct PreparedBlocks {
    pub(super) parsed: ParsedInput,
    pub(super) stage1: Stage1Blocks,
    pub(super) stage2: Stage2Spans,
    pub(super) relocations: Vec<crate::weighted_loc::relocation::Relocation>,
    pub(super) extraction_touched_lines: HashMap<String, u64>,
    pub(super) justifications: HashMap<String, [u64; 2]>,
}

/// Parse, filter and Stage-1/Stage-2-score one PR's whole diff -- every
/// step of the pipeline before Step A.
pub(super) fn prepare_scored_blocks(
    input: &DiffAnalysisInput,
    comment_styles: &CommentStyleTable,
    exclude_matcher: &ExcludeMatcher,
    weights: &EffortWeights,
) -> PreparedBlocks {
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

    let mut scored_blocks: Vec<ReplaceBlock> = parsed
        .blocks
        .into_iter()
        .filter(|b| !exclude_matcher.is_excluded(&b.file_path))
        .collect();

    let separated =
        super::justifications::separate(&input.diff_text, &input.original_snapshots, &mut scored_blocks);
    let relocations = crate::weighted_loc::relocation::prepare(
        &mut scored_blocks,
        &separated.original_blocks,
        &files,
        &input.original_snapshots,
        &input.dest_commit_hash,
    );
    // Keep verified pairs out of the heuristic matcher. Price the stub
    // and destination as additions first, then apply their single verified
    // relocation correction to the destination.
    scored_blocks.sort_by_key(|block| {
        relocations
            .iter()
            .any(|pair| pair.involves(&block.file_path))
    });
    let ordinary_blocks = scored_blocks.partition_point(|block| {
        !relocations
            .iter()
            .any(|pair| pair.involves(&block.file_path))
    });
    let relocation_blocks = scored_blocks.split_off(ordinary_blocks);
    let new_paths = files
        .iter()
        .filter(|f| f.is_new)
        .map(|f| f.path.as_str())
        .collect();
    let renamed_paths = files
        .iter()
        .filter(|f| f.old_path.as_deref().is_some_and(|old| old != f.path))
        .map(|f| f.path.as_str())
        .collect();
    let carved = extractions::carve(&mut scored_blocks, &new_paths, &renamed_paths, weights);
    let ordinary_blocks = scored_blocks.len();
    scored_blocks.extend(relocation_blocks);
    let first_extraction = scored_blocks.len();
    scored_blocks.extend(carved.paired_blocks);
    let scored_file_blocks: Vec<ScoredFileBlock> = scored_blocks
        .iter()
        .map(|block| {
            let lang = lang_for_path(&block.file_path);
            let mut scored = score_block(block, lang, weights);
            if relocations
                .iter()
                .any(|pair| pair.is_stub(&block.file_path))
            {
                // A forwarding directive is real work in a newly written
                // stub, even though ordinary pure-addition sizing leaves
                // C preprocessor tokens out of heuristic move matching.
                for token in &mut scored.new_tokens {
                    if token.kind == TokenKind::Structural && token.significant {
                        token.kind = TokenKind::Punctuation;
                    }
                }
            }
            ScoredFileBlock {
                file_path: block.file_path.clone(),
                scored,
            }
        })
        .collect();

    let spans = collect_leftover_spans(&scored_file_blocks);
    let ordinary_spans = spans.partition_point(|span| span.block_id < ordinary_blocks);
    let mut outcomes = detect_moves(&spans[..ordinary_spans], weights);
    outcomes.resize(spans.len(), SpanOutcome::Unmatched);
    let first_extraction = spans.partition_point(|span| span.block_id < first_extraction);
    for (pair, spans) in spans[first_extraction..].chunks_exact(2).enumerate() {
        let a = first_extraction + 2 * pair;
        let reused_size_units = spans[1]
            .tokens
            .iter()
            .filter(|t| crate::weighted_loc::move_detect::is_substantive(t))
            .count() as f64
            / weights.complexity.tokens_per_unit;
        for (index, other_index) in [(a, a + 1), (a + 1, a)] {
            outcomes[index] = SpanOutcome::Matched {
                other_index,
                confidence: MoveConfidence::Exact,
                edit_fraction: 0.0,
                reused_size_units,
                residual: None,
            };
        }
    }

    PreparedBlocks {
        parsed: ParsedInput {
            files,
            pure_renames,
            scored_blocks,
            excluded_counts,
        },
        stage1: Stage1Blocks { scored_file_blocks },
        stage2: Stage2Spans { spans, outcomes },
        relocations,
        extraction_touched_lines: carved.touched_lines,
        justifications: separated.totals,
    }
}

/// Mixed blocks' pairing to a leftover span Stage 2 matched is
/// informational only (see the parent module doc) -- collected up
/// front so Step A can attach it to the mixed block's own evidence row.
pub(super) fn build_mixed_block_pairing(
    spans: &[LeftoverSpan],
    outcomes: &[SpanOutcome],
    scored_file_blocks: &[ScoredFileBlock],
) -> HashMap<usize, MovePairing> {
    let mut mixed_block_pairing: HashMap<usize, MovePairing> = HashMap::new();
    for (i, outcome) in outcomes.iter().enumerate() {
        if let SpanOutcome::Matched {
            other_index,
            confidence,
            ..
        } = outcome
        {
            let block_id = spans[i].block_id;
            if scored_file_blocks[block_id]
                .scored
                .unit
                .score
                .category
                .is_some()
            {
                mixed_block_pairing
                    .entry(block_id)
                    .or_insert_with(|| MovePairing {
                        other_path: spans[*other_index].file_path.clone(),
                        confidence: *confidence,
                        other_repo: None,
                        other_pr_id: None,
                    });
            }
        }
    }
    mixed_block_pairing
}

/// Added/removed points, the by-category rollup and per-block evidence
/// -- the final scoring tally Steps A/B/D/D2 fold into, later
/// destructured straight into `ScoringResult`/`ScoringProvenance`.
#[derive(Default)]
pub(super) struct ScoreTotals {
    pub(super) by_category: HashMap<Bucket, CategoryTotals>,
    pub(super) evidence: Vec<ChangeEvidence>,
    pub(super) added_points: f64,
    pub(super) removed_points: f64,
    pub(super) block_added_points: HashMap<usize, f64>,
    /// Raw (pre-weight) size units behind each `block_added_points`
    /// contribution, keyed by `(block_id, bucket)` rather than just
    /// `block_id` -- a block can route points from more than one bucket
    /// (e.g. Step B's matched-span-plus-residual arm), so this can't
    /// collapse to the same one-f64-per-block shape `block_added_points`
    /// uses. Step C (`content.rs`) reads this alongside `evidence` to
    /// fill `ArtifactAccumulator::raw_grid` without re-deriving size
    /// units from scratch. Steps D/D2 (whole-file Move scoring) never go
    /// through `block_added_points` either, so they bypass this map too
    /// and update `raw_grid` directly -- see their own call sites.
    pub(super) block_bucket_raw_units: HashMap<(usize, Bucket), f64>,
    /// Stage 3's `ComplexityShape` for each `block_bucket_raw_units`
    /// contribution's block, keyed by `block_id` alone (not also
    /// `Bucket`, unlike that map): a given block resolves to exactly one
    /// shape regardless of how many buckets its raw units route to (the
    /// Step B matched-span-plus-residual arm's Move and residual entries
    /// share the one `complexity` value already computed for that
    /// span-pair). Step C reads this to route each `block_bucket_raw_units`
    /// contribution into `ArtifactAccumulator::raw_grid_by_shape`'s
    /// matching shape cell. Steps D/D2 bypass this map the same way they
    /// bypass `block_bucket_raw_units` itself -- they already have their
    /// own local `complexity.shape` in scope and update
    /// `raw_grid_by_shape` directly.
    pub(super) block_shape: HashMap<usize, ComplexityShape>,
    /// Step B's never-matched/too-small/matching-limited spans, plus any
    /// pure span matched only to a mixed block's leftover -- see
    /// `UnresolvedSpan`'s own doc comment. Folded straight into
    /// `ScoringMetadata.unresolved_spans`.
    pub(super) unresolved_spans: Vec<UnresolvedSpan>,
}

/// Content-type/traceability rollup Steps C/D/D2 accumulate into --
/// kept separate from [`ScoreTotals`] since several call sites in
/// [`content`] already thread `&mut acc.artifact.by_artifact` alone
/// rather than the whole accumulator.
#[derive(Default)]
pub(super) struct ArtifactAccumulator {
    pub(super) by_artifact: ArtifactTotals,
    /// The bucket x content-type joint breakdown -- see
    /// `RawContentSplit`'s own doc. Populated alongside `by_artifact` at
    /// every one of `by_artifact`'s own update sites (Steps C/D/D2), from
    /// the matching `size_units` rather than the already-bucket-weighted
    /// points `by_artifact` itself is split from.
    pub(super) raw_grid: HashMap<Bucket, RawContentSplit>,
    /// `raw_grid`'s own cells, further split by `ComplexityShape` -- see
    /// `ByShapeRawSplit`'s own doc. Populated at the same update sites as
    /// `raw_grid` (Steps C/D/D2), from `ScoreTotals::block_shape` (Step C)
    /// or each step's own local `complexity.shape` (Steps D/D2).
    pub(super) raw_grid_by_shape: HashMap<Bucket, ByShapeRawSplit>,
    /// Pre-`factor_comment`/`factor_doc` content-type split, pooled per
    /// bucket -- see `NeutralContentSplit`'s own doc. Populated at the
    /// same update sites as `raw_grid`.
    pub(super) neutral_content_grid: HashMap<Bucket, NeutralContentSplit>,
    /// One entry per Step-C-scored block whose `new_text` was non-empty
    /// -- see `RawContentRatio`'s own doc for why this is retained
    /// separately from `raw_grid` itself.
    pub(super) block_content_ratios: Vec<RawContentRatio>,
}

/// Move/diagnostic counters that never feed `ScoringResult` directly --
/// folded into `ScoringMetadata`/`excluded_counts` instead.
#[derive(Default)]
pub(super) struct MoveAndDiagAccumulator {
    pub(super) matching_limited: u64,
    pub(super) moved_lines: u64,
    pub(super) pr_touched_lines: u64,
}

/// Per-PR scoring accumulator threaded through Steps A-D2 -- bundles
/// what used to be half a dozen separately-threaded `&mut` locals in
/// the pre-split `score_pr_diff` so each stage function takes one
/// handle instead of one parameter per field.
#[derive(Default)]
pub(super) struct ScoringAccumulator {
    pub(super) totals: ScoreTotals,
    pub(super) artifact: ArtifactAccumulator,
    pub(super) diag: MoveAndDiagAccumulator,
    /// File-keyed mirror of `totals`/`artifact`/`diag`'s PR-wide totals
    /// -- see `FileScoringTotals`'s own doc. Credited at every call site
    /// that already folds into one of those three fields, via the
    /// `credit_file_*` helpers below, so it is cross-cutting rather than
    /// nested under any one of them.
    pub(super) per_file: HashMap<String, FileScoringTotals>,
}

/// Credit `path`'s added-points/category entry the same `points`/
/// `bucket` a call site just folded into `acc.totals.added_points`/
/// `acc.totals.by_category` -- Steps A/B (new/mixed/residual content).
pub(super) fn credit_file_added_points(
    per_file: &mut HashMap<String, FileScoringTotals>,
    path: &str,
    bucket: Bucket,
    points: f64,
) {
    let file = per_file.entry(path.to_string()).or_default();
    file.added_points += points;
    let totals = file.by_category.entry(bucket).or_default();
    totals.points += points;
    totals.unit_count += 1;
}

/// Credit `path`'s removed-points entry the same `points` a call site
/// just folded into `acc.totals.removed_points` -- Step B's
/// independently-removed (`SpanOrigin::Old`) spans only; unlike
/// `credit_file_added_points`, there is no matching bucket (see
/// `ScoringResult::removed_points`'s own doc: no `Bucket::Removed`).
pub(super) fn credit_file_removed_points(
    per_file: &mut HashMap<String, FileScoringTotals>,
    path: &str,
    points: f64,
) {
    per_file.entry(path.to_string()).or_default().removed_points += points;
}

/// Substantive (non-`Structural`) token count -- mirrors
/// `move_detect.rs`'s own `is_substantive` filter, so a never-matched
/// span's size stays on the same substantive-token basis Stage 2 uses
/// for a matched span's `reused_size_units`/residual sizing. Shared by
/// [`edits`] (Step B's unmatched spans) and [`content`] (Steps D/D2's
/// whole-file/untouched-text renames).
pub(super) fn substantive_count(tokens: &[Token]) -> f64 {
    tokens
        .iter()
        .filter(|t| t.kind != TokenKind::Structural)
        .count() as f64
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
pub(super) fn fold_baseline_counts(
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
