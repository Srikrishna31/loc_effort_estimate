//! Tokenizer for `Lang::Python`, including an approximate
//! `INDENT`/`DEDENT` structural-token pass over leading whitespace.
//!
//! To add a genuinely new language instead of extending this one, write
//! a sibling submodule with its own `KEYWORDS`/`OPERATORS` tables and
//! `tokenize` function, then wire it into `Lang` and the two match arms
//! in `tokenize/mod.rs`.

use super::common::{is_ident_start, is_ident_continue, match_operator, scan_quoted, PUNCTUATION};
use super::{Token, TokenKind};

/// Python keywords, kept as a distinct set from `c_family::KEYWORDS` --
/// in particular `and`/`or`/`not` are plain `Keyword` tokens here, never
/// mapped onto C's `&&`/`||`/`!` (Phase 6's Python complexity scan must
/// look them up separately).
pub(super) const KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class",
    "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if",
    "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try",
    "while", "with", "yield",
];

/// A reduced operator set compared to `c_family::OPERATORS` (no `->`,
/// `::`, etc.), longest-first.
pub(super) const OPERATORS: &[&str] = &[
    "**=", "//=", "<<=", ">>=", "**", "//", "<<", ">>", "<=", ">=", "==", "!=", ":=", "->", "+=",
    "-=", "*=", "/=", "%=", "&=", "|=", "^=", "+", "-", "*", "/", "%", "&", "|", "^", "~", "<",
    ">", "=", ".",
];

/// Leading-whitespace width of a physical line, counting tabs as 8
/// columns (matching common editor convention; this is an approximation,
/// not a real Python lexer's tokenize-module-accurate indentation model).
fn indent_width(line: &str) -> usize {
    let mut width = 0;
    for c in line.chars() {
        match c {
            ' ' => width += 1,
            '\t' => width += 8 - (width % 8),
            _ => break,
        }
    }
    width
}

/// Net bracket depth delta contributed by a line's tokens, used to track
/// "are we inside unbalanced `()`/`[]`/`{}`" across physical lines so a
/// continuation line never emits a spurious `INDENT`/`DEDENT`.
fn bracket_delta(tokens: &[Token]) -> i64 {
    let mut delta = 0i64;
    for t in tokens {
        if t.kind == TokenKind::Punctuation {
            match t.text.as_str() {
                "(" | "[" | "{" => delta += 1,
                ")" | "]" | "}" => delta -= 1,
                _ => {}
            }
        }
    }
    delta
}

