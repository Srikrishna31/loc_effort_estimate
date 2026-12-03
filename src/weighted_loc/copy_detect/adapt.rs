//! Align a whole added file to a plausible historical counterpart. Charge
//! the unmatched tokens, not the surrounding copied context.
use std::collections::HashMap;
use std::ops::Range;
use std::time::{Duration, Instant};

use similar::{Algorithm, DiffTag, capture_diff_slices_deadline};

use super::{
    CopyDetectParams, CopyKind, CopySource, Token, VerifiedRanges, is_substantive, lines,
    shingle_hashes,
};

#[derive(PartialEq, Eq)]
pub(in crate::weighted_loc) struct Edit {
    pub destination: Range<usize>,
    pub added_tokens: usize,
    pub replaced: bool,
    pub removed_tokens: usize,
}

pub(in crate::weighted_loc) struct Adaptation {
    pub copied: VerifiedRanges,
    pub edits: Vec<Edit>,
    pub reused: usize,
}

#[derive(Debug)]
pub(in crate::weighted_loc) struct AlignmentLimited;

pub(in crate::weighted_loc) fn align(
    destination: &[Token],
    source: &[Token],
    path: &str,
    base: &str,
    params: &CopyDetectParams,
) -> Result<Option<Adaptation>, AlignmentLimited> {
    // Punctuation alone can align freely in unrelated code. Require
    // distinctive contiguous content *before* attempting an alignment.
    let a = shingle_hashes(destination, params.copy_detect_shingle_size);
    let b = shingle_hashes(source, params.copy_detect_shingle_size);
    let shared = a.intersection(&b).count();
    if shared < 3 || (shared as f64) < 0.18 * a.len().min(b.len()) as f64 {
        return Ok(None);
    }

    // Patience anchors on distinctive tokens and avoids a whole-file
    // quadratic comparison when copied code has large inserts. Interning
    // keeps the repeated comparisons in the fallback regions cheap.
    fn keys<'a>(tokens: &'a [Token], ids: &mut HashMap<(u8, &'a str), usize>) -> Vec<usize> {
        tokens
            .iter()
            .map(|t| {
                let next = ids.len();
                *ids.entry((t.kind as u8, t.text.as_str())).or_insert(next)
            })
            .collect()
    }
    let mut ids = HashMap::new();
    let old = keys(source, &mut ids);
    let new = keys(destination, &mut ids);
    let deadline = Instant::now() + Duration::from_secs(5);
    let ops = capture_diff_slices_deadline(Algorithm::Patience, &old, &new, Some(deadline));
    // The library returns a best-effort diff on timeout. Don't use that
    // approximate alignment to change a score.
    if Instant::now() >= deadline {
        return Err(AlignmentLimited);
    }
    let count = |tokens: &[Token]| tokens.iter().filter(|t| is_substantive(t)).count();
    let reused: usize = ops
        .iter()
        .filter(|op| op.tag() == DiffTag::Equal)
        .map(|op| count(&destination[op.new_range()]))
        .sum();
    if reused < params.copy_detect_min_tokens
        // A small original file can be copied into a much larger one,
        // and a large original file can be split among several copies.
        // Only aligned tokens are zero-rated either way.
        || (reused as f64) < 0.5 * count(destination).min(count(source)) as f64
    {
        return Ok(None);
    }

    let mut copied = VerifiedRanges::new();
    let mut edits = Vec::new();
    for op in ops {
        let output = op.new_range();
        let original = &source[op.old_range()];
        if op.tag() == DiffTag::Equal {
            copied.insert(
                (output.start, output.end),
                vec![CopySource {
                    path: path.to_owned(),
                    commit: base.to_owned(),
                    line_range: lines(original, 1),
                    kind: CopyKind::AlignedTokens,
                }],
            );
            continue;
        }
        let added = count(&destination[output.clone()]);
        let removed = count(original);
        edits.push(Edit {
            destination: output,
            added_tokens: if added == 0 { 0 } else { added.max(removed) },
            replaced: added != 0 && removed != 0,
            removed_tokens: if added == 0 { removed } else { 0 },
        });
    }
    Ok(Some(Adaptation {
        copied,
        edits,
        reused,
    }))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::weighted_loc::{Lang, tokenize};

    #[test]
    fn aligns_changes_without_charging_the_unchanged_context() {
        let params = CopyDetectParams {
            copy_detect_shingle_size: 3,
            copy_detect_min_tokens: 8,
            ..Default::default()
        };
        let old = tokenize(
            "fn helper() { let baseline = first * second; let total = baseline + 7; return total; }",
            Lang::C,
        );
        let new = tokenize(
            "fn helper() { let baseline = first * second; let total = baseline + 9; return total; }",
            Lang::C,
        );
        let Some(result) = align(&new, &old, "old.cc", "base", &params).unwrap() else {
            panic!("expected adaptation")
        };
        assert_eq!(result.reused, new.len() - 1);
        assert_eq!(result.edits.len(), 1);
        assert_eq!(result.edits[0].added_tokens, 1);
        assert!(result.edits[0].replaced);
        assert_eq!(new[result.edits[0].destination.start].text, "9");
        assert!(
            align(
                &tokenize(
                    "fn start() { let extra = item % scale; yield result; }",
                    Lang::C
                ),
                &old,
                "old.cc",
                "base",
                &params,
            )
            .unwrap()
            .is_none()
        );
    }
}
