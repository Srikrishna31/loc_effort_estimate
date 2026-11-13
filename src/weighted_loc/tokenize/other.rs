//! Generic fallback tokenizer for `Lang::Other` (any extension without a
//! dedicated tokenizer): identifiers/operators/literals/punctuation
//! using `c_family::operators()` (a reasonable superset for most
//! curly-brace-free languages too), no preprocessor/indentation
//! handling, and no keyword table at all (everything word-shaped is
//! `Identifier`).

use super::c_family;
use super::common::{is_ident_start, is_ident_continue, match_operator, scan_quoted, PUNCTUATION};
use super::{Token, TokenKind};

pub(super) fn tokenize(block: &str) -> Vec<Token> {
    let operators = c_family::operators();
    let mut out = Vec::new();
    for (line_offset, line) in block.lines().enumerate() {
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0usize;
        while i < chars.len() {
            let c = chars[i];
            if c.is_whitespace() {
                i += 1;
                continue;
            }
            if c == '"' || c == '\'' {
                let (tok, next_i, _) = scan_quoted(&chars, i, c, line_offset);
                out.push(Token::new(tok, TokenKind::Literal, line_offset));
                i = next_i;
                continue;
            }
            if c.is_ascii_digit() {
                let start = i;
                i += 1;
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '.') {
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
                out.push(Token::new(tok, TokenKind::Identifier, line_offset));
                continue;
            }
            if PUNCTUATION.contains(&c) {
                out.push(Token::new(c.to_string(), TokenKind::Punctuation, line_offset));
                i += 1;
                continue;
            }
            if let Some(op) = match_operator(&chars, i, operators) {
                let len = op.chars().count();
                out.push(Token::new(op, TokenKind::Operator, line_offset));
                i += len;
                continue;
            }
            out.push(Token::new(c.to_string(), TokenKind::Punctuation, line_offset));
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::{Lang, TokenKind};

    #[test]
    fn unrecognized_extension_falls_back_to_generic_tokenizer() {
        let tokens = super::super::tokenize("foo(bar, 42)", Lang::Other);
        assert!(tokens.iter().any(|t| t.text == "foo" && t.kind == TokenKind::Identifier));
        assert!(tokens.iter().any(|t| t.text == "42" && t.kind == TokenKind::Literal));
        // Generic tokenizer has no keyword table at all.
        assert!(!tokens.iter().any(|t| t.kind == TokenKind::Keyword));
    }
}
