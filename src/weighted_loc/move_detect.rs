//! Stage 2 whole-PR move detection (`WEIGHTED_LOC_IMPLEMENTATION_PLAN.md`
//! Phase 5, `WEIGHTED_LOC_PLAN_UPDATED.md`'s "Stage 2 -- whole-PR move
//! detection"): matches the leftover insert/delete token spans Stage 1
//! (Phase 4, `edit_score.rs`) could not account for against *each other*,
//! across every file in a PR, so a block of code moved, renamed, or
//! lightly adapted between locations is charged once (as a move) instead
//! of twice (once as a deletion, once as a brand-new addition).
//!
//! Design decisions this module makes that the plan describes only at
//! the concept level (recorded here, not scattered across comments,
//! since they are genuine V1 choices rather than mechanical detail):
//! - **Token substrate for matching**: every hash/fingerprint/diff in
//!   this module runs over *substantive* tokens only (`TokenKind` other
//!   than `Structural`), never the raw token stream Stage 1 uses. A pure
//!   move legitimately crosses different structural contexts (deeper
//!   indentation, a different enclosing preprocessor region), and
//!   penalizing that would misclassify an exact copy-move as merely
//!   "approximate" or worse.
//! - **Fingerprint shape**: bucket key = `(length_bucket, last up-to-3
//!   substantive token texts joined)`. Deliberately *not* based on the
//!   first token (design doc: "a first-token mismatch must not be an
//!   unconditional rejection", since a renamed identifier legitimately
//!   changes the first token of e.g. a function definition) and
//!   deliberately *not* a single trailing token alone (too coarse --
//!   many statements share one closing punctuation token).
//! - **Tie-break substrate**: the plan's `(file_path, old_range)`
//!   tie-break assumes line-range data this module does not carry (a
//!   `LeftoverSpan` only has `block_id`, not physical line numbers).
//!   `(file_path, block_id, old_index, new_index)` is used instead --
//!   `block_id`/index order follows the same diff-hunk order a line
//!   range would, and the final two members make the sort a true total
//!   order (see `MoveConfidence::Ambiguous`'s doc comment below). As of
//!   the cross-PR move detection work (`CROSS_PR_MOVE_DETECTION_PLAN.md`
//!   step 2), this key is no longer hardcoded to `LeftoverSpan`'s own
//!   fields: `detect_moves` is generic over any `MatchSpan`, and each
//!   implementer supplies its own `sort_key()` -- `LeftoverSpan`'s is
//!   `(file_path, block_id)`, identical to the key used here before this
//!   generalization, so the PR-local call site's behavior is unchanged.
//!   The cross-PR matcher's own span type additionally folds repo/PR
//!   identity into its `sort_key()` so two different PRs' candidates
//!   sharing a `file_path` still sort deterministically.
//! - **Adapted-move residual accounting**: an approximate match's
//!   *reused* portion (the diff's `Equal` run) scores `bucket_move`
//!   sized by its own substantive token count; its *residual* portion
//!   (the `Insert`/`Delete`/`Replace` runs) becomes a separate
//!   `ChangeUnit`, bucketed via Stage 1's own `bucket_for_edit_fraction`
//!   over the *same* edit_fraction already computed for the match. The
//!   two sizes are disjoint subsets of the pair's substantive tokens, so
//!   reused content is never also counted in the residual.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use similar::{capture_diff_slices, Algorithm, DiffOp};

use super::{
    BlockScore, Bucket, ChangeUnit, EffortWeights, LeftoverIndexes, MoveConfidence, ScoredBlock,
    Token, TokenId, TokenKind, bucket_for_edit_fraction,
};

/// Which side of a `ScoredBlock`'s Stage 1 diff a `LeftoverSpan` came
/// from. A valid move match is always `Old` paired with `New` -- two
/// spans from the same side never match each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum SpanOrigin {
    Old,
    New,
}

/// One contiguous run of leftover tokens from a single block/side --
/// Stage 2's unit of matching. Built by `collect_leftover_spans`, which
/// groups each `ScoredBlock`'s flat `old_tokens_leftover`/
/// `new_tokens_leftover` index lists back into the maximal contiguous
/// runs the underlying Stage 1 diff ops actually produced.
#[derive(Debug, Clone)]
pub(crate) struct LeftoverSpan {
    pub origin: SpanOrigin,
    pub file_path: String,
    /// Which block (by its position in the caller's input slice) this
    /// span came from -- cheaper to carry through matching than cloning
    /// the whole `ReplaceBlock`, and enough for tie-break ordering and
    /// for a later phase to trace a match back to its source location.
    pub block_id: usize,
    pub tokens: Vec<Token>,
}

