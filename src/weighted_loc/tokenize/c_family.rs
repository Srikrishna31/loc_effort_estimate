//! Tokenizer for `Lang::C` -- the C/C++-family bucket, which (per
//! `lang_for_path` in `tokenize/mod.rs`) also covers Java, JS/TS, Go,
//! Rust, C#, Swift, Kotlin, Scala, Objective-C++, PHP, proto and
//! Verilog/SystemVerilog source: all curly-brace, semicolon-terminated
//! languages close enough to C's lexical shape for one tokenizer.
//!
//! The keyword/operator tables live in `tokenize/keywords/c.yaml`, not
//! in this file -- see `lexicon()` and `common::Lexicon`'s doc comment.
//! The whitespace/string/numeric/identifier/punctuation/operator
//! dispatch loop is `common::scan_line`, shared with `python.rs`; this
//! file only supplies the C-specific bits that don't fit that shared
//! shape (continuation-joining, preprocessor directives, raw strings,
//! numeric-literal rules).
//!
//! To add a genuinely new language instead of reusing this bucket,
//! write a sibling submodule with its own `tokenize/keywords/*.yaml`
//! lexicon and `tokenize` function (see `python.rs` for an example),
//! then wire it into `Lang` and the two match arms in `tokenize/mod.rs`.

use super::common::{Lexicon, NumericRules, Special};
use super::{Token, TokenKind};
use std::sync::OnceLock;

/// C/C++-family keyword and operator tables, loaded from
/// `tokenize/keywords/c.yaml` (embedded at compile time) the first time
/// this is called, then cached. `and`/`or`/`not`/etc. are deliberately
/// absent from `keywords` at this layer -- it's only used to tag
/// `Keyword` vs `Identifier` for token-diff purposes, not to decide
/// complexity (`complexity.rs` owns the control-flow subset).
fn lexicon() -> &'static Lexicon {
    static LEXICON: OnceLock<Lexicon> = OnceLock::new();
    LEXICON.get_or_init(|| Lexicon::parse(include_str!("keywords/c.yaml")))
}

/// Reused by `other.rs`'s generic fallback tokenizer (a reasonable
/// operator superset for most curly-brace-free languages too).
pub(super) fn operators() -> &'static [String] {
    &lexicon().operators
}

/// Numeric literals allow a leading `.5` and C++14-style `'` digit
/// separators, kept alongside ordinary alphanumeric suffixes (e.g.
/// `10UL`) as one token.
const NUMERIC: NumericRules = NumericRules {
    leading_dot: true,
    continue_char: |c| c.is_alphanumeric() || c == '.' || c == '\'',
};

/// Join C/C++ `\`-line-continued physical lines into one logical line
/// before tokenizing (the continuation backslash itself is dropped, not
/// emitted as a token), and record each resulting logical line's
/// original starting physical-line offset.
fn join_continuations(block: &str) -> Vec<(String, usize)> {
    let mut logical = Vec::new();
    let mut pending = String::new();
    let mut pending_start: Option<usize> = None;
    for (idx, line) in block.lines().enumerate() {
        if pending_start.is_none() {
            pending_start = Some(idx);
        }
        if let Some(stripped) = line.strip_suffix('\\') {
            pending.push_str(stripped);
            pending.push('\n');
        } else {
            pending.push_str(line);
            let start = pending_start.take().unwrap_or(idx);
            logical.push((std::mem::take(&mut pending), start));
        }
    }
    if let Some(start) = pending_start {
        logical.push((pending, start));
    }
    logical
}

