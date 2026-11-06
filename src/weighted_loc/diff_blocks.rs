//! Replace-block diff parser (`WEIGHTED_LOC_IMPLEMENTATION_PLAN.md`
//! Phase 3, `WEIGHTED_LOC_PLAN_UPDATED.md` "Parsing: replace blocks, not
//! whole hunks"): walk a PR's unified diff and group adjacent `-`-run/
//! `+`-run pairs into [`ReplaceBlock`]s, instead of Phase 2's per-line
//! view. Each block is later Stage 1's independent token-diff unit
//! (Phase 4) -- grouping at block, not whole-hunk, granularity is what
//! keeps two unrelated edits in the same hunk from contaminating each
//! other's similarity score.
//!
//! Reuses `comments::strip_diff_path_prefix` and `comments::classify_line`
//! directly (not reimplemented) so path-stripping and comment-state
//! transition rules stay identical to `--line-stats`'s.
//!
//! `#![allow(dead_code)]`: nothing outside this module calls these yet --
//! Phase 4 is the first consumer.
#![allow(dead_code)]

use super::ExcludedCounts;
use crate::comments::{classify_line, strip_diff_path_prefix, CommentStyle, CommentStyleTable};

/// One replace block: an adjacent group of removed (`-`) then added
/// (`+`) lines within a single diff hunk, flushed on a context line, a
/// new hunk header, or a file boundary -- see the module doc and
/// `parse_replace_blocks`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReplaceBlock {
    pub file_path: String,
    /// 1-based inclusive line numbers in the old file, from the hunk's
    /// `@@` header. An empty `old_text` (pure insertion) is represented
    /// as an inverted range (`start > end`) anchored just before the
    /// insertion point, rather than a misleadingly specific single line.
    pub old_range: (u32, u32),
    pub new_range: (u32, u32),
    /// Concatenated old-side lines, newline-joined; empty for a pure
    /// insertion.
    pub old_text: String,
    /// Concatenated new-side lines, newline-joined; empty for a pure
    /// deletion.
    pub new_text: String,
    /// True if this block starts without enough preceding context (shown
    /// diff content, tracked continuously from a confirmed start) to
    /// know the in-comment/in-string lexical state confidently. Phase 9
    /// resolves this using a full file snapshot when one is available;
    /// until then this block's comment/string classification must stay
    /// `Uncertain`, never guessed -- see `classify::classify_c_style_span`.
    pub needs_context: bool,
}

/// `parse_replace_blocks`'s full result: the blocks found, plus counts of
/// whole files skipped rather than scored (Phase 3 only ever populates
/// `binary_files` here; `generated_or_vendored_files`/
/// `matching_limited_units` are later phases' job -- see
/// `ExcludedCounts`).
#[derive(Debug, Clone, Default)]
pub(crate) struct ParsedDiffBlocks {
    pub blocks: Vec<ReplaceBlock>,
    pub excluded: ExcludedCounts,
}

/// Per-file-side in-comment/in-string state, tracked as either a single
/// confirmed value or two divergent hypotheses pending resolution.
///
/// A fresh hunk's leading edge is never trusted to carry the previous
/// hunk's confirmed state across the unshown lines between hunks (that
/// gap is exactly the case `WEIGHTED_LOC_PLAN_UPDATED.md`'s "Context and
/// full file snapshots may be needed to establish lexical state" calls
/// out) -- `parse_replace_blocks` resets to `Unknown` at every hunk
/// boundary that isn't contiguous with the previous one, including the
/// very first hunk when it doesn't start at line 1. Two hypotheses
/// (`in_block = true` and `in_block = false`) are then run in parallel
/// through `classify_line`, the same technique `weighted_loc::classify`
/// uses for per-line ambiguity, until they agree on the resulting state
/// -- at which point the ambiguity has genuinely resolved (e.g. a block
/// comment's closing marker appeared) and later lines are confirmed
/// again without needing a snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SideState {
    Known(bool),
    Unknown(bool, bool),
}

impl SideState {
    /// Advance past one line's content, returning the next state and
    /// whether *this* line was itself classified while still ambiguous
    /// (i.e. `self` was `Unknown` on entry) -- the caller ORs that flag
    /// into the current block's `needs_context`.
    fn advance(self, content: &str, style: Option<&CommentStyle>) -> (Self, bool) {
        match self {
            SideState::Known(in_block) => {
                let (_, next) = classify_line(content, style, in_block);
                (SideState::Known(next), false)
            }
            SideState::Unknown(a, b) => {
                let (_, next_a) = classify_line(content, style, a);
                let (_, next_b) = classify_line(content, style, b);
                let next = if next_a == next_b {
                    SideState::Known(next_a)
                } else {
                    SideState::Unknown(next_a, next_b)
                };
                (next, true)
            }
        }
    }
}

