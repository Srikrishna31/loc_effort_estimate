//! Per-language comment-style definitions and the extension/filename
//! lookup tables that drive `comment_style_for_path`.
use std::collections::HashMap;
use std::sync::OnceLock;

/// Comment/source/blank classification is a heuristic, not a real
/// per-language parser: it only looks at whole-line prefixes and
/// block-comment open/close tokens, so it can be fooled by e.g. "//"
/// inside a string literal, or a block comment that opens before the
/// 3-line diff context window starts. It covers common languages well;
/// files with an unrecognized extension are always counted as "source",
/// never silently guessed at as comments.
#[derive(Debug, Clone, Copy)]
pub(super) struct CommentStyle {
    pub(super) line_prefixes: &'static [&'static str],
    pub(super) block_start: Option<&'static str>,
    pub(super) block_end: Option<&'static str>,
}

const C_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &["//"],
    block_start: Some("/*"),
    block_end: Some("*/"),
};
const HASH_ONLY: CommentStyle = CommentStyle {
    line_prefixes: &["#"],
    block_start: None,
    block_end: None,
};
const SQL_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &["--"],
    block_start: Some("/*"),
    block_end: Some("*/"),
};
const LUA_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &["--"],
    block_start: Some("--[["),
    block_end: Some("]]"),
};
const HTML_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &[],
    block_start: Some("<!--"),
    block_end: Some("-->"),
};
const CSS_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &[],
    block_start: Some("/*"),
    block_end: Some("*/"),
};
const PS_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &["#"],
    block_start: Some("<#"),
    block_end: Some("#>"),
};
const VHDL_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &["--"],
    block_start: None,
    block_end: None,
};
const INI_STYLE: CommentStyle = CommentStyle {
    line_prefixes: &["#", ";"],
    block_start: None,
    block_end: None,
};

fn comment_styles() -> &'static HashMap<&'static str, CommentStyle> {
    static MAP: OnceLock<HashMap<&'static str, CommentStyle>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        for ext in [
            "c", "h", "cpp", "cc", "cxx", "hpp", "hxx", "java", "js", "jsx", "ts", "tsx", "go",
            "rs", "cs", "swift", "kt", "kts", "scala", "mm", "php", "proto", "v", "sv",
        ] {
            m.insert(ext, C_STYLE);
        }
        for ext in [
            "py", "rb", "sh", "bash", "zsh", "yaml", "yml", "toml", "pl", "pm", "r",
        ] {
            m.insert(ext, HASH_ONLY);
        }
        m.insert("sql", SQL_STYLE);
        m.insert("lua", LUA_STYLE);
        for ext in ["html", "htm", "xml", "vue", "svelte"] {
            m.insert(ext, HTML_STYLE);
        }
        for ext in ["css", "scss", "less"] {
            m.insert(ext, CSS_STYLE);
        }
        m.insert("ps1", PS_STYLE);
        for ext in ["vhd", "vhdl"] {
            m.insert(ext, VHDL_STYLE);
        }
        for ext in ["ini", "cfg"] {
            m.insert(ext, INI_STYLE);
        }
        m
    })
}

fn special_filenames() -> &'static HashMap<&'static str, CommentStyle> {
    static MAP: OnceLock<HashMap<&'static str, CommentStyle>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        m.insert("dockerfile", HASH_ONLY);
        m.insert("makefile", HASH_ONLY);
        m
    })
}

/// Look up the CommentStyle for a file path by its basename/extension, or
/// `None` if the extension isn't recognized (such files are always
/// classified as "source", never guessed at as comments).
pub(super) fn comment_style_for_path(path: &str) -> Option<CommentStyle> {
    if path.is_empty() {
        return None;
    }
    let basename = path.rsplit('/').next().unwrap_or(path);
    let lower = basename.to_lowercase();
    if let Some(style) = special_filenames().get(lower.as_str()) {
        return Some(*style);
    }
    if let Some(idx) = basename.rfind('.') {
        let ext = basename[idx + 1..].to_lowercase();
        return comment_styles().get(ext.as_str()).copied();
    }
    None
}
