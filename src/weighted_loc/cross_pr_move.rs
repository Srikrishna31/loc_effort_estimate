//! Global, post-scan cross-PR move detection
//! (`CROSS_PR_MOVE_DETECTION_PLAN.md` step 3+): pairs one PR's
//! `UnresolvedSpan`s (Stage 2's own in-PR matcher already gave up on
//! these, or matched them only to a mixed block's leftover -- see
//! `move_detect.rs`'s `UnresolvedSpan` doc comment) against every
//! *other* scanned PR's unresolved spans, same-repo or cross-repo, so a
//! block of code deleted in one PR and re-added near-verbatim in
//! another scores once as a move instead of double-counting as New in
//! one PR and independently-removed in the other.
//!
//! Reuses `move_detect::detect_moves` verbatim -- the same exact-match/
//! fingerprint/budgeted-approximate/greedy-assignment machinery Stage 2
//! already runs in-PR -- rather than reimplementing matching:
//! `CrossPrSpan` (below) is this module's own `MatchSpan` implementer,
//! and `CrossPrMoveDetectParams`'s four matching knobs are folded into a
//! throwaway `EffortWeights` clone (`detect_cross_pr_moves`) purely so
//! `detect_moves`'s existing signature can be called unchanged; no other
//! field of that cloned `EffortWeights` is read by `detect_moves` beside
//! `.move_detect`/`.complexity.tokens_per_unit`/`.buckets.*`, all of
//! which stay the real run's own values.
//!
//! `cross_pr_move_max_days` has no hook inside `detect_moves` itself (it
//! has no notion of per-span metadata beyond tokens/origin), so it is
//! applied as a second pass over that function's output: any `Matched`
//! pair whose two PRs' `merged_on` timestamps are further apart than the
//! window (or where either side's timestamp failed to parse) is demoted
//! back to `Unmatched` here, never inside the generic matcher.
//!
//! Known simplification: `apply_cross_pr_corrections` adjusts
//! `ScoringResult::added_points`/`removed_points`/`by_category` (the
//! headline totals PR 19128's evidence showed double-counting) but
//! deliberately leaves `ScoringResult::by_artifact` (production/test/
//! comment/doc split) untouched. Re-deriving which artifact category a
//! span's points should move to/from would need the same file-path/
//! test-matcher/content-classification context Step C's
//! `score_content_factors` had available mid-scoring, which
//! `UnresolvedSpan` does not retain (only `charged_points`+`bucket`, by
//! design -- see that type's own doc comment). Left as a known,
//! documented gap rather than a fabricated rebalancing.
//!
//! Wired in from `main.rs` (step 5) as one extra pass between the
//! merged+closed scan (`scan_all_repos`) and `build_rows`, gated on
//! `--cross-pr-move-detect` so passing only `--weighted-loc` is
//! byte-identical to today's output.

use std::collections::HashMap;

use chrono::{DateTime, Utc};

use crate::dateutil::parse_bb_ts;
use crate::stats::PrDetail;

use super::move_detect::{MatchSpan, SpanOrigin, SpanOutcome, UnresolvedSpan, detect_moves};
use super::{
    Bucket, ChangeEvidence, CrossPrMoveDetectParams, EffortWeights, MoveDetectParams, MoveConfidence,
    MovePairing, Token, TokenKind,
};

/// Where one `CrossPrSpan` came from, so `apply_cross_pr_corrections` can
/// route a match back to the exact `PrDetail`/`WeightedLocSummary` it
/// must adjust, and so `sort_key()` can give two different PRs sharing a
/// `file_path` a deterministic tie-break.
#[derive(Debug, Clone)]
pub(crate) struct CrossPrSpanLocator {
    pub author_uuid: String,
    pub repo: String,
    /// Index into that (uuid, repo)'s `Vec<PrDetail>` -- cheaper to carry
    /// than cloning the whole `PrDetail`, and stable for the lifetime of
    /// one `collect_cross_pr_spans`/`apply_cross_pr_corrections` pair:
    /// both walk the same `pr_details` map without inserting/removing
    /// entries in between.
    pub pr_index: usize,
    /// Index into that PR's own `ScoringMetadata.unresolved_spans`.
    pub span_index: usize,
}

/// One `UnresolvedSpan`, plus enough identity for `detect_moves`'s
/// generic matcher to tell two different PRs' spans apart
/// (`MatchSpan::sort_key`) and for `apply_cross_pr_corrections` to find
/// its way back to the exact summary it must adjust.
#[derive(Debug, Clone)]
pub(crate) struct CrossPrSpan {
    pub locator: CrossPrSpanLocator,
    pub pr_id: u64,
    /// `PrDetail::merged_on`, parsed once here rather than per candidate
    /// pair inside `detect_cross_pr_moves`'s day-window filter. `None`
    /// if parsing failed -- `detect_cross_pr_moves` then treats this
    /// span as never satisfying the window (fails closed, not open).
    pub merged_on: Option<DateTime<Utc>>,
    pub span: UnresolvedSpan,
}

