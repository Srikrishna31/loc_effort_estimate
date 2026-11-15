//! Stage 1 in-place edit scoring (`WEIGHTED_LOC_IMPLEMENTATION_PLAN.md`
//! Phase 4, `WEIGHTED_LOC_PLAN_UPDATED.md` "Stage 1 -- per-replace-block
//! token diff"): tokenize each [`ReplaceBlock`]'s old/new side and run
//! `similar`'s Myers token-slice diff over them to produce one
//! [`ChangeUnit`] -- its bidirectional `edit_fraction`, discrete
//! [`Bucket`], and `size_units` -- plus the token spans Stage 2's
//! whole-PR move detection (Phase 5) still needs to see: a pure
//! insertion/deletion block's tokens are *leftovers only*, not scored
//! here at all, since Stage 1 only ever classifies a nonempty
//! old/new pair.

use similar::{capture_diff_slices, Algorithm, DiffOp};

use super::{Bucket, EffortWeights, Lang, ReplaceBlock, Token};

/// Index into a [`ScoredBlock`]'s own `old_tokens`/`new_tokens` vector --
/// deliberately *not* a global id, since Stage 1 scores one block at a
/// time; Phase 5's move detection is the one that needs cross-block/
/// cross-file identity, and it builds that from `(block, TokenId)` pairs
/// rather than from this type alone.
pub(crate) type TokenId = usize;

/// Stage 1's semantic scoring result for one block -- the half of
/// [`ChangeUnit`] a caller/report actually weighs and displays, as
/// opposed to the half Stage 2 consumes (see [`LeftoverIndexes`]).
/// `category`/`edit_fraction` are `None` for an empty-pair block (pure
/// insertion or pure deletion) -- per the design doc, Stage 1 only
/// classifies a nonempty old/new pair, and a pure insert/delete is
/// routed to Stage 2 (Phase 5) via `LeftoverIndexes` instead.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BlockScore {
    pub category: Option<Bucket>,
    pub edit_fraction: Option<f64>,
    /// `max(old_scored_tokens, new_scored_tokens) / tokens_per_unit` --
    /// see `WEIGHTED_LOC_PLAN_UPDATED.md`'s "Scoring size and resistance
    /// to layout changes". Nonzero even for a `Formatting` unit (size and
    /// bucket weight are independent axes; a 0.0 `bucket_formatting`
    /// weight is what zeroes its contribution, not this field).
    pub size_units: f64,
    /// Set when `category == Some(Bucket::Low)` only because
    /// `needs_context` made a true `Formatting` call unsafe (normalized
    /// streams matched, but comment/string lexical state was uncertain --
    /// see `ReplaceBlock::needs_context`). Not part of the plan's
    /// `ChangeUnit` sketch; added so a caller/report can distinguish a
    /// "really is Low" unit from a "we are not confident this was a
    /// no-op" one, per the design doc's "do not assign a confident
    /// formatting-only result" rule, without silently defaulting to the
    /// cheaper bucket.
    pub formatting_uncertain: bool,
}

/// Token indices Phase 5's whole-PR move detection still needs to see
/// -- the half of [`ChangeUnit`] Stage 1 itself never reports, just
/// hands onward.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct LeftoverIndexes {
    /// Old-side token indices the diff matched to *something* on the new
    /// side (`Equal` or `Replace`) -- i.e. consumed by Stage 1, so Phase
    /// 5 must never also offer them as move-match leftovers. Empty for an
    /// empty-pair block.
    pub old_tokens_consumed: Vec<TokenId>,
    /// New-side token indices with no old-side counterpart at all: either
    /// a `Insert`/`Replace` op's new span in a nonempty pair, or the
    /// entire new side of a pure-insertion block.
    pub new_tokens_leftover: Vec<TokenId>,
    /// Old-side token indices with no new-side counterpart at all: either
    /// a `Delete`/`Replace` op's old span in a nonempty pair (note: a
    /// `Replace`'s old span is leftover *and* counted in
    /// `old_tokens_consumed` -- "consumed by scoring" and "leftover for
    /// move-matching" are different questions for the deleted side of a
    /// replacement, both true at once; see the module/field docs and the
    /// `critical_correction_zero_insertions_still_scores_the_deletion`
    /// test), or the entire old side of a pure-deletion block.
    pub old_tokens_leftover: Vec<TokenId>,
}

