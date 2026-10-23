use crate::filters::ExcludeMatcher;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Per-file comment/source/blank added/removed counts (--line-stats),
/// mirroring the Python script's `parse_unified_diff_line_stats` entries.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineStatsFile {
    pub path: String,
    pub comment_added: i64,
    pub comment_removed: i64,
    pub source_added: i64,
    pub source_removed: i64,
    pub blank_added: i64,
    pub blank_removed: i64,
}

/// Comment/source/blank classification is a heuristic, not a real
/// per-language parser: it only looks at whole-line prefixes and
/// block-comment open/close tokens, so it can be fooled by e.g. "//"
/// inside a string literal, or a block comment that opens before the
/// 3-line diff context window starts. It covers common languages well;
/// files with an unrecognized extension are always counted as "source",
/// never silently guessed at as comments.
#[derive(Debug, Clone, Copy)]
struct CommentStyle {
    line_prefixes: &'static [&'static str],
    block_start: Option<&'static str>,
    block_end: Option<&'static str>,
}

const C_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &["//"],
    block_start: Some("/*"),
    block_end: Some("*/"),
};
const HASH_ONLY: CommentStyle = CommentStyle {
    line_prefixes: &["#"],
    block_start: None,
    block_end: None,
};
const SQL_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &["--"],
    block_start: Some("/*"),
    block_end: Some("*/"),
};
const LUA_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &["--"],
    block_start: Some("--[["),
    block_end: Some("]]"),
};
const HTML_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &[],
    block_start: Some("<!--"),
    block_end: Some("-->"),
};
const CSS_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &[],
    block_start: Some("/*"),
    block_end: Some("*/"),
};
const PS_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &["#"],
    block_start: Some("<#"),
    block_end: Some("#>"),
};
const VHDL_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &["--"],
    block_start: None,
    block_end: None,
};
const INI_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &["#", ";"],
    block_start: None,
    block_end: None,
};

fn comment_styles() -> &'static HashMap<&'static str, CommentStyle> {
    static MAP: OnceLock<HashMap<&'static str, CommentStyle>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        for ext in [
            "c", "h", "cpp", "cc", "cxx", "hpp", "hxx", "java", "js", "jsx", "ts", "tsx", "go",
            "rs", "cs", "swift", "kt", "kts", "scala", "mm", "php", "proto", "v", "sv",
        ] {
            m.insert(ext, C_STYLE);
        }
        for ext in [
            "py", "rb", "sh", "bash", "zsh", "yaml", "yml", "toml", "pl", "pm", "r",
        ] {
            m.insert(ext, HASH_ONLY);
        }
        m.insert("sql", SQL_STYLE);
        m.insert("lua", LUA_STYLE);
        for ext in ["html", "htm", "xml", "vue", "svelte"] {
            m.insert(ext, HTML_STYLE);
        }
        for ext in ["css", "scss", "less"] {
            m.insert(ext, CSS_STYLE);
        }
        m.insert("ps1", PS_STYLE);
        for ext in ["vhd", "vhdl"] {
            m.insert(ext, VHDL_STYLE);
        }
        for ext in ["ini", "cfg"] {
            m.insert(ext, INI_STYLE);
        }
        m
    })
}

fn special_filenames() -> &'static HashMap<&'static str, CommentStyle> {
    static MAP: OnceLock<HashMap<&'static str, CommentStyle>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        m.insert("dockerfile", HASH_ONLY);
        m.insert("makefile", HASH_ONLY);
        m
    })
}