/// Parse one hunk header (`@@ -old_start[,old_len] +new_start[,new_len] @@`
/// optionally followed by a function-context suffix) into
/// `(old_start, new_start)`. A `,len` of 0 (new/deleted file) keeps
/// `start` as git reports it (often 0); callers must not assume `start
/// >= 1` universally.
fn parse_hunk_header(line: &str) -> Option<(u32, u32)> {
    let rest = line.strip_prefix("@@ -")?;
    let (old_part, rest) = rest.split_once(' ')?;
    let rest = rest.strip_prefix('+')?;
    let new_part = match rest.split_once(' ') {
        Some((part, _)) => part,
        None => rest.strip_suffix("@@").unwrap_or(rest).trim(),
    };
    let old_start: u32 = old_part.split(',').next()?.parse().ok()?;
    let new_start: u32 = new_part.split(',').next()?.parse().ok()?;
    Some((old_start, new_start))
}

/// A block under construction: text/line-number bookkeeping before it's
/// known whether the block is empty-on-one-side (insertion/deletion) or
/// balanced (in-place replace).
struct Building {
    old_lines: Vec<String>,
    new_lines: Vec<String>,
    old_start: u32,
    new_start: u32,
    old_end: u32,
    new_end: u32,
    needs_context: bool,
}

/// Diff header/metadata line prefixes that must be explicitly recognized
/// and skipped rather than ever falling through to content-line handling
/// (`WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 3): renames, mode-only
/// changes, and the other `diff --git` preamble lines that appear before
/// `---`/`+++`/`@@`.
const SKIPPED_HEADER_PREFIXES: &[&str] = &[
    "rename from ",
    "rename to ",
    "copy from ",
    "copy to ",
    "old mode ",
    "new mode ",
    "new file mode ",
    "deleted file mode ",
    "similarity index ",
    "dissimilarity index ",
    "index ",
];

