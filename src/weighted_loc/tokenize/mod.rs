//! Language-aware lexical tokenization for the Weighted Change Score
//! model (`WEIGHTED_LOC_PLAN_UPDATED.md` "Language-aware tokenization and
//! content classification", `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase
//! 2). This is deliberately a heuristic lexer, not a real per-language
//! parser: it preserves enough structure (identifiers, operators,
//! literals, preprocessor lines, Python indentation) for Stage 1/2's
//! token-diff and Stage 3's complexity scan, nothing more.
//!
//! Dispatched by the same extension-family grouping
//! `CommentStyleTable::built_in()` already uses (`comments/styles.rs:88-106`)
//! so a file's language family is decided in exactly one place.
//!
//! One tokenizer submodule per language family (`c_family`, `python`,
//! `other`), each owning its own keyword/operator tables and its own
//! `tokenize(block: &str) -> Vec<Token>` entry point, plus its own unit
//! tests. `common` holds the scanning primitives (identifier character
//! classes, quoted-string scanning, longest-first operator matching)
//! shared by more than one of them -- a new submodule is free to use
//! those, write its own, or mix the two.
//!
//! Adding a new language means: add a new submodule file here with its
//! own keyword/operator tables and a `tokenize` function following the
//! same convention, add a `Lang` variant, and add one match arm each to
//! `lang_for_path` and to this module's `tokenize` dispatcher below --
//! no existing language's file needs to change.
//!
//! `#![allow(dead_code)]`: nothing outside this module calls `tokenize`
//! yet -- `diff_blocks.rs` (Phase 3) is the first consumer. Remove this
//! once that lands; it covers the whole tree rather than every private
//! helper individually because the entire tree is unreachable as one
//! unit until then, not field-by-field like `types.rs`'s structs.
#![allow(dead_code)]

mod c_family;
mod common;
mod other;
mod python;

/// Coarse language family used to pick a tokenizer. `Other` covers any
/// extension this model doesn't have a dedicated tokenizer for; such
/// files still get a reasonable generic token stream (identifiers,
/// operators, literals) but no preprocessor/indentation handling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lang {
    C,
    Python,
    Other,
}

/// Same extension groupings as `CommentStyleTable::built_in()`'s C-style
/// bucket (`comments/styles.rs:100-105`) map onto `Lang::C`, and its
/// hash-only bucket's scripting languages that are actually Python-shaped
/// (indentation-significant) map onto `Lang::Python`. Anything else,
/// including unrecognized extensions, is `Lang::Other`.
pub(crate) fn lang_for_path(path: &str) -> Lang {
    let basename = path.rsplit('/').next().unwrap_or(path);
    let lower = basename.to_lowercase();
    let Some(idx) = lower.rfind('.') else {
        return Lang::Other;
    };
    let ext = &lower[idx + 1..];
    match ext {
        "c" | "h" | "cpp" | "cc" | "cxx" | "hpp" | "hxx" | "java" | "js" | "jsx" | "ts" | "tsx"
        | "go" | "rs" | "cs" | "swift" | "kt" | "kts" | "scala" | "mm" | "php" | "proto" | "v"
        | "sv" => Lang::C,
        "py" => Lang::Python,
        _ => Lang::Other,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TokenKind {
    Identifier,
    Keyword,
    Operator,
    Literal,
    Punctuation,
    /// C preprocessor directive lines, and Python `INDENT`/`DEDENT`
    /// structural markers -- never treated as ordinary source tokens by
    /// Stage 1's edit-fraction or Stage 3's complexity scan.
    Structural,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Token {
    pub text: String,
    pub kind: TokenKind,
    /// 0-based offset, in physical lines, from the start of the
    /// tokenized block/line, so callers can map a token back to the
    /// diff's line numbers.
    pub line_offset: usize,
    /// Whether this token should count toward Phase 4's `size_units`
    /// token count and the formatting-only normalized-stream equality
    /// check. Always `true` for every non-`Structural` kind (the field
    /// only varies `Structural`'s two cases): a C preprocessor directive
    /// line and a Python `INDENT`/`DEDENT` are real content/grouping
    /// changes (`true` -- see `tokenize/python.rs`'s doc comment: these
    /// are only ever emitted on a genuine indentation-width change, never
    /// for a reflow/continuation line), while Python's `NEWLINE` is a
    /// pure statement-boundary marker with no content of its own
    /// (`false`).
    pub significant: bool,
}

impl Token {
    fn new(text: impl Into<String>, kind: TokenKind, line_offset: usize) -> Self {
        Token {
            text: text.into(),
            kind,
            line_offset,
            significant: true,
        }
    }

    /// Like `new`, but for a `Structural` token that should not count
    /// toward `size_units` or the formatting-only equality check (so
    /// far, only Python's `NEWLINE` marker).
    fn new_insignificant(text: impl Into<String>, kind: TokenKind, line_offset: usize) -> Self {
        Token {
            text: text.into(),
            kind,
            line_offset,
            significant: false,
        }
    }
}

/// Tokenize one block of text (a replace-block's old or new side, or any
/// other multi-line span) for `lang`. `line_offset` on each returned
/// token is relative to the start of `line_or_block`.
pub(crate) fn tokenize(line_or_block: &str, lang: Lang) -> Vec<Token> {
    match lang {
        Lang::C => c_family::tokenize(line_or_block),
        Lang::Python => python::tokenize(line_or_block),
        Lang::Other => other::tokenize(line_or_block),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lang_for_path_groups_extensions_like_comment_style_table() {
        assert_eq!(lang_for_path("src/foo.rs"), Lang::C);
        assert_eq!(lang_for_path("src/foo.cpp"), Lang::C);
        assert_eq!(lang_for_path("scripts/tool.py"), Lang::Python);
        assert_eq!(lang_for_path("data.unknownext"), Lang::Other);
        assert_eq!(lang_for_path("Dockerfile"), Lang::Other);
    }
}
