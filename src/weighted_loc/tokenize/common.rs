//! Scanning primitives shared by more than one language submodule
//! (`c_family`, `python`, `other`): identifier character classes, a
//! shared punctuation set, longest-first operator matching, quoted
//! string scanning, the built-in per-language keyword/operator
//! `Lexicon` loader, and `scan_line` -- the generic
//! whitespace/string/numeric/identifier/punctuation/operator dispatch
//! loop both `c_family::tokenize_logical_line` and
//! `python::tokenize_logical_line` drive, parameterized by each
//! language's own keyword/operator tables, its numeric-literal rules,
//! and a `try_special` hook for whatever doesn't fit this shared shape
//! (C's raw strings and whole-line preprocessor directives; Python's
//! line comments and triple-quoted strings). Nothing here is mandatory
//! for a new language module to use -- it may reuse these, reuse only
//! `Lexicon`/`scan_line`, or define its own from scratch.

use super::{Token, TokenKind};
use serde::Deserialize;

/// Punctuation shared by every tokenizer in this module today. A
/// language with different bracket/punctuation conventions is free to
/// define its own set instead of using this one.
pub(super) const PUNCTUATION: &[char] = &['(', ')', '{', '}', '[', ']', ',', ';', ':'];

pub(super) fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

pub(super) fn is_ident_continue(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub(super) fn match_operator<'a>(chars: &[char], at: usize, ops: &'a [String]) -> Option<&'a str> {
    for op in ops {
        let op_chars: Vec<char> = op.chars().collect();
        if at + op_chars.len() <= chars.len() && chars[at..at + op_chars.len()] == op_chars[..] {
            return Some(op.as_str());
        }
    }
    None
}

/// Scan a `"..."` or `'...'` literal starting at `chars[start]` (the
/// opening quote), honoring backslash escapes and not terminating early
/// on an escaped quote. Returns the literal text, the index just past
/// its closing quote (or end of input if unterminated), and the
/// `line_offset` after any embedded newlines (unterminated single-line
/// literals cannot legitimately span lines in C, but we still advance
/// defensively rather than panic on malformed input).
pub(super) fn scan_quoted(
    chars: &[char],
    start: usize,
    quote: char,
    line_base: usize,
) -> (String, usize, usize) {
    let mut i = start + 1;
    let mut line = line_base;
    while i < chars.len() {
        match chars[i] {
            '\\' if i + 1 < chars.len() => {
                i += 2;
            }
            '\n' => {
                line += 1;
                i += 1;
            }
            c if c == quote => {
                i += 1;
                break;
            }
            _ => i += 1,
        }
    }
    let tok: String = chars[start..i].iter().collect();
    (tok, i, line)
}

/// One language's keyword/operator tables, loaded from its
/// `tokenize/keywords/<language>.yaml` file and embedded into the
/// binary at compile time via `include_str!` (see
/// `c_family::lexicon`/`python::lexicon`) -- editing the keyword or
/// operator list means editing that YAML file, not a Rust array
/// literal, with no runtime file dependency added. `operators` must
/// stay in longest-first order (each YAML file's own comment says so);
/// this is not re-sorted on load.
#[derive(Debug, Deserialize)]
pub(super) struct Lexicon {
    pub keywords: Vec<String>,
    pub operators: Vec<String>,
}

impl Lexicon {
    // Guaranteed Ok: `yaml` is always one of this crate's own
    // `tokenize/keywords/*.yaml` files, embedded at compile time via
    // `include_str!` -- a parse failure here can only mean a checked-in
    // config file is malformed, a build-time bug surfaced the moment
    // any test in this module runs (both `c_family::lexicon()` and
    // `python::lexicon()` are exercised by their modules' existing
    // tests), not a runtime failure mode worth propagating a `Result`
    // for.
    #[allow(clippy::expect_used)]
    pub(super) fn parse(yaml: &str) -> Lexicon {
        serde_yaml::from_str(yaml).expect("built-in tokenizer lexicon YAML")
    }
}

/// Outcome of a language's `try_special` hook at the current scan
/// position, called once per non-whitespace character not already
/// claimed by `scan_line`'s own string/numeric/identifier handling: see
/// `c_family.rs`'s preprocessor-directive/raw-string handling and
/// `python.rs`'s comment/triple-quoted-string handling for the two
/// cases that exist today.
pub(super) enum Special {
    /// Not this language's special case at this position -- fall
    /// through to `scan_line`'s shared string/numeric/identifier/
    /// punctuation/operator dispatch below.
    None,
    /// Already pushed whatever token(s) belong here onto `out`; resume
    /// scanning at `next_i`/`next_line`.
    Consumed { next_i: usize, next_line: usize },
    /// Consumed the rest of `chars` as one token representing an
    /// unterminated construct (so far only Python's triple-quoted
    /// string); `scan_line` stops immediately and reports this via its
    /// own `bool` return so the caller's `tokenize` loop can fold in
    /// more physical lines before re-tokenizing.
    UnterminatedTail,
}

