//! Verify exact cross-file subranges before ordinary hunk-level scoring.
//! A unique window nominates a range; overlapping windows on the same
//! alignment are merged. Each source and destination line is used once.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;

use super::{EffortWeights, Lang, ReplaceBlock, lang_for_path, tokenize};
use crate::weighted_loc::move_detect::is_substantive;

const WINDOW: usize = 8;

type Site = (usize, usize);

fn unique_windows<'a>(lines: &[Vec<&'a str>]) -> HashMap<[&'a str; WINDOW], Option<Site>> {
    let mut index = HashMap::new();
    for (block, lines) in lines.iter().enumerate() {
        for (start, window) in lines.windows(WINDOW).enumerate() {
            let key = std::array::from_fn(|i| window[i]);
            index
                .entry(key)
                .and_modify(|site| *site = None)
                .or_insert(Some((block, start)));
        }
    }
    index
}

pub(super) struct Extractions {
    /// Matched pure blocks appended in old/new pairs after ordinary scoring input.
    pub(super) paired_blocks: Vec<ReplaceBlock>,
    /// Original touched-line counts for files whose blocks were split.
    pub(super) touched_lines: HashMap<String, u64>,
}

pub(super) fn carve(
    blocks: &mut Vec<ReplaceBlock>,
    new_paths: &HashSet<&str>,
    renamed_paths: &HashSet<&str>,
    weights: &EffortWeights,
) -> Extractions {
    if !new_paths.iter().any(|path| lang_for_path(path) == Lang::C) {
        return Extractions {
            paired_blocks: Vec::new(),
            touched_lines: HashMap::new(),
        };
    }
    let old: Vec<Vec<_>> = blocks
        .iter()
        .map(|b| side_lines(&b.old_text, b.old_range))
        .collect();
    let new: Vec<Vec<_>> = blocks
        .iter()
        .map(|b| side_lines(&b.new_text, b.new_range))
        .collect();
    let old_index = unique_windows(&old);
    let new_index = unique_windows(&new);
    let mut seeds = Vec::new();
    for (key, from) in old_index {
        let (Some((a, i)), Some(Some((b, j)))) = (from, new_index.get(&key).copied()) else {
            continue;
        };
        let source = &blocks[a].file_path;
        let target = &blocks[b].file_path;
        // Keep rename scoring separate. Restrict masking to C-family
        // files, where blank lines don't produce indentation tokens.
        if source != target
            && new_paths.contains(target.as_str())
            && !renamed_paths.contains(source.as_str())
            && lang_for_path(source) == Lang::C
            && lang_for_path(target) == Lang::C
        {
            seeds.push((a, b, j as i64 - i as i64, i, j));
        }
    }
    seeds.sort_unstable();
    let mut runs = Vec::new();
    for (a, b, diagonal, i, j) in seeds {
        if let Some((pa, pb, pd, _, _, end)) = runs.last_mut()
            && (*pa, *pb, *pd) == (a, b, diagonal)
            && i < *end
        {
            *end = i + WINDOW;
        } else {
            runs.push((a, b, diagonal, i, j, i + WINDOW));
        }
    }
    // Longest verified range gets priority when two different alignments overlap.
    runs.sort_unstable_by_key(|&(a, b, _, i, j, end)| (std::cmp::Reverse(end - i), a, b, i, j));
    let mut removals: BTreeMap<usize, Vec<Range<usize>>> = BTreeMap::new();
    let mut additions: BTreeMap<usize, Vec<Range<usize>>> = BTreeMap::new();
    let mut paired_blocks = Vec::new();
    for (a, b, _, i, j, end) in runs {
        let removed = i..end;
        let added = j..j + removed.len();
        if overlaps(removals.get(&a), &removed) || overlaps(additions.get(&b), &added) {
            continue;
        }
        // The ordinary matcher already handles full pure-to-pure matches.
        if new[a].is_empty() && removed.len() == old[a].len() && added.len() == new[b].len() {
            continue;
        }
        let text = old[a][removed.clone()].join("\n");
        let tokens = tokenize(&text, Lang::C);
        let substantive = tokens.iter().filter(|t| is_substantive(t));
        if substantive.clone().count() < weights.move_detect.move_min_tokens
            || substantive.map(|t| &t.text).collect::<HashSet<_>>().len()
                < weights.move_detect.move_min_distinct_tokens
        {
            continue;
        }
        paired_blocks.push(pure_block(&blocks[a], &old[a], removed.clone(), true));
        paired_blocks.push(pure_block(&blocks[b], &new[b], added.clone(), false));
        removals.entry(a).or_default().push(removed);
        additions.entry(b).or_default().push(added);
    }

    if paired_blocks.is_empty() {
        return Extractions {
            paired_blocks,
            touched_lines: HashMap::new(),
        };
    }
    let affected: HashSet<_> = removals
        .keys()
        .chain(additions.keys())
        .map(|&id| blocks[id].file_path.as_str())
        .collect();
    let mut touched_lines = HashMap::new();
    let mut residuals = Vec::with_capacity(blocks.len());
    for (id, block) in blocks.iter().enumerate() {
        if affected.contains(block.file_path.as_str()) {
            // Same convention as Step C: use the old side for a pure deletion.
            let text = if block.new_text.is_empty() {
                &block.old_text
            } else {
                &block.new_text
            };
            *touched_lines.entry(block.file_path.clone()).or_default() +=
                text.lines().count() as u64;
        }
        if let Some(ranges) = removals.remove(&id) {
            if new[id].is_empty() {
                residuals.extend(
                    gaps(old[id].len(), ranges).map(|r| pure_block(block, &old[id], r, true)),
                );
            } else {
                // Keep the remaining old text aligned with the original hunk.
                // Masked lines have no tokens and are priced in the move blocks.
                let mut lines = old[id].clone();
                for range in ranges {
                    lines[range].fill("");
                }
                residuals.push(ReplaceBlock {
                    old_text: lines.join("\n"),
                    ..block.clone()
                });
            }
        } else if let Some(ranges) = additions.remove(&id) {
            residuals
                .extend(gaps(new[id].len(), ranges).map(|r| pure_block(block, &new[id], r, false)));
        } else {
            residuals.push(block.clone());
        }
    }
    *blocks = residuals;
    Extractions {
        paired_blocks,
        touched_lines,
    }
}