impl MatchSpan for CrossPrSpan {
    // `(repo, pr_id, span_index)`, not `UnresolvedSpan::file_path` alone:
    // two different repos (or two different PRs in the same repo)
    // routinely share a `file_path` (e.g. `src/main.rs`), unlike
    // `LeftoverSpan`'s `(file_path, block_id)` key where `file_path`
    // really does distinguish candidates within one PR's own diff.
    type SortKey = (String, u64, usize);

    fn origin(&self) -> SpanOrigin {
        self.span.origin
    }

    fn tokens(&self) -> &[Token] {
        &self.span.tokens
    }

    fn sort_key(&self) -> Self::SortKey {
        (
            self.locator.repo.clone(),
            self.pr_id,
            self.locator.span_index,
        )
    }
}

/// Collect every scanned PR's `UnresolvedSpan`s into one flat pool for
/// `detect_cross_pr_moves`, across every author and repo this run
/// scanned. No per-repo partitioning: a move is first-class whether it
/// crosses repos or just crosses PRs within the same repo
/// (`CROSS_PR_MOVE_DETECTION_PLAN.md`'s scope broadening), and code
/// moves are not scoped to one author either.
///
/// Called from `main.rs` only when `--cross-pr-move-detect` was passed
/// (step 5); the merged+closed `pr_details` map is the only one ever
/// passed in, since `--weighted-loc` itself never scores the open-PR
/// pass (see this module's own doc comment).
pub(crate) fn collect_cross_pr_spans(
    pr_details: &HashMap<String, HashMap<String, Vec<PrDetail>>>,
) -> Vec<CrossPrSpan> {
    let mut spans = Vec::new();
    for (author_uuid, by_repo) in pr_details {
        for (repo, prs) in by_repo {
            for (pr_index, pr) in prs.iter().enumerate() {
                let Some(summary) = &pr.weighted_loc else {
                    continue;
                };
                let merged_on = parse_bb_ts(&pr.merged_on).ok();
                for (span_index, span) in summary.metadata.unresolved_spans.iter().enumerate() {
                    spans.push(CrossPrSpan {
                        locator: CrossPrSpanLocator {
                            author_uuid: author_uuid.clone(),
                            repo: repo.clone(),
                            pr_index,
                            span_index,
                        },
                        pr_id: pr.id,
                        merged_on,
                        span: span.clone(),
                    });
                }
            }
        }
    }
    spans
}

/// Run the cross-PR matcher over every span `collect_cross_pr_spans`
/// pooled, reusing `detect_moves`'s exact-match/fingerprint/budgeted-
/// approximate/greedy-assignment machinery (see the module doc) with
/// `params`'s own thresholds in place of the in-PR `weights.move_detect`.
///
/// Applies `params.cross_pr_move_max_days` as a post-filter: a `Matched`
/// pair whose two sides' `merged_on` are further apart than the window
/// (or either side's timestamp is unknown) is demoted back to
/// `Unmatched` for *both* sides, since a match is only ever meaningful
/// as a pair. A negative `cross_pr_move_max_days` disables the window
/// entirely -- a deliberate escape hatch `CrossPrMoveDetectParams::validate`
/// does *not* reject (see that method's own doc comment), so this
/// function must keep handling it rather than assuming validation ruled
/// it out.
pub(crate) fn detect_cross_pr_moves(
    spans: &[CrossPrSpan],
    params: &CrossPrMoveDetectParams,
    weights: &EffortWeights,
) -> Vec<SpanOutcome> {
    let effective_weights = EffortWeights {
        move_detect: MoveDetectParams {
            move_match_threshold: params.cross_pr_move_match_threshold,
            move_min_tokens: params.cross_pr_move_min_tokens,
            move_min_distinct_tokens: params.cross_pr_move_min_distinct_tokens,
            move_candidate_budget: params.cross_pr_move_candidate_budget,
        },
        ..weights.clone()
    };

    let mut outcomes = detect_moves(spans, &effective_weights);

    if params.cross_pr_move_max_days < 0 {
        return outcomes;
    }
    let max_days = chrono::Duration::days(params.cross_pr_move_max_days);

    for i in 0..outcomes.len() {
        let SpanOutcome::Matched { other_index, .. } = &outcomes[i] else {
            continue;
        };
        let j = *other_index;
        if j < i {
            // Already handled (and possibly demoted) from the other
            // side's own pass through this loop.
            continue;
        }
        let within_window = match (spans[i].merged_on, spans[j].merged_on) {
            (Some(a), Some(b)) => {
                let diff = if a >= b { a - b } else { b - a };
                diff <= max_days
            }
            _ => false,
        };
        if !within_window {
            outcomes[i] = SpanOutcome::Unmatched;
            outcomes[j] = SpanOutcome::Unmatched;
        }
    }

    outcomes
}