/// Walk `diff_text` (a unified diff, as returned by Bitbucket's `.../diff`
/// endpoint) into [`ReplaceBlock`]s, reusing `comments::`'s per-file/hunk
/// boundary and path-stripping conventions. See the module doc and
/// `ReplaceBlock`/`SideState` for the grouping and lexical-state-tracking
/// rules.
pub(crate) fn parse_replace_blocks(diff_text: &str, styles: &CommentStyleTable) -> ParsedDiffBlocks {
    let mut blocks = Vec::new();
    let mut excluded = ExcludedCounts::default();

    let mut file_path = String::new();
    let mut old_path = String::new();
    let mut old_style: Option<&CommentStyle> = None;
    let mut new_style: Option<&CommentStyle> = None;
    let mut old_state = SideState::Known(false);
    let mut new_state = SideState::Known(false);
    let mut skip_file = false;

    let mut old_cursor: u32 = 1;
    let mut new_cursor: u32 = 1;

    let mut building: Option<Building> = None;

    macro_rules! flush_block {
        () => {
            if let Some(b) = building.take() {
                if !b.old_lines.is_empty() || !b.new_lines.is_empty() {
                    let old_range = if b.old_lines.is_empty() {
                        (b.old_start, b.old_start.saturating_sub(1))
                    } else {
                        (b.old_start, b.old_end)
                    };
                    let new_range = if b.new_lines.is_empty() {
                        (b.new_start, b.new_start.saturating_sub(1))
                    } else {
                        (b.new_start, b.new_end)
                    };
                    blocks.push(ReplaceBlock {
                        file_path: file_path.clone(),
                        old_range,
                        new_range,
                        old_text: b.old_lines.join("\n"),
                        new_text: b.new_lines.join("\n"),
                        needs_context: b.needs_context,
                    });
                }
            }
        };
    }

    for raw_line in diff_text.lines() {
        if raw_line.starts_with("diff --git ") {
            flush_block!();
            file_path.clear();
            old_path.clear();
            old_style = None;
            new_style = None;
            old_state = SideState::Known(false);
            new_state = SideState::Known(false);
            old_cursor = 1;
            new_cursor = 1;
            skip_file = false;
            continue;
        }
        if skip_file {
            continue;
        }
        if let Some(rest) = raw_line.strip_prefix("--- ") {
            old_path = strip_diff_path_prefix(rest);
            old_style = if old_path != "/dev/null" {
                styles.style_for_path(&old_path)
            } else {
                None
            };
            continue;
        }
        if let Some(rest) = raw_line.strip_prefix("+++ ") {
            let new_path = strip_diff_path_prefix(rest);
            file_path = if new_path != "/dev/null" {
                new_path.clone()
            } else {
                old_path.clone()
            };
            new_style = if new_path != "/dev/null" {
                styles.style_for_path(&new_path)
            } else {
                old_style
            };
            continue;
        }
        if raw_line.starts_with("Binary files ") {
            flush_block!();
            excluded.binary_files += 1;
            skip_file = true;
            continue;
        }
        if SKIPPED_HEADER_PREFIXES
            .iter()
            .any(|prefix| raw_line.starts_with(prefix))
        {
            continue;
        }
        if raw_line.starts_with('\\') {
            continue; // "\ No newline at end of file"
        }
        if let Some((hunk_old_start, hunk_new_start)) = parse_hunk_header(raw_line) {
            flush_block!();
            if hunk_old_start != old_cursor {
                old_state = SideState::Unknown(true, false);
            }
            if hunk_new_start != new_cursor {
                new_state = SideState::Unknown(true, false);
            }
            old_cursor = hunk_old_start;
            new_cursor = hunk_new_start;
            continue;
        }

        let mut chars = raw_line.chars();
        let Some(prefix) = chars.next() else {
            continue;
        };
        let content = chars.as_str();

        match prefix {
            '+' => {
                let (next, uncertain) = new_state.advance(content, new_style);
                new_state = next;
                let b = building.get_or_insert_with(|| Building {
                    old_lines: Vec::new(),
                    new_lines: Vec::new(),
                    old_start: old_cursor,
                    new_start: new_cursor,
                    old_end: old_cursor,
                    new_end: new_cursor,
                    needs_context: false,
                });
                if b.new_lines.is_empty() {
                    b.new_start = new_cursor;
                }
                b.new_lines.push(content.to_string());
                b.new_end = new_cursor;
                b.needs_context |= uncertain;
                new_cursor += 1;
            }
            '-' => {
                let (next, uncertain) = old_state.advance(content, old_style);
                old_state = next;
                let b = building.get_or_insert_with(|| Building {
                    old_lines: Vec::new(),
                    new_lines: Vec::new(),
                    old_start: old_cursor,
                    new_start: new_cursor,
                    old_end: old_cursor,
                    new_end: new_cursor,
                    needs_context: false,
                });
                if b.old_lines.is_empty() {
                    b.old_start = old_cursor;
                }
                b.old_lines.push(content.to_string());
                b.old_end = old_cursor;
                b.needs_context |= uncertain;
                old_cursor += 1;
            }
            ' ' => {
                flush_block!();
                let (next_new, _) = new_state.advance(content, new_style);
                new_state = next_new;
                let (next_old, _) = old_state.advance(content, old_style);
                old_state = next_old;
                old_cursor += 1;
                new_cursor += 1;
            }
            _ => {
                // Unrecognized content inside a hunk body: flush
                // defensively rather than silently folding unknown
                // lines into the current block.
                flush_block!();
            }
        }
    }
    flush_block!();

    ParsedDiffBlocks { blocks, excluded }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn styles() -> CommentStyleTable {
        CommentStyleTable::built_in()
    }

    /// Join `lines` with `\n` (plus a trailing `\n`), exactly like a real
    /// diff. Deliberately not written as one backslash-continued string
    /// literal: Rust's `\`-newline continuation strips *all* leading
    /// whitespace on the next line, which would silently eat an intended
    /// unified-diff context-line " " prefix.
    fn diff(lines: &[&str]) -> String {
        let mut s = lines.join("\n");
        s.push('\n');
        s
    }

    #[test]
    fn multi_hunk_single_file_keeps_blocks_independent() {
        let diff = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,3 +1,3 @@",
            "-int a = 1;",
            "+int a = 2;",
            " int b;",
            "@@ -10,3 +10,3 @@",
            "-int c = 3;",
            "+int c = 4;",
            " int d;",
        ]);
        let result = parse_replace_blocks(&diff, &styles());
        assert_eq!(result.blocks.len(), 2);
        assert_eq!(result.blocks[0].old_text, "int a = 1;");
        assert_eq!(result.blocks[0].new_text, "int a = 2;");
        assert_eq!(result.blocks[1].old_text, "int c = 3;");
        assert_eq!(result.blocks[1].new_text, "int c = 4;");
        // Hunk 2 starts at line 10, not contiguous with hunk 1's end (line
        // 4) -- the gap is real (unseen lines 4-9), so needs_context is
        // set, but critically the two blocks' *text* never merged.
        assert!(result.blocks[1].needs_context);
    }

    #[test]
    fn reflow_only_hunk_is_one_block_differing_only_in_newlines() {
        let diff = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,2 +1,3 @@",
            "-foo(a, b);",
            "+foo(",
            "+    a, b);",
        ]);
        let result = parse_replace_blocks(&diff, &styles());
        assert_eq!(result.blocks.len(), 1);
        assert_eq!(result.blocks[0].old_text, "foo(a, b);");
        assert_eq!(result.blocks[0].new_text, "foo(\n    a, b);");
        // "Differing only in newlines" means differing only in
        // whitespace, full stop -- collapsing to single spaces still
        // fails here because the reflow also moved a token boundary
        // right next to whitespace it didn't have before (`foo(` / `a,`
        // become separate tokens once a newline+indent is inserted
        // between them), so the only reflow-invariant check is to drop
        // whitespace entirely rather than normalize its width.
        let normalize = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        assert_eq!(
            normalize(&result.blocks[0].old_text),
            normalize(&result.blocks[0].new_text)
        );
    }

    #[test]
    fn binary_file_is_recorded_as_excluded_not_scored() {
        let diff = diff(&[
            "diff --git a/img.png b/img.png",
            "index 1111111..2222222 100644",
            "Binary files a/img.png and b/img.png differ",
        ]);
        let result = parse_replace_blocks(&diff, &styles());
        assert!(result.blocks.is_empty());
        assert_eq!(result.excluded.binary_files, 1);
    }

    #[test]
    fn rename_only_header_produces_zero_blocks() {
        let diff = diff(&[
            "diff --git a/old.txt b/new.txt",
            "similarity index 100%",
            "rename from old.txt",
            "rename to new.txt",
        ]);
        let result = parse_replace_blocks(&diff, &styles());
        assert!(result.blocks.is_empty());
    }

    #[test]
    fn new_file_produces_one_block_with_empty_old_text() {
        let diff = diff(&[
            "diff --git a/f.py b/f.py",
            "new file mode 100644",
            "--- /dev/null",
            "+++ b/f.py",
            "@@ -0,0 +1,2 @@",
            "+def foo():",
            "+    return 1",
        ]);
        let result = parse_replace_blocks(&diff, &styles());
        assert_eq!(result.blocks.len(), 1);
        assert_eq!(result.blocks[0].old_text, "");
        assert_eq!(result.blocks[0].new_text, "def foo():\n    return 1");
        assert_eq!(result.blocks[0].file_path, "f.py");
    }

    #[test]
    fn deleted_file_produces_one_block_with_empty_new_text() {
        let diff = diff(&[
            "diff --git a/f.py b/f.py",
            "deleted file mode 100644",
            "--- a/f.py",
            "+++ /dev/null",
            "@@ -1,2 +0,0 @@",
            "-def foo():",
            "-    return 1",
        ]);
        let result = parse_replace_blocks(&diff, &styles());
        assert_eq!(result.blocks.len(), 1);
        assert_eq!(result.blocks[0].new_text, "");
        assert_eq!(result.blocks[0].old_text, "def foo():\n    return 1");
        assert_eq!(result.blocks[0].file_path, "f.py");
    }

    #[test]
    fn hunk_opening_mid_multiline_comment_sets_needs_context() {
        // old_start = 10: this hunk does not start at line 1, so there is
        // unseen leading file content whose comment-state we never
        // observed -- entry state for the old side must be Unknown, not
        // assumed `false`.
        let diff = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -10,2 +10,2 @@",
            "-   still commented */ int x = 1;",
            "+   still commented */ int x = 2;",
        ]);
        let result = parse_replace_blocks(&diff, &styles());
        assert_eq!(result.blocks.len(), 1);
        assert!(result.blocks[0].needs_context);
    }

    #[test]
    fn hunk_starting_at_line_one_is_confident_not_flagged() {
        let diff = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,1 +1,1 @@",
            "-int a = 1;",
            "+int a = 2;",
        ]);
        let result = parse_replace_blocks(&diff, &styles());
        assert_eq!(result.blocks.len(), 1);
        assert!(!result.blocks[0].needs_context);
    }

    #[test]
    fn old_and_new_ranges_use_hunk_line_numbers() {
        let diff = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -5,2 +5,3 @@",
            " int ctx;",
            "-int a = 1;",
            "+int a = 2;",
            "+int a2 = 2;",
        ]);
        let result = parse_replace_blocks(&diff, &styles());
        assert_eq!(result.blocks.len(), 1);
        assert_eq!(result.blocks[0].old_range, (6, 6));
        assert_eq!(result.blocks[0].new_range, (6, 7));
    }

    #[test]
    fn no_newline_at_end_of_file_marker_does_not_flush_or_contaminate() {
        let diff = diff(&[
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,1 +1,1 @@",
            "-int a = 1;",
            "\\ No newline at end of file",
            "+int a = 2;",
            "\\ No newline at end of file",
        ]);
        let result = parse_replace_blocks(&diff, &styles());
        assert_eq!(result.blocks.len(), 1);
        assert_eq!(result.blocks[0].old_text, "int a = 1;");
        assert_eq!(result.blocks[0].new_text, "int a = 2;");
    }
}
