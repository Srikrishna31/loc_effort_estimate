//! Content classification layered on top of `comments::classify_line`'s
//! Blank/Comment/Source state machine
//! (`WEIGHTED_LOC_PLAN_UPDATED.md` "Language-aware tokenization and
//! content classification", `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase
//! 2's other half).
//!
//! This module adds three things `comments::classify_line` does not
//! attempt on its own:
//! - Doxygen-vs-plain-comment tagging for a C/C++-style comment run.
//! - Span-level mixed source+comment data for a physical line whose
//!   *documented* classification is `Source` (matching
//!   `comments::classify_line`'s existing whole-line-prefix behavior,
//!   so `--line-stats` output never changes) but which also carries a
//!   trailing/inline comment later on the same line.
//! - Confirmed-vs-uncertain Python docstring detection, using the
//!   Phase-2 tokenizer's INDENT/NEWLINE structure to establish "first
//!   statement of a `def`/`class` body".
//! - Explicit `Uncertain` classification when the entry in-block-comment
//!   state for a span of lines (e.g. a diff hunk opening mid multi-line
//!   comment with no preceding context) cannot be established, instead
//!   of guessing.
//!
//! Comment stripping is this module's job, not the tokenizer's: the
//! C/C++ tokenizer in `tokenize/c_family.rs` assumes comments have
//! already been separated out and may emit garbage if fed comment text
//! directly (see that module's `c_block_comment_text_is_not_tokenized_as_source`
//! test). Keyword-in-string/comment exclusion for Phase 6's complexity
//! scan therefore falls out for free: it only ever looks at spans this
//! module tags `Source`.

use super::{EffortWeights, Lang, Token, TokenKind};
use crate::comments::{CommentStyle, LineKind, classify_line};

/// Confidence level for a detected Python docstring: see
/// `python_docstring_confidence`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DocConfidence {
    Confirmed,
    Uncertain,
}

/// Richer than `comments::LineKind`: documentation signals layered on
/// top of the base Blank/Comment/Source split, plus an explicit
/// `Uncertain` state for when entry lexical context is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContentKind {
    Blank,
    Source,
    /// `is_doxygen` is true for a comment run that opens with `/**`/
    /// `/*!`, consists of `///`/`//!` line comments, or contains a
    /// recognized documentation tag (`@param`, `@brief`, `@return`,
    /// `\param`, `\brief`, `\return`) anywhere in the run. Plain
    /// `//`/`/* */` comments are `is_doxygen: false`.
    Comment {
        is_doxygen: bool,
    },
    /// A Python triple-quoted string literal -- see
    /// `python_docstring_confidence` for how `confidence` is decided.
    DocString {
        confidence: DocConfidence,
    },
    /// The entry in-block-comment state for this line could not be
    /// established from the available context (e.g. a diff hunk opening
    /// mid multi-line comment with no preceding lines) -- never
    /// silently guessed as `Source` or `Comment`.
    Uncertain,
}

/// One physical line's classification: `kind` is the single documented
/// physical-line-level result (what e.g. `--line-stats`-style reporting
/// would use), `inline_comment` is additional span-level data that does
/// not change `kind` -- see the module doc's "mixed source+comment"
/// point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LineClassification {
    pub kind: ContentKind,
    /// `Some(trailing text)` when this line's documented `kind` is
    /// `Source` but it also contains a later, unquoted comment-start
    /// marker (e.g. `x = 1; // trailing note`). `None` otherwise,
    /// including for lines already classified `Comment`/`Blank`/
    /// `Uncertain` (those have no separate "source part" to speak of).
    pub inline_comment: Option<String>,
}

const DOXYGEN_PREFIXES: &[&str] = &["/**", "/*!", "///", "//!"];
const DOXYGEN_TAGS: &[&str] = &[
    "@param", "@brief", "@return", "\\param", "\\brief", "\\return",
];

