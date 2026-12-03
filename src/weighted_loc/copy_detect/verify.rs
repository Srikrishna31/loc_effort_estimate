use std::collections::BTreeMap;

use super::{CopyKind, CopySource, Lang, Token, TokenKind};

/// Half-open destination token range with one or more verified historical
/// sources. Multiple sources for the same range never multiply the discount.
pub(in crate::weighted_loc) type VerifiedRanges = BTreeMap<(usize, usize), Vec<CopySource>>;

pub(super) fn lines(tokens: &[Token], first_line: u64) -> (u64, u64) {
    let start = tokens.first().map_or(0, |t| t.line_offset as u64);
    let end = tokens.last().map_or(start, |t| t.line_offset as u64);
    (first_line + start, first_line + end)
}

pub(super) fn verify(
    destination: &[Token],
    source: &[Token],
    lang: Lang,
    path: &str,
    base: &str,
    min_tokens: usize,
    matches: &mut VerifiedRanges,
) {
    let mut record = |start, end, source_range, kind| {
        matches.entry((start, end)).or_default().push(CopySource {
            path: path.to_owned(),
            commit: base.to_owned(),
            line_range: lines(&source[source_range], 1),
            kind,
        });
    };
    if let Some(start) = exact_subslice(source, destination) {
        record(
            0,
            destination.len(),
            start..start + destination.len(),
            CopyKind::ExactTokens,
        );
        return;
    }

    if lang != Lang::C {
        return;
    }
    let original = integer_initializers(source, min_tokens);
    for copied in integer_initializers(destination, min_tokens) {
        for from in &original {
            if from.name == copied.name && from.values == copied.values {
                let kind = if from.unsigned == copied.unsigned {
                    CopyKind::IntegerInitializer
                } else {
                    CopyKind::IntegerSuffixRewrite
                };
                record(copied.start, copied.end, from.start..from.end, kind);
            }
        }
    }
}

/// Linear-time token subsequence search. Compare token text (including
/// literals and structural markers), but not formatting or line numbers.
fn exact_subslice(haystack: &[Token], needle: &[Token]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    let same = |a: &Token, b: &Token| a.kind == b.kind && a.text == b.text;
    let mut prefix = vec![0; needle.len()];
    let mut matched = 0;
    for i in 1..needle.len() {
        while matched > 0 && !same(&needle[i], &needle[matched]) {
            matched = prefix[matched - 1];
        }
        if same(&needle[i], &needle[matched]) {
            matched += 1;
        }
        prefix[i] = matched;
    }
    matched = 0;
    for (i, token) in haystack.iter().enumerate() {
        while matched > 0 && !same(token, &needle[matched]) {
            matched = prefix[matched - 1];
        }
        if same(token, &needle[matched]) {
            matched += 1;
            if matched == needle.len() {
                return Some(i + 1 - matched);
            }
        }
    }
    None
}

struct Table<'a> {
    name: &'a str,
    start: usize,
    end: usize,
    values: Vec<u64>,
    unsigned: bool,
}

/// Deliberately narrow: a named `std::array<T, N>` with a flat,
/// double-braced initializer of hexadecimal integers. Validate the entire
/// initializer and count before interpreting a uniform `U`-suffix rewrite.
/// The returned range excludes the declaration and braces.
fn integer_initializers(tokens: &[Token], min_tokens: usize) -> Vec<Table<'_>> {
    let mut tables = Vec::new();
    // The scoring tokenizer treats colons as punctuation, so `::`
    // arrives as two tokens.
    for (i, decl) in tokens.windows(10).enumerate() {
        if !decl[..5]
            .iter()
            .map(|t| t.text.as_str())
            .eq(["std", ":", ":", "array", "<"])
            || decl[6].text != ","
            || decl[8].text != ">"
            || decl[9].kind != TokenKind::Identifier
        {
            continue;
        }
        let count_text = &decl[7].text;
        let Ok(count) = count_text
            .strip_suffix(['u', 'U'])
            .unwrap_or(count_text)
            .parse::<usize>()
        else {
            continue;
        };
        let mut start = i + decl.len();
        if tokens.get(start).is_some_and(|t| t.text == "=") {
            start += 1;
        }
        if !tokens
            .get(start..start + 2)
            .is_some_and(|brace| brace.iter().all(|t| t.text == "{"))
        {
            continue;
        }
        start += 2;
        let Some((end, values, unsigned)) = array_values(tokens, start, count) else {
            continue;
        };
        if end - start >= min_tokens && values.iter().any(|value| Some(value) != values.first()) {
            tables.push(Table {
                name: &decl[9].text,
                start,
                end,
                values,
                unsigned,
            });
        }
    }
    tables
}