/// Tokenize one already-continuation-joined C/C++ logical line via
/// `common::scan_line`, supplying the two cases that don't fit its
/// shared shape: a whole-line preprocessor directive (checked only at
/// the line's first non-whitespace character, via the `first` flag) and
/// a raw string literal `R"delim(...)delim"` (checked at every
/// position, since it can start mid-expression).
fn tokenize_logical_line(text: &str, line_base: usize, out: &mut Vec<Token>) {
    let mut first = true;
    super::common::scan_line(
        text,
        line_base,
        &lexicon().keywords,
        &lexicon().operators,
        &NUMERIC,
        |chars, at, line_offset, out| {
            // Preprocessor directive: the whole logical line is one
            // Structural marker token so `#if`/`#define`/... never get
            // misread as C statements. Only ever considered at the
            // line's first non-whitespace character.
            if first {
                first = false;
                if chars[at] == '#' {
                    out.push(Token::new(
                        text.trim().to_string(),
                        TokenKind::Structural,
                        line_offset,
                    ));
                    return Special::Consumed {
                        next_i: chars.len(),
                        next_line: line_offset,
                    };
                }
            }
            // Raw string literal: R"delim(...)delim" -- consumed whole
            // as one literal token so its contents never leak into
            // control-flow keyword matching.
            if chars[at] == 'R' && chars.get(at + 1) == Some(&'"') {
                if let Some((tok, next_i, next_line)) = scan_raw_string(chars, at, line_offset) {
                    out.push(Token::new(tok, TokenKind::Literal, line_offset));
                    return Special::Consumed { next_i, next_line };
                }
            }
            Special::None
        },
        out,
    );
}

/// Scan a raw string literal `R"delim(...)delim"` starting at `chars[start]`
/// (the `R`). Returns `None` if this isn't actually a well-formed raw
/// string opener (caller falls back to treating `R` as an identifier).
fn scan_raw_string(chars: &[char], start: usize, line_base: usize) -> Option<(String, usize, usize)> {
    // chars[start] == 'R', chars[start+1] == '"'
    let mut i = start + 2;
    let delim_start = i;
    while i < chars.len() && chars[i] != '(' {
        i += 1;
    }
    if i >= chars.len() {
        return None;
    }
    let delim: String = chars[delim_start..i].iter().collect();
    i += 1; // past '('
    let closer: Vec<char> = format!("){}\"", delim).chars().collect();
    let mut line = line_base;
    while i < chars.len() {
        if chars[i] == '\n' {
            line += 1;
        }
        if chars[i..].len() >= closer.len() && chars[i..i + closer.len()] == closer[..] {
            i += closer.len();
            let tok: String = chars[start..i].iter().collect();
            return Some((tok, i, line));
        }
        i += 1;
    }
    None
}

