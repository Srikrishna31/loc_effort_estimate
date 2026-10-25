"""Classify diff lines as comment/source/blank (heuristically, per
CommentStyle) and summarize the results, for the --line-stats feature.

This is a heuristic, not a real per-language parser: it only looks at
whole-line prefixes and block-comment open/close tokens, so it can be
fooled by e.g. "//" inside a string literal, or a block comment that opens
before the 3-line diff context window starts (in which case the first
lines of that comment inside the hunk are misread as code). It covers
common languages well; files with an unrecognized extension are always
counted as "source" (never silently counted as comments).
"""
from collections import namedtuple

from .filters import is_excluded

CommentStyle = namedtuple("CommentStyle", ["line_prefixes", "block_start", "block_end"])

_C_STYLE = CommentStyle(("//",), "/*", "*/")
_HASH_ONLY = CommentStyle(("#",), None, None)
_SQL_STYLE = CommentStyle(("--",), "/*", "*/")
_LUA_STYLE = CommentStyle(("--",), "--[[", "]]")
_HTML_STYLE = CommentStyle((), "<!--", "-->")
_CSS_STYLE = CommentStyle((), "/*", "*/")
_PS_STYLE = CommentStyle(("#",), "<#", "#>")
_VHDL_STYLE = CommentStyle(("--",), None, None)
_INI_STYLE = CommentStyle(("#", ";"), None, None)

COMMENT_STYLES = {
    ".c": _C_STYLE, ".h": _C_STYLE, ".cpp": _C_STYLE, ".cc": _C_STYLE, ".cxx": _C_STYLE,
    ".hpp": _C_STYLE, ".hxx": _C_STYLE, ".java": _C_STYLE, ".js": _C_STYLE, ".jsx": _C_STYLE,
    ".ts": _C_STYLE, ".tsx": _C_STYLE, ".go": _C_STYLE, ".rs": _C_STYLE, ".cs": _C_STYLE,
    ".swift": _C_STYLE, ".kt": _C_STYLE, ".kts": _C_STYLE, ".scala": _C_STYLE, ".mm": _C_STYLE,
    ".php": _C_STYLE, ".proto": _C_STYLE, ".v": _C_STYLE, ".sv": _C_STYLE,
    ".py": _HASH_ONLY, ".rb": _HASH_ONLY, ".sh": _HASH_ONLY, ".bash": _HASH_ONLY, ".zsh": _HASH_ONLY,
    ".yaml": _HASH_ONLY, ".yml": _HASH_ONLY, ".toml": _HASH_ONLY, ".pl": _HASH_ONLY, ".pm": _HASH_ONLY,
    ".r": _HASH_ONLY,
    ".sql": _SQL_STYLE,
    ".lua": _LUA_STYLE,
    ".html": _HTML_STYLE, ".htm": _HTML_STYLE, ".xml": _HTML_STYLE, ".vue": _HTML_STYLE, ".svelte": _HTML_STYLE,
    ".css": _CSS_STYLE, ".scss": _CSS_STYLE, ".less": _CSS_STYLE,
    ".ps1": _PS_STYLE,
    ".vhd": _VHDL_STYLE, ".vhdl": _VHDL_STYLE,
    ".ini": _INI_STYLE, ".cfg": _INI_STYLE,
}
SPECIAL_FILENAMES = {
    "dockerfile": _HASH_ONLY,
    "makefile": _HASH_ONLY,
}


def comment_style_for_path(path: str, styles: dict | None = None, special_filenames: dict | None = None):
    """Look up the CommentStyle for a file path by its basename/extension,
    or None if the extension isn't recognized (such files are always
    classified as "source", never guessed at as comments).

    `styles`/`special_filenames` default to the built-in
    COMMENT_STYLES/SPECIAL_FILENAMES tables; pass the merged tables from
    `build_comment_style_tables` to honor a config's `comment_styles:`
    overrides (see §2.1 in ROADMAP.md / LINE_STATS.md §3).
    """
    styles = COMMENT_STYLES if styles is None else styles
    special_filenames = SPECIAL_FILENAMES if special_filenames is None else special_filenames
    if not path:
        return None
    basename = path.rsplit("/", 1)[-1]
    special = special_filenames.get(basename.lower())
    if special is not None:
        return special
    if "." in basename:
        ext = "." + basename.rsplit(".", 1)[-1].lower()
        return styles.get(ext)
    return None


def validate_comment_style_override(key: str, override: dict):
    """An override must set at least one of `line_prefixes` (non-empty) or
    `block_start` -- one with neither would never classify anything as a
    comment, which is indistinguishable from just not listing the
    extension at all and is almost certainly a config mistake.
    """
    allowed_keys = {"line_prefixes", "block_start", "block_end"}
    unknown = set(override) - allowed_keys
    if unknown:
        raise ValueError(f"comment_styles.{key}: unknown key(s) {sorted(unknown)}")
    has_prefixes = bool(override.get("line_prefixes"))
    has_block_start = bool(override.get("block_start"))
    if not has_prefixes and not has_block_start:
        raise ValueError(
            f"comment_styles.{key}: must set at least one of "
            "`line_prefixes` (non-empty) or `block_start`"
        )