/// Classify a span of physical lines (e.g. one side of a diff hunk) of
/// C/C++-style source under an explicit entry in-block-comment state:
/// `Some(in_block)` when the caller can establish it for certain (e.g.
/// tracked from the top of the file, or a hunk with enough preceding
/// context), `None` when it cannot (Phase 3's
/// `ReplaceBlock::needs_context`).
///
/// When entry state is `None`, each line is classified by running both
/// possible entry states (`in_block = true` and `in_block = false`)
/// through `comments::classify_line`'s state machine in parallel: once
/// they agree on both the resulting `LineKind` and the next line's entry
/// state, the ambiguity has resolved and later lines classify normally
/// and confidently. Lines classified before that point are
/// `ContentKind::Uncertain`, never a guess.
pub(crate) fn classify_c_style_span(
    lines: &[&str],
    style: &CommentStyle,
    entry: Option<bool>,
) -> Vec<LineClassification> {
    let resolved = resolve_line_kinds(lines, style, entry);
    let kinds = tag_doxygen_runs(lines, &resolved);
    kinds
        .into_iter()
        .zip(resolved.iter())
        .zip(lines.iter())
        .map(|((kind, resolved_kind), line)| {
            let inline_comment = if matches!(kind, ContentKind::Source)
                && *resolved_kind == Some(LineKind::Source)
            {
                find_inline_comment_start(line, style)
                    .map(|pos| line.chars().skip(pos).collect::<String>())
            } else {
                None
            };
            LineClassification {
                kind,
                inline_comment,
            }
        })
        .collect()
}

/// First pass: resolve each line's base `LineKind` (or `None` for
/// "ambiguous, entry state unknown and this line's result still depends
/// on it") via `comments::classify_line`'s existing state machine.
fn resolve_line_kinds(
    lines: &[&str],
    style: &CommentStyle,
    entry: Option<bool>,
) -> Vec<Option<LineKind>> {
    let mut resolved = Vec::with_capacity(lines.len());
    match entry {
        Some(mut in_block) => {
            for line in lines {
                let (kind, next) = classify_line(line, Some(style), in_block);
                resolved.push(Some(kind));
                in_block = next;
            }
        }
        None => {
            let mut hypothesis_a = true;
            let mut hypothesis_b = false;
            let mut converged: Option<bool> = None;
            for line in lines {
                if let Some(in_block) = converged {
                    let (kind, next) = classify_line(line, Some(style), in_block);
                    resolved.push(Some(kind));
                    converged = Some(next);
                    continue;
                }
                let (kind_a, next_a) = classify_line(line, Some(style), hypothesis_a);
                let (kind_b, next_b) = classify_line(line, Some(style), hypothesis_b);
                if kind_a == kind_b && next_a == next_b {
                    resolved.push(Some(kind_a));
                    converged = Some(next_a);
                } else {
                    resolved.push(None);
                    hypothesis_a = next_a;
                    hypothesis_b = next_b;
                }
            }
        }
    }
    resolved
}

/// Second pass: group consecutive resolved `Comment` lines into runs and
/// tag the whole run `is_doxygen: true` if any line in it opens with a
/// Doxygen marker or contains a recognized documentation tag. `Blank`/
/// `Source`/unresolved lines pass straight through.
fn tag_doxygen_runs(lines: &[&str], resolved: &[Option<LineKind>]) -> Vec<ContentKind> {
    let mut out = vec![ContentKind::Source; lines.len()];
    let mut i = 0;
    while i < lines.len() {
        match resolved[i] {
            None => {
                out[i] = ContentKind::Uncertain;
                i += 1;
            }
            Some(LineKind::Blank) => {
                out[i] = ContentKind::Blank;
                i += 1;
            }
            Some(LineKind::Source) => {
                out[i] = ContentKind::Source;
                i += 1;
            }
            Some(LineKind::Comment) => {
                let start = i;
                while i < lines.len() && resolved[i] == Some(LineKind::Comment) {
                    i += 1;
                }
                let run = &lines[start..i];
                let is_doxygen = run.iter().any(|line| {
                    let trimmed = line.trim_start();
                    DOXYGEN_PREFIXES.iter().any(|p| trimmed.starts_with(p))
                        || DOXYGEN_TAGS.iter().any(|tag| line.contains(tag))
                });
                for slot in &mut out[start..i] {
                    *slot = ContentKind::Comment { is_doxygen };
                }
            }
        }
    }
    out
}

