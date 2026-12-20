//! A rename can show up as an addition plus a rewrite if the PR also
//! recreates the old path as a compatibility header.
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;

use super::copy_detect::{adapt, correct};
use super::{
    EffortWeights, FileBaseline, Lang, ReplaceBlock, SpanOrigin, WeightedLocSummary, lang_for_path,
    tokenize,
};

pub(super) struct Relocation {
    source: String,
    destination: String,
    alignment: adapt::Adaptation,
}

/// Return verified pairs and replace the old-path diffs with the stub's
/// actual additions. Leave the file baselines and original diff intact.
pub(super) fn prepare(
    blocks: &mut Vec<ReplaceBlock>,
    original_blocks: &HashMap<usize, ReplaceBlock>,
    files: &[FileBaseline],
    snapshots: &HashMap<String, Option<String>>,
    base: &str,
) -> Vec<Relocation> {
    let mut by_path: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, block) in blocks.iter().enumerate() {
        by_path.entry(&block.file_path).or_default().push(index);
    }
    let added: HashSet<_> = files
        .iter()
        .filter(|file| file.is_new)
        .map(|file| file.path.as_str())
        .collect();
    let mut candidates = Vec::new();
    let mut destination_count = HashMap::new();
    for file in files
        .iter()
        .filter(|f| f.old_path.as_deref() == Some(f.path.as_str()) && !f.is_deleted)
    {
        if lang_for_path(&file.path) != Lang::C {
            continue;
        }
        let Some(indices) = by_path.get(file.path.as_str()) else {
            continue;
        };
        // Verify the stub against literal diff text, but align the
        // destination against the same masked text scoring will tokenize.
        let changes: Vec<_> = indices
            .iter()
            .map(|&index| original_blocks.get(&index).unwrap_or(&blocks[index]))
            .collect();
        // Only a newly introduced forwarding include can nominate a pair.
        let targets: HashSet<_> = changes
            .iter()
            .flat_map(|block| block.new_text.lines())
            .filter_map(include_path)
            .filter(|path| added.contains(path))
            .collect();
        let mut targets = targets.into_iter();
        let Some(target) = targets.next() else {
            continue;
        };
        if targets.next().is_some() || lang_for_path(target) != Lang::C {
            continue;
        }
        let Some(Some(original)) = snapshots.get(&file.path) else {
            continue;
        };
        if without_comments(original)
            .lines()
            .any(|line| include_path(line) == Some(target))
            || forwarding_stub(original, &changes, target).is_none()
        {
            continue;
        }
        let Some(&[destination_index]) = by_path.get(target).map(Vec::as_slice) else {
            continue;
        };
        let destination = &blocks[destination_index];
        if !destination.old_text.is_empty() || destination.new_range.0 != 1 {
            continue;
        }
        *destination_count.entry(target).or_insert(0_u32) += 1;
        candidates.push((&file.path, original, destination));
    }

    let mut relocated = Vec::new();
    let mut stubs = HashSet::new();
    for (source, original, destination) in candidates {
        if destination_count[destination.file_path.as_str()] != 1 {
            continue;
        }
        if is_forwarder_to(original, None) {
            continue;
        }
        let old_tokens = tokenize(original, Lang::C);
        let new_tokens = tokenize(&destination.new_text, Lang::C);
        let params = super::CopyDetectParams::default();
        let Ok(Some(alignment)) = adapt::align(&new_tokens, &old_tokens, source, base, &params)
        else {
            continue;
        };
        // Stronger than copy evidence: most of the original implementation
        // must be present in the new file, not just a small shared snippet.
        let original_size = old_tokens
            .iter()
            .filter(|t| t.kind != super::TokenKind::Structural)
            .count();
        if alignment.reused * 3 < original_size * 2 {
            continue;
        }
        relocated.push(Relocation {
            source: source.clone(),
            destination: destination.file_path.clone(),
            alignment,
        });
        stubs.insert(source.clone());
    }
    drop(by_path);

    blocks.retain_mut(|block| {
        if !stubs.contains(&block.file_path) {
            return true;
        }
        block.old_range = (0, 0);
        block.old_text.clear();
        !block.new_text.is_empty()
    });
    relocated
}