/// Substantive (non-`Structural`) token count, as `f64` -- duplicated
/// from `summary/stages/mod.rs`'s own `substantive_count` (that one is
/// `pub(super)` to `summary`, not reachable from this sibling module)
/// rather than plumbing a new cross-module export for one call site.
fn substantive_count(tokens: &[Token]) -> f64 {
    tokens
        .iter()
        .filter(|t| t.kind != TokenKind::Structural)
        .count() as f64
}

/// Physical line count a token span covers -- duplicated from
/// `summary/stages/edits.rs`'s own `span_line_count` for the same
/// module-boundary reason as `substantive_count` above.
fn span_line_count(tokens: &[Token]) -> u64 {
    tokens
        .iter()
        .map(|t| t.line_offset)
        .collect::<std::collections::HashSet<_>>()
        .len() as u64
}

fn pr_mut<'a>(
    pr_details: &'a mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    locator: &CrossPrSpanLocator,
) -> Option<&'a mut PrDetail> {
    pr_details
        .get_mut(&locator.author_uuid)?
        .get_mut(&locator.repo)?
        .get_mut(locator.pr_index)
}

/// Subtract a resolved `Old`-origin span's already-charged
/// `removed_points` from its PR -- mirrors `score_unmatched_pure_span`'s
/// `Old` branch exactly in reverse: that branch only ever touched
/// `removed_points` (no `by_category`, no `ChangeEvidence` row, per
/// `UnresolvedSpan::bucket`'s own doc comment), so there is nothing else
/// to undo here.
fn correct_old_side(pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>, old: &CrossPrSpan) {
    let Some(pr) = pr_mut(pr_details, &old.locator) else {
        return;
    };
    let Some(summary) = pr.weighted_loc.as_mut() else {
        return;
    };
    summary.result.removed_points = (summary.result.removed_points - old.span.charged_points).max(0.0);
    if let Some(file) = summary.result.per_file.get_mut(&old.span.file_path) {
        file.removed_points = (file.removed_points - old.span.charged_points).max(0.0);
    }
    // Keep locator indices stable for the copy pass, but don't report
    // an old-side charge that this correction has already reversed.
    if let Some(span) = summary.metadata.unresolved_spans.get_mut(old.locator.span_index) {
        span.charged_points = 0.0;
    }
}