/// Numeric-literal lexing rules that differ just enough between C
/// (leading `.5`, trailing `'` digit-separators) and Python (no leading
/// dot, trailing `_` separators) to parameterize rather than duplicate
/// the whole scan.
pub(super) struct NumericRules {
    /// Whether `.` followed by a digit starts a numeric literal (C:
    /// `true`; Python requires a leading digit, so `false`).
    pub leading_dot: bool,
    /// Whether a character continues an already-started numeric
    /// literal (beyond plain alphanumerics/`.`, which both languages
    /// always allow).
    pub continue_char: fn(char) -> bool,
}

/// Shared token-scanning engine driving both
/// `c_family::tokenize_logical_line` and
/// `python::tokenize_logical_line`: skip whitespace/newlines, give
/// `try_special` first refusal at each remaining position, then (if it
/// declined) dispatch quoted-string, numeric-literal, identifier/
/// keyword, punctuation and longest-first operator matching, identically
/// for every caller. Each language supplies its own `keywords`/
/// `operators` tables, its own `numeric` rules, and its own
/// `try_special` hook for whatever doesn't fit this shared shape.
/// Returns `true` if `try_special` ever reported
/// `Special::UnterminatedTail` (Python's only use of it; C's hook never
/// produces it, so `c_family` ignores this return value).
#[allow(clippy::too_many_arguments)] // One shared engine threading every axis
// the two tokenizers vary on (keyword/operator tables, numeric rules,
// the per-language special-case hook) -- fewer parameters would mean
// hardcoding one language's choice back into this "shared" engine.
pub(super) fn scan_line(
    text: &str,
    line_base: usize,
    keywords: &[String],
    operators: &[String],
    numeric: &NumericRules,
    mut try_special: impl FnMut(&[char], usize, usize, &mut Vec<Token>) -> Special,
    out: &mut Vec<Token>,
) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    let mut line_offset = line_base;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            line_offset += 1;
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match try_special(&chars, i, line_offset, out) {
            Special::Consumed { next_i, next_line } => {
                i = next_i;
                line_offset = next_line;
                continue;
            }
            Special::UnterminatedTail => return true,
            Special::None => {}
        }
        // String/char literal (including escapes), consumed whole.
        if c == '"' || c == '\'' {
            let (tok, next_i, next_line) = scan_quoted(&chars, i, c, line_offset);
            out.push(Token::new(tok, TokenKind::Literal, line_offset));
            i = next_i;
            line_offset = next_line;
            continue;
        }
        // Numeric literal, including suffixes/separators as part of the
        // same token (language-specific via `numeric.continue_char`).
        if c.is_ascii_digit()
            || (numeric.leading_dot
                && c == '.'
                && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
        {
            let start = i;
            i += 1;
            while i < chars.len() && (numeric.continue_char)(chars[i]) {
                i += 1;
            }
            let tok: String = chars[start..i].iter().collect();
            out.push(Token::new(tok, TokenKind::Literal, line_offset));
            continue;
        }
        if is_ident_start(c) {
            let start = i;
            i += 1;
            while i < chars.len() && is_ident_continue(chars[i]) {
                i += 1;
            }
            let tok: String = chars[start..i].iter().collect();
            let kind = if keywords.iter().any(|k| k == &tok) {
                TokenKind::Keyword
            } else {
                TokenKind::Identifier
            };
            out.push(Token::new(tok, kind, line_offset));
            continue;
        }
        if PUNCTUATION.contains(&c) {
            out.push(Token::new(c.to_string(), TokenKind::Punctuation, line_offset));
            i += 1;
            continue;
        }
        if let Some(op) = match_operator(&chars, i, operators) {
            let len = op.chars().count();
            let op_text = op.to_string();
            out.push(Token::new(op_text, TokenKind::Operator, line_offset));
            i += len;
            continue;
        }
        // Unrecognized character: emit as a single-char punctuation token
        // rather than silently dropping it.
        out.push(Token::new(c.to_string(), TokenKind::Punctuation, line_offset));
        i += 1;
    }
    false
}