fn include_path(line: &str) -> Option<&str> {
    let text = line
        .trim_start()
        .strip_prefix('#')?
        .trim_start()
        .strip_prefix("include")?
        .trim_start();
    let (begin, end) = if text.starts_with('"') {
        ('"', '"')
    } else {
        ('<', '>')
    };
    Some(text.strip_prefix(begin)?.split_once(end)?.0)
}

/// Verify deleted lines against the snapshot instead of trusting a
/// similarly named file or using a stale snapshot to reconstruct a stub.
fn forwarding_stub(original: &str, changes: &[&ReplaceBlock], target: &str) -> Option<()> {
    let old: Vec<_> = original.lines().collect();
    let mut cursor = 0;
    let mut removed = 0;
    let mut output = Vec::new();
    for block in changes {
        let start = (block.old_range.0 as usize).checked_sub(1)?;
        output.extend_from_slice(old.get(cursor..start)?);
        // The parser joins lines without a terminating newline. The range
        // distinguishes a blank changed line from a side with no lines.
        let line_count =
            |(first, last): (u32, u32)| last.checked_sub(first).map_or(0, |len| len as usize + 1);
        let removed_lines = line_count(block.old_range);
        let added_lines = line_count(block.new_range);
        let end = start + removed_lines;
        if !old
            .get(start..end)?
            .iter()
            .copied()
            .eq(block.old_text.split('\n').take(removed_lines))
        {
            return None;
        }
        if added_lines > 0 && output.len() + 1 != block.new_range.0 as usize {
            return None;
        }
        removed += removed_lines;
        output.extend(block.new_text.split('\n').take(added_lines));
        cursor = end;
    }
    output.extend_from_slice(old.get(cursor..)?);
    // Comment and namespace scaffolding can dwarf a small old
    // implementation. Check what remains, not the percentage of lines
    // removed by the diff.
    if removed == 0 || output.len() > 80 || !is_forwarder_to(&output.join("\n"), Some(target)) {
        return None;
    }
    Some(())
}

fn without_comments(text: &str) -> std::borrow::Cow<'_, str> {
    // Match quoted text first so comment delimiters inside literals or
    // quoted include paths cannot hide tokens from the verifier.
    #[allow(clippy::expect_used)]
    static COMMENTS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#""(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|(?P<comment>//[^\n]*|(?s:/\*.*?\*/))"#,
        )
        .expect("valid C comment pattern")
    });
    COMMENTS.replace_all(text, |captures: &regex::Captures<'_>| {
        if let Some(comment) = captures.name("comment") {
            // A comment separates tokens and can span directive boundaries.
            format!(" {}", "\n".repeat(comment.as_str().matches('\n').count()))
        } else {
            captures[0].to_owned()
        }
    })
}