/// Subtract a resolved `New`-origin span's already-charged `New`-bucket
/// points from its PR, then add the `Move`-bucket (+ approximate-match
/// residual) replacement -- mirrors `score_pure_block_spans`'s pure-move
/// branch in `summary/stages/edits.rs`, except the `complexity_multiplier`
/// that branch would normally recompute via `score_complexity` from the
/// pair's raw old/new text is instead back-derived algebraically from
/// `charged_points` (see the module doc's "known simplification" note
/// for why `by_artifact` is not similarly touched): since
/// `score_unmatched_pure_span`'s `New` branch computed
/// `charged_points = size_units * bucket_new * complexity_multiplier`,
/// and `size_units` is independently reproducible from `span.tokens`
/// (same formula, same global `weights`), `complexity_multiplier` falls
/// out exactly without needing the original block's raw source text at
/// all -- which `UnresolvedSpan` never retained in the first place.
#[allow(clippy::too_many_arguments)]
fn correct_new_side(
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    new: &CrossPrSpan,
    old: &CrossPrSpan,
    confidence: MoveConfidence,
    edit_fraction: f64,
    reused_size_units: f64,
    residual: Option<&super::ChangeUnit>,
    weights: &EffortWeights,
) {
    let Some(pr) = pr_mut(pr_details, &new.locator) else {
        return;
    };
    let Some(summary) = pr.weighted_loc.as_mut() else {
        return;
    };

    let charged = new.span.charged_points;
    let size_units = substantive_count(&new.span.tokens) / weights.complexity.tokens_per_unit;
    let denom = size_units * weights.buckets.bucket_new;
    let complexity_multiplier = if denom > 0.0 { charged / denom } else { 1.0 };

    summary.result.added_points = (summary.result.added_points - charged).max(0.0);
    {
        let totals = summary.result.by_category.entry(Bucket::New).or_default();
        totals.points = (totals.points - charged).max(0.0);
        totals.unit_count = totals.unit_count.saturating_sub(1);
    }
    if let Some(file) = summary.result.per_file.get_mut(&new.span.file_path) {
        file.added_points = (file.added_points - charged).max(0.0);
        let totals = file.by_category.entry(Bucket::New).or_default();
        totals.points = (totals.points - charged).max(0.0);
        totals.unit_count = totals.unit_count.saturating_sub(1);
    }
    if let Some(idx) = summary.provenance.evidence.iter().position(|e| {
        e.path == new.span.file_path && e.line_range == new.span.line_range && e.bucket == Bucket::New
    }) {
        summary.provenance.evidence.remove(idx);
    }

    let move_points = reused_size_units * weights.buckets.bucket_move * complexity_multiplier;
    summary.result.added_points += move_points;
    {
        let totals = summary.result.by_category.entry(Bucket::Move).or_default();
        totals.points += move_points;
        totals.unit_count += 1;
    }
    {
        let file = summary
            .result
            .per_file
            .entry(new.span.file_path.clone())
            .or_default();
        file.added_points += move_points;
        let totals = file.by_category.entry(Bucket::Move).or_default();
        totals.points += move_points;
        totals.unit_count += 1;
    }
    summary.provenance.evidence.push(ChangeEvidence {
        path: new.span.file_path.clone(),
        line_range: new.span.line_range,
        bucket: Bucket::Move,
        size_units: reused_size_units,
        edit_fraction: Some(edit_fraction),
        complexity_multiplier,
        move_pairing: Some(MovePairing {
            other_path: old.span.file_path.clone(),
            confidence,
            other_repo: Some(old.locator.repo.clone()),
            other_pr_id: Some(old.pr_id),
        }),
        copy_sources: Vec::new(),
    });

    let residual_units = residual.map_or(0.0, |r| r.score.size_units);
    let total_units = reused_size_units + residual_units;
    let span_lines = span_line_count(&new.span.tokens) as f64;
    let reused_lines = if total_units > 0.0 {
        span_lines * (reused_size_units / total_units)
    } else {
        span_lines
    };
    let reused_lines_rounded = reused_lines.round() as u64;
    summary.metadata.moved_lines += reused_lines_rounded;
    summary.metadata.moved_lines_cross_pr += reused_lines_rounded;

    if let Some(residual) = residual {
        let residual_bucket = residual.score.category.unwrap_or(Bucket::Low);
        let residual_points = residual.score.size_units
            * weights.buckets.weight(residual_bucket)
            * complexity_multiplier;
        summary.result.added_points += residual_points;
        {
            let totals = summary.result.by_category.entry(residual_bucket).or_default();
            totals.points += residual_points;
            totals.unit_count += 1;
        }
        summary.provenance.evidence.push(ChangeEvidence {
            path: new.span.file_path.clone(),
            line_range: new.span.line_range,
            bucket: residual_bucket,
            size_units: residual.score.size_units,
            edit_fraction: residual.score.edit_fraction,
            complexity_multiplier,
            move_pairing: Some(MovePairing {
                other_path: old.span.file_path.clone(),
                confidence,
                other_repo: Some(old.locator.repo.clone()),
                other_pr_id: Some(old.pr_id),
            }),
            copy_sources: Vec::new(),
        });
    }
}

/// Apply every cross-PR move `detect_cross_pr_moves` found, mutating the
/// matched PRs' already-built `WeightedLocSummary`s in place -- the
/// "adjust totals" approach the plan's sign-off chose, over e.g.
/// rescoring either PR from scratch.
pub(crate) fn apply_cross_pr_corrections(
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    spans: &[CrossPrSpan],
    outcomes: &[SpanOutcome],
    weights: &EffortWeights,
) {
    for (i, outcome) in outcomes.iter().enumerate() {
        let SpanOutcome::Matched {
            other_index,
            confidence,
            edit_fraction,
            reused_size_units,
            residual,
        } = outcome
        else {
            continue;
        };
        if spans[i].span.origin == SpanOrigin::Old {
            // Applied once, from the New-origin side below -- mirrors
            // `score_pure_block_spans`'s in-PR convention exactly.
            continue;
        }
        let new_span = &spans[i];
        let old_span = &spans[*other_index];

        correct_old_side(pr_details, old_span);
        correct_new_side(
            pr_details,
            new_span,
            old_span,
            *confidence,
            *edit_fraction,
            *reused_size_units,
            residual.as_ref(),
            weights,
        );
    }
}

