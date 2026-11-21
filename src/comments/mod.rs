//! Classify diff lines as comment/source/blank (heuristically, per
//! `styles::CommentStyle`) and summarize the results, for the
//! `--line-stats` feature.
mod styles;

use crate::filters::ExcludeMatcher;
use serde::{Deserialize, Serialize};
pub(crate) use styles::CommentStyle;
pub use styles::CommentStyleOverride;
pub(crate) use styles::CommentStyleTable;

/// Comment/source/blank added/removed counts, shared by `LineStatsFile`
/// (one file's counts) and `LineStatsSummary` (the total across files).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "elm_codegen", derive(elm_rs::Elm, elm_rs::ElmDecode))]
pub struct LineCounts {
    pub comment_added: i64,
    pub comment_removed: i64,
    pub source_added: i64,
    pub source_removed: i64,
    pub blank_added: i64,
    pub blank_removed: i64,
}

/// Per-file comment/source/blank added/removed counts (--line-stats),
/// mirroring the Python script's `parse_unified_diff_line_stats` entries.
/// `counts` is `#[serde(flatten)]`ed so the on-disk cache's JSON shape is
/// unchanged from before this field was split out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineStatsFile {
    pub path: String,
    #[serde(flatten)]
    pub counts: LineCounts,
}

/// Promoted to `pub(crate)` so `weighted_loc::classify` can reuse this
/// state machine as the base for its own richer `ContentKind`
/// (`WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LineKind {
    Blank,
    Comment,
    Source,
}

/// Classify one diff line's content (without its leading +/-/space) as
/// Blank/Comment/Source, and return the updated in-block-comment state for
/// the next line of this same file-side stream. `pub(crate)`: reused by
/// `weighted_loc::classify` as the base state machine for its own
/// richer, documentation-aware classification.
pub(crate) fn classify_line(
    content: &str,
    style: Option<&CommentStyle>,
    in_block: bool,
) -> (LineKind, bool) {
    let stripped = content.trim();
    if stripped.is_empty() {
        return (LineKind::Blank, in_block);
    }
    let Some(style) = style else {
        return (LineKind::Source, in_block);
    };
    if in_block {
        if let Some(end) = style.block_end.as_deref()
            && stripped.contains(end)
        {
            return (LineKind::Comment, false);
        }
        return (LineKind::Comment, true);
    }
    for prefix in &style.line_prefixes {
        if stripped.starts_with(prefix.as_str()) {
            return (LineKind::Comment, false);
        }
    }
    if let Some(start) = style.block_start.as_deref()
        && stripped.starts_with(start)
    {
        let after = &stripped[start.len()..];
        let closes = style
            .block_end
            .as_deref()
            .map(|end| after.contains(end))
            .unwrap_or(false);
        return (LineKind::Comment, !closes);
    }
    (LineKind::Source, false)
}

/// Turn a diff "--- a/path" / "+++ b/path" operand into a bare path,
/// stripping the leading "a/"/"b/" git adds and any trailing tab-separated
/// timestamp some diff tools append. "/dev/null" (added/deleted files) is
/// returned unchanged. `pub(crate)`: reused directly (not reimplemented)
/// by `weighted_loc::diff_blocks` (`WEIGHTED_LOC_IMPLEMENTATION_PLAN.md`
/// Phase 3), which must agree with this module on path conventions.
pub(crate) fn strip_diff_path_prefix(raw: &str) -> String {
    let s = raw.trim().split('\t').next().unwrap_or("").to_string();
    if s == "/dev/null" {
        return s;
    }
    if let Some(stripped) = s.strip_prefix("a/").or_else(|| s.strip_prefix("b/")) {
        return stripped.to_string();
    }
    s
}