/// What `detect_moves` needs from one candidate span, independent of
/// which phase produced it -- lets the same exact-match/fingerprint/
/// budgeted-approximate matching logic run over `LeftoverSpan` (the
/// existing in-PR call site, `collect_leftover_spans`) and, later, over
/// the cross-PR matcher's own span type (`CROSS_PR_MOVE_DETECTION_PLAN.md`
/// step 2/3), without either call site's shape leaking into the other.
pub(crate) trait MatchSpan {
    /// Deterministic identity used only for step 4's tie-break (see the
    /// module doc comment's "Tie-break substrate" note) -- never for
    /// matching itself. Must combine with `(old_idx, new_idx)` to form a
    /// true total order, since two distinct candidate pairs comparing
    /// equal here would silently make `MoveConfidence::Ambiguous`
    /// reachable (it currently is not; see `detect_moves`'s doc comment).
    type SortKey: Ord;

    fn origin(&self) -> SpanOrigin;
    fn tokens(&self) -> &[Token];
    fn sort_key(&self) -> Self::SortKey;
}

impl MatchSpan for LeftoverSpan {
    type SortKey = (String, usize);

    fn origin(&self) -> SpanOrigin {
        self.origin
    }

    fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    fn sort_key(&self) -> (String, usize) {
        (self.file_path.clone(), self.block_id)
    }
}

/// One file's Stage 1 result, keyed by path -- the shape
/// `collect_leftover_spans` needs from every block across a whole PR.
#[derive(Debug, Clone)]
pub(crate) struct ScoredFileBlock {
    pub file_path: String,
    pub scored: ScoredBlock,
}

/// Confidence-tagged outcome of attempting to pair one `LeftoverSpan`
/// during Stage 2. Parallel to the `Vec<LeftoverSpan>` `detect_moves` was
/// given: `outcomes[i]` is the fate of `spans[i]`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SpanOutcome {
    /// Matched to the span at `other_index` (same input slice) with
    /// `confidence`. `reused_size_units` scores at `bucket_move`;
    /// `residual` is `Some` only for an `Approximate` match that left
    /// genuinely unmatched content behind (new wrapper code, parameter
    /// changes) -- always `None` for `Exact` (edit_fraction 0.0 by
    /// construction, nothing left over to charge separately).
    Matched {
        other_index: usize,
        confidence: MoveConfidence,
        edit_fraction: f64,
        reused_size_units: f64,
        residual: Option<ChangeUnit>,
    },
    /// Below `move_min_tokens`/`move_min_distinct_tokens` -- never
    /// entered matching at all, per the design doc's "mark unmatched,
    /// not silently discarded" rule.
    TooSmall,
    /// Entered matching but no acceptable candidate was found anywhere,
    /// and the comparison budget was not exhausted.
    Unmatched,
    /// The comparison budget (`move_candidate_budget`) was exhausted
    /// before this span could be resolved either way -- must surface in
    /// `WeightedLocSummary.limitations`, not just drop silently to
    /// `Unmatched`.
    MatchingLimited,
}

/// A `LeftoverSpan` this PR's own Stage 2 could not pair with an in-PR
/// move partner (`SpanOutcome::TooSmall`/`Unmatched`/`MatchingLimited`),
/// or that matched only a *mixed* block's leftover (priced once already
/// via that mixed block, per `summary.rs`'s doc -- so this pure side
/// still counts as unresolved for move-matching purposes). Retained past
/// `score_unmatched_pure_span`'s own scoring (`summary/stages/edits.rs`)
/// so a later, PR-external pass -- the cross-PR move detector,
/// `CROSS_PR_MOVE_DETECTION_PLAN.md` -- can attempt to pair it against
/// another PR's own unresolved spans, instead of that information simply
/// disappearing once this PR's own scoring is done.
///
/// Always populated, not gated behind `--cross-pr-move-detect`: cheap
/// relative to the scoring it rides along with, and it must already be
/// present in a *cached* `WeightedLocSummary` for the cross-PR pass to
/// use on a cache-hit run, not only on a freshly-scored one.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct UnresolvedSpan {
    pub file_path: String,
    /// New-side line range for `SpanOrigin::New`, old-side for
    /// `SpanOrigin::Old` -- whichever side `tokens` actually came from,
    /// mirroring `ChangeEvidence::line_range`'s own convention.
    pub line_range: (u64, u64),
    pub origin: SpanOrigin,
    /// Same substantive-token substrate Stage 2's own matching runs
    /// over (see this module's doc comment) -- so a later cross-PR pass
    /// can re-run the identical fingerprint/diff machinery, not a
    /// weaker approximation of it.
    pub tokens: Vec<Token>,
    /// Points this span already contributed under ordinary (non-move)
    /// scoring: `added_points` (and `by_category[Bucket::New]`, see
    /// `bucket`) for `SpanOrigin::New`, `removed_points` alone for
    /// `SpanOrigin::Old`. A correction pass must subtract exactly this
    /// much from exactly those totals before adding the `Bucket::Move`
    /// replacement its own match produces.
    pub charged_points: f64,
    /// `Some(Bucket::New)` for `SpanOrigin::New` (the only bucket
    /// `score_unmatched_pure_span` ever assigns a pure span); `None` for
    /// `SpanOrigin::Old` -- there is no `Bucket::Removed` and no
    /// `by_category` entry to undo for independently-removed content,
    /// per `types.rs`'s `ScoringResult` doc.
    pub bucket: Option<Bucket>,
}

