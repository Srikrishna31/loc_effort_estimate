//! Per-language comment-style definitions and the extension/filename
//! lookup tables that drive `CommentStyleTable::style_for_path`.
//!
//! The built-in table can be extended/overridden at startup via the
//! optional `comment_styles:` config section (see
//! `CommentStyleOverride` and `CommentStyleTable::with_overrides`), so
//! entries are owned `String`/`Vec<String>` rather than `'static` string
//! slices.
use serde::Deserialize;
use std::collections::HashMap;

/// Comment/source/blank classification is a heuristic, not a real
/// per-language parser: it only looks at whole-line prefixes and
/// block-comment open/close tokens, so it can be fooled by e.g. "//"
/// inside a string literal, or a block comment that opens before the
/// 3-line diff context window starts. It covers common languages well;
/// files with an unrecognized extension are always counted as "source",
/// never silently guessed at as comments.
#[derive(Debug, Clone)]
pub(crate) struct CommentStyle {
    pub(crate) line_prefixes: Vec<String>,
    pub(crate) block_start: Option<String>,
    pub(crate) block_end: Option<String>,
}

impl CommentStyle {
    fn new(line_prefixes: &[&str], block_start: Option<&str>, block_end: Option<&str>) -> Self {
        CommentStyle {
            line_prefixes: line_prefixes.iter().map(|s| s.to_string()).collect(),
            block_start: block_start.map(str::to_string),
            block_end: block_end.map(str::to_string),
        }
    }
}

/// One entry of the optional `comment_styles:` config section: maps an
/// extension (key starts with `.`, e.g. `.myext`) or an exact special
/// filename (e.g. `dockerfile`) to a comment style, merged on top of the
/// built-in table at startup. A config entry fully replaces any built-in
/// style for the same key (fields aren't merged field-by-field).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommentStyleOverride {
    #[serde(default)]
    pub line_prefixes: Option<Vec<String>>,
    #[serde(default)]
    pub block_start: Option<String>,
    #[serde(default)]
    pub block_end: Option<String>,
}

impl CommentStyleOverride {
    /// At least one of `line_prefixes` (non-empty) or `block_start` must
    /// be given — an override with neither would never classify anything
    /// as a comment, which is indistinguishable from just not listing the
    /// extension at all and is almost certainly a config mistake.
    pub fn validate(&self) -> Result<(), String> {
        let has_prefixes = self.line_prefixes.as_deref().is_some_and(|p| !p.is_empty());
        let has_block_start = self.block_start.is_some();
        if !has_prefixes && !has_block_start {
            return Err(
                "must set at least one of `line_prefixes` (non-empty) or `block_start`".to_string(),
            );
        }
        Ok(())
    }

    fn into_style(self) -> CommentStyle {
        CommentStyle {
            line_prefixes: self.line_prefixes.unwrap_or_default(),
            block_start: self.block_start,
            block_end: self.block_end,
        }
    }
}

/// The extension/special-filename lookup tables used by
/// `style_for_path`, built once at startup from the built-in defaults
/// plus any `comment_styles:` config overrides.
#[derive(Debug, Clone)]
pub(crate) struct CommentStyleTable {
    extensions: HashMap<String, CommentStyle>,
    special_filenames: HashMap<String, CommentStyle>,
}

impl CommentStyleTable {
    /// The built-in table, with no config overrides applied.
    pub(crate) fn built_in() -> Self {
        let c_style = CommentStyle::new(&["//"], Some("/*"), Some("*/"));
        let hash_only = CommentStyle::new(&["#"], None, None);
        let sql_style = CommentStyle::new(&["--"], Some("/*"), Some("*/"));
        let lua_style = CommentStyle::new(&["--"], Some("--[["), Some("]]"));
        let html_style = CommentStyle::new(&[], Some("<!--"), Some("-->"));
        let css_style = CommentStyle::new(&[], Some("/*"), Some("*/"));
        let ps_style = CommentStyle::new(&["#"], Some("<#"), Some("#>"));
        let vhdl_style = CommentStyle::new(&["--"], None, None);
        let ini_style = CommentStyle::new(&["#", ";"], None, None);

        let mut extensions = HashMap::new();
        for ext in [
            "c", "h", "cpp", "cc", "cxx", "hpp", "hxx", "java", "js", "jsx", "ts", "tsx", "go",
            "rs", "cs", "swift", "kt", "kts", "scala", "mm", "php", "proto", "v", "sv",
        ] {
            extensions.insert(ext.to_string(), c_style.clone());
        }
        for ext in [
            "py", "rb", "sh", "bash", "zsh", "yaml", "yml", "toml", "pl", "pm", "r",
        ] {
            extensions.insert(ext.to_string(), hash_only.clone());
        }
        extensions.insert("sql".to_string(), sql_style);
        extensions.insert("lua".to_string(), lua_style);
        for ext in ["html", "htm", "xml", "vue", "svelte"] {
            extensions.insert(ext.to_string(), html_style.clone());
        }
        for ext in ["css", "scss", "less"] {
            extensions.insert(ext.to_string(), css_style.clone());
        }
        extensions.insert("ps1".to_string(), ps_style);
        for ext in ["vhd", "vhdl"] {
            extensions.insert(ext.to_string(), vhdl_style.clone());
        }
        for ext in ["ini", "cfg"] {
            extensions.insert(ext.to_string(), ini_style.clone());
        }

        let mut special_filenames = HashMap::new();
        special_filenames.insert("dockerfile".to_string(), hash_only.clone());
        special_filenames.insert("makefile".to_string(), hash_only);

        CommentStyleTable {
            extensions,
            special_filenames,
        }
    }