/// Production scoring's entry point: `classify_c_style_span` plus, for
/// `Lang::Python`, the Python-docstring overlay the module doc promises
/// ("Confirmed-vs-uncertain Python docstring detection"). For any other
/// `lang` this is identical to calling `classify_c_style_span` directly
/// (`complexity.rs`'s `source_shape` still calls that one itself, since
/// it needs the un-overlaid `Source`/`Comment` split to do its own,
/// separate doc-token exclusion).
///
/// Every physical line covered by a `python_docstring_confidence` token
/// has its `kind` overridden to `ContentKind::DocString`, clearing
/// `inline_comment` (which only ever applies to a `Source` line, see
/// `LineClassification`'s doc comment). `block_text` must be the same
/// text `lines` was split from (`text.lines().collect()`), since
/// `python_docstring_confidence`'s token `line_offset`s are indices into
/// that same physical-line numbering.
pub(crate) fn classify_span(
    lines: &[&str],
    style: &CommentStyle,
    entry: Option<bool>,
    lang: Lang,
    block_text: &str,
) -> Vec<LineClassification> {
    let mut out = classify_c_style_span(lines, style, entry);
    if lang == Lang::Python {
        for (token, confidence) in python_docstring_confidence(block_text) {
            let span = token.text.matches('\n').count();
            let start = token.line_offset;
            let end = (start + span).min(out.len().saturating_sub(1));
            if start >= out.len() {
                continue;
            }
            for line in &mut out[start..=end] {
                line.kind = ContentKind::DocString { confidence };
                line.inline_comment = None;
            }
        }
    }
    out
}

