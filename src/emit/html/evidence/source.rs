//! Display-only diff rows. Text is never written to the scan cache.
use crate::comments::{CommentStyleTable, strip_diff_path_prefix};
use crate::filters::ExcludeMatcher;
use crate::weighted_loc::{classify_span, lang_for_path, parse_hunk_header, tokenize};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct FileDiff {
    pub(crate) is_test: bool,
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    has_source_text: bool,
    rows: Vec<Line>,
}

fn default_true() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

#[derive(Debug, Serialize, Deserialize)]
struct Line {
    kind: char,
    old: Option<u32>,
    new: Option<u32>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    text: String,
    tokens: usize,
    #[serde(default)]
    inline_comment_tokens: usize,
}

pub(super) fn parse(
    diff: &str,
    allowed_paths: &[&str],
    tests: &ExcludeMatcher,
) -> BTreeMap<String, FileDiff> {
    let mut files = parse_files(diff, |path| allowed_paths.contains(&path));
    for (path, file) in &mut files {
        file.is_test = tests.is_test_file(path);
    }
    files
}

/// Keep only coordinates and scoring allocation inputs, never diff text.
#[cfg(feature = "dashboard")]
pub(crate) fn parse_metadata(diff: &str) -> BTreeMap<String, FileDiff> {
    let mut files = parse_files(diff, |_| true);
    for file in files.values_mut() {
        file.has_source_text = false;
        for line in &mut file.rows {
            line.text = String::new();
        }
    }
    files
}

fn parse_files(diff: &str, allowed: impl Fn(&str) -> bool) -> BTreeMap<String, FileDiff> {
    let mut files = BTreeMap::new();
    let mut old_path = String::new();
    let mut path = String::new();
    let mut cursor = None;
    for line in diff.lines() {
        if line.starts_with("diff --git ") {
            cursor = None;
            path.clear();
            old_path.clear();
        } else if let Some((old, new)) = parse_hunk_header(line) {
            cursor = (!path.is_empty() && allowed(&path)).then_some((old, new));
            if cursor.is_some() {
                let file = files.entry(path.clone()).or_insert_with(|| FileDiff {
                    is_test: false,
                    has_source_text: true,
                    rows: Vec::new(),
                });
                file.rows.push(Line {
                    kind: '@',
                    old: None,
                    new: None,
                    text: line.to_owned(),
                    tokens: 0,
                    inline_comment_tokens: 0,
                });
            }
        } else if let Some((old, new)) = cursor.as_mut() {
            let (kind, old_line, new_line) = match line.as_bytes().first() {
                Some(b'+') => {
                    let number = *new;
                    *new += 1;
                    ('+', None, Some(number))
                }
                Some(b'-') => {
                    let number = *old;
                    *old += 1;
                    ('-', Some(number), None)
                }
                Some(b' ') => {
                    let numbers = (Some(*old), Some(*new));
                    *old += 1;
                    *new += 1;
                    (' ', numbers.0, numbers.1)
                }
                _ => continue,
            };
            if let Some(file) = files.get_mut(&path) {
                file.rows.push(Line {
                    kind,
                    old: old_line,
                    new: new_line,
                    text: line[1..].to_owned(),
                    tokens: 0,
                    inline_comment_tokens: 0,
                });
            }
        } else if let Some(header) = line.strip_prefix("--- ") {
            old_path = strip_diff_path_prefix(header);
        } else if let Some(header) = line.strip_prefix("+++ ") {
            path = strip_diff_path_prefix(header);
            if path == "/dev/null" {
                path.clone_from(&old_path);
            }
        }
    }
    let styles = CommentStyleTable::built_in();
    for (path, file) in &mut files {
        // Use the scorer's tokenizer on contiguous added lines for the
        // allocation, not character counts or uniform line weights.
        for block in file
            .rows
            .chunk_by_mut(|a, b| a.kind == '+' && b.kind == '+')
        {
            if block.first().is_some_and(|line| line.kind == '+') {
                let text = block
                    .iter()
                    .map(|line| line.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                let lang = lang_for_path(path);
                for token in tokenize(&text, lang) {
                    if token.significant
                        && let Some(line) = block.get_mut(token.line_offset)
                    {
                        line.tokens += 1;
                    }
                }
                if let Some(style) = styles.style_for_path(path) {
                    let lines: Vec<_> = block.iter().map(|line| line.text.as_str()).collect();
                    let classified = classify_span(&lines, style, Some(false), lang, &text);
                    for (line, classification) in block.iter_mut().zip(classified) {
                        if let Some(comment) = classification.inline_comment
                            && style
                                .line_prefixes
                                .iter()
                                .any(|prefix| comment.starts_with(prefix.as_str()))
                        {
                            line.inline_comment_tokens = tokenize(&comment, lang)
                                .iter()
                                .filter(|token| token.significant)
                                .count()
                                .min(line.tokens);
                        }
                    }
                }
            }
        }
    }
    files
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn counts_trailing_comment_tokens_without_treating_strings_as_comments() {
        let files = parse(
            "diff --git a/a.cc b/a.cc\n--- /dev/null\n+++ b/a.cc\n@@ -0,0 +1,4 @@\n+namespace {\n+const char *url = \"http://example\";\n+// ordinary comment\n+}  // namespace\n",
            &["a.cc"],
            &ExcludeMatcher::new(&[]).unwrap(),
        );
        let rows = &files["a.cc"].rows;
        assert_eq!((rows[1].tokens, rows[1].inline_comment_tokens), (2, 0));
        assert_eq!(rows[2].inline_comment_tokens, 0);
        assert_eq!(rows[3].inline_comment_tokens, 0);
        assert_eq!((rows[4].tokens, rows[4].inline_comment_tokens), (4, 3));
    }

    #[test]
    fn retains_diff_context_and_coordinates_without_treating_source_as_headers() {
        let files = parse(
            "diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n@@ -8,2 +8,3 @@\n keep()\n-old()\n+new()\n++++ oops\n",
            &["a.rs"],
            &ExcludeMatcher::new(&[]).unwrap(),
        );
        let lines = &files["a.rs"].rows;
        assert_eq!(lines[1].old.zip(lines[1].new), Some((8, 8)));
        assert_eq!(lines[2].old, Some(9));
        assert_eq!(lines[3].new, Some(9));
        assert!(lines[3].tokens > 0);
        assert_eq!(lines[4].text, "+++ oops");
    }
}