/// Whether `token` counts toward a span's size/distinctness/matching --
/// every kind except `Structural` (C preprocessor lines, Python
/// `INDENT`/`DEDENT`/`NEWLINE`), mirroring `edit_score.rs`'s own
/// `scored_texts` filter but at the `TokenKind` level rather than via
/// `Token::significant` (Stage 2 cares about *all* `Structural` tokens
/// being excluded, including `INDENT`/`DEDENT`, which `significant`
/// alone keeps as `true`).
pub(super) fn is_substantive(token: &Token) -> bool {
    token.kind != TokenKind::Structural
}

/// Substantive tokens' original indices (into `tokens`) and texts, in
/// order -- computed together so the two never drift out of sync.
fn substantive_pairs(tokens: &[Token]) -> (Vec<usize>, Vec<&str>) {
    let mut indices = Vec::new();
    let mut texts = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        if is_substantive(t) {
            indices.push(i);
            texts.push(t.text.as_str());
        }
    }
    (indices, texts)
}

/// Group a sorted, duplicate-free list of token indices (as produced by
/// `edit_score.rs`'s `old_tokens_leftover`/`new_tokens_leftover`, which
/// are built via `.extend(a..b)` for each diff op in increasing order)
/// into maximal contiguous runs, returned as half-open `[start, end)`
/// ranges ready to slice the originating token vector.
fn contiguous_runs(indices: &[TokenId]) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut iter = indices.iter().peekable();
    while let Some(&start) = iter.next() {
        let mut end = start + 1;
        while let Some(&&next) = iter.peek() {
            if next == end {
                end += 1;
                iter.next();
            } else {
                break;
            }
        }
        runs.push((start, end));
    }
    runs
}

/// Collect every `LeftoverSpan` across every file's Stage 1 result --
/// Stage 2's required input shape (see the module doc comment and the
/// design doc's `LeftoverSpan { origin, file_path, tokens, block_id }`).
pub(crate) fn collect_leftover_spans(blocks: &[ScoredFileBlock]) -> Vec<LeftoverSpan> {
    let mut spans = Vec::new();
    for (block_id, block) in blocks.iter().enumerate() {
        for (start, end) in contiguous_runs(&block.scored.unit.leftovers.old_tokens_leftover) {
            spans.push(LeftoverSpan {
                origin: SpanOrigin::Old,
                file_path: block.file_path.clone(),
                block_id,
                tokens: block.scored.old_tokens[start..end].to_vec(),
            });
        }
        for (start, end) in contiguous_runs(&block.scored.unit.leftovers.new_tokens_leftover) {
            spans.push(LeftoverSpan {
                origin: SpanOrigin::New,
                file_path: block.file_path.clone(),
                block_id,
                tokens: block.scored.new_tokens[start..end].to_vec(),
            });
        }
    }
    spans
}

/// Step 1 (minimum span filter): a span smaller than `move_min_tokens`
/// substantive tokens, or with fewer than `move_min_distinct_tokens`
/// distinct substantive token *values*, never enters matching -- too
/// small/common a snippet (e.g. `return false;`) to safely establish a
/// move on its own.
fn is_too_small(tokens: &[Token], weights: &EffortWeights) -> bool {
    let (_, texts) = substantive_pairs(tokens);
    if texts.len() < weights.move_detect.move_min_tokens {
        return true;
    }
    let distinct: HashSet<&str> = texts.iter().copied().collect();
    distinct.len() < weights.move_detect.move_min_distinct_tokens
}

/// Step 2 (exact-match index) key: the normalized (substantive-only)
/// token sequence, joined with a separator no legitimate token text
/// contains.
fn exact_match_key(tokens: &[Token]) -> String {
    let (_, texts) = substantive_pairs(tokens);
    texts.join("\u{1}")
}