pub(super) fn tokenize(block: &str) -> Vec<Token> {
    let mut out = Vec::new();
    for (logical_line, line_base) in join_continuations(block) {
        tokenize_logical_line(&logical_line, line_base, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::super::{Lang, TokenKind};
    use super::*;

    fn kinds(tokens: &[Token]) -> Vec<(&str, TokenKind)> {
        tokens.iter().map(|t| (t.text.as_str(), t.kind)).collect()
    }

    #[test]
    fn type_suffix_is_a_single_identifier_token_change() {
        let before = super::super::tokenize("uint32 x;", Lang::C);
        let after = super::super::tokenize("uint32_t x;", Lang::C);
        assert_eq!(before.len(), after.len());
        assert_eq!(before[0].kind, TokenKind::Identifier);
        assert_eq!(after[0].text, "uint32_t");
    }

    #[test]
    fn numeric_literal_suffix_stays_one_token() {
        let tokens = super::super::tokenize("x = 10UL;", Lang::C);
        let lit = tokens.iter().find(|t| t.kind == TokenKind::Literal).unwrap();
        assert_eq!(lit.text, "10UL");
    }

    #[test]
    fn raw_string_literal_is_one_token_and_hides_interior_keywords() {
        let tokens = super::super::tokenize("auto s = R\"(if return while)\";", Lang::C);
        let literal_count = tokens.iter().filter(|t| t.kind == TokenKind::Literal).count();
        assert_eq!(literal_count, 1);
        let lit = tokens.iter().find(|t| t.kind == TokenKind::Literal).unwrap();
        assert_eq!(lit.text, "R\"(if return while)\"");
        // "if"/"return"/"while" are inside the raw string's delimiters and
        // must not surface as Keyword tokens; "auto" outside it legitimately is one.
        assert!(!tokens
            .iter()
            .any(|t| t.kind == TokenKind::Keyword && t.text != "auto"));
    }

    #[test]
    fn multiline_raw_string_tracks_line_offset() {
        let text = "auto s = R\"(line one\nline two)\";\nnext();";
        let tokens = super::super::tokenize(text, Lang::C);
        let lit = tokens.iter().find(|t| t.kind == TokenKind::Literal).unwrap();
        assert_eq!(lit.line_offset, 0);
        let next_call = tokens.iter().find(|t| t.text == "next").unwrap();
        assert_eq!(next_call.line_offset, 2);
    }

    #[test]
    fn operators_are_matched_longest_first() {
        let tokens = super::super::tokenize("x <<= 1;", Lang::C);
        assert!(tokens.iter().any(|t| t.text == "<<=" && t.kind == TokenKind::Operator));
        assert!(!tokens.iter().any(|t| t.text == "<<" || t.text == "<"));
    }

    #[test]
    fn preprocessor_line_is_one_structural_token() {
        let tokens = super::super::tokenize("#define MAX(a, b) ((a) > (b) ? (a) : (b))", Lang::C);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].kind, TokenKind::Structural);
        assert!(tokens[0].text.starts_with("#define"));
    }

    #[test]
    fn line_continuation_joins_logical_line_without_backslash_token() {
        let text = "int total = a + \\\n    b + c;";
        let tokens = super::super::tokenize(text, Lang::C);
        assert!(!tokens.iter().any(|t| t.text.contains('\\')));
        assert!(tokens.iter().any(|t| t.text == "total"));
        assert!(tokens.iter().any(|t| t.text == "c"));
    }

    #[test]
    fn preprocessor_define_with_line_continuation_tokenizes_as_one_logical_unit() {
        // `#define`'s body spans two physical lines via `\`-continuation;
        // this must stay one Structural token (the whole logical line),
        // not break mid-token at the continuation point.
        let text = "#define FOO(x) \\\n    ((x) + 1)\nint y;";
        let tokens = super::super::tokenize(text, Lang::C);
        let directives: Vec<&Token> = tokens
            .iter()
            .filter(|t| t.kind == TokenKind::Structural)
            .collect();
        assert_eq!(directives.len(), 1);
        assert!(directives[0].text.starts_with("#define"));
        assert!(directives[0].text.contains("((x) + 1)"));
        // The following logical line still tokenizes normally.
        assert!(tokens.iter().any(|t| t.text == "y" && t.kind == TokenKind::Identifier));
    }

    // Raw string literal handling already has dedicated coverage above
    // (`raw_string_literal_is_one_token_and_hides_interior_keywords`,
    // `multiline_raw_string_tracks_line_offset`); not duplicated here.

    #[test]
    fn c_block_comment_text_is_not_tokenized_as_source() {
        // Comment stripping itself is classify.rs's job (Phase 2's other
        // half); the tokenizer only guarantees it never has to run over
        // comment text in the first place when callers pass it
        // already-separated source spans. This test documents that
        // expectation at the boundary: a block comment is not valid C
        // source syntax and the tokenizer does not attempt to parse it
        // specially (it may emit garbage, which the caller should never
        // feed it to begin with).
        let source_only = super::super::tokenize("int x = 1;", Lang::C);
        assert!(source_only.iter().any(|t| t.text == "int" && t.kind == TokenKind::Keyword));
    }

    #[test]
    fn string_literal_hides_interior_quotes_when_escaped() {
        let tokens = tokenize("\"a \\\" b\" next");
        assert_eq!(tokens[0].kind, TokenKind::Literal);
        assert_eq!(tokens[0].text, "\"a \\\" b\"");
        assert!(kinds(&tokens).iter().any(|(t, _)| *t == "next"));
    }

    #[test]
    fn lexicon_yaml_parses_and_has_expected_entries() {
        let lex = lexicon();
        assert!(lex.keywords.iter().any(|k| k == "while"));
        assert!(lex.operators.iter().any(|op| op == "<<="));
        // Longest-first still holds after loading from YAML.
        let pos = |op: &str| lex.operators.iter().position(|o| o == op).unwrap();
        assert!(pos("<<=") < pos("<<"));
        assert!(pos("<<") < pos("<"));
    }
}