/// One block's Stage 1 scoring result: the reportable score plus the
/// token-index bookkeeping Stage 2 needs. See [`BlockScore`]/
/// [`LeftoverIndexes`] for the two independent halves this groups.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ChangeUnit {
    pub score: BlockScore,
    pub leftovers: LeftoverIndexes,
}

/// One block's Stage 1 output: the result plus the token streams
/// `old_tokens_consumed`/`new_tokens_leftover`/`old_tokens_leftover`
/// index into, since a bare `ChangeUnit` is meaningless without them
/// (Phase 5 needs each leftover token's text/kind to match across
/// blocks).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ScoredBlock {
    pub old_tokens: Vec<Token>,
    pub new_tokens: Vec<Token>,
    pub unit: ChangeUnit,
}

/// Tokenize `block`'s old/new text for `lang` and score it per Stage 1.
pub(crate) fn score_block(block: &ReplaceBlock, lang: Lang, weights: &EffortWeights) -> ScoredBlock {
    let old_tokens = super::tokenize(&block.old_text, lang);
    let new_tokens = super::tokenize(&block.new_text, lang);

    let unit = match (old_tokens.is_empty(), new_tokens.is_empty()) {
        (true, true) => ChangeUnit {
            score: BlockScore {
                category: None,
                edit_fraction: None,
                size_units: 0.0,
                formatting_uncertain: false,
            },
            leftovers: LeftoverIndexes {
                old_tokens_consumed: Vec::new(),
                new_tokens_leftover: Vec::new(),
                old_tokens_leftover: Vec::new(),
            },
        },
        (true, false) => ChangeUnit {
            score: BlockScore {
                category: None,
                edit_fraction: None,
                size_units: 0.0,
                formatting_uncertain: false,
            },
            leftovers: LeftoverIndexes {
                old_tokens_consumed: Vec::new(),
                new_tokens_leftover: (0..new_tokens.len()).collect(),
                old_tokens_leftover: Vec::new(),
            },
        },
        (false, true) => ChangeUnit {
            score: BlockScore {
                category: None,
                edit_fraction: None,
                size_units: 0.0,
                formatting_uncertain: false,
            },
            leftovers: LeftoverIndexes {
                old_tokens_consumed: Vec::new(),
                new_tokens_leftover: Vec::new(),
                old_tokens_leftover: (0..old_tokens.len()).collect(),
            },
        },
        (false, false) => score_in_place(&old_tokens, &new_tokens, block.needs_context, weights),
    };

    ScoredBlock {
        old_tokens,
        new_tokens,
        unit,
    }
}

/// Tokens that count toward `size_units` and the formatting-only
/// normalized-stream equality check -- every token except an
/// insignificant `Structural` marker (so far, only Python's `NEWLINE`;
/// see `Token::significant`'s doc comment).
fn scored_texts(tokens: &[Token]) -> Vec<&str> {
    tokens
        .iter()
        .filter(|t| t.significant)
        .map(|t| t.text.as_str())
        .collect()
}