fn side_lines(text: &str, range: (u32, u32)) -> Vec<&str> {
    if range.0 > range.1 {
        Vec::new()
    } else {
        text.split('\n').collect()
    }
}

fn overlaps(ranges: Option<&Vec<Range<usize>>>, next: &Range<usize>) -> bool {
    ranges.is_some_and(|ranges| {
        ranges
            .iter()
            .any(|r| r.start < next.end && next.start < r.end)
    })
}

fn gaps(len: usize, mut ranges: Vec<Range<usize>>) -> impl Iterator<Item = Range<usize>> {
    ranges.sort_unstable_by_key(|r| r.start);
    let mut end = 0;
    ranges
        .into_iter()
        .chain(std::iter::once(len..len))
        .filter_map(move |r| {
            let gap = end..r.start;
            end = r.end;
            (!gap.is_empty()).then_some(gap)
        })
}

fn pure_block(
    block: &ReplaceBlock,
    lines: &[&str],
    range: Range<usize>,
    old: bool,
) -> ReplaceBlock {
    let start = if old {
        block.old_range.0
    } else {
        block.new_range.0
    };
    let coordinates = (start + range.start as u32, start + range.end as u32 - 1);
    let needs_context = block.needs_context || range.start != 0;
    let text = lines[range].join("\n");
    let (old_range, old_text, new_range, new_text) = if old {
        (coordinates, text, (1, 0), String::new())
    } else {
        ((1, 0), String::new(), coordinates, text)
    };
    ReplaceBlock {
        file_path: block.file_path.clone(),
        old_range,
        new_range,
        old_text,
        new_text,
        needs_context,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_destinations_do_not_claim_the_same_source() {
        let body = (0..WINDOW)
            .map(|i| format!("int value_{i} = {i};"))
            .collect::<Vec<_>>()
            .join("\n");
        let block = |path: &str, old: bool| ReplaceBlock {
            file_path: path.into(),
            old_range: if old { (1, WINDOW as u32) } else { (1, 0) },
            new_range: if old { (1, 0) } else { (1, WINDOW as u32 + 1) },
            old_text: if old { body.clone() } else { String::new() },
            new_text: if old {
                String::new()
            } else {
                format!("/* Header */\n{body}")
            },
            needs_context: false,
        };
        let mut blocks = vec![
            block("old.c", true),
            block("a.c", false),
            block("b.c", false),
        ];
        let before = blocks.clone();
        let scored = carve(
            &mut blocks,
            &HashSet::from(["a.c", "b.c"]),
            &HashSet::new(),
            &EffortWeights::default(),
        );
        assert!(scored.paired_blocks.is_empty());
        assert_eq!(blocks, before);
    }
}