/// Step 3 (approximate candidates) bucket key: `(length_bucket,
/// fingerprint)`. `fingerprint` is the last up-to-3 substantive tokens'
/// text joined -- see the module doc comment for why trailing tokens,
/// not leading ones, anchor this.
fn bucket_key(tokens: &[Token]) -> (usize, String) {
    let (_, texts) = substantive_pairs(tokens);
    let take = texts.len().min(3);
    let fingerprint = texts[texts.len() - take..].join("\u{1}");
    (texts.len() / 5, fingerprint)
}

/// Result of diffing one candidate old/new span pair, over substantive
/// tokens only (see the module doc comment's "token substrate" note).
struct PairDiff {
    edit_fraction: f64,
    equal_substantive: usize,
    /// Old-side indices (into the old span's own `tokens`) left over
    /// after the match -- the `Delete`/`Replace` runs.
    old_residual_indices: Vec<usize>,
    /// New-side indices (into the new span's own `tokens`) left over
    /// after the match -- the `Insert`/`Replace` runs.
    new_residual_indices: Vec<usize>,
}

fn diff_pair(old_tokens: &[Token], new_tokens: &[Token]) -> PairDiff {
    let (old_map, old_texts) = substantive_pairs(old_tokens);
    let (new_map, new_texts) = substantive_pairs(new_tokens);
    let ops = capture_diff_slices(Algorithm::Myers, &old_texts, &new_texts);

    let mut equal_substantive = 0usize;
    let mut old_residual_indices = Vec::new();
    let mut new_residual_indices = Vec::new();
    for op in &ops {
        match *op {
            DiffOp::Equal { len, .. } => equal_substantive += len,
            DiffOp::Delete {
                old_index, old_len, ..
            } => {
                old_residual_indices.extend(old_map[old_index..old_index + old_len].iter().copied());
            }
            DiffOp::Insert {
                new_index, new_len, ..
            } => {
                new_residual_indices.extend(new_map[new_index..new_index + new_len].iter().copied());
            }
            DiffOp::Replace {
                old_index,
                old_len,
                new_index,
                new_len,
            } => {
                old_residual_indices.extend(old_map[old_index..old_index + old_len].iter().copied());
                new_residual_indices.extend(new_map[new_index..new_index + new_len].iter().copied());
            }
        }
    }

    let denom = (old_texts.len() + new_texts.len()) as f64;
    let edit_fraction = if denom == 0.0 {
        0.0
    } else {
        (old_residual_indices.len() + new_residual_indices.len()) as f64 / denom
    };

    PairDiff {
        edit_fraction,
        equal_substantive,
        old_residual_indices,
        new_residual_indices,
    }
}

/// One accepted approximate-match candidate, pending step 4's
/// one-to-one assignment.
struct Candidate {
    old_idx: usize,
    new_idx: usize,
    diff: PairDiff,
}