fn array_values(tokens: &[Token], start: usize, count: usize) -> Option<(usize, Vec<u64>, bool)> {
    if count == 0 || count > tokens.len().saturating_sub(start) {
        return None;
    }
    let mut at = start;
    let mut values = Vec::new();
    let mut unsigned = None;
    for i in 0..count {
        let token = tokens.get(at)?;
        if token.kind != TokenKind::Literal {
            return None;
        }
        let digits = token
            .text
            .strip_prefix("0x")
            .or_else(|| token.text.strip_prefix("0X"))?;
        let suffix = digits.ends_with(['u', 'U']);
        if unsigned.replace(suffix).is_some_and(|old| old != suffix) {
            return None;
        }
        let digits = if suffix {
            &digits[..digits.len() - 1]
        } else {
            digits
        };
        if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        values.push(u64::from_str_radix(digits, 16).ok()?);
        at += 1;
        if tokens.get(at)?.text == "," {
            at += 1;
        } else if i + 1 < count {
            return None;
        }
    }
    tokens
        .get(at..at + 2)?
        .iter()
        .all(|t| t.text == "}")
        .then_some((at, values, unsigned?))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::weighted_loc::tokenize;

    #[test]
    fn verifies_only_the_initializer_and_preserves_every_numeric_value() {
        let old = tokenize(
            "const std::array<uint16_t, 3> table = {{0x12, 0x34, 0x56,}};",
            Lang::C,
        );
        let new = |values: &str| {
            tokenize(
                &format!("constexpr std::array<U16, 3U> table{{{{\n {values}\n}}}};"),
                Lang::C,
            )
        };
        let mut matches = VerifiedRanges::new();
        let copied = new("0x12U, 0x34U, 0x56U,");
        verify(&copied, &old, Lang::C, "old.cc", "base", 4, &mut matches);
        let (&(start, end), sources) = matches.first_key_value().unwrap();
        assert_eq!(end - start, 6);
        assert_eq!(lines(&copied[start..end], 1), (2, 2));
        assert_eq!(sources[0].kind, CopyKind::IntegerSuffixRewrite);
        for different in [
            "0x12U, 0x34U, 0x57U,",
            "0x34U, 0x12U, 0x56U,",
            "0x12, 0x34U, 0x56U,",
            "0x12U + 0x34U, 0x34U, 0x56U,",
        ] {
            matches.clear();
            verify(
                &new(different),
                &old,
                Lang::C,
                "old.cc",
                "base",
                4,
                &mut matches,
            );
            assert!(matches.is_empty(), "{different}");
        }
    }

    #[test]
    fn exact_match_locates_a_block_inside_a_larger_source() {
        let old = tokenize("first\nalpha beta alpha beta gamma\nlast", Lang::Other);
        let copied = tokenize("alpha beta gamma", Lang::Other);
        let mut matches = VerifiedRanges::new();
        for path in ["one", "two"] {
            verify(&copied, &old, Lang::Other, path, "base", 3, &mut matches);
        }
        assert_eq!(matches[&(0, 3)].len(), 2);
        assert_eq!(matches[&(0, 3)][0].line_range, (2, 2));
    }
}