/// Scan `content` (a physical line already classified `Source` by
/// `comments::classify_line`'s whole-line check) for the first
/// occurrence of one of `style`'s comment-start markers that is not
/// inside a quoted string literal -- i.e. a genuine inline/trailing
/// comment such as `x = 1; // trailing note`. Returns the 0-based
/// **character** index it starts at, or `None` if there is no such
/// marker (including when one only appears inside a `"..."`/`'...'`
/// literal, which this deliberately does not treat as a comment start).
fn find_inline_comment_start(content: &str, style: &CommentStyle) -> Option<usize> {
    let chars: Vec<char> = content.chars().collect();
    let mut in_quote: Option<char> = None;
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if let Some(q) = in_quote {
            if c == '\\' && i + 1 < chars.len() {
                i += 2;
                continue;
            }
            if c == q {
                in_quote = None;
            }
            i += 1;
            continue;
        }
        if c == '"' || c == '\'' {
            in_quote = Some(c);
            i += 1;
            continue;
        }
        let rest: String = chars[i..].iter().collect();
        if style
            .line_prefixes
            .iter()
            .any(|prefix| rest.starts_with(prefix.as_str()))
        {
            return Some(i);
        }
        if let Some(start) = style.block_start.as_deref()
            && rest.starts_with(start)
        {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Phase 7's `ArtifactTotals` rollup a `ContentKind` belongs to --
/// `None` for `ContentKind::Blank`, which still carries a factor
/// (`factor_blank`, default 0.0) but is not rolled into any of
/// `ArtifactTotals`'s named totals (there is no "blank" field there).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArtifactCategory {
    Production,
    Test,
    Comment,
    Doc,
}

/// Phase 7's content-factor lookup
/// (`WEIGHTED_IMPLEMENTATION_PLAN.md` Phase 7's table): maps one
/// line/span's `ContentKind` to the `EffortWeights` factor it scores
/// under, plus the `ArtifactTotals` bucket it rolls into (`None` for
/// `Blank`).
///
/// Two deliberate non-obvious calls, both already decided by the plan:
/// - `DocString { confidence: Uncertain }` is **not** `factor_doc`: an
///   unconfirmed triple-quoted string is ordinary string content living
///   inside `Source` until `python_docstring_confidence` actually
///   confirms it, so it scores (and rolls up) exactly like `Source`
///   rather than being given documentation credit this codebase's own
///   detector couldn't confirm.
/// - `ContentKind::Uncertain` (entry in-block-comment state could not be
///   established, see `classify_c_style_span`'s doc comment) also scores
///   as `Source`. This is not explicitly in the plan's table, but it is
///   this module's existing precedent carried forward: a line of diff
///   content must be scored as *something*, and
///   `comments::styles::CommentStyleTable` already establishes that an
///   unrecognized/unconfirmed case defaults to being counted as source,
///   never silently guessed at as the "softer" category (comment/doc).
///
/// `is_test_path` is a file-level fact (`ExcludeMatcher::is_test_file`
/// against the changed file's path), not a per-line one: every
/// `Source`/unconfirmed-docstring line in a test file scores under
/// `factor_test`/`ArtifactCategory::Test` instead of
/// `factor_production`/`ArtifactCategory::Production`. Generated/vendor
/// exclusion (`ExcludeMatcher::is_excluded`) is independent of this and
/// must be applied by the caller *before* reaching this function --
/// excluded files are dropped from scoring entirely, never passed
/// through here with some factor.
pub(crate) fn content_factor(
    kind: ContentKind,
    is_test_path: bool,
    weights: &EffortWeights,
) -> (f64, Option<ArtifactCategory>) {
    match kind {
        ContentKind::Blank => (weights.content.factor_blank, None),
        ContentKind::Source
        | ContentKind::Uncertain
        | ContentKind::DocString {
            confidence: DocConfidence::Uncertain,
        } => {
            if is_test_path {
                (weights.content.factor_test, Some(ArtifactCategory::Test))
            } else {
                (
                    weights.content.factor_production,
                    Some(ArtifactCategory::Production),
                )
            }
        }
        ContentKind::Comment { is_doxygen: false } => (
            weights.content.factor_comment,
            Some(ArtifactCategory::Comment),
        ),
        ContentKind::Comment { is_doxygen: true }
        | ContentKind::DocString {
            confidence: DocConfidence::Confirmed,
        } => (weights.content.factor_doc, Some(ArtifactCategory::Doc)),
    }
}

/// Determine Python docstring confidence for each triple-quoted-string
/// `Literal` token in `block`'s tokenization (`super::tokenize(block,
/// Lang::Python)`): `Confirmed` only when the literal is lexically the
/// very first token of the whole block (a module docstring), or the
/// first statement immediately following a `def`/`class` header's
/// `INDENT` token. Every other triple-quoted string -- including the
/// first statement of an `if`/`for`/`while`/... block, which Python
/// itself does not treat as documentation, or any string that isn't the
/// first statement of its block -- is `Uncertain`, never silently
/// promoted.
pub(crate) fn python_docstring_confidence(block: &str) -> Vec<(Token, DocConfidence)> {
    let tokens = super::tokenize(block, Lang::Python);
    let mut out = Vec::new();
    for (idx, tok) in tokens.iter().enumerate() {
        if tok.kind != TokenKind::Literal {
            continue;
        }
        if !(tok.text.starts_with("\"\"\"") || tok.text.starts_with("'''")) {
            continue;
        }
        out.push((tok.clone(), docstring_confidence_at(&tokens, idx)));
    }
    out
}

/// `idx` is a triple-quoted `Literal` token's index into `tokens`; see
/// `python_docstring_confidence`.
fn docstring_confidence_at(tokens: &[Token], idx: usize) -> DocConfidence {
    if idx == 0 {
        return DocConfidence::Confirmed;
    }
    let is_indent_before = tokens
        .get(idx - 1)
        .is_some_and(|t| t.kind == TokenKind::Structural && t.text == "INDENT");
    if !is_indent_before {
        return DocConfidence::Uncertain;
    }
    // The header logical line's own NEWLINE should sit directly before
    // the INDENT, with the header's tokens before that.
    let Some(newline_idx) = idx.checked_sub(2) else {
        return DocConfidence::Uncertain;
    };
    let is_newline = tokens
        .get(newline_idx)
        .is_some_and(|t| t.kind == TokenKind::Structural && t.text == "NEWLINE");
    if !is_newline {
        return DocConfidence::Uncertain;
    }
    // Walk back to the nearest Structural boundary (or the start of the
    // token stream) to find the header line's first token.
    let mut start = newline_idx;
    while start > 0 && tokens[start - 1].kind != TokenKind::Structural {
        start -= 1;
    }
    match tokens.get(start) {
        Some(header_first)
            if header_first.kind == TokenKind::Keyword
                && (header_first.text == "def" || header_first.text == "class") =>
        {
            DocConfidence::Confirmed
        }
        _ => DocConfidence::Uncertain,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn c_style() -> CommentStyle {
        CommentStyle {
            line_prefixes: vec!["//".to_string()],
            block_start: Some("/*".to_string()),
            block_end: Some("*/".to_string()),
        }
    }

    #[test]
    fn hunk_starting_mid_multiline_comment_with_insufficient_context_is_uncertain_not_guessed() {
        let style = c_style();
        let lines = [
            "still inside the comment",
            "end of comment */",
            "int x = 1;",
        ];
        let result = classify_c_style_span(&lines, &style, None);
        assert_eq!(result[0].kind, ContentKind::Uncertain);
        assert_eq!(result[1].kind, ContentKind::Uncertain);
        // By line 2 both "were we in a block comment" hypotheses have
        // provably converged (whichever one was true, line 1's "*/"
        // closed it), so this line is confidently Source, not a guess.
        assert_eq!(result[2].kind, ContentKind::Source);
    }

    #[test]
    fn mixed_source_and_comment_on_one_physical_line_keeps_one_classification_plus_span_data() {
        let style = c_style();
        let lines = ["x = 1; // trailing note"];
        let result = classify_c_style_span(&lines, &style, Some(false));
        // One documented physical-line classification: Source (matches
        // comments::classify_line's existing whole-line-prefix check,
        // so --line-stats behavior is unchanged).
        assert_eq!(result[0].kind, ContentKind::Source);
        // Span-level data still records the trailing comment separately.
        assert_eq!(
            result[0].inline_comment.as_deref(),
            Some("// trailing note")
        );
    }

    #[test]
    fn inline_comment_marker_inside_string_literal_is_not_misdetected_as_a_comment() {
        let style = c_style();
        let lines = ["printf(\"choose // or / for division\");"];
        let result = classify_c_style_span(&lines, &style, Some(false));
        assert_eq!(result[0].kind, ContentKind::Source);
        assert_eq!(result[0].inline_comment, None);
    }

    #[test]
    fn doxygen_block_is_tagged_separately_from_plain_comments() {
        let style = c_style();
        let doxygen_lines = ["/**", " * @brief does a thing", " */"];
        let doxygen_result = classify_c_style_span(&doxygen_lines, &style, Some(false));
        assert!(
            doxygen_result
                .iter()
                .all(|l| l.kind == ContentKind::Comment { is_doxygen: true })
        );

        let plain_lines = ["// just an explanation"];
        let plain_result = classify_c_style_span(&plain_lines, &style, Some(false));
        assert_eq!(
            plain_result[0].kind,
            ContentKind::Comment { is_doxygen: false }
        );
    }

    #[test]
    fn triple_slash_and_bang_line_comments_are_tagged_doxygen() {
        // `///` and `//!` are Doxygen's line-comment doc markers (vs.
        // plain `//`) -- see `DOXYGEN_PREFIXES`.
        let style = c_style();
        let triple_slash = ["/// Does a thing.", "/// Returns a value."];
        let result = classify_c_style_span(&triple_slash, &style, Some(false));
        assert!(
            result
                .iter()
                .all(|l| l.kind == ContentKind::Comment { is_doxygen: true })
        );

        let bang_style = ["//! Module-level docs."];
        let result = classify_c_style_span(&bang_style, &style, Some(false));
        assert!(
            result
                .iter()
                .all(|l| l.kind == ContentKind::Comment { is_doxygen: true })
        );
    }

    #[test]
    fn keyword_inside_comment_is_never_classified_as_source() {
        let style = c_style();
        let lines = ["// if this had been code it would branch"];
        let result = classify_c_style_span(&lines, &style, Some(false));
        assert_eq!(result[0].kind, ContentKind::Comment { is_doxygen: false });
    }

    #[test]
    fn python_docstring_confirmed_for_module_level_first_statement() {
        let block = "\"\"\"Module doc.\"\"\"\n";
        let results = python_docstring_confidence(block);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].1, DocConfidence::Confirmed);
    }

    #[test]
    fn python_docstring_confirmed_for_function_body_first_statement() {
        let block = "def foo():\n    \"\"\"doc\"\"\"\n    return 1\n";
        let results = python_docstring_confidence(block);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].1, DocConfidence::Confirmed);
    }

    #[test]
    fn python_docstring_uncertain_for_non_def_class_block() {
        let block = "if x:\n    \"\"\"not a docstring\"\"\"\n";
        let results = python_docstring_confidence(block);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].1, DocConfidence::Uncertain);
    }

    #[test]
    fn python_docstring_uncertain_when_not_first_statement_of_block() {
        let block = "def foo():\n    x = 1\n    \"\"\"not first\"\"\"\n";
        let results = python_docstring_confidence(block);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].1, DocConfidence::Uncertain);
    }

    fn weights() -> EffortWeights {
        EffortWeights::default()
    }

    #[test]
    fn blank_scores_factor_blank_with_no_artifact_category() {
        let (factor, category) = content_factor(ContentKind::Blank, false, &weights());
        assert_eq!(factor, weights().content.factor_blank);
        assert_eq!(category, None);
    }

    #[test]
    fn source_in_production_path_scores_production() {
        let (factor, category) = content_factor(ContentKind::Source, false, &weights());
        assert_eq!(factor, weights().content.factor_production);
        assert_eq!(category, Some(ArtifactCategory::Production));
    }

    #[test]
    fn source_in_test_path_scores_test_not_production() {
        let (factor, category) = content_factor(ContentKind::Source, true, &weights());
        assert_eq!(factor, weights().content.factor_test);
        assert_eq!(category, Some(ArtifactCategory::Test));
    }

    #[test]
    fn plain_comment_scores_factor_comment() {
        let (factor, category) = content_factor(
            ContentKind::Comment { is_doxygen: false },
            false,
            &weights(),
        );
        assert_eq!(factor, weights().content.factor_comment);
        assert_eq!(category, Some(ArtifactCategory::Comment));
    }

    #[test]
    fn doxygen_comment_scores_factor_doc_not_factor_comment() {
        let (factor, category) =
            content_factor(ContentKind::Comment { is_doxygen: true }, false, &weights());
        assert_eq!(factor, weights().content.factor_doc);
        assert_eq!(category, Some(ArtifactCategory::Doc));
    }

    #[test]
    fn confirmed_docstring_scores_factor_doc() {
        let (factor, category) = content_factor(
            ContentKind::DocString {
                confidence: DocConfidence::Confirmed,
            },
            false,
            &weights(),
        );
        assert_eq!(factor, weights().content.factor_doc);
        assert_eq!(category, Some(ArtifactCategory::Doc));
    }

    #[test]
    fn uncertain_docstring_scores_as_ordinary_source_not_factor_doc() {
        let (factor, category) = content_factor(
            ContentKind::DocString {
                confidence: DocConfidence::Uncertain,
            },
            false,
            &weights(),
        );
        assert_eq!(factor, weights().content.factor_production);
        assert_eq!(category, Some(ArtifactCategory::Production));

        // Also respects the test-path override, same as plain `Source`.
        let (factor, category) = content_factor(
            ContentKind::DocString {
                confidence: DocConfidence::Uncertain,
            },
            true,
            &weights(),
        );
        assert_eq!(factor, weights().content.factor_test);
        assert_eq!(category, Some(ArtifactCategory::Test));
    }

    #[test]
    fn uncertain_entry_state_scores_as_source_never_as_comment() {
        let (factor, category) = content_factor(ContentKind::Uncertain, false, &weights());
        assert_eq!(factor, weights().content.factor_production);
        assert_eq!(category, Some(ArtifactCategory::Production));
    }

    fn python_style() -> CommentStyle {
        CommentStyle {
            line_prefixes: vec!["#".to_string()],
            block_start: None,
            block_end: None,
        }
    }

    #[test]
    fn classify_span_overlays_confirmed_module_docstring_for_python() {
        let block = "\"\"\"Module doc.\"\"\"\nx = 1\n";
        let lines: Vec<&str> = block.lines().collect();
        let result = classify_span(&lines, &python_style(), Some(false), Lang::Python, block);
        assert_eq!(
            result[0].kind,
            ContentKind::DocString {
                confidence: DocConfidence::Confirmed
            }
        );
        assert_eq!(result[0].inline_comment, None);
        assert_eq!(result[1].kind, ContentKind::Source);
    }

    #[test]
    fn classify_span_overlays_uncertain_docstring_for_python() {
        let block = "def foo():\n    x = 1\n    \"\"\"not first\"\"\"\n";
        let lines: Vec<&str> = block.lines().collect();
        let result = classify_span(&lines, &python_style(), Some(false), Lang::Python, block);
        assert_eq!(
            result[2].kind,
            ContentKind::DocString {
                confidence: DocConfidence::Uncertain
            }
        );
    }

    #[test]
    fn classify_span_covers_every_physical_line_of_a_multiline_docstring() {
        let block = "\"\"\"Line one.\nLine two.\nLine three.\"\"\"\nx = 1\n";
        let lines: Vec<&str> = block.lines().collect();
        let result = classify_span(&lines, &python_style(), Some(false), Lang::Python, block);
        for line in &result[0..3] {
            assert_eq!(
                line.kind,
                ContentKind::DocString {
                    confidence: DocConfidence::Confirmed
                }
            );
        }
        assert_eq!(result[3].kind, ContentKind::Source);
    }

    #[test]
    fn classify_span_is_unchanged_from_classify_c_style_span_for_non_python_lang() {
        let style = c_style();
        let lines = ["// a comment", "int x = 1;"];
        let direct = classify_c_style_span(&lines, &style, Some(false));
        let via_span = classify_span(&lines, &style, Some(false), Lang::C, &lines.join("\n"));
        assert_eq!(direct, via_span);
    }
}