/// Accept only directives used by forwarding headers, namespaces, and
/// using declarations. In particular, a header that still owns a class,
/// function, storage definition, or value macro is not a stub.
fn is_forwarder_to(text: &str, target: Option<&str>) -> bool {
    use super::TokenKind::{Identifier, Structural};
    // C splices physical lines before recognizing comments. Decline
    // continuations rather than treating a commented-out include as live.
    if text.lines().any(|line| line.trim_end().ends_with('\\')) {
        return false;
    }
    let tokens = tokenize(&without_comments(text), Lang::C);
    let mut tail = tokens.as_slice();
    let mut matched_target = target.is_none();
    while let Some((token, rest)) = tail.split_first() {
        tail = rest;
        if token.kind == Structural {
            let directive = token.text.trim();
            if let Some(path) = include_path(directive) {
                matched_target |= Some(path) == target;
                continue;
            }
            let Some(directive) = directive.strip_prefix('#') else {
                return false;
            };
            let parts: Vec<_> = directive.split_whitespace().collect();
            if !matches!(
                parts.as_slice(),
                ["pragma", "once"] | ["ifndef" | "define", _] | ["endif"]
            ) {
                return false;
            }
        } else if token.text == "}" {
            continue;
        } else if token.text == "namespace" || token.text == "using" {
            let namespace = token.text == "namespace";
            let Some(end) = tail
                .iter()
                .position(|t| t.text == if namespace { "{" } else { ";" })
            else {
                return false;
            };
            if end == 0
                || !tail[..end].iter().all(|t| {
                    t.kind == Identifier
                        || t.text == ":"
                        || (!namespace && matches!(t.text.as_str(), "=" | "namespace"))
                })
            {
                return false;
            }
            tail = &tail[end + 1..];
        } else {
            return false;
        }
    }
    matched_target
}

impl Relocation {
    pub(super) fn involves(&self, path: &str) -> bool {
        self.source == path || self.destination == path
    }

    pub(super) fn is_stub(&self, path: &str) -> bool {
        self.source == path
    }

    pub(super) fn score(self, summary: &mut WeightedLocSummary, weights: &EffortWeights) {
        let Some(index) =
            summary.metadata.unresolved_spans.iter().position(|span| {
                span.origin == SpanOrigin::New && span.file_path == self.destination
            })
        else {
            return;
        };
        let span = summary.metadata.unresolved_spans[index].clone();
        let attribution = summary
            .metadata
            .block_content_ratios
            .iter()
            .find(|r| r.file_path == span.file_path && r.new_range == span.line_range)
            .cloned();
        if attribution.is_some_and(|ratio| {
            correct::apply_reuse(
                summary,
                &span,
                self.alignment.copied,
                Some(&self.alignment.edits),
                weights,
                &ratio,
                correct::Reuse::Relocation(&self.source),
            )
        }) {
            summary
                .metadata
                .unresolved_spans
                .retain(|span| span.file_path != self.source && span.file_path != self.destination);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forwarder_may_keep_scaffolding_but_not_implementation() {
        let shim = "/* compatibility header */\n#ifndef API_H\n#define API_H\n#include \"new/api.h\"\nnamespace old {\nusing Item = new_api::Item;\n} // namespace old\n#endif\n";
        assert!(is_forwarder_to(shim, None));
        assert!(is_forwarder_to(shim, Some("new/api.h")));
        assert!(!is_forwarder_to(shim, Some("other/api.h")));
        assert!(!is_forwarder_to(
            "/*\n#include \"new/api.h\"\n*/",
            Some("new/api.h")
        ));
        assert!(!is_forwarder_to(
            "// continuation \\\n#include \"new/api.h\"",
            Some("new/api.h")
        ));
        for extra in [
            "inline int version() { return 1; }",
            "class Item {};",
            "#define VERSION 1",
        ] {
            assert!(!is_forwarder_to(&format!("{shim}{extra}\n"), None));
        }
    }

    #[test]
    fn reconstructs_a_stub_from_multiple_blocks_that_end_with_blank_lines() {
        let original = "struct Impl {};\n\n// compatibility\nint method();\n";
        let first = ReplaceBlock {
            file_path: "api.h".into(),
            old_range: (1, 2),
            new_range: (1, 2),
            old_text: "struct Impl {};\n".into(),
            new_text: "#include \"new/api.h\"\n".into(),
            needs_context: false,
        };
        let last = ReplaceBlock {
            file_path: "api.h".into(),
            old_range: (4, 4),
            new_range: (4, 3),
            old_text: "int method();".into(),
            new_text: String::new(),
            needs_context: false,
        };
        assert!(forwarding_stub(original, &[&first, &last], "new/api.h").is_some());
        assert!(forwarding_stub(original, &[&first], "new/api.h").is_none());
    }
}