/// `(author_uuid, repo, pr_index, span_index)` for every `New`-origin
/// span `detect_cross_pr_moves` matched -- `copy_detect.rs`'s
/// `run_copy_detect` (Step 7) consults this so a span already resolved
/// as a cross-PR move is never double-evaluated for copy-detection too
/// (plan's architecture sketch). `Old`-origin matches are never included:
/// a copy-detect span is always `New`-origin by construction
/// (`find_copy_candidates`'s own precondition), so an `Old`-origin
/// locator could never collide with one anyway. Returns an empty set
/// (not called at all, in practice) when `--cross-pr-move-detect` was
/// not passed, since `main.rs` only has `spans`/`outcomes` to pass in
/// when that pass actually ran.
pub(crate) fn resolved_new_span_locators(
    spans: &[CrossPrSpan],
    outcomes: &[SpanOutcome],
) -> std::collections::HashSet<(String, String, usize, usize)> {
    spans
        .iter()
        .zip(outcomes.iter())
        .filter(|(span, outcome)| {
            span.span.origin == SpanOrigin::New && matches!(outcome, SpanOutcome::Matched { .. })
        })
        .map(|(span, _)| {
            (
                span.locator.author_uuid.clone(),
                span.locator.repo.clone(),
                span.locator.pr_index,
                span.locator.span_index,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use crate::pr_state::PrState;
    use crate::weighted_loc::{
        BaselineScope, CategoryTotals, ComparisonIdentity, ComparisonMode, ExcludedCounts,
        InputCompleteness, RawCounts, ScoringMetadata, ScoringProvenance, ScoringResult,
        WeightedLocSummary,
    };

    fn tok(text: &str) -> Token {
        Token {
            text: text.to_string(),
            kind: TokenKind::Identifier,
            line_offset: 0,
            significant: true,
        }
    }

    fn tokens(words: &[&str]) -> Vec<Token> {
        words
            .iter()
            .enumerate()
            .map(|(i, w)| Token {
                line_offset: i,
                ..tok(w)
            })
            .collect()
    }

    fn bare_summary() -> WeightedLocSummary {
        WeightedLocSummary {
            result: ScoringResult::default(),
            provenance: ScoringProvenance {
                evidence: Vec::new(),
                diff_fingerprint: None,
                comparison: ComparisonIdentity {
                    source_commit_hash: "src".into(),
                    dest_commit_hash: "dst".into(),
                    mode: ComparisonMode::DirectDiff,
                },
                algorithm_version: 1,
                config_fingerprint: 0,
            },
            metadata: ScoringMetadata {
                raw_counts: RawCounts::default(),
                moved_lines: 0,
                moved_lines_cross_pr: 0,
                copied_lines: 0,
                pr_touched_lines: 0,
                baseline_scope: BaselineScope::default(),
                completeness: InputCompleteness::default(),
                excluded_counts: ExcludedCounts::default(),
                limitations: Vec::new(),
                unresolved_spans: Vec::new(),
                block_content_ratios: Vec::new(),
            },
        }
    }

    fn pr_with_unresolved_span(
        id: u64,
        merged_on: &str,
        origin: SpanOrigin,
        words: &[&str],
        charged_points: f64,
    ) -> PrDetail {
        let mut summary = bare_summary();
        let toks = tokens(words);
        let line_range = (1, toks.len() as u64);
        match origin {
            SpanOrigin::New => {
                summary.result.added_points = charged_points;
                summary
                    .result
                    .by_category
                    .insert(Bucket::New, CategoryTotals { points: charged_points, unit_count: 1 });
                summary.provenance.evidence.push(ChangeEvidence {
                    path: "src/widget.rs".into(),
                    line_range,
                    bucket: Bucket::New,
                    size_units: toks.len() as f64 / 10.0,
                    edit_fraction: None,
                    complexity_multiplier: 1.0,
                    move_pairing: None,
                    copy_sources: Vec::new(),
                });
            }
            SpanOrigin::Old => {
                summary.result.removed_points = charged_points;
            }
        }
        summary.metadata.unresolved_spans.push(UnresolvedSpan {
            file_path: "src/widget.rs".into(),
            line_range,
            origin,
            tokens: toks,
            charged_points,
            bucket: if origin == SpanOrigin::New {
                Some(Bucket::New)
            } else {
                None
            },
        });

        PrDetail {
            id,
            title: format!("PR {id}"),
            merged_on: merged_on.to_string(),
            created_on: merged_on.to_string(),
            state: PrState::Merged,
            dest_commit_hash: "dst".into(),
            source_commit_hash: "src".into(),
            url: format!("https://example.invalid/pr/{id}"),
            total: Default::default(),
            new: Default::default(),
            modified: Default::default(),
            test: Default::default(),
            production: Default::default(),
            files: Vec::new(),
            line_stats: None,
            weighted_loc: Some(summary),
        }
    }

    fn one_pr_map(repo: &str, pr: PrDetail) -> HashMap<String, HashMap<String, Vec<PrDetail>>> {
        let mut m = HashMap::new();
        m.insert(
            "author-1".to_string(),
            HashMap::from([(repo.to_string(), vec![pr])]),
        );
        m
    }

    #[test]
    fn collects_unresolved_spans_across_prs() {
        let old_pr = pr_with_unresolved_span(
            1,
            "2024-01-01T00:00:00+00:00",
            SpanOrigin::Old,
            &["fn", "foo", "(", ")", "{", "bar", "(", ")", ";", "}"],
            3.0,
        );
        let new_pr = pr_with_unresolved_span(
            2,
            "2024-02-01T00:00:00+00:00",
            SpanOrigin::New,
            &["fn", "foo", "(", ")", "{", "bar", "(", ")", ";", "}"],
            10.0,
        );
        let mut pr_details = one_pr_map("repo-a", old_pr);
        pr_details
            .get_mut("author-1")
            .unwrap()
            .get_mut("repo-a")
            .unwrap()
            .push(new_pr);

        let spans = collect_cross_pr_spans(&pr_details);
        assert_eq!(spans.len(), 2);
    }

    #[test]
    fn same_repo_cross_pr_exact_move_scores_once_and_corrects_both_sides() {
        let old_pr = pr_with_unresolved_span(
            1,
            "2024-01-01T00:00:00+00:00",
            SpanOrigin::Old,
            &["fn", "foo", "(", ")", "{", "bar", "(", ")", ";", "}"],
            3.0,
        );
        let new_pr = pr_with_unresolved_span(
            2,
            "2024-02-01T00:00:00+00:00",
            SpanOrigin::New,
            &["fn", "foo", "(", ")", "{", "bar", "(", ")", ";", "}"],
            10.0,
        );
        let mut pr_details = one_pr_map("repo-a", old_pr);
        pr_details
            .get_mut("author-1")
            .unwrap()
            .get_mut("repo-a")
            .unwrap()
            .push(new_pr);

        let spans = collect_cross_pr_spans(&pr_details);
        let weights = EffortWeights::default();
        let params = CrossPrMoveDetectParams::default();
        let outcomes = detect_cross_pr_moves(&spans, &params, &weights);
        assert!(matches!(
            outcomes.iter().find(|o| matches!(o, SpanOutcome::Matched { .. })),
            Some(SpanOutcome::Matched { confidence: MoveConfidence::Exact, .. })
        ));

        apply_cross_pr_corrections(&mut pr_details, &spans, &outcomes, &weights);

        let by_repo = &pr_details["author-1"]["repo-a"];
        let old_summary = by_repo.iter().find(|p| p.id == 1).unwrap().weighted_loc.as_ref().unwrap();
        let new_summary = by_repo.iter().find(|p| p.id == 2).unwrap().weighted_loc.as_ref().unwrap();

        assert_eq!(old_summary.result.removed_points, 0.0);
        assert_eq!(old_summary.metadata.unresolved_spans[0].charged_points, 0.0);
        assert_eq!(
            new_summary
                .result
                .by_category
                .get(&Bucket::New)
                .map(|t| t.unit_count)
                .unwrap_or(0),
            0
        );
        assert!(new_summary.result.by_category.contains_key(&Bucket::Move));
        assert!(
            new_summary
                .provenance
                .evidence
                .iter()
                .any(|e| e.bucket == Bucket::Move && e.move_pairing.is_some())
        );
        assert!(new_summary.metadata.moved_lines > 0);
        assert_eq!(
            new_summary.metadata.moved_lines_cross_pr,
            new_summary.metadata.moved_lines,
            "every moved line here came from the cross-PR pass, not Stage 2"
        );

        let pairing = new_summary
            .provenance
            .evidence
            .iter()
            .find(|e| e.bucket == Bucket::Move)
            .unwrap()
            .move_pairing
            .as_ref()
            .unwrap();
        assert_eq!(pairing.other_pr_id, Some(1));
        assert_eq!(
            pairing.other_repo.as_deref(),
            Some("repo-a"),
            "same-repo cross-PR match: other_repo must equal the matched PR's own repo"
        );
    }

    #[test]
    fn resolved_new_span_locators_contains_only_the_matched_new_side() {
        let old_pr = pr_with_unresolved_span(
            1,
            "2024-01-01T00:00:00+00:00",
            SpanOrigin::Old,
            &["fn", "foo", "(", ")", "{", "bar", "(", ")", ";", "}"],
            3.0,
        );
        let new_pr = pr_with_unresolved_span(
            2,
            "2024-02-01T00:00:00+00:00",
            SpanOrigin::New,
            &["fn", "foo", "(", ")", "{", "bar", "(", ")", ";", "}"],
            10.0,
        );
        let mut pr_details = one_pr_map("repo-a", old_pr);
        pr_details
            .get_mut("author-1")
            .unwrap()
            .get_mut("repo-a")
            .unwrap()
            .push(new_pr);

        let spans = collect_cross_pr_spans(&pr_details);
        let weights = EffortWeights::default();
        let params = CrossPrMoveDetectParams::default();
        let outcomes = detect_cross_pr_moves(&spans, &params, &weights);

        let resolved = resolved_new_span_locators(&spans, &outcomes);
        assert_eq!(resolved.len(), 1, "only the New-origin side belongs in the set: {resolved:?}");

        let new_locator = spans
            .iter()
            .find(|s| s.span.origin == SpanOrigin::New)
            .unwrap()
            .locator
            .clone();
        assert!(resolved.contains(&(
            new_locator.author_uuid.clone(),
            new_locator.repo.clone(),
            new_locator.pr_index,
            new_locator.span_index,
        )));
    }

    #[test]
    fn resolved_new_span_locators_is_empty_when_nothing_matched() {
        let lone_pr = pr_with_unresolved_span(
            1,
            "2024-01-01T00:00:00+00:00",
            SpanOrigin::New,
            &["alpha", "beta", "gamma"],
            5.0,
        );
        let pr_details = one_pr_map("repo-a", lone_pr);

        let spans = collect_cross_pr_spans(&pr_details);
        let weights = EffortWeights::default();
        let params = CrossPrMoveDetectParams::default();
        let outcomes = detect_cross_pr_moves(&spans, &params, &weights);

        assert!(resolved_new_span_locators(&spans, &outcomes).is_empty());
    }

    #[test]
    fn cross_repo_move_detected_too() {
        let old_pr = pr_with_unresolved_span(
            1,
            "2024-01-01T00:00:00+00:00",
            SpanOrigin::Old,
            &["fn", "foo", "(", ")", "{", "bar", "(", ")", ";", "}"],
            3.0,
        );
        let new_pr = pr_with_unresolved_span(
            2,
            "2024-02-01T00:00:00+00:00",
            SpanOrigin::New,
            &["fn", "foo", "(", ")", "{", "bar", "(", ")", ";", "}"],
            10.0,
        );
        let mut pr_details = one_pr_map("repo-a", old_pr);
        pr_details
            .entry("author-1".to_string())
            .or_default()
            .insert("repo-b".to_string(), vec![new_pr]);

        let spans = collect_cross_pr_spans(&pr_details);
        let weights = EffortWeights::default();
        let params = CrossPrMoveDetectParams::default();
        let outcomes = detect_cross_pr_moves(&spans, &params, &weights);
        apply_cross_pr_corrections(&mut pr_details, &spans, &outcomes, &weights);

        let new_summary = pr_details["author-1"]["repo-b"][0].weighted_loc.as_ref().unwrap();
        assert!(new_summary.result.by_category.contains_key(&Bucket::Move));

        let pairing = new_summary
            .provenance
            .evidence
            .iter()
            .find(|e| e.bucket == Bucket::Move)
            .unwrap()
            .move_pairing
            .as_ref()
            .unwrap();
        assert_eq!(pairing.other_pr_id, Some(1));
        assert_eq!(
            pairing.other_repo.as_deref(),
            Some("repo-a"),
            "literal cross-repo match: other_repo must differ from the matched PR's own repo (repo-b)"
        );
    }

    #[test]
    fn outside_max_days_window_stays_unmatched() {
        let old_pr = pr_with_unresolved_span(
            1,
            "2023-01-01T00:00:00+00:00",
            SpanOrigin::Old,
            &["fn", "foo", "(", ")", "{", "bar", "(", ")", ";", "}"],
            3.0,
        );
        let new_pr = pr_with_unresolved_span(
            2,
            "2024-02-01T00:00:00+00:00",
            SpanOrigin::New,
            &["fn", "foo", "(", ")", "{", "bar", "(", ")", ";", "}"],
            10.0,
        );
        let mut pr_details = one_pr_map("repo-a", old_pr);
        pr_details
            .get_mut("author-1")
            .unwrap()
            .get_mut("repo-a")
            .unwrap()
            .push(new_pr);

        let spans = collect_cross_pr_spans(&pr_details);
        let weights = EffortWeights::default();
        let params = CrossPrMoveDetectParams {
            cross_pr_move_max_days: 180,
            ..CrossPrMoveDetectParams::default()
        };
        let outcomes = detect_cross_pr_moves(&spans, &params, &weights);
        assert!(outcomes.iter().all(|o| !matches!(o, SpanOutcome::Matched { .. })));

        apply_cross_pr_corrections(&mut pr_details, &spans, &outcomes, &weights);
        let by_repo = &pr_details["author-1"]["repo-a"];
        let old_summary = by_repo.iter().find(|p| p.id == 1).unwrap().weighted_loc.as_ref().unwrap();
        assert_eq!(old_summary.result.removed_points, 3.0);
    }

    #[test]
    fn too_small_span_never_matches() {
        let old_pr = pr_with_unresolved_span(1, "2024-01-01T00:00:00+00:00", SpanOrigin::Old, &["x"], 0.1);
        let new_pr = pr_with_unresolved_span(2, "2024-01-02T00:00:00+00:00", SpanOrigin::New, &["x"], 0.1);
        let mut pr_details = one_pr_map("repo-a", old_pr);
        pr_details
            .get_mut("author-1")
            .unwrap()
            .get_mut("repo-a")
            .unwrap()
            .push(new_pr);

        let spans = collect_cross_pr_spans(&pr_details);
        let weights = EffortWeights::default();
        let params = CrossPrMoveDetectParams::default();
        let outcomes = detect_cross_pr_moves(&spans, &params, &weights);
        assert!(outcomes.iter().all(|o| matches!(o, SpanOutcome::TooSmall)));
    }

    /// Mirrors `move_detect.rs`'s own
    /// `changed_first_token_still_matches_via_fingerprinting`, through
    /// this module's `CrossPrMoveDetectParams` -> `detect_moves` wiring
    /// rather than calling `detect_moves` directly -- confirms the
    /// fingerprint/approximate-match path (not just exact-match) survives
    /// the cross-PR params mapping (`detect_cross_pr_moves`'s
    /// `effective_weights` construction).
    #[test]
    fn approximate_match_within_threshold_still_matches_across_prs() {
        let old_words = [
            "int", "compute", "(", "a", ",", "b", ")", "return", "a", "+", "b", ";",
        ];
        // Only the function name changes -- same shape as move_detect.rs's
        // FN_WORDS/renamed-function fixture.
        let new_words = [
            "int", "computeRenamed", "(", "a", ",", "b", ")", "return", "a", "+", "b", ";",
        ];
        let old_pr = pr_with_unresolved_span(
            1,
            "2024-01-01T00:00:00+00:00",
            SpanOrigin::Old,
            &old_words,
            3.0,
        );
        let new_pr = pr_with_unresolved_span(
            2,
            "2024-01-15T00:00:00+00:00",
            SpanOrigin::New,
            &new_words,
            10.0,
        );
        let mut pr_details = one_pr_map("repo-a", old_pr);
        pr_details
            .get_mut("author-1")
            .unwrap()
            .get_mut("repo-a")
            .unwrap()
            .push(new_pr);

        let spans = collect_cross_pr_spans(&pr_details);
        let weights = EffortWeights::default();
        let params = CrossPrMoveDetectParams::default();
        let outcomes = detect_cross_pr_moves(&spans, &params, &weights);
        assert!(
            outcomes
                .iter()
                .any(|o| matches!(o, SpanOutcome::Matched { confidence: MoveConfidence::Approximate, .. })),
            "expected an Approximate match, got {outcomes:?}"
        );
    }

    /// Mirrors `move_detect.rs`'s own
    /// `budget_exhaustion_leaves_content_matching_limited`: four distinct
    /// (non-exact) spans across four different PRs sharing one
    /// fingerprint bucket, with `cross_pr_move_candidate_budget` capped
    /// at 1 -- confirms the cross-PR candidate budget (a separate knob
    /// from the in-PR `move_candidate_budget`, per the plan's "Weighting/
    /// risk" section) actually reaches `detect_moves` and produces its
    /// own `MatchingLimited` diagnostic rather than silently matching
    /// everything or panicking.
    #[test]
    fn budget_exhaustion_leaves_cross_pr_matching_limited() {
        let old1 = pr_with_unresolved_span(
            1,
            "2024-01-01T00:00:00+00:00",
            SpanOrigin::Old,
            &["int", "alpha", "(", "a", ",", "b", ")", "return", "a", "+", "b", ";"],
            3.0,
        );
        let old2 = pr_with_unresolved_span(
            2,
            "2024-01-02T00:00:00+00:00",
            SpanOrigin::Old,
            &["int", "beta", "(", "a", ",", "b", ")", "return", "a", "+", "b", ";"],
            3.0,
        );
        let new1 = pr_with_unresolved_span(
            3,
            "2024-01-03T00:00:00+00:00",
            SpanOrigin::New,
            &["int", "gamma", "(", "a", ",", "b", ")", "return", "a", "+", "b", ";"],
            10.0,
        );
        let new2 = pr_with_unresolved_span(
            4,
            "2024-01-04T00:00:00+00:00",
            SpanOrigin::New,
            &["int", "delta", "(", "a", ",", "b", ")", "return", "a", "+", "b", ";"],
            10.0,
        );
        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.insert(
            "author-1".to_string(),
            HashMap::from([("repo-a".to_string(), vec![old1, old2, new1, new2])]),
        );

        let spans = collect_cross_pr_spans(&pr_details);
        let weights = EffortWeights::default();
        let params = CrossPrMoveDetectParams {
            cross_pr_move_candidate_budget: 1,
            ..CrossPrMoveDetectParams::default()
        };
        let outcomes = detect_cross_pr_moves(&spans, &params, &weights);
        let limited_count = outcomes
            .iter()
            .filter(|o| matches!(o, SpanOutcome::MatchingLimited))
            .count();
        assert!(
            limited_count > 0,
            "expected at least one MatchingLimited outcome, got {outcomes:?}"
        );
    }
}
