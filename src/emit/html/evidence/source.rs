//! Display-only diff rows. Text is never written to the scan cache.
use crate::comments::strip_diff_path_prefix;
use crate::filters::ExcludeMatcher;
use crate::weighted_loc::{lang_for_path, parse_hunk_header, tokenize};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Serialize)]
pub(super) struct FileDiff {
    is_test: bool,
    rows: Vec<Line>,
}

#[derive(Debug, Serialize)]
struct Line {
    kind: char,
    old: Option<u32>,
    new: Option<u32>,
    text: String,
    tokens: usize,
}

pub(super) fn parse(
    diff: &str,
    allowed_paths: &[&str],
    tests: &ExcludeMatcher,
) -> BTreeMap<String, FileDiff> {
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
            cursor = allowed_paths.contains(&path.as_str()).then_some((old, new));
            if cursor.is_some() {
                let file = files.entry(path.clone()).or_insert_with(|| FileDiff {
                    is_test: tests.is_test_file(&path),
                    rows: Vec::new(),
                });
                file.rows.push(Line {
                    kind: '@',
                    old: None,
                    new: None,
                    text: line.to_owned(),
                    tokens: 0,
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
                for token in tokenize(&text, lang_for_path(path)) {
                    if token.significant
                        && let Some(line) = block.get_mut(token.line_offset)
                    {
                        line.tokens += 1;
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