/// Stage 1 scoring for a nonempty old/new token pair: run the Myers
/// token diff over the *raw* (unfiltered) token text so `edit_fraction`
/// matches the design doc's formula exactly (it is defined over
/// `old_token_count`/`new_token_count`, not a normalized subset), then
/// separately check normalized-stream equality (over the *scored*,
/// filtered subset) to decide `Formatting`.
fn score_in_place(
    old_tokens: &[Token],
    new_tokens: &[Token],
    needs_context: bool,
    weights: &EffortWeights,
) -> ChangeUnit {
    let old_texts: Vec<&str> = old_tokens.iter().map(|t| t.text.as_str()).collect();
    let new_texts: Vec<&str> = new_tokens.iter().map(|t| t.text.as_str()).collect();
    let ops = capture_diff_slices(Algorithm::Myers, &old_texts, &new_texts);

    let mut old_tokens_consumed = Vec::new();
    let mut new_tokens_leftover = Vec::new();
    let mut old_tokens_leftover = Vec::new();
    let mut inserted = 0usize;
    let mut deleted = 0usize;
    for op in &ops {
        match *op {
            DiffOp::Equal { .. } => {}
            DiffOp::Delete {
                old_index, old_len, ..
            } => {
                deleted += old_len;
                old_tokens_consumed.extend(old_index..old_index + old_len);
                old_tokens_leftover.extend(old_index..old_index + old_len);
            }
            DiffOp::Insert {
                new_index, new_len, ..
            } => {
                inserted += new_len;
                new_tokens_leftover.extend(new_index..new_index + new_len);
            }
            DiffOp::Replace {
                old_index,
                old_len,
                new_index,
                new_len,
            } => {
                // Critical correction (design doc): the old span consumed
                // by a replacement keeps its deletion contribution to
                // `edit_fraction` even though it is matched to *a*
                // replacement rather than left fully unmatched -- do not
                // discard it or let it silently read as zero change.
                deleted += old_len;
                inserted += new_len;
                old_tokens_consumed.extend(old_index..old_index + old_len);
                old_tokens_leftover.extend(old_index..old_index + old_len);
                new_tokens_leftover.extend(new_index..new_index + new_len);
            }
        }
    }

    let denom = (old_tokens.len() + new_tokens.len()) as f64;
    let edit_fraction = if denom == 0.0 {
        0.0
    } else {
        (inserted + deleted) as f64 / denom
    };

    let old_scored = scored_texts(old_tokens);
    let new_scored = scored_texts(new_tokens);
    let normalized_equal = old_scored == new_scored;

    let (category, formatting_uncertain) = if normalized_equal {
        if needs_context {
            // Design doc: "If the available context is insufficient,
            // label normalization uncertain; do not assign a confident
            // formatting-only result." Fall back to the cheapest bucket
            // that is still a real classification, not a silent 0.0.
            (Bucket::Low, true)
        } else {
            (Bucket::Formatting, false)
        }
    } else {
        (bucket_for_edit_fraction(edit_fraction, weights), false)
    };

    let size_units =
        old_scored.len().max(new_scored.len()) as f64 / weights.complexity.tokens_per_unit;

    ChangeUnit {
        score: BlockScore {
            category: Some(category),
            edit_fraction: Some(edit_fraction),
            size_units,
            formatting_uncertain,
        },
        leftovers: LeftoverIndexes {
            old_tokens_consumed,
            new_tokens_leftover,
            old_tokens_leftover,
        },
    }
}

