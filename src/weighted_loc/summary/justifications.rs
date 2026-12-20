//! Tool annotations are charged separately from regular diff scoring.
//! Only lines on the changed side are charged; hunk context establishes
//! marker state but never contributes points.

use super::super::{Lang, ReplaceBlock, lang_for_path, parse_hunk_header};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Tool {
    Polyspace,
    Ctc,
}

#[derive(Default)]
struct Context {
    polyspace_depth: usize,
    ctc_justify: bool,
}

impl Context {
    fn classify(&mut self, line: &str) -> Option<Tool> {
        let line = line.trim();
        if matches!(line, "#pragma CTC SKIP" | "#pragma CTC ENDSKIP") {
            return Some(Tool::Ctc);
        }
        let Some(comment) = line.strip_prefix("//").map(str::trim_start) else {
            self.ctc_justify = false;
            return None;
        };
        if let Some("polyspace-begin") = comment.split_whitespace().next() {
            self.polyspace_depth += 1;
            self.ctc_justify = false;
            return Some(Tool::Polyspace);
        }
        if let Some("polyspace-end") = comment.split_whitespace().next() {
            self.polyspace_depth = self.polyspace_depth.saturating_sub(1);
            self.ctc_justify = false;
            return Some(Tool::Polyspace);
        }
        if comment.starts_with("CTC++ Justify ") {
            self.ctc_justify = true;
        }
        if self.ctc_justify {
            Some(Tool::Ctc)
        } else if self.polyspace_depth > 0 {
            Some(Tool::Polyspace)
        } else {
            None
        }
    }
}

fn classify_side(lines: &BTreeMap<u32, &str>) -> HashMap<u32, Tool> {
    let mut context = Context::default();
    let mut previous = 0;
    let mut matched = HashMap::new();
    for (&number, &line) in lines {
        if number != previous + 1 {
            // Don't infer that a block remains open across omitted context.
            context = Context::default();
        }
        if let Some(tool) = context.classify(line) {
            matched.insert(number, tool);
            if tool == Tool::Ctc
                && matches!(line.trim(), "#pragma CTC SKIP" | "#pragma CTC ENDSKIP")
                && lines
                    .get(&number.saturating_sub(1))
                    .is_some_and(|s| s.trim() == "#ifdef __CTC__")
                && lines
                    .get(&(number + 1))
                    .is_some_and(|s| s.trim() == "#endif")
            {
                matched.insert(number - 1, tool);
                matched.insert(number + 1, tool);
                if line.trim() == "#pragma CTC SKIP"
                    && let Some(reason) = number.checked_sub(2)
                    && lines
                        .get(&reason)
                        .is_some_and(|s| s.trim_start().starts_with("// Coverage:"))
                {
                    matched.entry(reason).or_insert(tool);
                }
            }
        }
        previous = number;
    }
    matched
}

type Side = BTreeMap<u32, Tool>;
type Marks = HashMap<String, (Side, Side)>;

fn markers(diff: &str, snapshots: &HashMap<String, Option<String>>) -> Marks {
    let mut marks = HashMap::new();
    let mut path = String::new();
    let mut old_path = String::new();
    let mut old = BTreeMap::new();
    let mut new = BTreeMap::new();
    let mut cursor: Option<(u32, u32)> = None;
    let mut previous_end = (1, 1);
    let mut flush = |path: &str, old: &mut BTreeMap<_, _>, new: &mut BTreeMap<_, _>| {
        if lang_for_path(path) == Lang::C {
            let a = classify_side(old).into_iter().collect();
            let b = classify_side(new).into_iter().collect();
            marks.insert(path.to_owned(), (a, b));
        }
        old.clear();
        new.clear();
    };
    for line in diff.lines() {
        if line.starts_with("diff --git ") {
            flush(&path, &mut old, &mut new);
            path.clear();
            old_path.clear();
            cursor = None;
            previous_end = (1, 1);
        } else if let Some(offsets) = parse_hunk_header(line) {
            if let Some((a, b)) = cursor {
                previous_end = (a.max(1), b.max(1));
            }
            // Fill omitted unchanged lines when we have the original file.
            // Equal gap sizes are required so a missing hunk can't shift state.
            let (a, b) = previous_end;
            let old_start = offsets.0.max(1);
            let new_start = offsets.1.max(1);
            if old_start
                .checked_sub(a)
                .is_some_and(|gap| Some(gap) == new_start.checked_sub(b))
                && let Some(Some(snapshot)) = snapshots.get(&old_path)
            {
                for (i, text) in snapshot
                    .lines()
                    .skip((a - 1) as usize)
                    .take(old_start.saturating_sub(a) as usize)
                    .enumerate()
                {
                    old.insert(a + i as u32, text);
                    new.insert(b + i as u32, text);
                }
            }
            cursor = Some(offsets);
        } else if let Some((a, b)) = cursor.as_mut() {
            if let Some(text) = line.strip_prefix(' ') {
                old.insert(*a, text);
                new.insert(*b, text);
                *a += 1;
                *b += 1;
            } else if let Some(text) = line.strip_prefix('-') {
                old.insert(*a, text);
                *a += 1;
            } else if let Some(text) = line.strip_prefix('+') {
                new.insert(*b, text);
                *b += 1;
            }
        } else if let Some(header) = line.strip_prefix("--- ") {
            old_path = crate::comments::strip_diff_path_prefix(header);
        } else if let Some(header) = line.strip_prefix("+++ ") {
            path = crate::comments::strip_diff_path_prefix(header);
            if path == "/dev/null" {
                path.clone_from(&old_path);
            }
        }
    }
    flush(&path, &mut old, &mut new);
    marks
}

/// Mask annotation text without changing diff coordinates. Cancel identical
/// old/new annotations within a replacement before counting changes.
pub(super) struct Separated {
    pub(super) totals: HashMap<String, [u64; 2]>,
    /// Retained for checks that must verify a patch against literal source.
    pub(super) original_blocks: HashMap<usize, ReplaceBlock>,
}

pub(super) fn separate(
    diff: &str,
    snapshots: &HashMap<String, Option<String>>,
    blocks: &mut [ReplaceBlock],
) -> Separated {
    let marks = markers(diff, snapshots);
    let mut totals = HashMap::new();
    let mut original_blocks = HashMap::new();
    for (index, block) in blocks.iter_mut().enumerate() {
        let Some((old, new)) = marks.get(&block.file_path) else {
            continue;
        };
        if old.is_empty() && new.is_empty() {
            continue;
        }
        let original = block.clone();
        let mut changes = HashMap::<(Tool, String), i64>::new();
        for (text, start, marks, sign) in [
            (&mut block.old_text, block.old_range.0, old, -1),
            (&mut block.new_text, block.new_range.0, new, 1),
        ] {
            if text.is_empty() || marks.is_empty() {
                continue;
            }
            let mut found = false;
            let lines = text
                .split('\n')
                .enumerate()
                .map(|(i, line)| {
                    if let Some(&tool) = marks.get(&(start + i as u32))
                        && !line.trim().is_empty()
                    {
                        *changes.entry((tool, line.trim().to_owned())).or_default() += sign;
                        found = true;
                        return " ";
                    }
                    line
                })
                .collect::<Vec<_>>()
                .join("\n");
            if found {
                *text = lines;
            }
        }
        for ((tool, _), count) in changes {
            let counts = totals.entry(block.file_path.clone()).or_insert([0, 0]);
            counts[usize::from(tool == Tool::Ctc)] += count.unsigned_abs();
        }
        if *block != original {
            original_blocks.insert(index, original);
        }
    }
    Separated { totals, original_blocks }
}