/// Run Stage 2 over every span Phase 4 left over. Returns one
/// `SpanOutcome` per input span, in input order.
///
/// Generic over `S: MatchSpan` so the same exact-match/fingerprint/
/// budgeted-approximate logic serves both the in-PR call site
/// (`S = LeftoverSpan`, via `collect_leftover_spans`) and the cross-PR
/// matcher's own span type -- see the module doc comment's "Tie-break
/// substrate" note and `MatchSpan`'s own doc comment.
///
/// `MoveConfidence::Ambiguous` is never constructed by this
/// implementation: step 4's tie-break chain --
/// `(edit_fraction, sort_key, old_index, new_index)` -- is a true total
/// order (the final two members are unique per span), so two distinct
/// candidate pairs can never compare equal. The design doc calls this
/// case out as "shouldn't happen given a total order, but guard it";
/// the guard here *is* having a genuinely total order, kept available
/// in `MoveConfidence` for a future globally-optimal (rather than
/// greedy) assignment strategy that might need it.
pub(crate) fn detect_moves<S: MatchSpan>(spans: &[S], weights: &EffortWeights) -> Vec<SpanOutcome> {
    let n = spans.len();
    let mut outcomes: Vec<Option<SpanOutcome>> = vec![None; n];
    let mut too_small = vec![false; n];

    for (i, span) in spans.iter().enumerate() {
        if is_too_small(span.tokens(), weights) {
            too_small[i] = true;
            outcomes[i] = Some(SpanOutcome::TooSmall);
        }
    }

    let eligible_old: Vec<usize> = (0..n)
        .filter(|&i| !too_small[i] && spans[i].origin() == SpanOrigin::Old)
        .collect();
    let eligible_new: Vec<usize> = (0..n)
        .filter(|&i| !too_small[i] && spans[i].origin() == SpanOrigin::New)
        .collect();

    let mut consumed_old: HashSet<usize> = HashSet::new();
    let mut consumed_new: HashSet<usize> = HashSet::new();

    // Step 2: exact-match index. No comparison budget spent here -- a
    // hash lookup, not a pairwise diff.
    let mut exact_buckets: HashMap<String, Vec<usize>> = HashMap::new();
    for &i in &eligible_old {
        exact_buckets
            .entry(exact_match_key(spans[i].tokens()))
            .or_default()
            .push(i);
    }
    for &j in &eligible_new {
        let key = exact_match_key(spans[j].tokens());
        let Some(candidates) = exact_buckets.get_mut(&key) else {
            continue;
        };
        if candidates.is_empty() {
            continue;
        }
        // Deterministic: candidates were pushed in ascending `eligible_old`
        // order, so this always consumes the lowest-index remaining old
        // span sharing this exact content -- a repeated-copy snippet
        // discounts at most one new span per old occurrence.
        let i = candidates.remove(0);
        consumed_old.insert(i);
        consumed_new.insert(j);
        let reused = substantive_pairs(spans[i].tokens()).1.len() as f64
            / weights.complexity.tokens_per_unit;
        outcomes[i] = Some(SpanOutcome::Matched {
            other_index: j,
            confidence: MoveConfidence::Exact,
            edit_fraction: 0.0,
            reused_size_units: reused,
            residual: None,
        });
        outcomes[j] = Some(SpanOutcome::Matched {
            other_index: i,
            confidence: MoveConfidence::Exact,
            edit_fraction: 0.0,
            reused_size_units: reused,
            residual: None,
        });
    }

    // Step 3: approximate candidates, bucketed, within the comparison
    // budget.
    let remaining_old: Vec<usize> = eligible_old
        .iter()
        .copied()
        .filter(|i| !consumed_old.contains(i))
        .collect();
    let remaining_new: Vec<usize> = eligible_new
        .iter()
        .copied()
        .filter(|j| !consumed_new.contains(j))
        .collect();

    let mut fingerprint_buckets: BTreeMap<(usize, String), (Vec<usize>, Vec<usize>)> = BTreeMap::new();
    for &i in &remaining_old {
        fingerprint_buckets
            .entry(bucket_key(spans[i].tokens()))
            .or_default()
            .0
            .push(i);
    }
    for &j in &remaining_new {
        fingerprint_buckets
            .entry(bucket_key(spans[j].tokens()))
            .or_default()
            .1
            .push(j);
    }

    let mut budget = weights.move_detect.move_candidate_budget;
    let mut budget_exhausted = false;
    let mut candidates: Vec<Candidate> = Vec::new();

    'buckets: for (olds, news) in fingerprint_buckets.values() {
        for &j in news {
            for &i in olds {
                if budget == 0 {
                    budget_exhausted = true;
                    break 'buckets;
                }
                budget -= 1;
                let diff = diff_pair(spans[i].tokens(), spans[j].tokens());
                if diff.edit_fraction <= weights.move_detect.move_match_threshold {
                    candidates.push(Candidate {
                        old_idx: i,
                        new_idx: j,
                        diff,
                    });
                }
            }
        }
    }

    // Step 4: one-to-one greedy assignment, best edit_fraction first --
    // explicitly a greedy assignment, not a globally-optimal bipartite
    // matching (named V1 limitation per the design doc).
    candidates.sort_by(|a, b| {
        // `edit_fraction` is always finite (computed from finite token
        // counts), so `partial_cmp` never returns `None` in practice;
        // `Equal` is a harmless fallback that keeps the rest of the
        // tie-break chain (still a total order) in control either way.
        a.diff
            .edit_fraction
            .partial_cmp(&b.diff.edit_fraction)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| spans[a.old_idx].sort_key().cmp(&spans[b.old_idx].sort_key()))
            .then_with(|| a.old_idx.cmp(&b.old_idx))
            .then_with(|| a.new_idx.cmp(&b.new_idx))
    });

    for c in candidates {
        if consumed_old.contains(&c.old_idx) || consumed_new.contains(&c.new_idx) {
            continue;
        }
        consumed_old.insert(c.old_idx);
        consumed_new.insert(c.new_idx);

        let reused = c.diff.equal_substantive as f64 / weights.complexity.tokens_per_unit;
        let residual_size = c
            .diff
            .old_residual_indices
            .len()
            .max(c.diff.new_residual_indices.len()) as f64
            / weights.complexity.tokens_per_unit;
        let bucket = bucket_for_edit_fraction(c.diff.edit_fraction, weights);
        let residual = ChangeUnit {
            score: BlockScore {
                category: Some(bucket),
                edit_fraction: Some(c.diff.edit_fraction),
                size_units: residual_size,
                formatting_uncertain: false,
            },
            leftovers: LeftoverIndexes {
                old_tokens_consumed: c.diff.old_residual_indices.clone(),
                new_tokens_leftover: c.diff.new_residual_indices.clone(),
                old_tokens_leftover: c.diff.old_residual_indices,
            },
        };

        outcomes[c.old_idx] = Some(SpanOutcome::Matched {
            other_index: c.new_idx,
            confidence: MoveConfidence::Approximate,
            edit_fraction: c.diff.edit_fraction,
            reused_size_units: reused,
            residual: Some(residual.clone()),
        });
        outcomes[c.new_idx] = Some(SpanOutcome::Matched {
            other_index: c.old_idx,
            confidence: MoveConfidence::Approximate,
            edit_fraction: c.diff.edit_fraction,
            reused_size_units: reused,
            residual: Some(residual),
        });
    }

    // Step 5: anything still unresolved is either genuinely unmatched or
    // a casualty of the budget running out -- the design doc requires
    // the latter stay visible, not silently reported as fully resolved.
    for outcome in outcomes.iter_mut() {
        if outcome.is_none() {
            *outcome = Some(if budget_exhausted {
                SpanOutcome::MatchingLimited
            } else {
                SpanOutcome::Unmatched
            });
        }
    }

    // Every entry was set either in the minimum-span-filter pass, the
    // exact/approximate matching passes above, or the resolution loop
    // immediately above this one -- `unwrap_or` only exists so this
    // final step never panics even if that invariant is ever violated.
    outcomes
        .into_iter()
        .map(|o| o.unwrap_or(SpanOutcome::Unmatched))
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use crate::weighted_loc::MoveDetectParams;

    fn tok(text: &str) -> Token {
        Token {
            text: text.to_string(),
            kind: TokenKind::Identifier,
            line_offset: 0,
            significant: true,
        }
    }

    fn tokens(words: &[&str]) -> Vec<Token> {
        words.iter().map(|w| tok(w)).collect()
    }

    fn old_span(file_path: &str, block_id: usize, words: &[&str]) -> LeftoverSpan {
        LeftoverSpan {
            origin: SpanOrigin::Old,
            file_path: file_path.to_string(),
            block_id,
            tokens: tokens(words),
        }
    }

    fn new_span(file_path: &str, block_id: usize, words: &[&str]) -> LeftoverSpan {
        LeftoverSpan {
            origin: SpanOrigin::New,
            file_path: file_path.to_string(),
            block_id,
            tokens: tokens(words),
        }
    }

    // A 12-token, 12-distinct-value snippet -- comfortably clears the
    // default `move_min_tokens: 10` / `move_min_distinct_tokens: 3`.
    const FN_WORDS: [&str; 12] = [
        "int", "compute", "(", "a", ",", "b", ")", "return", "a", "+", "b", ";",
    ];

    #[test]
    fn cross_file_exact_move_is_matched_with_zero_edit_fraction() {
        let spans = vec![
            old_span("a.c", 0, &FN_WORDS),
            new_span("b.c", 1, &FN_WORDS),
        ];
        let outcomes = detect_moves(&spans, &EffortWeights::default());

        let SpanOutcome::Matched {
            other_index,
            confidence,
            edit_fraction,
            reused_size_units,
            residual,
        } = &outcomes[0]
        else {
            panic!("expected old span to match, got {:?}", outcomes[0]);
        };
        assert_eq!(*other_index, 1);
        assert_eq!(*confidence, MoveConfidence::Exact);
        assert_eq!(*edit_fraction, 0.0);
        assert!(*reused_size_units > 0.0);
        assert!(residual.is_none());
        assert_eq!(outcomes[1], outcomes[0].clone().swap_other(0));
    }

    // Small helper used only by the test above to restate "the other
    // side's outcome mirrors this one but points back" without
    // duplicating every field by hand.
    impl SpanOutcome {
        fn swap_other(self, other_index: usize) -> SpanOutcome {
            match self {
                SpanOutcome::Matched {
                    confidence,
                    edit_fraction,
                    reused_size_units,
                    residual,
                    ..
                } => SpanOutcome::Matched {
                    other_index,
                    confidence,
                    edit_fraction,
                    reused_size_units,
                    residual,
                },
                other => other,
            }
        }
    }

    #[test]
    fn adapted_move_scores_residual_once_not_twice() {
        // Same 12-token base, but the new side renames one parameter --
        // a real adapted move (single-token replace in the middle), not
        // a pure copy. Trailing tokens deliberately left unchanged so the
        // two spans still land in the same fingerprint bucket (see the
        // module doc comment's "fingerprint shape" note).
        let old_words = FN_WORDS;
        let new_words = [
            "int", "compute", "(", "x", ",", "b", ")", "return", "a", "+", "b", ";",
        ];
        let spans = vec![
            old_span("a.c", 0, &old_words),
            new_span("b.c", 1, &new_words),
        ];
        let weights = EffortWeights::default();
        let outcomes = detect_moves(&spans, &weights);

        let SpanOutcome::Matched {
            confidence,
            edit_fraction,
            reused_size_units,
            residual,
            ..
        } = &outcomes[0]
        else {
            panic!("expected approximate match, got {:?}", outcomes[0]);
        };
        assert_eq!(*confidence, MoveConfidence::Approximate);
        assert!(*edit_fraction > 0.0 && *edit_fraction <= weights.move_detect.move_match_threshold);
        let residual = residual.as_ref().expect("approximate match has a residual");
        assert!(residual.score.edit_fraction.unwrap() > 0.0);
        assert_eq!(residual.leftovers.old_tokens_leftover.len(), 1);

        // No double counting: the reused portion's token count plus the
        // residual's own (disjoint) old-side leftover count accounts for
        // every old-span token exactly once -- not more, not less.
        let reused_tokens =
            (*reused_size_units * weights.complexity.tokens_per_unit).round() as usize;
        assert_eq!(
            reused_tokens + residual.leftovers.old_tokens_leftover.len(),
            old_words.len()
        );
    }

    #[test]
    fn repeated_copy_discounts_only_one_new_span() {
        let spans = vec![
            old_span("a.c", 0, &FN_WORDS),
            new_span("b.c", 1, &FN_WORDS),
            new_span("c.c", 2, &FN_WORDS),
            new_span("d.c", 3, &FN_WORDS),
        ];
        let outcomes = detect_moves(&spans, &EffortWeights::default());

        let matched_count = outcomes
            .iter()
            .filter(|o| matches!(o, SpanOutcome::Matched { confidence: MoveConfidence::Exact, .. }))
            .count();
        // One old <-> one new pairing = exactly two Matched outcomes.
        assert_eq!(matched_count, 2);
        let unmatched_count = outcomes
            .iter()
            .filter(|o| matches!(o, SpanOutcome::Unmatched))
            .count();
        assert_eq!(unmatched_count, 2);
    }

    #[test]
    fn short_common_snippet_never_matches() {
        let words = ["return", "false", ";"];
        let spans = vec![old_span("a.c", 0, &words), new_span("b.c", 1, &words)];
        let outcomes = detect_moves(&spans, &EffortWeights::default());
        assert_eq!(outcomes[0], SpanOutcome::TooSmall);
        assert_eq!(outcomes[1], SpanOutcome::TooSmall);
    }

    #[test]
    fn changed_first_token_still_matches_via_fingerprinting() {
        let old_words = FN_WORDS;
        // Only the function name (not the first *word* "int", but the
        // leading identifier of the signature) changes.
        let new_words = [
            "int", "computeRenamed", "(", "a", ",", "b", ")", "return", "a", "+", "b", ";",
        ];
        let spans = vec![
            old_span("a.c", 0, &old_words),
            new_span("b.c", 1, &new_words),
        ];
        let outcomes = detect_moves(&spans, &EffortWeights::default());
        assert!(matches!(
            outcomes[0],
            SpanOutcome::Matched {
                confidence: MoveConfidence::Approximate,
                ..
            }
        ));
    }

    #[test]
    fn tied_candidates_resolve_deterministically() {
        // Two new spans with *identical* token content (so `diff_pair`
        // scores them identically against the one old span) -- step 4's
        // tie-break chain must still pick the same winner every time,
        // not whichever one a HashMap happened to iterate first.
        let old_words = FN_WORDS;
        let new_words = [
            "int", "computeAdapted", "(", "a", ",", "b", ")", "return", "a", "+", "b", ";",
        ];
        let spans = vec![
            old_span("a.c", 0, &old_words),
            new_span("b.c", 1, &new_words),
            new_span("b.c", 2, &new_words),
        ];
        let weights = EffortWeights::default();

        let run1 = detect_moves(&spans, &weights);
        let run2 = detect_moves(&spans, &weights);
        assert_eq!(run1, run2, "repeated runs must resolve the tie identically");

        let SpanOutcome::Matched { other_index, .. } = &run1[0] else {
            panic!("expected old span to match, got {:?}", run1[0]);
        };
        assert_eq!(
            *other_index, 1,
            "tie-break must deterministically prefer the lower input index"
        );
        assert_eq!(run1[2], SpanOutcome::Unmatched);
    }

    #[test]
    fn budget_exhaustion_leaves_content_matching_limited() {
        // Four distinct (non-exact) spans sharing one fingerprint bucket
        // (same length bucket, same trailing tokens) -- four candidate
        // comparisons needed, but the budget only allows one.
        let old1 = [
            "int", "alpha", "(", "a", ",", "b", ")", "return", "a", "+", "b", ";",
        ];
        let old2 = [
            "int", "beta", "(", "a", ",", "b", ")", "return", "a", "+", "b", ";",
        ];
        let new1 = [
            "int", "gamma", "(", "a", ",", "b", ")", "return", "a", "+", "b", ";",
        ];
        let new2 = [
            "int", "delta", "(", "a", ",", "b", ")", "return", "a", "+", "b", ";",
        ];
        let spans = vec![
            old_span("a.c", 0, &old1),
            old_span("a.c", 1, &old2),
            new_span("b.c", 2, &new1),
            new_span("b.c", 3, &new2),
        ];
        let weights = EffortWeights {
            move_detect: MoveDetectParams {
                move_candidate_budget: 1,
                ..MoveDetectParams::default()
            },
            ..EffortWeights::default()
        };
        let outcomes = detect_moves(&spans, &weights);
        let limited_count = outcomes
            .iter()
            .filter(|o| matches!(o, SpanOutcome::MatchingLimited))
            .count();
        assert!(limited_count > 0, "expected at least one MatchingLimited outcome, got {:?}", outcomes);
    }

    #[test]
    #[ignore = "benchmark-style: guards against O(n^2) blowup on a large repetitive diff"]
    fn large_repetitive_bucket_respects_budget_and_terminates() {
        let base = [
            "if", "(", "x", ")", "{", "doThing", "(", "x", ")", ";", "}",
        ];
        let mut spans = Vec::new();
        for i in 0..2_000 {
            let mut words: Vec<String> = base.iter().map(|w| w.to_string()).collect();
            words.insert(1, format!("v{i}"));
            let words: Vec<&str> = words.iter().map(|s| s.as_str()).collect();
            spans.push(old_span("a.c", i, &words));
        }
        for i in 0..2_000 {
            let mut words: Vec<String> = base.iter().map(|w| w.to_string()).collect();
            words.insert(1, format!("w{i}"));
            let words: Vec<&str> = words.iter().map(|s| s.as_str()).collect();
            spans.push(new_span("b.c", 2_000 + i, &words));
        }

        let weights = EffortWeights::default();
        let start = std::time::Instant::now();
        let outcomes = detect_moves(&spans, &weights);
        assert_eq!(outcomes.len(), spans.len());
        assert!(
            start.elapsed() < std::time::Duration::from_secs(30),
            "move detection took too long on a large repetitive bucket"
        );
    }

    // A minimal, independent `MatchSpan` implementor -- stands in for
    // the cross-PR matcher's own span type (`CROSS_PR_MOVE_DETECTION_PLAN.md`
    // step 3), folding a repo/PR identity into `sort_key()` that
    // `LeftoverSpan` has no notion of. Exists only to prove `detect_moves`
    // is genuinely generic, not just that `LeftoverSpan` still compiles.
    struct FakeCrossPrSpan {
        origin: SpanOrigin,
        repo: &'static str,
        pr_id: u64,
        file_path: &'static str,
        tokens: Vec<Token>,
    }

    impl MatchSpan for FakeCrossPrSpan {
        type SortKey = (String, u64, String);

        fn origin(&self) -> SpanOrigin {
            self.origin
        }

        fn tokens(&self) -> &[Token] {
            &self.tokens
        }

        fn sort_key(&self) -> Self::SortKey {
            (self.repo.to_string(), self.pr_id, self.file_path.to_string())
        }
    }

    #[test]
    fn detect_moves_is_generic_over_non_leftover_span_types() {
        let spans = vec![
            FakeCrossPrSpan {
                origin: SpanOrigin::Old,
                repo: "repo-a",
                pr_id: 100,
                file_path: "a.c",
                tokens: tokens(&FN_WORDS),
            },
            FakeCrossPrSpan {
                origin: SpanOrigin::New,
                repo: "repo-b",
                pr_id: 200,
                file_path: "b.c",
                tokens: tokens(&FN_WORDS),
            },
        ];
        let outcomes = detect_moves(&spans, &EffortWeights::default());

        let SpanOutcome::Matched {
            other_index,
            confidence,
            edit_fraction,
            ..
        } = &outcomes[0]
        else {
            panic!("expected old span to match, got {:?}", outcomes[0]);
        };
        assert_eq!(*other_index, 1);
        assert_eq!(*confidence, MoveConfidence::Exact);
        assert_eq!(*edit_fraction, 0.0);
    }
}