/// Map a nonzero `edit_fraction` onto one of the four replacement
/// buckets using `weights`' configured thresholds (see
/// `WEIGHTED_LOC_PLAN_UPDATED.md`'s "Discrete bucket weights" table;
/// `EffortWeights::validate` already enforces
/// `threshold_low < threshold_medium_low < threshold_medium_high`, so the
/// `else if` chain below is well-ordered for any valid config, not just
/// the defaults).
///
/// `pub(crate)`: Phase 5's move detection (`move_detect.rs`) reuses this
/// directly to bucket the residual edit left behind by an *adapted*
/// move match (same edit-fraction formula, same thresholds -- no reason
/// to duplicate the chain there).
pub(crate) fn bucket_for_edit_fraction(edit_fraction: f64, weights: &EffortWeights) -> Bucket {
    if edit_fraction <= weights.buckets.threshold_low {
        Bucket::Low
    } else if edit_fraction <= weights.buckets.threshold_medium_low {
        Bucket::MediumLow
    } else if edit_fraction <= weights.buckets.threshold_medium_high {
        Bucket::MediumHigh
    } else {
        Bucket::High
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::weighted_loc::Lang;

    fn block(old_text: &str, new_text: &str, needs_context: bool) -> ReplaceBlock {
        ReplaceBlock {
            file_path: "f.c".to_string(),
            old_range: (1, 1),
            new_range: (1, 1),
            old_text: old_text.to_string(),
            new_text: new_text.to_string(),
            needs_context,
        }
    }

    #[test]
    fn reflow_only_is_formatting_with_zero_edit_fraction() {
        let b = block("foo(a, b);", "foo(\n    a, b);", false);
        let scored = score_block(&b, Lang::C, &EffortWeights::default());
        assert_eq!(scored.unit.score.category, Some(Bucket::Formatting));
        assert_eq!(scored.unit.score.edit_fraction, Some(0.0));
        assert!(!scored.unit.score.formatting_uncertain);
    }

    #[test]
    fn reflow_with_needs_context_is_low_and_marked_uncertain_not_formatting() {
        let b = block("foo(a, b);", "foo(\n    a, b);", true);
        let scored = score_block(&b, Lang::C, &EffortWeights::default());
        assert_eq!(scored.unit.score.category, Some(Bucket::Low));
        assert!(scored.unit.score.formatting_uncertain);
    }

    #[test]
    fn critical_correction_zero_insertions_still_scores_the_deletion() {
        // All new tokens equal old tokens (a pure deletion of `&& healthy`),
        // but this must not be scored as 0.0/Formatting: the condition
        // itself changed.
        let b = block("return enabled && healthy;", "return enabled;", false);
        let scored = score_block(&b, Lang::C, &EffortWeights::default());
        assert_ne!(scored.unit.score.category, Some(Bucket::Formatting));
        assert!(scored.unit.score.edit_fraction.unwrap() > 0.0);
        assert!(!scored.unit.leftovers.old_tokens_consumed.is_empty());
    }

    #[test]
    fn removed_argument_scores_the_deletion_once() {
        // The old side's trailing `, c` argument has no new-side
        // counterpart: a real signature-narrowing edit, not a no-op.
        let b = block("foo(a, b, c);", "foo(a, b);", false);
        let scored = score_block(&b, Lang::C, &EffortWeights::default());
        assert_ne!(scored.unit.score.category, Some(Bucket::Formatting));
        assert!(scored.unit.score.edit_fraction.unwrap() > 0.0);
        assert!(!scored.unit.leftovers.old_tokens_consumed.is_empty());
        let unique: std::collections::HashSet<_> =
            scored.unit.leftovers.old_tokens_consumed.iter().collect();
        assert_eq!(
            unique.len(),
            scored.unit.leftovers.old_tokens_consumed.len()
        );
    }

    #[test]
    fn removed_null_check_scores_the_deletion_once() {
        // The guard statement is deleted outright; the surviving call is
        // untouched -- must not read as formatting-only.
        let b = block(
            "if (ptr == nullptr) return;\nptr->doWork();",
            "ptr->doWork();",
            false,
        );
        let scored = score_block(&b, Lang::C, &EffortWeights::default());
        assert_ne!(scored.unit.score.category, Some(Bucket::Formatting));
        assert!(scored.unit.score.edit_fraction.unwrap() > 0.0);
        assert!(!scored.unit.leftovers.old_tokens_consumed.is_empty());
        let unique: std::collections::HashSet<_> =
            scored.unit.leftovers.old_tokens_consumed.iter().collect();
        assert_eq!(
            unique.len(),
            scored.unit.leftovers.old_tokens_consumed.len()
        );
    }

    #[test]
    fn negation_change_scores_the_deletion_once() {
        // Dropping the `!` flips the condition's meaning -- a one-token
        // deletion that must still score as a real change.
        let b = block("if (!enabled)", "if (enabled)", false);
        let scored = score_block(&b, Lang::C, &EffortWeights::default());
        assert_ne!(scored.unit.score.category, Some(Bucket::Formatting));
        assert!(scored.unit.score.edit_fraction.unwrap() > 0.0);
        assert!(!scored.unit.leftovers.old_tokens_consumed.is_empty());
        let unique: std::collections::HashSet<_> =
            scored.unit.leftovers.old_tokens_consumed.iter().collect();
        assert_eq!(
            unique.len(),
            scored.unit.leftovers.old_tokens_consumed.len()
        );
    }

    #[test]
    fn bucket_boundaries_match_default_thresholds() {
        let weights = EffortWeights::default();
        assert_eq!(bucket_for_edit_fraction(0.2, &weights), Bucket::Low);
        assert_eq!(bucket_for_edit_fraction(0.200_001, &weights), Bucket::MediumLow);
        assert_eq!(bucket_for_edit_fraction(0.5, &weights), Bucket::MediumLow);
        assert_eq!(bucket_for_edit_fraction(0.500_001, &weights), Bucket::MediumHigh);
        assert_eq!(bucket_for_edit_fraction(0.8, &weights), Bucket::MediumHigh);
        assert_eq!(bucket_for_edit_fraction(0.800_001, &weights), Bucket::High);
    }

    #[test]
    fn python_indentation_change_is_not_formatting_and_keeps_nonzero_size_units() {
        // Same statement, but now indented one level deeper -- a real
        // Python statement-grouping change, not layout. Each side is
        // tokenized fresh (as a standalone block), so "pass" alone has no
        // INDENT and "    pass" does.
        let b = block("pass", "    pass", false);
        let scored = score_block(&b, Lang::Python, &EffortWeights::default());
        assert_ne!(scored.unit.score.category, Some(Bucket::Formatting));
        assert!(scored.unit.score.size_units > 0.0);
    }

    #[test]
    fn pure_insertion_block_has_no_category_and_all_new_tokens_leftover() {
        let b = block("", "int a = 1;", false);
        let scored = score_block(&b, Lang::C, &EffortWeights::default());
        assert_eq!(scored.unit.score.category, None);
        assert_eq!(scored.unit.score.edit_fraction, None);
        assert_eq!(scored.unit.score.size_units, 0.0);
        assert!(scored.unit.leftovers.old_tokens_leftover.is_empty());
        assert_eq!(
            scored.unit.leftovers.new_tokens_leftover.len(),
            scored.new_tokens.len()
        );
    }

    #[test]
    fn pure_deletion_block_has_no_category_and_all_old_tokens_leftover() {
        let b = block("int a = 1;", "", false);
        let scored = score_block(&b, Lang::C, &EffortWeights::default());
        assert_eq!(scored.unit.score.category, None);
        assert_eq!(scored.unit.score.edit_fraction, None);
        assert!(scored.unit.leftovers.new_tokens_leftover.is_empty());
        assert_eq!(
            scored.unit.leftovers.old_tokens_leftover.len(),
            scored.old_tokens.len()
        );
    }

    #[test]
    fn empty_pair_block_has_no_category_and_no_leftovers() {
        let b = block("", "", false);
        let scored = score_block(&b, Lang::C, &EffortWeights::default());
        assert_eq!(scored.unit.score.category, None);
        assert!(scored.unit.leftovers.old_tokens_leftover.is_empty());
        assert!(scored.unit.leftovers.new_tokens_leftover.is_empty());
        assert!(scored.unit.leftovers.old_tokens_consumed.is_empty());
    }

    #[test]
    fn high_bucket_for_near_total_rewrite() {
        // Fully disjoint token streams of equal length: no token in
        // common at all, so the Myers diff is all-delete + all-insert
        // and `edit_fraction` is exactly 1.0.
        let b = block("alpha beta gamma", "delta epsilon zeta", false);
        let scored = score_block(&b, Lang::C, &EffortWeights::default());
        assert_eq!(scored.unit.score.category, Some(Bucket::High));
        assert_eq!(scored.unit.score.edit_fraction, Some(1.0));
    }

    #[test]
    fn whitespace_only_reflow_across_multiple_lines_is_still_formatting() {
        let old = "if (a &&\n    b) {\n    foo();\n}";
        let new = "if (a && b) {\n  foo();\n}";
        let b = block(old, new, false);
        let scored = score_block(&b, Lang::C, &EffortWeights::default());
        assert_eq!(scored.unit.score.category, Some(Bucket::Formatting));
        assert_eq!(scored.unit.score.edit_fraction, Some(0.0));
    }
}