/// Tokenize one logical line of Python source (possibly spanning several
/// physical lines joined by `\n`, e.g. a bracket- or backslash-continued
/// statement, or text containing a multi-line triple-quoted string).
/// `line_base` is the physical-line offset of the first character;
/// `line_offset` advances every time an embedded `\n` is crossed so
/// tokens on later physical lines of the same logical line still map
/// back to their real line.
///
/// Returns `true` if `text` ends partway through an unterminated
/// triple-quoted string (no closing `"""`/`'''` found before the end of
/// `text`) -- the caller must treat this as "still continuing" and feed
/// more physical lines in before re-tokenizing, the same way it already
/// does for open brackets/trailing backslashes.
fn tokenize_logical_line(text: &str, line_base: usize, out: &mut Vec<Token>) -> bool {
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
        if c == '#' {
            // Rest of this physical line is a comment, not source tokens
            // -- skip to the next embedded newline (if any).
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        // Triple-quoted string literal, consumed whole as one literal
        // token, including any indentation-looking whitespace inside it.
        if (c == '"' || c == '\'') && matches_triple(&chars, i, c) {
            match scan_python_triple(&chars, i, c, line_offset) {
                Some((tok, next_i, next_line)) => {
                    out.push(Token::new(tok, TokenKind::Literal, line_offset));
                    i = next_i;
                    line_offset = next_line;
                    continue;
                }
                None => {
                    // No closing triple-quote before end of text: consume
                    // the rest as one (open) literal and signal the
                    // caller to keep accumulating physical lines, rather
                    // than falling through to single-quote handling below
                    // (which would misread the first two quote chars as
                    // an empty string literal).
                    let tok: String = chars[i..].iter().collect();
                    out.push(Token::new(tok, TokenKind::Literal, line_offset));
                    return true;
                }
            }
        }
        if c == '"' || c == '\'' {
            let (tok, next_i, next_line) = scan_quoted(&chars, i, c, line_offset);
            out.push(Token::new(tok, TokenKind::Literal, line_offset));
            i = next_i;
            line_offset = next_line;
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '.' || chars[i] == '_')
            {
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
            let kind = if KEYWORDS.contains(&tok.as_str()) {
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
        if let Some(op) = match_operator(&chars, i, OPERATORS) {
            let len = op.chars().count();
            out.push(Token::new(op, TokenKind::Operator, line_offset));
            i += len;
            continue;
        }
        out.push(Token::new(c.to_string(), TokenKind::Punctuation, line_offset));
        i += 1;
    }
    false
}

fn matches_triple(chars: &[char], at: usize, quote: char) -> bool {
    chars.get(at) == Some(&quote) && chars.get(at + 1) == Some(&quote) && chars.get(at + 2) == Some(&quote)
}

/// Scan a `'''...'''`/`"""..."""` literal starting at `chars[start]`.
/// Returns the literal text, the index just past its closing triple
/// quote, and the `line_offset` after any embedded newlines. `None` if
/// unterminated (caller should not have reached here in that case for
/// well-formed input, but malformed/truncated hunks are possible).
fn scan_python_triple(
    chars: &[char],
    start: usize,
    quote: char,
    line_base: usize,
) -> Option<(String, usize, usize)> {
    let mut i = start + 3;
    let mut line = line_base;
    while i < chars.len() {
        if chars[i] == '\n' {
            line += 1;
        }
        if matches_triple(chars, i, quote) {
            i += 3;
            let tok: String = chars[start..i].iter().collect();
            return Some((tok, i, line));
        }
        i += 1;
    }
    None
}

/// Tokenize a Python block, approximating `INDENT`/`DEDENT` structural
/// tokens from physical-line leading whitespace. This is explicitly
/// **approximate**, not a real Python lexer: a continuation line inside
/// unbalanced brackets, or ending in a backslash, is folded into the
/// same logical line and never triggers an `INDENT`/`DEDENT` on its own;
/// triple-quoted strings spanning multiple physical lines are likewise
/// consumed as a single literal token (via `scan_python_triple`) and
/// never reinterpreted as layout, by construction, since their interior
/// newlines are only ever visited while still inside the literal scan.
pub(super) fn tokenize(block: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut indent_stack: Vec<usize> = vec![0];
    let mut bracket_depth: i64 = 0;
    let mut pending_logical = String::new();
    let mut pending_start_line: Option<usize> = None;
    let mut pending_indent: Option<usize> = None;

    let lines: Vec<&str> = block.lines().collect();
    for (line_no, raw_line) in lines.iter().enumerate() {
        let continuing = bracket_depth > 0 || pending_logical.ends_with('\\');
        if pending_logical.ends_with('\\') {
            // Drop the continuation backslash itself; join with a space
            // so tokens on either side don't accidentally merge.
            pending_logical.pop();
            pending_logical.push(' ');
        } else if !pending_logical.is_empty() {
            pending_logical.push('\n');
        }
        if pending_start_line.is_none() {
            pending_start_line = Some(line_no);
            pending_indent = Some(indent_width(raw_line));
        }
        pending_logical.push_str(raw_line);

        // Re-tokenize the accumulated logical line so far from scratch to
        // get its total bracket depth (cheap: blocks are small diff
        // hunks/files, not whole source trees).
        let mut probe = Vec::new();
        let in_open_triple_string = tokenize_logical_line(&pending_logical, 0, &mut probe);
        let depth_now = bracket_delta(&probe);

        let ends_with_backslash_before_join = raw_line.ends_with('\\');
        let still_continuing =
            depth_now > 0 || ends_with_backslash_before_join || in_open_triple_string;

        if !continuing {
            // Starting a fresh logical line: emit INDENT/DEDENT relative
            // to the previous logical line, based on this line's own
            // leading whitespace -- blank/whitespace-only lines never
            // affect indentation tracking.
            if !raw_line.trim().is_empty() {
                let width = pending_indent.unwrap_or(0);
                let current = *indent_stack.last().unwrap_or(&0);
                if width > current {
                    indent_stack.push(width);
                    out.push(Token::new(
                        "INDENT".to_string(),
                        TokenKind::Structural,
                        pending_start_line.unwrap_or(line_no),
                    ));
                } else {
                    while *indent_stack.last().unwrap_or(&0) > width {
                        indent_stack.pop();
                        out.push(Token::new(
                            "DEDENT".to_string(),
                            TokenKind::Structural,
                            pending_start_line.unwrap_or(line_no),
                        ));
                    }
                }
            }
        }

        if !still_continuing {
            bracket_depth = 0;
            let start_line = pending_start_line.take().unwrap_or(line_no);
            let logical = std::mem::take(&mut pending_logical);
            if !logical.trim().is_empty() {
                tokenize_logical_line(&logical, start_line, &mut out);
                out.push(Token::new_insignificant(
                    "NEWLINE".to_string(),
                    TokenKind::Structural,
                    start_line,
                ));
            }
            pending_indent = None;
        } else {
            bracket_depth = depth_now;
        }
    }
    if let Some(start_line) = pending_start_line {
        let logical = pending_logical;
        if !logical.trim().is_empty() {
            tokenize_logical_line(&logical, start_line, &mut out);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::super::{Lang, TokenKind};

    #[test]
    fn python_and_or_not_are_plain_keywords_not_mapped_to_c_operators() {
        let tokens = super::super::tokenize("if a and not b:", Lang::Python);
        let kind_of = |name: &str| tokens.iter().find(|t| t.text == name).map(|t| t.kind);
        assert_eq!(kind_of("and"), Some(TokenKind::Keyword));
        assert_eq!(kind_of("not"), Some(TokenKind::Keyword));
        assert_eq!(kind_of("if"), Some(TokenKind::Keyword));
    }

    #[test]
    fn python_indent_emits_structural_token_on_deeper_block() {
        let text = "if x:\n    y = 1\n";
        let tokens = super::super::tokenize(text, Lang::Python);
        assert!(tokens
            .iter()
            .any(|t| t.text == "INDENT" && t.kind == TokenKind::Structural));
    }

    #[test]
    fn python_dedent_emitted_on_return_to_shallower_block() {
        let text = "if x:\n    y = 1\nz = 2\n";
        let tokens = super::super::tokenize(text, Lang::Python);
        assert!(tokens
            .iter()
            .any(|t| t.text == "DEDENT" && t.kind == TokenKind::Structural));
    }

    #[test]
    fn python_bracket_continuation_does_not_emit_spurious_indent() {
        let text = "values = [\n    1,\n    2,\n]\n";
        let tokens = super::super::tokenize(text, Lang::Python);
        assert!(!tokens.iter().any(|t| t.kind == TokenKind::Structural
            && (t.text == "INDENT" || t.text == "DEDENT")));
    }

    #[test]
    fn python_backslash_continuation_does_not_emit_spurious_indent() {
        let text = "total = a + \\\n    b\n";
        let tokens = super::super::tokenize(text, Lang::Python);
        assert!(!tokens.iter().any(|t| t.kind == TokenKind::Structural
            && (t.text == "INDENT" || t.text == "DEDENT")));
        assert!(tokens.iter().any(|t| t.text == "total"));
        assert!(tokens.iter().any(|t| t.text == "b"));
    }

    #[test]
    fn python_triple_quoted_string_is_one_literal_token_with_interior_whitespace_preserved() {
        let text = "x = \"\"\"\n    indented inside the string\n\"\"\"\n";
        let tokens = super::super::tokenize(text, Lang::Python);
        let lit = tokens.iter().find(|t| t.kind == TokenKind::Literal).unwrap();
        assert!(lit.text.contains("    indented inside the string"));
    }
}