/// Look up the CommentStyle for a file path by its basename/extension, or
/// `None` if the extension isn't recognized (such files are always
/// classified as "source", never guessed at as comments).
fn comment_style_for_path(path: &str) -> Option<CommentStyle> {
    if path.is_empty() {
        return None;
    }
    let basename = path.rsplit('/').next().unwrap_or(path);
    let lower = basename.to_lowercase();
    if let Some(style) = special_filenames().get(lower.as_str()) {
        return Some(*style);
    }
    if let Some(idx) = basename.rfind('.') {
        let ext = basename[idx + 1..].to_lowercase();
        return comment_styles().get(ext.as_str()).copied();
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineKind {
    Blank,
    Comment,
    Source,
}

/// Classify one diff line's content (without its leading +/-/space) as
/// Blank/Comment/Source, and return the updated in-block-comment state for
/// the next line of this same file-side stream.
fn classify_line(content: &str, style: Option<CommentStyle>, in_block: bool) -> (LineKind, bool) {
    let stripped = content.trim();
    if stripped.is_empty() {
        return (LineKind::Blank, in_block);
    }
    let Some(style) = style else {
        return (LineKind::Source, in_block);
    };
    if in_block {
        if let Some(end) = style.block_end
            && stripped.contains(end)
        {
            return (LineKind::Comment, false);
        }
        return (LineKind::Comment, true);
    }
    for prefix in style.line_prefixes {
        if stripped.starts_with(prefix) {
            return (LineKind::Comment, false);
        }
    }
    if let Some(start) = style.block_start
        && stripped.starts_with(start)
    {
        let after = &stripped[start.len()..];
        let closes = style
            .block_end
            .map(|end| after.contains(end))
            .unwrap_or(false);
        return (LineKind::Comment, !closes);
    }
    (LineKind::Source, false)
}

/// Turn a diff "--- a/path" / "+++ b/path" operand into a bare path,
/// stripping the leading "a/"/"b/" git adds and any trailing tab-separated
/// timestamp some diff tools append. "/dev/null" (added/deleted files) is
/// returned unchanged.
fn strip_diff_path_prefix(raw: &str) -> String {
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
/// counts.
///
/// Two independent in-block-comment states are tracked per file: one for
/// the "old" side (removed + context lines) and one for the "new" side
/// (added + context lines), since they can be different file versions.
/// Context lines advance both states but aren't counted themselves.
pub fn parse_unified_diff_line_stats(diff_text: &str) -> Vec<LineStatsFile> {
    let mut results = Vec::new();
    let mut current: Option<LineStatsFile> = None;
    let mut old_in_block = false;
    let mut new_in_block = false;
    let mut old_style: Option<CommentStyle> = None;
    let mut new_style: Option<CommentStyle> = None;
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
                comment_style_for_path(&old_path)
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
                comment_style_for_path(&new_path)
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
                    LineKind::Comment => cur.comment_added += 1,
                    LineKind::Source => cur.source_added += 1,
                    LineKind::Blank => cur.blank_added += 1,
                }
            }
            '-' => {
                let (kind, next_block) = classify_line(content, old_style, old_in_block);
                old_in_block = next_block;
                match kind {
                    LineKind::Comment => cur.comment_removed += 1,
                    LineKind::Source => cur.source_removed += 1,
                    LineKind::Blank => cur.blank_removed += 1,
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
/// across all kept files' comment/source/blank added/removed counts.
#[derive(Debug, Clone, Copy, Default)]
pub struct LineStatsSummary {
    pub comment_added: i64,
    pub comment_removed: i64,
    pub source_added: i64,
    pub source_removed: i64,
    pub blank_added: i64,
    pub blank_removed: i64,
}

pub fn summarize_line_stats(files: &[LineStatsFile], matcher: &ExcludeMatcher) -> LineStatsSummary {
    let mut totals = LineStatsSummary::default();
    for f in files.iter().filter(|f| !matcher.is_excluded(&f.path)) {
        totals.comment_added += f.comment_added;
        totals.comment_removed += f.comment_removed;
        totals.source_added += f.source_added;
        totals.source_removed += f.source_removed;
        totals.blank_added += f.blank_added;
        totals.blank_removed += f.blank_removed;
    }
    totals
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::filters::ExcludeMatcher;

    const DIFF: &str = "diff --git a/src/foo.py b/src/foo.py\nindex 1111111..2222222 100644\n--- a/src/foo.py\n+++ b/src/foo.py\n@@ -1,6 +1,9 @@\n def foo():\n-    # old comment\n-    return 1\n+    # new comment\n+    # another comment line\n+\n+    return 2\n+    return 3\n \ndiff --git a/src/bar.js b/src/bar.js\nnew file mode 100644\nindex 0000000..3333333\n--- /dev/null\n+++ b/src/bar.js\n@@ -0,0 +1,5 @@\n+// header comment\n+function bar() {\n+  /* block\n+     comment */\n+}\n";

    #[test]
    fn classifies_python_hash_comments_and_blanks() {
        let files = parse_unified_diff_line_stats(DIFF);
        assert_eq!(files[0].path, "src/foo.py");
        assert_eq!(files[0].comment_removed, 1);
        assert_eq!(files[0].source_removed, 1);
        assert_eq!(files[0].comment_added, 2);
        assert_eq!(files[0].blank_added, 1);
        assert_eq!(files[0].source_added, 2);
    }

    #[test]
    fn classifies_c_style_line_and_block_comments_on_new_file() {
        let files = parse_unified_diff_line_stats(DIFF);
        assert_eq!(files[1].path, "src/bar.js");
        assert_eq!(files[1].comment_added, 3);
        assert_eq!(files[1].source_added, 2);
    }

    #[test]
    fn summarize_totals_across_files_and_applies_exclusions() {
        let files = parse_unified_diff_line_stats(DIFF);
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
        let files = parse_unified_diff_line_stats(diff);
        assert_eq!(files[0].source_added, 1);
        assert_eq!(files[0].comment_added, 0);
        assert_eq!(files[0].blank_added, 1);
    }

    #[test]
    fn excluded_file_does_not_contribute_to_summary() {
        let files = parse_unified_diff_line_stats(DIFF);
        let matcher = ExcludeMatcher::new(&["*.py".to_string()]).unwrap();
        let summary = summarize_line_stats(&files, &matcher);
        // only src/bar.js should remain
        assert_eq!(summary.comment_added, 3);
        assert_eq!(summary.source_added, 2);
        assert_eq!(summary.blank_added, 0);
    }
}
