//! Scanning primitives shared by more than one language submodule
//! (`c_family`, `python`, `other`): identifier character classes, a
//! shared punctuation set, longest-first operator matching, and quoted
//! string scanning. Nothing here is mandatory for a new language module
//! to use -- it may reuse these, or define its own.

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

pub(super) fn match_operator<'a>(chars: &[char], at: usize, ops: &[&'a str]) -> Option<&'a str> {
    for op in ops {
        let op_chars: Vec<char> = op.chars().collect();
        if at + op_chars.len() <= chars.len() && chars[at..at + op_chars.len()] == op_chars[..] {
            return Some(op);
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