def build_comment_style_tables(config: dict) -> tuple[dict, dict]:
    """Merge the optional `comment_styles:` config section on top of the
    built-in COMMENT_STYLES/SPECIAL_FILENAMES tables: a key starting with
    "." overrides/adds an extension (case-insensitive, leading dot
    stripped); any other key overrides/adds an exact special filename
    match (case-insensitive), the same way "dockerfile"/"makefile" are
    matched today. Returns (styles, special_filenames) ready to pass to
    comment_style_for_path.
    """
    styles = dict(COMMENT_STYLES)
    special_filenames = dict(SPECIAL_FILENAMES)
    overrides = config.get("comment_styles") or {}
    for key, override in overrides.items():
        validate_comment_style_override(key, override)
        style = CommentStyle(
            tuple(override.get("line_prefixes") or ()),
            override.get("block_start"),
            override.get("block_end"),
        )
        if key.startswith("."):
            styles[key.lower()] = style
        else:
            special_filenames[key.lower()] = style
    return styles, special_filenames


def classify_line(content: str, style, in_block: bool) -> tuple[str, bool]:
    """Classify one diff line's content (without its leading +/-/space) as
    "blank", "comment", or "source", and return the updated in-block-comment
    state for the next line of this same file-side stream.
    """
    stripped = content.strip()
    if stripped == "":
        return "blank", in_block
    if style is None:
        return "source", in_block
    if in_block:
        if style.block_end and style.block_end in stripped:
            return "comment", False
        return "comment", True
    for prefix in style.line_prefixes:
        if stripped.startswith(prefix):
            return "comment", False
    if style.block_start and stripped.startswith(style.block_start):
        after = stripped[len(style.block_start):]
        closes = bool(style.block_end) and style.block_end in after
        return "comment", not closes
    return "source", False


def _strip_diff_path_prefix(raw: str) -> str:
    """Turn a diff "--- a/path" / "+++ b/path" operand into a bare path,
    stripping the leading "a/"/"b/" git adds and any trailing tab-separated
    timestamp some diff tools append. "/dev/null" (added/deleted files) is
    returned unchanged.
    """
    s = raw.strip().split("\t", 1)[0]
    if s == "/dev/null":
        return s
    if s.startswith("a/") or s.startswith("b/"):
        return s[2:]
    return s


def parse_unified_diff_line_stats(
    diff_text: str, styles: dict | None = None, special_filenames: dict | None = None
) -> list[dict]:
    """Parse a unified diff (as returned by Bitbucket's .../diff endpoint)
    into one dict per file with comment/source/blank added/removed counts.

    Two independent in-block-comment states are tracked per file: one for
    the "old" side (removed + context lines) and one for the "new" side
    (added + context lines), since they can be different file versions.
    Context lines advance both states but aren't counted themselves.

    `styles`/`special_filenames` default to the built-in tables; pass the
    tables from `build_comment_style_tables` to honor a config's
    `comment_styles:` overrides.
    """
    results: list[dict] = []
    current: dict | None = None
    old_in_block = new_in_block = False
    old_style = new_style = None
    old_path = ""

    def flush():
        if current is not None:
            results.append(current)

    for raw_line in diff_text.splitlines():
        if raw_line.startswith("diff --git "):
            flush()
            current = {
                "path": "",
                "comment_added": 0, "comment_removed": 0,
                "source_added": 0, "source_removed": 0,
                "blank_added": 0, "blank_removed": 0,
            }
            old_in_block = new_in_block = False
            old_style = new_style = None
            old_path = ""
            continue
        if current is None:
            continue
        if raw_line.startswith("--- "):
            old_path = _strip_diff_path_prefix(raw_line[4:])
            old_style = (
                comment_style_for_path(old_path, styles, special_filenames)
                if old_path != "/dev/null"
                else None
            )
            continue
        if raw_line.startswith("+++ "):
            new_path = _strip_diff_path_prefix(raw_line[4:])
            current["path"] = new_path if new_path != "/dev/null" else old_path
            new_style = (
                comment_style_for_path(new_path, styles, special_filenames)
                if new_path != "/dev/null"
                else old_style
            )
            continue
        if raw_line.startswith("@@") or raw_line.startswith("\\"):
            continue  # hunk header, or "\ No newline at end of file"
        if not raw_line:
            continue
        prefix, content = raw_line[0], raw_line[1:]
        if prefix == "+":
            cat, new_in_block = classify_line(content, new_style, new_in_block)
            current[f"{cat}_added"] += 1
        elif prefix == "-":
            cat, old_in_block = classify_line(content, old_style, old_in_block)
            current[f"{cat}_removed"] += 1
        else:
            _, new_in_block = classify_line(content, new_style, new_in_block)
            _, old_in_block = classify_line(content, old_style, old_in_block)
    flush()
    return results


def summarize_line_stats(line_stats: list[dict], patterns: list[str]) -> dict:
    """Apply exclusion patterns (matching summarize_diffstat's), then total
    comment/source/blank added/removed counts across all kept files.
    """
    kept = [f for f in line_stats if not is_excluded(f["path"], patterns)]
    totals = {
        "comment_added": 0, "comment_removed": 0,
        "source_added": 0, "source_removed": 0,
        "blank_added": 0, "blank_removed": 0,
    }
    for f in kept:
        for key in totals:
            totals[key] += f.get(key, 0)
    return totals
