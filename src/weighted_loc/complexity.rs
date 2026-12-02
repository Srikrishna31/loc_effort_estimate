//! Stage 3 complexity multiplier (`WEIGHTED_LOC_IMPLEMENTATION_PLAN.md`
//! Phase 6, `WEIGHTED_LOC_PLAN_UPDATED.md`'s complexity-multiplier
//! section): classifies a change unit's lexical control-flow shape --
//! `Plain`/`Branch`/`Nested` -- from the old/new token streams, never a
//! guess for an unsupported language.
//!
//! Scope note: this module takes *raw* old/new text (not pre-tokenized
//! `Token` vectors) and re-tokenizes/re-classifies internally, so it can
//! apply Phase 2's `classify_c_style_span`/`python_docstring_confidence`
//! comment/docstring filtering itself -- "keyword-in-string/comment has
//! zero effect" (the plan's Phase 6 test list) is this module's own
//! responsibility, not a precondition the caller must already satisfy.
//! Wiring real `ReplaceBlock`/move-detected spans into this entry point
//! is Phase 8's (assembly) job; this module only needs old/new text,
//! `Lang`, the resolved `LanguageComplexityRules` (or `None` for an
//! unsupported language), `needs_context`, and `EffortWeights`.
//!
//! Design decisions beyond the plan's sketch:
//! - **Comment-classification entry state**: this module has no access
//!   to `diff_blocks.rs`'s real cross-file in-block-comment tracking, so
//!   it always assumes `Some(false)` (not inside a block comment) when
//!   calling `classify_c_style_span` -- deliberately *not* driven by
//!   `needs_context`: that flag is about comment-entry ambiguity across
//!   a whole diff hunk, and feeding it through as `None` here would let
//!   a single-line unit with no real surrounding comment context at all
//!   resolve as fully `Uncertain` (dropping every token, including a
//!   confidently-`Source` branch keyword) just because this module lacks
//!   the cross-block state `diff_blocks.rs` tracks. `Known(false)` is
//!   that module's own default/initial assumption at every point it
//!   considers confident (file start, or a hunk-contiguous
//!   continuation), so this reconstructs the common case; a block that
//!   sits inside a real, correctly-tracked `Known(true)` region is a
//!   named V1 limitation, not a silent bug. `needs_context` is used
//!   instead for nesting-*depth* confidence only (see below) -- the
//!   plan treats that as a separate concern from comment-entry state.
//! - **Docstring tokens**: a Python triple-quoted literal (per
//!   `python_docstring_confidence`) is excluded from the scan outright,
//!   `Confirmed` or `Uncertain` alike -- confidence only matters for the
//!   Phase 7 content-type factor, not here.
//! - **Nesting evidence**: brace/paren depth (C) or INDENT/DEDENT depth
//!   (Python) is tracked from the start of *this unit's own text*, not
//!   the whole file (no wider context is available); a `branch_keywords`
//!   token is "nested" only if that running depth is already above zero
//!   when it occurs. An unmatched closing bracket/DEDENT (depth would go
//!   negative) marks nesting evidence for the rest of this side as
//!   unreliable -- `nesting_confidence: Unknown`, never a guessed
//!   `Nested`.

use std::collections::{HashMap, HashSet};

use crate::comments::CommentStyle;

use super::{
    ContentKind, EffortWeights, Lang, Token, TokenKind, classify_c_style_span,
    python_docstring_confidence,
};

/// One language family's lexical complexity vocabulary -- see the
/// module doc and `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md:445-448`.
#[derive(Debug, Clone)]
pub(crate) struct LanguageComplexityRules {
    pub branch_keywords: Vec<String>,
    pub bool_operators: Vec<String>,
}

/// Extension-keyed lookup for `LanguageComplexityRules`, mirroring
/// `CommentStyleTable`'s extension/family grouping
/// (`comments/styles.rs:80-106`) but scoped to the two families this
/// model has validated complexity vocabulary for in V1: C/C++ (and the
/// rest of `CommentStyleTable`'s C-style bucket) and Python. Any other
/// extension, including ones `CommentStyleTable` itself recognizes
/// (e.g. SQL, HTML), is unsupported here -- `shape_for_path` returns
/// `None`, and the caller must use `complexity_multiplier = 1.0` with an
/// explicit "unsupported language" tag, never a guess.
#[derive(Debug, Clone)]
pub(crate) struct ComplexityStyleTable {
    extensions: HashMap<String, LanguageComplexityRules>,
}