    /// Build the built-in table, then merge `overrides` on top: a key
    /// starting with `.` overrides/add an extension (case-insensitive,
    /// leading dot stripped); any other key overrides/adds an exact
    /// special filename match (case-insensitive), the same way
    /// `dockerfile`/`makefile` are matched today.
    pub(crate) fn with_overrides(overrides: &HashMap<String, CommentStyleOverride>) -> Self {
        let mut table = Self::built_in();
        for (key, over) in overrides {
            let style = over.clone().into_style();
            if let Some(ext) = key.strip_prefix('.') {
                table.extensions.insert(ext.to_lowercase(), style);
            } else {
                table.special_filenames.insert(key.to_lowercase(), style);
            }
        }
        table
    }

    /// Look up the `CommentStyle` for a file path by its basename/
    /// extension, or `None` if the extension isn't recognized (such files
    /// are always classified as "source", never guessed at as comments).
    pub(crate) fn style_for_path(&self, path: &str) -> Option<&CommentStyle> {
        if path.is_empty() {
            return None;
        }
        let basename = path.rsplit('/').next().unwrap_or(path);
        let lower = basename.to_lowercase();
        if let Some(style) = self.special_filenames.get(lower.as_str()) {
            return Some(style);
        }
        let idx = basename.rfind('.')?;
        let ext = basename[idx + 1..].to_lowercase();
        self.extensions.get(ext.as_str())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn built_in_resolves_known_extensions_case_insensitively() {
        let table = CommentStyleTable::built_in();
        assert!(table.style_for_path("src/Foo.RS").is_some());
        assert!(table.style_for_path("Dockerfile").is_some());
        assert!(table.style_for_path("data.unknownext").is_none());
    }

    #[test]
    fn override_extension_replaces_built_in_style() {
        let mut overrides = HashMap::new();
        overrides.insert(
            ".py".to_string(),
            CommentStyleOverride {
                line_prefixes: Some(vec!["REM".to_string()]),
                block_start: None,
                block_end: None,
            },
        );
        let table = CommentStyleTable::with_overrides(&overrides);
        let style = table.style_for_path("foo.py").unwrap();
        assert_eq!(style.line_prefixes, vec!["REM".to_string()]);
    }

    #[test]
    fn override_adds_new_extension() {
        let mut overrides = HashMap::new();
        overrides.insert(
            ".myext".to_string(),
            CommentStyleOverride {
                line_prefixes: Some(vec!["//".to_string()]),
                block_start: Some("/*".to_string()),
                block_end: Some("*/".to_string()),
            },
        );
        let table = CommentStyleTable::with_overrides(&overrides);
        let style = table.style_for_path("foo.MYEXT").unwrap();
        assert_eq!(style.block_start.as_deref(), Some("/*"));
    }

    #[test]
    fn override_without_leading_dot_overrides_special_filename() {
        let mut overrides = HashMap::new();
        overrides.insert(
            "Makefile".to_string(),
            CommentStyleOverride {
                line_prefixes: Some(vec!["//".to_string()]),
                block_start: None,
                block_end: None,
            },
        );
        let table = CommentStyleTable::with_overrides(&overrides);
        let style = table.style_for_path("makefile").unwrap();
        assert_eq!(style.line_prefixes, vec!["//".to_string()]);
    }

    #[test]
    fn validate_rejects_override_with_neither_prefixes_nor_block_start() {
        let over = CommentStyleOverride {
            line_prefixes: None,
            block_start: None,
            block_end: None,
        };
        assert!(over.validate().is_err());
    }

    #[test]
    fn validate_accepts_block_start_only() {
        let over = CommentStyleOverride {
            line_prefixes: None,
            block_start: Some("/*".to_string()),
            block_end: Some("*/".to_string()),
        };
        assert!(over.validate().is_ok());
    }

    #[test]
    fn validate_rejects_empty_line_prefixes_with_no_block_start() {
        let over = CommentStyleOverride {
            line_prefixes: Some(vec![]),
            block_start: None,
            block_end: None,
        };
        assert!(over.validate().is_err());
    }
}