/// Parse a unified diff (as returned by Bitbucket's .../diff endpoint)
/// into one entry per file with comment/source/blank added/removed
/// counts, using `styles` to look up each file's comment style (the
/// built-in table, or the built-in table merged with any
/// `comment_styles:` config overrides — see `CommentStyleTable`).
///
/// Two independent in-block-comment states are tracked per file: one for
/// the "old" side (removed + context lines) and one for the "new" side
/// (added + context lines), since they can be different file versions.
/// Context lines advance both states but aren't counted themselves.
pub(crate) fn parse_unified_diff_line_stats(
    diff_text: &str,
    styles: &CommentStyleTable,
) -> Vec<LineStatsFile> {
    let mut results = Vec::new();
    let mut current: Option<LineStatsFile> = None;
    let mut old_in_block = false;
    let mut new_in_block = false;
    let mut old_style: Option<&CommentStyle> = None;
    let mut new_style: Option<&CommentStyle> = None;
    let mut old_path = String::new();

    macro_rules! flush {
        () => {
            if let Some(f) = current.take() {
                results.push(f);
            }
        };
    }

    for raw_line in diff_text.lines() {
        if let Some(rest) = raw_line.strip_prefix("diff --git ") {
            let _ = rest;
            flush!();
            current = Some(LineStatsFile::default());
            old_in_block = false;
            new_in_block = false;
            old_style = None;
            new_style = None;
            old_path.clear();
            continue;
        }
        let Some(cur) = current.as_mut() else {
            continue;
        };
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
            cur.path = if new_path != "/dev/null" {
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
        if raw_line.starts_with("@@") || raw_line.starts_with('\\') {
            continue; // hunk header, or "\ No newline at end of file"
        }
        let mut chars = raw_line.chars();
        let Some(prefix) = chars.next() else {
            continue;
        };
        let content = chars.as_str();
        match prefix {
            '+' => {
                let (kind, next_block) = classify_line(content, new_style, new_in_block);
                new_in_block = next_block;
                match kind {
                    LineKind::Comment => cur.counts.comment_added += 1,
                    LineKind::Source => cur.counts.source_added += 1,
                    LineKind::Blank => cur.counts.blank_added += 1,
                }
            }
            '-' => {
                let (kind, next_block) = classify_line(content, old_style, old_in_block);
                old_in_block = next_block;
                match kind {
                    LineKind::Comment => cur.counts.comment_removed += 1,
                    LineKind::Source => cur.counts.source_removed += 1,
                    LineKind::Blank => cur.counts.blank_removed += 1,
                }
            }
            _ => {
                let (_, next_new) = classify_line(content, new_style, new_in_block);
                new_in_block = next_new;
                let (_, next_old) = classify_line(content, old_style, old_in_block);
                old_in_block = next_old;
            }
        }
    }
    flush!();
    results
}

/// Totals after applying exclusion patterns (matching `summarize_diffstat`'s),
/// across all kept files' comment/source/blank added/removed counts. Never
/// serialized, so this is a plain alias rather than its own struct.
pub type LineStatsSummary = LineCounts;

pub fn summarize_line_stats(files: &[LineStatsFile], matcher: &ExcludeMatcher) -> LineStatsSummary {
    let mut totals = LineStatsSummary::default();
    for f in files.iter().filter(|f| !matcher.is_excluded(&f.path)) {
        totals.comment_added += f.counts.comment_added;
        totals.comment_removed += f.counts.comment_removed;
        totals.source_added += f.counts.source_added;
        totals.source_removed += f.counts.source_removed;
        totals.blank_added += f.counts.blank_added;
        totals.blank_removed += f.counts.blank_removed;
    }
    totals
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::filters::ExcludeMatcher;
    use std::collections::HashMap;

    const DIFF: &str = "diff --git a/src/foo.py b/src/foo.py\nindex 1111111..2222222 100644\n--- a/src/foo.py\n+++ b/src/foo.py\n@@ -1,6 +1,9 @@\n def foo():\n-    # old comment\n-    return 1\n+    # new comment\n+    # another comment line\n+\n+    return 2\n+    return 3\n \ndiff --git a/src/bar.js b/src/bar.js\nnew file mode 100644\nindex 0000000..3333333\n--- /dev/null\n+++ b/src/bar.js\n@@ -0,0 +1,5 @@\n+// header comment\n+function bar() {\n+  /* block\n+     comment */\n+}\n";

    #[test]
    fn classifies_python_hash_comments_and_blanks() {
        let styles = CommentStyleTable::built_in();
        let files = parse_unified_diff_line_stats(DIFF, &styles);
        assert_eq!(files[0].path, "src/foo.py");
        assert_eq!(files[0].counts.comment_removed, 1);
        assert_eq!(files[0].counts.source_removed, 1);
        assert_eq!(files[0].counts.comment_added, 2);
        assert_eq!(files[0].counts.blank_added, 1);
        assert_eq!(files[0].counts.source_added, 2);
    }

    #[test]
    fn classifies_c_style_line_and_block_comments_on_new_file() {
        let styles = CommentStyleTable::built_in();
        let files = parse_unified_diff_line_stats(DIFF, &styles);
        assert_eq!(files[1].path, "src/bar.js");
        assert_eq!(files[1].counts.comment_added, 3);
        assert_eq!(files[1].counts.source_added, 2);
    }

    #[test]
    fn summarize_totals_across_files_and_applies_exclusions() {
        let styles = CommentStyleTable::built_in();
        let files = parse_unified_diff_line_stats(DIFF, &styles);
        let matcher = ExcludeMatcher::new(&[]).unwrap();
        let summary = summarize_line_stats(&files, &matcher);
        assert_eq!(summary.comment_added, 5);
        assert_eq!(summary.source_added, 4);
        assert_eq!(summary.blank_added, 1);
        assert_eq!(summary.comment_removed, 1);
    }

    #[test]
    fn unrecognized_extension_is_always_source() {
        let diff = "diff --git a/data.unknownext b/data.unknownext\n--- a/data.unknownext\n+++ b/data.unknownext\n@@ -0,0 +1,2 @@\n+// not actually a comment here\n+\n";
        let styles = CommentStyleTable::built_in();
        let files = parse_unified_diff_line_stats(diff, &styles);
        assert_eq!(files[0].counts.source_added, 1);
        assert_eq!(files[0].counts.comment_added, 0);
        assert_eq!(files[0].counts.blank_added, 1);
    }

    #[test]
    fn excluded_file_does_not_contribute_to_summary() {
        let styles = CommentStyleTable::built_in();
        let files = parse_unified_diff_line_stats(DIFF, &styles);
        let matcher = ExcludeMatcher::new(&["*.py".to_string()]).unwrap();
        let summary = summarize_line_stats(&files, &matcher);
        // only src/bar.js should remain
        assert_eq!(summary.comment_added, 3);
        assert_eq!(summary.source_added, 2);
        assert_eq!(summary.blank_added, 0);
    }

    #[test]
    fn config_override_extension_is_honored_during_parsing() {
        let mut overrides = HashMap::new();
        overrides.insert(
            ".myext".to_string(),
            CommentStyleOverride {
                line_prefixes: Some(vec!["%%".to_string()]),
                block_start: None,
                block_end: None,
            },
        );
        let styles = CommentStyleTable::with_overrides(&overrides);
        let diff = "diff --git a/data.myext b/data.myext\n--- a/data.myext\n+++ b/data.myext\n@@ -0,0 +1,2 @@\n+%% a comment\n+not a comment\n";
        let files = parse_unified_diff_line_stats(diff, &styles);
        assert_eq!(files[0].counts.comment_added, 1);
        assert_eq!(files[0].counts.source_added, 1);
    }
}