impl ComplexityStyleTable {
    pub(crate) fn built_in() -> Self {
        let c_family = LanguageComplexityRules {
            branch_keywords: ["if", "else", "for", "while", "switch", "case", "do"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            bool_operators: ["&&", "||", "!", "?"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        };
        let python = LanguageComplexityRules {
            branch_keywords: [
                "if", "elif", "else", "for", "while", "try", "except", "with", "match", "case",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
            bool_operators: ["and", "or", "not"].iter().map(|s| s.to_string()).collect(),
        };

        let mut extensions = HashMap::new();
        for ext in [
            "c", "h", "cpp", "cc", "cxx", "hpp", "hxx", "java", "js", "jsx", "ts", "tsx", "go",
            "rs", "cs", "swift", "kt", "kts", "scala", "mm", "php", "proto", "v", "sv",
        ] {
            extensions.insert(ext.to_string(), c_family.clone());
        }
        extensions.insert("py".to_string(), python);

        ComplexityStyleTable { extensions }
    }

    /// Look up `LanguageComplexityRules` for a file path by its
    /// basename/extension, or `None` if this file's language is not
    /// one Phase 6 has validated vocabulary for.
    pub(crate) fn shape_for_path(&self, path: &str) -> Option<&LanguageComplexityRules> {
        if path.is_empty() {
            return None;
        }
        let basename = path.rsplit('/').next().unwrap_or(path);
        let lower = basename.to_lowercase();
        let idx = lower.rfind('.')?;
        let ext = &lower[idx + 1..];
        self.extensions.get(ext)
    }
}

/// Discrete lexical control-flow shape level -- declaration order is
/// significant: `derive(Ord)` ranks `Plain < Branch < Nested`, which
/// `score_complexity`'s old/new "maximum of the two" rule relies on.
/// `Hash` lets a block's resolved shape key straight into
/// `ScoreTotals::block_bucket_raw_units` (`summary/stages/mod.rs`)
/// alongside its bucket, so Step C (`content.rs`) can split raw units
/// by shape as well as bucket -- the dynamic-weights panel's Complexity
/// sliders (`Score.elm`) need this to live-recompute, the same way
/// Tier-1's bucket-weight sliders already do from the bucket axis
/// alone.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde::Serialize,
    serde::Deserialize,
)]
pub(crate) enum ComplexityShape {
    #[default]
    Plain,
    Branch,
    Nested,
}

/// Whether the nesting-depth evidence behind a `Nested` call (as
/// opposed to the compound-boolean path, which never depends on depth)
/// could be established with confidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NestingConfidence {
    Known,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ComplexityResult {
    pub shape: ComplexityShape,
    pub multiplier: f64,
    pub nesting_confidence: NestingConfidence,
    /// `false` for an unsupported-language file -- `multiplier` is then
    /// always exactly `1.0`, not a guessed/derived value.
    pub language_supported: bool,
}

fn comment_style_for(lang: Lang) -> CommentStyle {
    match lang {
        Lang::C => CommentStyle {
            line_prefixes: vec!["//".to_string()],
            block_start: Some("/*".to_string()),
            block_end: Some("*/".to_string()),
        },
        Lang::Python => CommentStyle {
            line_prefixes: vec!["#".to_string()],
            block_start: None,
            block_end: None,
        },
        Lang::Other => CommentStyle {
            line_prefixes: vec![],
            block_start: None,
            block_end: None,
        },
    }
}

/// Score one unit's complexity from raw old/new text. `rules` is the
/// file's `LanguageComplexityRules` (from `ComplexityStyleTable`), or
/// `None` for an unsupported language -- which short-circuits to a
/// fixed `multiplier: 1.0`, `language_supported: false` result without
/// looking at `old_text`/`new_text` at all.
pub(crate) fn score_complexity(
    old_text: &str,
    new_text: &str,
    lang: Lang,
    rules: Option<&LanguageComplexityRules>,
    needs_context: bool,
    weights: &EffortWeights,
) -> ComplexityResult {
    let Some(rules) = rules else {
        return ComplexityResult {
            shape: ComplexityShape::Plain,
            multiplier: 1.0,
            nesting_confidence: NestingConfidence::Known,
            language_supported: false,
        };
    };

    let (old_shape, old_unknown) = source_shape(old_text, lang, rules, needs_context);
    let (new_shape, new_unknown) = source_shape(new_text, lang, rules, needs_context);
    let shape = old_shape.max(new_shape);
    let nesting_confidence = if old_unknown || new_unknown {
        NestingConfidence::Unknown
    } else {
        NestingConfidence::Known
    };

    let base = match shape {
        ComplexityShape::Plain => weights.complexity.complexity_plain,
        ComplexityShape::Branch => weights.complexity.complexity_branch,
        ComplexityShape::Nested => weights.complexity.complexity_nested,
    };
    let multiplier = base.min(weights.complexity.complexity_cap);

    ComplexityResult {
        shape,
        multiplier,
        nesting_confidence,
        language_supported: true,
    }
}

/// Filter `text` down to its `Source`-classified tokens (Phase 2's
/// `classify_c_style_span`, plus Python docstring exclusion), then
/// compute its shape level. Empty text is trivially `Plain`/`Known` --
/// there is no evidence of any kind to be uncertain about.
fn source_shape(
    text: &str,
    lang: Lang,
    rules: &LanguageComplexityRules,
    needs_context: bool,
) -> (ComplexityShape, bool) {
    if text.is_empty() {
        return (ComplexityShape::Plain, false);
    }

    let style = comment_style_for(lang);
    let lines: Vec<&str> = text.lines().collect();
    // Always `Some(false)` -- deliberately *not* driven by `needs_context`
    // here. `needs_context` (`ReplaceBlock`'s flag) is about comment-entry
    // ambiguity across a whole diff hunk; feeding it through as `None`
    // would let a single-line unit with no real comment ambiguity at all
    // resolve to `Uncertain` (dropping every token, including a
    // confidently-`Source` branch keyword) just because this module lacks
    // the cross-block tracking state `diff_blocks.rs` has. `Known(false)`
    // is that module's own default/initial assumption at every point it
    // considers confident (file start, hunk-contiguous continuation), so
    // this reconstructs the common case; `needs_context` is instead used
    // below purely for nesting-*depth* confidence, which the plan
    // documents as a separate concern from comment-entry state. A block
    // that truly opens mid real-comment is this module's named V1
    // limitation, not a silent bug -- see the module doc.
    let entry = Some(false);
    let classifications = classify_c_style_span(&lines, &style, entry);
    let source_lines: HashSet<usize> = classifications
        .iter()
        .enumerate()
        .filter(|(_, c)| c.kind == ContentKind::Source)
        .map(|(i, _)| i)
        .collect();

    let all_tokens = super::tokenize(text, lang);
    let doc_tokens: Vec<Token> = if lang == Lang::Python {
        python_docstring_confidence(text)
            .into_iter()
            .map(|(t, _)| t)
            .collect()
    } else {
        Vec::new()
    };

    let filtered: Vec<&Token> = all_tokens
        .iter()
        .filter(|t| t.kind != TokenKind::Literal)
        .filter(|t| source_lines.contains(&t.line_offset))
        .filter(|t| !doc_tokens.contains(t))
        .collect();

    shape_for_tokens(&filtered, lang, rules, needs_context)
}

/// Core shape-detection heuristic over an already-filtered (comment/
/// docstring/literal-free) token slice for one side (old or new) of a
/// unit. See the module doc's "Nesting evidence" decision for the depth
/// tracking this relies on.
fn shape_for_tokens(
    tokens: &[&Token],
    lang: Lang,
    rules: &LanguageComplexityRules,
    needs_context: bool,
) -> (ComplexityShape, bool) {
    let mut bool_count = 0usize;
    let mut has_branch = false;
    let mut nested_branch = false;
    let mut depth: i64 = 0;
    let mut depth_went_negative = false;

    for t in tokens {
        if rules.branch_keywords.iter().any(|k| k == &t.text) {
            has_branch = true;
            if depth > 0 {
                nested_branch = true;
            }
        }
        if rules.bool_operators.iter().any(|o| o == &t.text) {
            bool_count += 1;
        }

        match lang {
            Lang::C => {
                if t.kind == TokenKind::Punctuation {
                    match t.text.as_str() {
                        "(" | "{" | "[" => depth += 1,
                        ")" | "}" | "]" => {
                            depth -= 1;
                            if depth < 0 {
                                depth_went_negative = true;
                            }
                        }
                        _ => {}
                    }
                }
            }
            Lang::Python => {
                if t.kind == TokenKind::Structural {
                    match t.text.as_str() {
                        "INDENT" => depth += 1,
                        "DEDENT" => {
                            depth -= 1;
                            if depth < 0 {
                                depth_went_negative = true;
                            }
                        }
                        _ => {}
                    }
                }
            }
            Lang::Other => {}
        }
    }

    let compound_bool = bool_count >= 2;
    // Depth-based nesting evidence is distrusted (never claimed) when
    // this side's own bracket/indent balance went negative (an
    // edge-of-hunk unmatched close, so the true enclosing depth is
    // unknowable) or when the caller's `needs_context` already flags
    // the surrounding lexical state as unresolved.
    let depth_untrusted = depth_went_negative || needs_context;
    let effective_nested = compound_bool || (nested_branch && !depth_untrusted);
    let shape = if effective_nested {
        ComplexityShape::Nested
    } else if has_branch {
        ComplexityShape::Branch
    } else {
        ComplexityShape::Plain
    };
    // Only worth flagging Unknown when there was a branch construct to
    // begin with (nothing to nest otherwise) and depth evidence was
    // untrusted, and the compound-boolean path did not already give an
    // independently-confident Nested verdict.
    let unknown = has_branch && depth_untrusted && !compound_bool;
    (shape, unknown)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::weighted_loc::ComplexityWeights;

    fn c_rules(table: &ComplexityStyleTable) -> LanguageComplexityRules {
        table.shape_for_path("f.c").unwrap().clone()
    }

    fn py_rules(table: &ComplexityStyleTable) -> LanguageComplexityRules {
        table.shape_for_path("f.py").unwrap().clone()
    }

    #[test]
    fn keyword_inside_comment_has_zero_effect_on_complexity() {
        let table = ComplexityStyleTable::built_in();
        let rules = c_rules(&table);
        let new = "// if this had been code it would branch\nfoo();";
        let result = score_complexity(
            "",
            new,
            Lang::C,
            Some(&rules),
            false,
            &EffortWeights::default(),
        );
        assert_eq!(result.shape, ComplexityShape::Plain);
    }

    #[test]
    fn keyword_inside_python_docstring_has_zero_effect_on_complexity() {
        let table = ComplexityStyleTable::built_in();
        let rules = py_rules(&table);
        let new = "def foo():\n    \"\"\"if this were code it would branch\"\"\"\n    return 1\n";
        let result = score_complexity(
            "",
            new,
            Lang::Python,
            Some(&rules),
            false,
            &EffortWeights::default(),
        );
        assert_eq!(result.shape, ComplexityShape::Plain);
    }

    #[test]
    fn c_and_python_bool_operators_are_never_cross_recognized() {
        let table = ComplexityStyleTable::built_in();
        let c = c_rules(&table);
        let py = py_rules(&table);
        assert!(!c.bool_operators.contains(&"and".to_string()));
        assert!(!c.bool_operators.contains(&"or".to_string()));
        assert!(!py.bool_operators.contains(&"&&".to_string()));
        assert!(!py.bool_operators.contains(&"||".to_string()));
    }

    #[test]
    fn bare_parentheses_without_branch_keyword_stay_plain() {
        let table = ComplexityStyleTable::built_in();
        let rules = c_rules(&table);
        let result = score_complexity(
            "",
            "foo(a, b, (c + d));",
            Lang::C,
            Some(&rules),
            false,
            &EffortWeights::default(),
        );
        assert_eq!(result.shape, ComplexityShape::Plain);
    }

    #[test]
    fn compound_boolean_condition_is_nested_without_real_depth_nesting() {
        let table = ComplexityStyleTable::built_in();
        let rules = c_rules(&table);
        let result = score_complexity(
            "",
            "if (a && b || c) foo();",
            Lang::C,
            Some(&rules),
            false,
            &EffortWeights::default(),
        );
        assert_eq!(result.shape, ComplexityShape::Nested);
        assert_eq!(result.nesting_confidence, NestingConfidence::Known);
    }

    #[test]
    fn c_depth_nested_branch_is_nested() {
        let table = ComplexityStyleTable::built_in();
        let rules = c_rules(&table);
        let result = score_complexity(
            "",
            "if (a) { if (b) { foo(); } }",
            Lang::C,
            Some(&rules),
            false,
            &EffortWeights::default(),
        );
        assert_eq!(result.shape, ComplexityShape::Nested);
    }

    #[test]
    fn python_indent_nested_branch_is_nested() {
        let table = ComplexityStyleTable::built_in();
        let rules = py_rules(&table);
        let result = score_complexity(
            "",
            "if a:\n    if b:\n        foo()\n",
            Lang::Python,
            Some(&rules),
            false,
            &EffortWeights::default(),
        );
        assert_eq!(result.shape, ComplexityShape::Nested);
    }

    #[test]
    fn old_side_shape_retained_after_construct_deleted() {
        let table = ComplexityStyleTable::built_in();
        let rules = c_rules(&table);
        let old = "if (a) { if (b) { foo(); } }";
        let new = "foo();";
        let result = score_complexity(
            old,
            new,
            Lang::C,
            Some(&rules),
            false,
            &EffortWeights::default(),
        );
        assert_eq!(result.shape, ComplexityShape::Nested);
    }

    #[test]
    fn insufficient_context_marks_nesting_confidence_unknown_and_caps_below_nested() {
        let table = ComplexityStyleTable::built_in();
        let rules = c_rules(&table);
        // Same nested construct as `c_depth_nested_branch_is_nested`, but
        // now `needs_context` is true: depth-based nesting evidence must
        // not be trusted, so this caps at `Branch`, not `Nested`.
        let result = score_complexity(
            "",
            "if (a) { if (b) { foo(); } }",
            Lang::C,
            Some(&rules),
            true,
            &EffortWeights::default(),
        );
        assert_eq!(result.shape, ComplexityShape::Branch);
        assert_eq!(result.nesting_confidence, NestingConfidence::Unknown);
    }

    #[test]
    fn unmatched_closing_brace_at_hunk_edge_marks_nesting_confidence_unknown() {
        let table = ComplexityStyleTable::built_in();
        let rules = c_rules(&table);
        // Starts mid-construct with an unmatched closing brace: depth
        // tracking cannot establish the true enclosing depth.
        let result = score_complexity(
            "",
            "} else { foo(); }",
            Lang::C,
            Some(&rules),
            false,
            &EffortWeights::default(),
        );
        assert_eq!(result.nesting_confidence, NestingConfidence::Unknown);
        assert_ne!(result.shape, ComplexityShape::Nested);
    }

    #[test]
    fn unsupported_language_gets_multiplier_one_and_explicit_tag() {
        let result = score_complexity(
            "if (a) {}",
            "",
            Lang::Other,
            None,
            false,
            &EffortWeights::default(),
        );
        assert_eq!(result.multiplier, 1.0);
        assert!(!result.language_supported);
        assert_eq!(result.shape, ComplexityShape::Plain);
    }

    #[test]
    fn complexity_style_table_has_no_entry_for_unsupported_extension() {
        let table = ComplexityStyleTable::built_in();
        assert!(table.shape_for_path("data.sql").is_none());
        assert!(table.shape_for_path("data.unknownext").is_none());
    }

    #[test]
    fn default_multipliers_match_plain_branch_nested_table() {
        let table = ComplexityStyleTable::built_in();
        let rules = c_rules(&table);
        let weights = EffortWeights::default();

        let plain = score_complexity("", "foo();", Lang::C, Some(&rules), false, &weights);
        assert_eq!(plain.multiplier, 1.0);

        let branch = score_complexity("", "if (a) foo();", Lang::C, Some(&rules), false, &weights);
        assert_eq!(branch.multiplier, 1.3);

        let nested = score_complexity(
            "",
            "if (a && b || c) foo();",
            Lang::C,
            Some(&rules),
            false,
            &weights,
        );
        assert_eq!(nested.multiplier, 1.6);
    }

    #[test]
    fn complexity_multiplier_is_capped_even_when_configured_above_cap() {
        let table = ComplexityStyleTable::built_in();
        let rules = c_rules(&table);
        let weights = EffortWeights {
            complexity: ComplexityWeights {
                complexity_nested: 2.0,
                complexity_cap: 1.6,
                ..ComplexityWeights::default()
            },
            ..EffortWeights::default()
        };
        let result = score_complexity(
            "",
            "if (a && b || c) foo();",
            Lang::C,
            Some(&rules),
            false,
            &weights,
        );
        assert_eq!(result.shape, ComplexityShape::Nested);
        assert_eq!(result.multiplier, 1.6);
    }
}
