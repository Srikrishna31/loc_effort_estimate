#!/usr/bin/env python3
"""
Calculate lines-of-code changed from merged Bitbucket Cloud PRs, for a given
list of users across a given list of repos.

Auth: set BB_API_TOKEN in the environment. The token is sent as a Bearer
token (scope needed: `pullrequest`, read-only).

Usage:
    export BB_API_TOKEN=xxxxx
    python3 bb_loc_report.py --config report_settings.yaml --output csv

    # resolve usernames to UUIDs for report_settings.yaml (needs 'account' scope)
    python3 bb_loc_report.py --config report_settings.yaml --list-members --filter bhargav

    # export to Excel (needs the 'openpyxl' package: pip install openpyxl)
    python3 bb_loc_report.py --config report_settings.yaml --output xlsx --outfile report.xlsx

    # include per-file rows, with extra build-system patterns excluded
    python3 bb_loc_report.py --config report_settings.yaml --file-details --exclude "*.generated.go"
"""
import argparse
import csv
import fnmatch
import json
import os
import sys
import time
from collections import defaultdict, namedtuple
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime, timezone
from urllib.parse import quote

import requests
import yaml

API_ROOT = "https://api.bitbucket.org/2.0"
PAGELEN = 50
MAX_RETRIES = 5
MAX_WORKERS = 8  # concurrent diffstat/diff fetches; keep modest to avoid tripping rate limits

# Files matching any of these glob patterns (matched against the full path
# and against the basename) are dropped from every LOC total, so generated
# build metadata doesn't inflate a contributor's numbers. Overridable via
# `exclude_patterns` in the config, or appended to via --exclude.
DEFAULT_EXCLUDE_PATTERNS = ["BUILD", "BUILD.bazel", "*.bzl", "WORKSPACE", "WORKSPACE.bazel"]

# --- Comment/source/blank line classification (--line-stats) --------------
#
# This is a heuristic, not a real per-language parser: it only looks at
# whole-line prefixes and block-comment open/close tokens, so it can be
# fooled by e.g. "//" inside a string literal, or a block comment that
# opens before the 3-line diff context window starts (in which case the
# first lines of that comment inside the hunk are misread as code). It
# covers common languages well; files with an unrecognized extension are
# always counted as "source" (never silently counted as comments).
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


def pr_url(workspace: str, repo: str, pr_id: int) -> str:
    """Bitbucket Cloud's web (not API) URL for a pull request, so a reader
    can click straight through to it from the report."""
    return f"https://bitbucket.org/{workspace}/{repo}/pull-requests/{pr_id}"


def progress(msg: str):
    """Overwrite the current terminal line with a status message."""
    if sys.stderr.isatty():
        print(f"\r\033[K{msg}", end="", file=sys.stderr, flush=True)
    else:
        # non-interactive (redirected to a file/log): plain line, no carriage return
        print(msg, file=sys.stderr, flush=True)


def progress_done():
    if sys.stderr.isatty():
        print(file=sys.stderr)


class BitbucketClient:
    def __init__(self, token: str):
        self.session = requests.Session()
        self.session.headers.update(
            {"Authorization": f"Bearer {token}", "Accept": "application/json"}
        )

    def _request(self, url: str, params: dict | None = None):
        """GET with retry/backoff on 429 and 5xx; returns the raw Response
        so callers can read either `.json()` or `.text` as needed.
        """
        for attempt in range(1, MAX_RETRIES + 1):
            resp = self.session.get(url, params=params, timeout=30)
            if resp.status_code == 429:
                wait = int(resp.headers.get("Retry-After", 2 ** attempt))
                print(f"  rate limited, waiting {wait}s...", file=sys.stderr)
                time.sleep(wait)
                continue
            if resp.status_code >= 500:
                wait = 2 ** attempt
                print(
                    f"  server error {resp.status_code}, retrying in {wait}s...",
                    file=sys.stderr,
                )
                time.sleep(wait)
                continue
            resp.raise_for_status()
            return resp
        raise RuntimeError(f"Exceeded retries for GET {url}")

    def get(self, url: str, params: dict | None = None) -> dict:
        """GET a JSON endpoint with retry/backoff on 429 and 5xx."""
        return self._request(url, params).json()

    def get_text(self, url: str, params: dict | None = None) -> str:
        """GET a plain-text endpoint (e.g. a raw diff) with the same
        retry/backoff as `get`.
        """
        return self._request(url, params).text

    def paginate(self, url: str, params: dict | None = None, on_page=None):
        """Yield every item across all pages of a paginated endpoint.

        If `on_page` is given, it is called after each page fetch as
        on_page(fetched_so_far, total_size_or_None) so callers can render
        progress without needing to know about pagination internals.
        """
        next_url, next_params = url, params
        fetched = 0
        while next_url:
            data = self.get(next_url, next_params)
            values = data.get("values", [])
            fetched += len(values)
            if on_page:
                on_page(fetched, data.get("size"))
            yield from values
            next_url = data.get("next")
            next_params = None  # `next` already encodes query params

    def resolve_user(self, identifier: str) -> dict:
        """Resolve a username/nickname/UUID to a stable account object.

        Requires the `account` scope on the token. If the config already
        provides a UUID, prefer skipping this call entirely (see
        resolve_identifier below), since matching PR authors only needs the
        `pullrequest` scope.
        """
        url = f"{API_ROOT}/users/{quote(identifier, safe='')}"
        return self.get(url)

    def list_workspace_members(self, workspace: str, on_page=None):
        """Yield {display_name, uuid, ...} for every member of a workspace.

        Requires the `account` scope on the token.
        """
        url = f"{API_ROOT}/workspaces/{quote(workspace, safe='')}/members"
        for entry in self.paginate(url, {"pagelen": PAGELEN}, on_page=on_page):
            yield entry.get("user") or {}

    def build_member_index(self, workspace: str) -> dict:
        """Fetch all workspace members once and index them by lowercased
        username, nickname, and display_name, so multiple username lookups
        don't each re-fetch the whole member list. Requires the `account`
        scope; returns {} (not raised) on 4xx so callers can fall back.
        """
        index = {}
        try:
            for member in self.list_workspace_members(workspace):
                for key in (member.get("username"), member.get("nickname"), member.get("display_name")):
                    if key:
                        index.setdefault(key.lower(), member)
        except requests.HTTPError as e:
            if e.response is not None and 400 <= e.response.status_code < 500:
                return {}
            raise
        return index

    def supports_author_query(self, workspace: str, repo: str, uuids: list[str]) -> bool:
        """Probe whether this Bitbucket instance accepts a BBQL `author.uuid`
        filter on the pull requests list endpoint. Returns False (and lets
        the caller fall back to unfiltered scanning + client-side matching)
        on any 4xx, since BBQL support/field names can vary.
        """
        url = f"{API_ROOT}/repositories/{workspace}/{repo}/pullrequests"
        q = " OR ".join(f'author.uuid="{u}"' for u in uuids)
        try:
            self.get(url, {"state": "MERGED", "pagelen": 1, "q": q})
            return True
        except requests.HTTPError as e:
            if e.response is not None and 400 <= e.response.status_code < 500:
                return False
            raise


def parse_args():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--config", default="report_settings.yaml")
    p.add_argument("--since", default=None, help="ISO date, overrides config")
    p.add_argument("--until", default=None, help="ISO date, overrides config")
    p.add_argument(
        "--output",
        choices=["table", "csv", "json", "xlsx", "markdown", "html"],
        default="table",
    )
    p.add_argument(
        "--outfile",
        default=None,
        help="write output to this file (required for --output xlsx)",
    )
    p.add_argument(
        "--cache", default=None, help="path to a JSON cache file for PR diffstats"
    )
    p.add_argument(
        "--list-members",
        action="store_true",
        help="list workspace members (display_name + uuid) and exit; "
        "requires the 'account' scope on BB_API_TOKEN",
    )
    p.add_argument(
        "--filter",
        default=None,
        help="with --list-members, only show members whose display_name or "
        "username contains this substring (case-insensitive)",
    )
    p.add_argument(
        "--exclude",
        action="append",
        default=None,
        metavar="PATTERN",
        help="glob pattern of file paths to exclude from LOC totals (repeatable); "
        "added on top of exclude_patterns from config, which itself defaults to "
        f"{DEFAULT_EXCLUDE_PATTERNS!r}",
    )
    p.add_argument(
        "--file-details",
        action="store_true",
        help="include one row per changed file (path, status, lines added/removed) "
        "under each PR, in addition to the PR/subtotal/total rows",
    )
    p.add_argument(
        "--line-stats",
        action="store_true",
        help="additionally classify added/removed lines as comment/source/blank "
        "(heuristic, per-file-extension) by fetching each PR's full diff; "
        "slower than the default diffstat-only totals (one extra API call per PR)",
    )
    p.add_argument(
        "--charts",
        action="store_true",
        help="with --output xlsx, add charts (lines added/removed, PR split, "
        "contribution share, new-vs-modified) to the Delivered sheet; off by "
        "default since charts increase file size and generation time",
    )
    return p.parse_args()


def load_config(path: str) -> dict:
    with open(path) as f:
        return yaml.safe_load(f)


def resolve_exclude_patterns(config: dict, cli_excludes: list[str] | None) -> list[str]:
    """Config's `exclude_patterns` replaces the built-in default list when
    given; --exclude always appends on top of whichever list that resolves
    to, so a user can both override the defaults and bolt on a one-off
    pattern for a single run.
    """
    base = config.get("exclude_patterns")
    patterns = list(base) if base else list(DEFAULT_EXCLUDE_PATTERNS)
    patterns.extend(cli_excludes or [])
    return patterns


def is_excluded(path: str, patterns: list[str]) -> bool:
    """Match `path` against each glob pattern, both as the full path and as
    just its basename, so a bare pattern like "BUILD" matches
    "services/foo/BUILD" the way a .gitignore entry would, while a pattern
    containing "/" or other glob metacharacters can still target a full
    path.
    """
    if not path:
        return False
    basename = path.rsplit("/", 1)[-1]
    for pattern in patterns:
        if fnmatch.fnmatch(path, pattern) or fnmatch.fnmatch(basename, pattern):
            return True
    return False


def within_window(iso_ts: str, since: datetime | None, until: datetime | None) -> bool:
    ts = datetime.fromisoformat(iso_ts.replace("Z", "+00:00"))
    if since and ts < since:
        return False
    if until and ts > until:
        return False
    return True


def to_utc_dt(s: str | None) -> datetime | None:
    if not s:
        return None
    d = datetime.fromisoformat(s)
    if d.tzinfo is None:
        d = d.replace(tzinfo=timezone.utc)
    return d


def load_cache(path: str | None) -> dict:
    if path and os.path.exists(path):
        with open(path) as f:
            return json.load(f)
    return {}


def save_cache(path: str | None, cache: dict):
    if path:
        with open(path, "w") as f:
            json.dump(cache, f)


def cached_files(cache: dict, cache_key: str) -> list[dict] | None:
    """Return the raw per-file diffstat entries for `cache_key` if present
    in the current (v2) cache format, else None so the caller treats it as
    a cache miss and re-fetches. This makes the cache forward-compatible
    with older `{key: [added, removed]}` entries: they're simply ignored
    and that one PR is re-fetched once, instead of crashing or silently
    returning stale/wrong totals.
    """
    entry = cache.get(cache_key)
    if isinstance(entry, dict) and entry.get("v") == 2:
        return entry.get("files", [])
    return None


def store_cache_files(cache: dict, cache_key: str, files: list[dict]):
    cache[cache_key] = {"v": 2, "files": files}


def cached_line_stats(cache: dict, cache_key: str) -> list[dict] | None:
    """Return the cached per-file comment/source/blank line stats for
    `cache_key`, or None on a cache miss (key absent, or present without a
    `line_stats` entry yet — e.g. written by a run that didn't use
    --line-stats).
    """
    entry = cache.get(cache_key)
    if isinstance(entry, dict) and entry.get("v") == 2 and "line_stats" in entry:
        return entry["line_stats"]
    return None


def store_cache_line_stats(cache: dict, cache_key: str, line_stats: list[dict]):
    """Attach line_stats to an existing v2 cache entry for `cache_key`,
    creating a bare one first if diffstat hasn't been cached for it yet.
    """
    entry = cache.setdefault(cache_key, {"v": 2, "files": []})
    entry["line_stats"] = line_stats


def extract_diffstat_file(entry: dict) -> dict:
    """Normalize one raw Bitbucket diffstat entry down to the fields this
    tool cares about. `status` is one of "added", "modified", "removed",
    "renamed". Binary files report null for the line-count fields.
    """
    new = entry.get("new") or {}
    old = entry.get("old") or {}
    path = new.get("path") or old.get("path") or ""
    return {
        "path": path,
        "status": entry.get("status") or "modified",
        "lines_added": entry.get("lines_added") or 0,
        "lines_removed": entry.get("lines_removed") or 0,
    }


def fetch_diffstat_entries(client: BitbucketClient, workspace: str, repo: str, pr_id: int) -> list[dict]:
    """Fetch every file's raw diffstat entry for a PR (unfiltered — exclusion
    patterns are applied later by summarize_diffstat, not here, so a cached
    copy can be re-summarized if exclude_patterns changes between runs).
    """
    url = f"{API_ROOT}/repositories/{workspace}/{repo}/pullrequests/{pr_id}/diffstat"
    return [extract_diffstat_file(entry) for entry in client.paginate(url, {"pagelen": PAGELEN})]


def summarize_diffstat(files: list[dict], patterns: list[str]) -> dict:
    """Apply exclusion patterns, then total lines added/removed overall and
    split by whether the file is brand-new ("added" status) or an edit to
    an existing file (modified/removed/renamed).
    """
    kept = [f for f in files if not is_excluded(f["path"], patterns)]
    added = sum(f["lines_added"] for f in kept)
    removed = sum(f["lines_removed"] for f in kept)
    added_new = sum(f["lines_added"] for f in kept if f["status"] == "added")
    removed_new = sum(f["lines_removed"] for f in kept if f["status"] == "added")
    return {
        "files": kept,
        "added": added,
        "removed": removed,
        "added_new": added_new,
        "removed_new": removed_new,
        "added_modified": added - added_new,
        "removed_modified": removed - removed_new,
    }


def fetch_line_stats(
    client: BitbucketClient,
    workspace: str,
    repo: str,
    pr_id: int,
    styles: dict | None = None,
    special_filenames: dict | None = None,
) -> list[dict]:
    """Fetch and parse a PR's full unified diff into per-file comment/
    source/blank added/removed counts. One extra API call per PR beyond
    the diffstat fetch, so this is only done when --line-stats is set.
    """
    url = f"{API_ROOT}/repositories/{workspace}/{repo}/pullrequests/{pr_id}/diff"
    diff_text = client.get_text(url)
    return parse_unified_diff_line_stats(diff_text, styles, special_filenames)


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


def format_duration(seconds: float) -> str:
    minutes, secs = divmod(seconds, 60)
    hours, minutes = divmod(int(minutes), 60)
    if hours:
        return f"{hours}h {minutes}m {secs:.1f}s"
    if minutes:
        return f"{minutes}m {secs:.1f}s"
    return f"{secs:.2f}s"


def _pr_row(name: str, repo: str, pr: dict) -> dict:
    ls = pr["line_stats"] or {}
    return {
        "row_type": "pr",
        "user": name,
        "repo": repo,
        "pr_id": pr["id"],
        "title": pr["title"],
        "merged_on": pr["merged_on"],
        "pr_state": pr["state"],
        "pr_url": pr["url"],
        "file_path": None,
        "file_status": None,
        "prs": None,
        "lines_added": pr["added"],
        "lines_removed": pr["removed"],
        "lines_net": pr["net"],
        "lines_total_change": pr["added"] + pr["removed"],
        "lines_added_new": pr["added_new"],
        "lines_removed_new": pr["removed_new"],
        "lines_added_modified": pr["added_modified"],
        "lines_removed_modified": pr["removed_modified"],
        "comment_lines_added": ls.get("comment_added"),
        "comment_lines_removed": ls.get("comment_removed"),
        "source_lines_added": ls.get("source_added"),
        "source_lines_removed": ls.get("source_removed"),
        "blank_lines_added": ls.get("blank_added"),
        "blank_lines_removed": ls.get("blank_removed"),
        "closed_prs": None,
        "closed_lines_added": None,
        "closed_lines_removed": None,
        "closed_lines_net": None,
        "closed_lines_total_change": None,
        "delivered_prs": None,
        "delivered_lines_added": None,
        "delivered_lines_removed": None,
        "delivered_lines_net": None,
        "delivered_lines_total_change": None,
    }


def _file_row(name: str, repo: str, pr_id: int, pr_state: str, f: dict) -> dict:
    return {
        "row_type": "file",
        "user": name,
        "repo": repo,
        "pr_id": pr_id,
        "title": None,
        "merged_on": None,
        "pr_state": pr_state,
        "pr_url": None,
        "file_path": f["path"],
        "file_status": f["status"],
        "prs": None,
        "lines_added": f["lines_added"],
        "lines_removed": f["lines_removed"],
        "lines_net": f["lines_added"] - f["lines_removed"],
        "lines_total_change": f["lines_added"] + f["lines_removed"],
        "lines_added_new": None,
        "lines_removed_new": None,
        "lines_added_modified": None,
        "lines_removed_modified": None,
        "comment_lines_added": None,
        "comment_lines_removed": None,
        "source_lines_added": None,
        "source_lines_removed": None,
        "blank_lines_added": None,
        "blank_lines_removed": None,
        "closed_prs": None,
        "closed_lines_added": None,
        "closed_lines_removed": None,
        "closed_lines_net": None,
        "closed_lines_total_change": None,
        "delivered_prs": None,
        "delivered_lines_added": None,
        "delivered_lines_removed": None,
        "delivered_lines_net": None,
        "delivered_lines_total_change": None,
    }


def _summary_row(row_type: str, name: str, repo: str, merged: dict, closed: dict, line_stats: bool) -> dict:
    """Build a subtotal/total/grand_total row. The headline
    prs/lines_added/lines_removed/lines_net/lines_total_change are total
    effort: merged + closed (declined) PRs combined, so the summary always
    reflects all the work a user put in, not just what shipped.
    `delivered_*` is the merged-only subset (what actually shipped) and
    `closed_*` is the closed-only subset; delivered + closed always sums
    back to the headline. The new/modified-file breakdown and line-stats
    detail (comment/source/blank) stay merged-only, since they describe
    delivered code specifically rather than declined attempts.
    """
    effort_prs = merged["prs"] + closed["prs"]
    effort_added = merged["added"] + closed["added"]
    effort_removed = merged["removed"] + closed["removed"]
    return {
        "row_type": row_type,
        "user": name,
        "repo": repo,
        "pr_id": None,
        "title": None,
        "merged_on": None,
        "pr_state": None,
        "pr_url": None,
        "file_path": None,
        "file_status": None,
        "prs": effort_prs,
        "lines_added": effort_added,
        "lines_removed": effort_removed,
        "lines_net": effort_added - effort_removed,
        "lines_total_change": effort_added + effort_removed,
        "lines_added_new": merged["added_new"],
        "lines_removed_new": merged["removed_new"],
        "lines_added_modified": merged["added_modified"],
        "lines_removed_modified": merged["removed_modified"],
        "comment_lines_added": merged["comment_added"] if line_stats else None,
        "comment_lines_removed": merged["comment_removed"] if line_stats else None,
        "source_lines_added": merged["source_added"] if line_stats else None,
        "source_lines_removed": merged["source_removed"] if line_stats else None,
        "blank_lines_added": merged["blank_added"] if line_stats else None,
        "blank_lines_removed": merged["blank_removed"] if line_stats else None,
        "closed_prs": closed["prs"],
        "closed_lines_added": closed["added"],
        "closed_lines_removed": closed["removed"],
        "closed_lines_net": closed["added"] - closed["removed"],
        "closed_lines_total_change": closed["added"] + closed["removed"],
        "delivered_prs": merged["prs"],
        "delivered_lines_added": merged["added"],
        "delivered_lines_removed": merged["removed"],
        "delivered_lines_net": merged["added"] - merged["removed"],
        "delivered_lines_total_change": merged["added"] + merged["removed"],
    }


def _legend_columns() -> list[tuple[str, str]]:
    """(column label, description) pairs covering every column in the
    report, in the same order they appear in the table/CSV/XLSX output.
    Shared by the table legend (joined into "Label: description" lines)
    and the XLSX Legend sheet (laid out as a two-column table), so the two
    stay in sync.
    """
    return [
        ("Row types", "a PR row is one matched pull request; a File row (only with --file-details) is one file changed within the PR above it; subtotal sums a user's PRs within one repo; TOTAL sums a user across all repos; GRAND TOTAL sums every user."),
        ("User", "the PR/file author, or \"GRAND TOTAL\" on the final row."),
        ("Repo", "the repository slug, or \"TOTAL\" on a user's across-repo row."),
        ("PR #", "the Bitbucket pull request ID (PR rows only)."),
        ("Title / File", "the PR title (PR rows) or the changed file's path (File rows)."),
        ("File Status", "how the file changed: added, modified, removed, etc. (File rows only)."),
        ("Merged On", "the date the PR merged, YYYY-MM-DD (PR rows only; blank for closed PRs, which never merged)."),
        ("PR State", "\"merged\" or \"closed\" (declined) (PR/File rows only)."),
        ("PRs", "pull request count; blank on PR/File rows. On subtotal/total/grand_total rows this is total effort: merged + closed combined."),
        ("Lines Added / Lines Removed", "lines added/removed by this row. On summary rows, total effort (merged + closed) combined."),
        ("Lines Net", "Lines Added minus Lines Removed."),
        ("Total Change", "Lines Added plus Lines Removed -- diff volume regardless of direction."),
        ("Added (New Files) / Removed (New Files)", "the subset of Lines Added/Removed that came from brand-new files. Merged-only; blank unless computed."),
        ("Added (Modified Files) / Removed (Modified Files)", "the subset from edits to pre-existing files. New + Modified always sum back to Lines Added/Removed. Merged-only; blank unless computed."),
        ("Comment/Source/Blank Lines Added/Removed", "--line-stats line classification (independent counters, not nested under New/Modified). Merged-only; blank unless --line-stats is used."),
        ("Delivered (Merged) PRs/Lines Added/Removed/Net/Total Change", "the merged-only subset of the headline PRs/Lines columns: code that actually shipped. Only populated on subtotal/total/grand_total rows (CSV/JSON/table only -- the XLSX LOC Report sheet omits these columns in favor of the separate Delivered sheet, one row per user)."),
        ("Closed PRs/Lines Added/Removed/Net/Total Change", "the closed-only subset of the headline PRs/Lines columns: PRs raised but declined. Only populated on subtotal/total/grand_total rows (CSV/JSON/table only -- omitted from the XLSX LOC Report sheet). Delivered + Closed always sums back to the headline."),
        ("PR Link", "Bitbucket's web URL for the PR (PR rows only)."),
    ]


def _legend_lines() -> list[str]:
    """A short explanation of every column, appended once after the grand
    total. The headline figures on every subtotal/total/grand_total row are
    merged+closed combined ("effort"), which is easy to misread as "what
    shipped" -- this spells out the full column-by-column meaning so a
    reader doesn't have to guess.
    """
    lines = ["Legend:"]
    for label, desc in _legend_columns():
        lines.append(f"{label}: {desc}")
    return lines


def _accumulate(acc: dict, bucket: dict) -> dict:
    """Fold `bucket` into a running accumulator, field by field."""
    for key in acc:
        acc[key] += bucket[key]
    return acc


def list_members(client: BitbucketClient, workspace: str, name_filter: str | None):
    """Print every workspace member's display_name, username, and uuid so
    they can be copied into report_settings.yaml's `users:` list. Requires
    the 'account' scope on BB_API_TOKEN.
    """
    print(f"Listing members of workspace '{workspace}'...", file=sys.stderr)
    state = {"fetched": 0, "total": None}

    def on_page(fetched, total):
        state["fetched"] = fetched
        state["total"] = total
        progress(f"  fetched: {fetched}/{total if total is not None else '?'}")

    try:
        members = list(client.list_workspace_members(workspace, on_page=on_page))
    except requests.HTTPError as e:
        progress_done()
        print(f"ERROR: could not list members: {e}", file=sys.stderr)
        print(
            "  (hint: this endpoint needs the 'account' scope on your token)",
            file=sys.stderr,
        )
        sys.exit(1)
    progress_done()

    needle = name_filter.lower() if name_filter else None
    shown = 0
    for m in sorted(members, key=lambda m: (m.get("display_name") or "").lower()):
        display_name = m.get("display_name", "")
        username = m.get("username") or m.get("nickname", "")
        uuid = m.get("uuid", "")
        if needle and needle not in display_name.lower() and needle not in username.lower():
            continue
        shown += 1
        print(f"{display_name:<30} {username:<25} {uuid}")

    print(f"\n{shown}/{len(members)} member(s) shown.", file=sys.stderr)


def main():
    start = time.perf_counter()
    args = parse_args()
    config = load_config(args.config)

    token = os.environ.get("BB_API_TOKEN")
    if not token:
        print("ERROR: set BB_API_TOKEN in the environment", file=sys.stderr)
        sys.exit(1)

    workspace = config["workspace"]
    repos = config["repos"]
    user_identifiers = config["users"]
    exclude_patterns = resolve_exclude_patterns(config, args.exclude)
    try:
        comment_styles, comment_special_filenames = build_comment_style_tables(config)
    except ValueError as e:
        print(f"ERROR: invalid config: {e}", file=sys.stderr)
        sys.exit(1)

    client = BitbucketClient(token)

    if args.list_members:
        list_members(client, workspace, args.filter)
        return

    since = to_utc_dt(args.since or config.get("since"))
    until = to_utc_dt(args.until or config.get("until"))

    cache = load_cache(args.cache)

    # Step 1: resolve users to stable UUIDs so we match PR authors reliably.
    # A UUID given in config (e.g. "{abc-123-...}") is used as-is (needs no
    # extra scope). A username/nickname is first tried via /users/{id}
    # (exact match); if that 404s (wrong case, nickname vs username, etc),
    # fall back to a case-insensitive search across workspace members. Both
    # paths need the `account` scope on the token.
    print(f"Resolving {len(user_identifiers)} user(s)...", file=sys.stderr)
    uuid_to_name = {}
    raw_uuid_idents = set()  # UUIDs given as-is in config, pending a real name
    member_index = None  # built lazily, only if a plain username needs it

    for ident in user_identifiers:
        if ident.startswith("{") and ident.endswith("}"):
            uuid_to_name[ident] = ident
            raw_uuid_idents.add(ident)
            continue

        try:
            acct = client.resolve_user(ident)
            uuid_to_name[acct["uuid"]] = acct.get("display_name", ident)
            continue
        except requests.HTTPError as e:
            first_error = e

        # Exact lookup failed (wrong case, nickname vs username, etc).
        # Fall back to a case-insensitive search across workspace members,
        # built once and reused for every identifier that needs it.
        if member_index is None:
            print("  direct lookup failed; fetching workspace members to search by name...", file=sys.stderr)
            member_index = client.build_member_index(workspace)

        member = member_index.get(ident.lower())
        if member and member.get("uuid"):
            uuid_to_name[member["uuid"]] = member.get("display_name", ident)
            continue

        print(f"  WARNING: could not resolve user '{ident}': {first_error}", file=sys.stderr)
        print(
            "    (hint: usernames need the 'account' scope on your token;"
            " or pass the UUID directly in config to skip this lookup."
            " Use --list-members to search by name.)",
            file=sys.stderr,
        )

    if not uuid_to_name:
        print("ERROR: no users could be resolved, aborting", file=sys.stderr)
        sys.exit(1)

    # results[uuid][repo] = {"merged": bucket, "closed": bucket}, each bucket
    # a running total post-exclusion, split by whether the file was
    # brand-new ("added" status) or an edit to an existing file. Merged and
    # closed (declined) PRs are tracked separately so existing merged-only
    # totals stay unchanged; combined "effort" figures are derived at
    # row-build time by summing the two.
    def new_bucket():
        return {
            "prs": 0, "added": 0, "removed": 0,
            "added_new": 0, "removed_new": 0,
            "added_modified": 0, "removed_modified": 0,
            "comment_added": 0, "comment_removed": 0,
            "source_added": 0, "source_removed": 0,
            "blank_added": 0, "blank_removed": 0,
        }

    def new_repo_stats():
        return {"merged": new_bucket(), "closed": new_bucket()}

    results = defaultdict(lambda: defaultdict(new_repo_stats))
    # pr_rows[uuid][repo] = [{"id", "title", "merged_on", "state", "added",
    #                         "removed", "net", "added_new", "removed_new",
    #                         "added_modified", "removed_modified",
    #                         "files": [kept file dicts]}, ...]
    pr_rows = defaultdict(lambda: defaultdict(list))

    tracked_uuids = list(uuid_to_name.keys())

    for repo in repos:
        repo_start = time.perf_counter()
        print(f"Scanning repo {workspace}/{repo} ...", file=sys.stderr)
        url = f"{API_ROOT}/repositories/{workspace}/{repo}/pullrequests"
        # Bitbucket Cloud's pullrequests endpoint accepts a repeated `state`
        # query param to match more than one state in a single call, so
        # merged and closed (declined) PRs come back interleaved, sorted
        # together by -updated_on, in one pass. `requests` serializes a list
        # value as repeated params automatically.
        params = {
            "state": ["MERGED", "DECLINED"],
            "pagelen": PAGELEN,
            "sort": "-updated_on",
        }

        # Narrow the PR listing itself to our tracked authors wherever the
        # instance accepts a BBQL `q` filter, instead of scanning every
        # merged PR and discarding most of them client-side.
        if client.supports_author_query(workspace, repo, tracked_uuids):
            author_q = " OR ".join(f'author.uuid="{u}"' for u in tracked_uuids)
            params["q"] = author_q
            print(f"  [{repo}] using server-side author filter", file=sys.stderr)
        else:
            print(
                f"  [{repo}] author filter not supported here; scanning all merged PRs",
                file=sys.stderr,
            )

        state = {"pr_fetched": 0, "total": None, "matched": 0}

        def render():
            total_str = state["total"] if state["total"] is not None else "?"
            progress(
                f"  [{repo}] PRs scanned: {state['pr_fetched']}/{total_str} | "
                f"matched: {state['matched']}"
            )

        def on_page(pr_fetched, total):
            state["pr_fetched"] = pr_fetched
            state["total"] = total
            render()

        # Bitbucket Cloud reports a PR's `state` as one of OPEN, MERGED,
        # DECLINED, SUPERSEDED. `state=MERGED`/`state=DECLINED` are already
        # sent as server-side filters above, so only those two come back;
        # map DECLINED to "closed" (our user-facing term) and skip anything
        # else defensively.
        STATE_MAP = {"MERGED": "merged", "DECLINED": "closed"}

        matched_prs = []  # (author_uuid, pr_id, title, merged_on, state)
        for pr in client.paginate(url, params, on_page=on_page):
            pr_state = STATE_MAP.get(pr.get("state"))
            if pr_state is None:
                continue

            author = pr.get("author") or {}
            author_uuid = author.get("uuid")
            if author_uuid not in uuid_to_name:
                continue

            # Fill in the real display_name the first time we see this
            # author, for users whose config entry was a bare UUID.
            if author_uuid in raw_uuid_idents:
                real_name = author.get("display_name")
                if real_name:
                    uuid_to_name[author_uuid] = real_name
                    raw_uuid_idents.discard(author_uuid)

            merge_ts = pr.get("updated_on")
            if merge_ts and not within_window(merge_ts, since, until):
                # results are sorted by -updated_on, so once we're older than
                # `since` for this repo we can stop early. Only safe when we
                # are not also filtering by author server-side, since that
                # changes the ordering semantics minimally but updated_on
                # sort still holds either way.
                if since and datetime.fromisoformat(merge_ts.replace("Z", "+00:00")) < since:
                    break
                continue

            state["matched"] += 1
            render()
            matched_prs.append((author_uuid, pr["id"], pr.get("title", ""), merge_ts, pr_state))

        progress_done()
        print(
            f"  [{repo}] {len(matched_prs)} matching PR(s) (merged + closed), fetching diffstats...",
            file=sys.stderr,
        )

        def apply_pr(author_uuid, pr_id, title, merge_ts, pr_state, raw_files):
            summary = summarize_diffstat(raw_files, exclude_patterns)
            bucket = results[author_uuid][repo][pr_state]
            bucket["prs"] += 1
            for key in ("added", "removed", "added_new", "removed_new", "added_modified", "removed_modified"):
                bucket[key] += summary[key]
            pr_rows[author_uuid][repo].append(
                {
                    "id": pr_id,
                    "title": title,
                    "merged_on": merge_ts,
                    "state": pr_state,
                    "url": pr_url(workspace, repo, pr_id),
                    "added": summary["added"],
                    "removed": summary["removed"],
                    "net": summary["added"] - summary["removed"],
                    "added_new": summary["added_new"],
                    "removed_new": summary["removed_new"],
                    "added_modified": summary["added_modified"],
                    "removed_modified": summary["removed_modified"],
                    "files": summary["files"],
                    # Filled in below by apply_line_stats when --line-stats is
                    # set; stays None otherwise so output doesn't imply a
                    # real (possibly zero) count was computed.
                    "line_stats": None,
                }
            )

        # pr_index[(author_uuid, pr_id)] -> the dict just appended to
        # pr_rows[author_uuid][repo], so apply_line_stats can attach results
        # without re-walking pr_rows for every PR.
        pr_index = {}

        def apply_pr_indexed(author_uuid, pr_id, title, merge_ts, pr_state, raw_files):
            apply_pr(author_uuid, pr_id, title, merge_ts, pr_state, raw_files)
            pr_index[(author_uuid, pr_id)] = pr_rows[author_uuid][repo][-1]

        def apply_line_stats(author_uuid, pr_id, pr_state, raw_line_stats):
            summary = summarize_line_stats(raw_line_stats, exclude_patterns)
            bucket = results[author_uuid][repo][pr_state]
            for key in summary:
                bucket[key] += summary[key]
            pr_index[(author_uuid, pr_id)]["line_stats"] = summary

        # Diffstat fetches are independent HTTP calls, so run them concurrently.
        # The cache stores raw (unfiltered) per-file entries, so changing
        # --exclude/exclude_patterns between runs never requires a cache wipe:
        # filtering happens in apply_pr -> summarize_diffstat, after the read.
        to_fetch = []
        for author_uuid, pr_id, title, merge_ts, pr_state in matched_prs:
            cache_key = f"{workspace}/{repo}/{pr_id}"
            raw_files = cached_files(cache, cache_key)
            if raw_files is not None:
                apply_pr_indexed(author_uuid, pr_id, title, merge_ts, pr_state, raw_files)
            else:
                to_fetch.append((author_uuid, pr_id, title, merge_ts, pr_state, cache_key))

        done_count = 0

        def render_diffstat():
            progress(f"  [{repo}] diffstats fetched: {done_count}/{len(to_fetch)}")

        if to_fetch:
            with ThreadPoolExecutor(max_workers=MAX_WORKERS) as pool:
                futures = {
                    pool.submit(fetch_diffstat_entries, client, workspace, repo, pr_id): (
                        author_uuid,
                        pr_id,
                        title,
                        merge_ts,
                        pr_state,
                        cache_key,
                    )
                    for author_uuid, pr_id, title, merge_ts, pr_state, cache_key in to_fetch
                }
                for future in as_completed(futures):
                    author_uuid, pr_id, title, merge_ts, pr_state, cache_key = futures[future]
                    raw_files = future.result()
                    store_cache_files(cache, cache_key, raw_files)
                    apply_pr_indexed(author_uuid, pr_id, title, merge_ts, pr_state, raw_files)
                    done_count += 1
                    render_diffstat()
            progress_done()

        # Optional second pass: fetch each PR's full diff and classify its
        # added/removed lines as comment/source/blank. Independent of the
        # diffstat fetch above (different endpoint, its own cache entry),
        # so it's only done when --line-stats is requested.
        if args.line_stats:
            ls_to_fetch = []
            for author_uuid, pr_id, title, merge_ts, pr_state in matched_prs:
                cache_key = f"{workspace}/{repo}/{pr_id}"
                raw_line_stats = cached_line_stats(cache, cache_key)
                if raw_line_stats is not None:
                    apply_line_stats(author_uuid, pr_id, pr_state, raw_line_stats)
                else:
                    ls_to_fetch.append((author_uuid, pr_id, pr_state, cache_key))

            ls_done_count = 0

            def render_line_stats():
                progress(f"  [{repo}] diffs fetched: {ls_done_count}/{len(ls_to_fetch)}")

            if ls_to_fetch:
                with ThreadPoolExecutor(max_workers=MAX_WORKERS) as pool:
                    futures = {
                        pool.submit(
                            fetch_line_stats,
                            client,
                            workspace,
                            repo,
                            pr_id,
                            comment_styles,
                            comment_special_filenames,
                        ): (
                            author_uuid,
                            pr_id,
                            pr_state,
                            cache_key,
                        )
                        for author_uuid, pr_id, pr_state, cache_key in ls_to_fetch
                    }
                    for future in as_completed(futures):
                        author_uuid, pr_id, pr_state, cache_key = futures[future]
                        raw_line_stats = future.result()
                        store_cache_line_stats(cache, cache_key, raw_line_stats)
                        apply_line_stats(author_uuid, pr_id, pr_state, raw_line_stats)
                        ls_done_count += 1
                        render_line_stats()
                progress_done()

        print(f"  [{repo}] done in {format_duration(time.perf_counter() - repo_start)}", file=sys.stderr)

    save_cache(args.cache, cache)

    # Any UUID with zero matching merged PRs never got a display_name from an
    # author object. Try one best-effort lookup (needs the 'account' scope);
    # if that fails too, fall back to showing the UUID as-is.
    for uuid in list(raw_uuid_idents):
        try:
            acct = client.resolve_user(uuid)
            uuid_to_name[uuid] = acct.get("display_name", uuid)
        except requests.HTTPError:
            pass  # keep showing the UUID; not worth failing the whole report over

    # Build rows for output: one "pr" row per matched PR (optionally followed
    # by one "file" row per changed file, when --file-details is set), a
    # "subtotal" row per user+repo, and a "total" row per user across all
    # repos. Each row has a `row_type` so emit() can render/indent them
    # differently.
    rows = []
    for uuid, per_repo in results.items():
        name = uuid_to_name[uuid]
        total_merged = new_bucket()
        total_closed = new_bucket()
        for repo, repo_stats in per_repo.items():
            # Merged PRs first, closed PRs after (per the requested
            # ordering); newest-first within each group.
            merged_prs = sorted(
                (p for p in pr_rows[uuid][repo] if p["state"] == "merged"),
                key=lambda p: p["merged_on"] or "",
                reverse=True,
            )
            closed_prs = sorted(
                (p for p in pr_rows[uuid][repo] if p["state"] == "closed"),
                key=lambda p: p["merged_on"] or "",
                reverse=True,
            )
            for pr in merged_prs + closed_prs:
                rows.append(_pr_row(name, repo, pr))
                if args.file_details:
                    for f in pr["files"]:
                        rows.append(_file_row(name, repo, pr["id"], pr["state"], f))
            rows.append(
                _summary_row(
                    "subtotal", name, repo, repo_stats["merged"], repo_stats["closed"], args.line_stats
                )
            )
            total_merged = _accumulate(total_merged, repo_stats["merged"])
            total_closed = _accumulate(total_closed, repo_stats["closed"])
        rows.append(_summary_row("total", name, "TOTAL", total_merged, total_closed, args.line_stats))

    # Users resolved but with zero matching merged PRs still show up with a TOTAL=0 row
    seen_users = {r["user"] for r in rows if r["row_type"] == "total"}
    for uuid, name in uuid_to_name.items():
        if name not in seen_users:
            rows.append(_summary_row("total", name, "TOTAL", new_bucket(), new_bucket(), args.line_stats))

    # Grand total: sums every user's "total" row into one final row, so the
    # report always ends with a single across-all-users figure.
    grand_merged = new_bucket()
    grand_closed = new_bucket()
    for r in rows:
        if r["row_type"] == "total":
            grand_merged["prs"] += r["delivered_prs"]
            grand_merged["added"] += r["delivered_lines_added"]
            grand_merged["removed"] += r["delivered_lines_removed"]
            grand_merged["added_new"] += r["lines_added_new"]
            grand_merged["removed_new"] += r["lines_removed_new"]
            grand_merged["added_modified"] += r["lines_added_modified"]
            grand_merged["removed_modified"] += r["lines_removed_modified"]
            if args.line_stats:
                grand_merged["comment_added"] += r["comment_lines_added"] or 0
                grand_merged["comment_removed"] += r["comment_lines_removed"] or 0
                grand_merged["source_added"] += r["source_lines_added"] or 0
                grand_merged["source_removed"] += r["source_lines_removed"] or 0
                grand_merged["blank_added"] += r["blank_lines_added"] or 0
                grand_merged["blank_removed"] += r["blank_lines_removed"] or 0
            grand_closed["prs"] += r["closed_prs"] or 0
            grand_closed["added"] += r["closed_lines_added"] or 0
            grand_closed["removed"] += r["closed_lines_removed"] or 0
    rows.append(
        _summary_row("grand_total", "GRAND TOTAL", "TOTAL", grand_merged, grand_closed, args.line_stats)
    )

    elapsed = time.perf_counter() - start
    print(f"Total time: {format_duration(elapsed)}", file=sys.stderr)

    emit(rows, args.output, args.outfile, args.charts)


def write_xlsx(rows, outfile, charts=False):
    """Write rows to an .xlsx with one data table: PR rows (plus optional
    file rows), bolded subtotal/total rows, matching the table/csv layout.
    Requires openpyxl.
    """
    try:
        from openpyxl import Workbook
        from openpyxl.styles import Font, PatternFill
    except ImportError:
        print(
            "ERROR: --output xlsx requires the 'openpyxl' package "
            "(pip install openpyxl)",
            file=sys.stderr,
        )
        sys.exit(1)

    wb = Workbook()
    ws = wb.active
    ws.title = "LOC Report"

    headers = [
        "User", "Repo", "PR #", "Title / File", "File Status", "Merged On", "PR State",
        "PRs", "Lines Added", "Lines Removed", "Lines Net", "Total Change",
        "Added (New Files)", "Removed (New Files)",
        "Added (Modified Files)", "Removed (Modified Files)",
        "Comment Lines Added", "Comment Lines Removed",
        "Source Lines Added", "Source Lines Removed",
        "Blank Lines Added", "Blank Lines Removed",
        "PR Link",
    ]
    ws.append(headers)
    for cell in ws[1]:
        cell.font = Font(bold=True)

    subtotal_fill = PatternFill("solid", start_color="DCE6F1", end_color="DCE6F1")
    total_fill = PatternFill("solid", start_color="B8CCE4", end_color="B8CCE4")
    grand_total_fill = PatternFill("solid", start_color="8EA9DB", end_color="8EA9DB")
    file_fill = PatternFill("solid", start_color="F2F2F2", end_color="F2F2F2")
    link_font = Font(color="0563C1", underline="single")

    for r in rows:
        merged = (r["merged_on"] or "")[:10] if r["row_type"] == "pr" else ""
        title_or_file = r["file_path"] if r["row_type"] == "file" else r["title"]
        ws.append(
            [
                r["user"],
                r["repo"],
                r["pr_id"],
                title_or_file,
                r["file_status"],
                merged,
                r.get("pr_state"),
                r.get("prs"),
                r["lines_added"],
                r["lines_removed"],
                r["lines_net"],
                r["lines_total_change"],
                r.get("lines_added_new"),
                r.get("lines_removed_new"),
                r.get("lines_added_modified"),
                r.get("lines_removed_modified"),
                r.get("comment_lines_added"),
                r.get("comment_lines_removed"),
                r.get("source_lines_added"),
                r.get("source_lines_removed"),
                r.get("blank_lines_added"),
                r.get("blank_lines_removed"),
                r.get("pr_url") or "",
            ]
        )
        row_idx = ws.max_row
        if r["row_type"] in ("subtotal", "total", "grand_total"):
            fill = (
                grand_total_fill
                if r["row_type"] == "grand_total"
                else total_fill if r["row_type"] == "total" else subtotal_fill
            )
            for cell in ws[row_idx]:
                cell.font = Font(bold=True)
                cell.fill = fill
        elif r["row_type"] == "file":
            for cell in ws[row_idx]:
                cell.fill = file_fill
        if r.get("pr_url"):
            link_cell = ws.cell(row=row_idx, column=len(headers))
            link_cell.hyperlink = r["pr_url"]
            link_cell.font = link_font

    widths = [
        20, 12, 8, 50, 10, 12, 10, 6, 12, 14, 10, 12, 10, 10, 10, 10, 12, 12, 12, 12, 12, 12, 40,
    ]
    for i, w in enumerate(widths, start=1):
        ws.column_dimensions[ws.cell(row=1, column=i).column_letter].width = w

    legend_ws = wb.create_sheet("Legend")
    legend_ws.column_dimensions["A"].width = 42
    legend_ws.column_dimensions["B"].width = 110
    legend_ws.append(["Column", "Meaning"])
    for cell in legend_ws[1]:
        cell.font = Font(bold=True)
    for label, desc in _legend_columns():
        legend_ws.append([label, desc])
        legend_ws.cell(row=legend_ws.max_row, column=1).font = Font(bold=True)

    _write_delivered_sheet(wb, rows, grand_total_fill, charts)

    wb.save(outfile)


def _write_delivered_sheet(wb, rows, grand_total_fill, charts=False):
    """A one-row-per-user table of delivered (merged-only) totals, pulled
    from each user's existing "total" row (which already carries
    `delivered_*`, `closed_prs`, and the merged-only new/modified split).
    Lets a reader see "what shipped" per person at a glance, without
    wading through the merged+closed headline or per-repo subtotals. With
    charts=True, also adds a handful of charts covering different aspects
    of the same per-user data (see `_write_delivered_charts`).
    """
    from openpyxl.styles import Font

    ws = wb.create_sheet("Delivered")
    headers = [
        "User", "Delivered PRs", "Delivered Lines Added", "Delivered Lines Removed",
        "Delivered Lines Net", "Delivered Total Change",
        "Closed PRs", "New Lines Added", "Modified Lines Added",
    ]
    ws.append(headers)
    for cell in ws[1]:
        cell.font = Font(bold=True)

    grand = [0, 0, 0, 0, 0, 0, 0, 0]
    for r in rows:
        if r["row_type"] != "total":
            continue
        values = [
            r["delivered_prs"] or 0,
            r["delivered_lines_added"] or 0,
            r["delivered_lines_removed"] or 0,
            r["delivered_lines_net"] or 0,
            r["delivered_lines_total_change"] or 0,
            r["closed_prs"] or 0,
            r["lines_added_new"] or 0,
            r["lines_added_modified"] or 0,
        ]
        ws.append([r["user"], *values])
        for i, v in enumerate(values):
            grand[i] += v

    # Capture the per-user row range before appending GRAND TOTAL below, so
    # charts compare users against each other without the grand total's
    # much larger bar/slice distorting the scale.
    last_user_row = ws.max_row

    ws.append(["GRAND TOTAL", *grand])
    for cell in ws[ws.max_row]:
        cell.font = Font(bold=True)
        cell.fill = grand_total_fill

    widths = [20, 14, 18, 18, 16, 18, 12, 16, 18]
    for i, w in enumerate(widths, start=1):
        ws.column_dimensions[ws.cell(row=1, column=i).column_letter].width = w

    if charts and last_user_row >= 2:
        _write_delivered_charts(ws, last_user_row)


def _write_delivered_charts(ws, last_user_row):
    """Four charts covering different aspects of the same per-user
    Delivered data, stacked vertically starting at column K: added-vs-
    removed volume, merged-vs-closed PR split, each user's share of total
    delivered effort, and a new-vs-modified breakdown of what they added.
    All exclude the GRAND TOTAL row so per-user bars/slices aren't dwarfed
    by the sum of everyone.
    """
    from openpyxl.chart import BarChart, PieChart, Reference
    from openpyxl.chart.label import DataLabelList

    categories = Reference(ws, min_col=1, min_row=2, max_row=last_user_row)

    added_vs_removed = BarChart()
    added_vs_removed.type = "col"
    added_vs_removed.title = "Delivered Lines Added vs Removed by User"
    added_vs_removed.legend.position = "b"
    added = Reference(ws, min_col=3, min_row=1, max_row=last_user_row)
    removed = Reference(ws, min_col=4, min_row=1, max_row=last_user_row)
    added_vs_removed.add_data(added, titles_from_data=True)
    added_vs_removed.add_data(removed, titles_from_data=True)
    added_vs_removed.set_categories(categories)
    ws.add_chart(added_vs_removed, "K1")

    pr_split = BarChart()
    pr_split.type = "col"
    pr_split.title = "Merged vs Closed PRs by User"
    pr_split.legend.position = "b"
    delivered_prs = Reference(ws, min_col=2, min_row=1, max_row=last_user_row)
    closed_prs = Reference(ws, min_col=7, min_row=1, max_row=last_user_row)
    pr_split.add_data(delivered_prs, titles_from_data=True)
    pr_split.add_data(closed_prs, titles_from_data=True)
    pr_split.set_categories(categories)
    ws.add_chart(pr_split, "K17")

    contribution_share = PieChart()
    contribution_share.title = "Share of Total Delivered Effort by User"
    total_change = Reference(ws, min_col=6, min_row=1, max_row=last_user_row)
    contribution_share.add_data(total_change, titles_from_data=True)
    contribution_share.set_categories(categories)
    contribution_share.dataLabels = DataLabelList()
    contribution_share.dataLabels.showPercent = True
    ws.add_chart(contribution_share, "K33")

    new_vs_modified = BarChart()
    new_vs_modified.type = "col"
    new_vs_modified.grouping = "stacked"
    new_vs_modified.overlap = 100
    new_vs_modified.title = "New vs Modified Lines Added by User"
    new_vs_modified.legend.position = "b"
    new_added = Reference(ws, min_col=8, min_row=1, max_row=last_user_row)
    modified_added = Reference(ws, min_col=9, min_row=1, max_row=last_user_row)
    new_vs_modified.add_data(new_added, titles_from_data=True)
    new_vs_modified.add_data(modified_added, titles_from_data=True)
    new_vs_modified.set_categories(categories)
    ws.add_chart(new_vs_modified, "K49")


def _main_table_headers():
    """The 23 columns of the main report table, in the same order as the
    XLSX "LOC Report" sheet (no Delivered (Merged)/Closed columns -- those
    live in the separate Delivered summary, mirroring the XLSX design).
    Shared by write_xlsx, render_markdown, and render_html so the three
    stay in sync.
    """
    return [
        "User", "Repo", "PR #", "Title / File", "File Status", "Merged On", "PR State",
        "PRs", "Lines Added", "Lines Removed", "Lines Net", "Total Change",
        "Added (New Files)", "Removed (New Files)",
        "Added (Modified Files)", "Removed (Modified Files)",
        "Comment Lines Added", "Comment Lines Removed",
        "Source Lines Added", "Source Lines Removed",
        "Blank Lines Added", "Blank Lines Removed",
        "PR Link",
    ]


def _main_row_values(r):
    """The 22 non-link cell values for one row of the main report table (as
    display strings, matching the table/CSV conventions), plus the raw PR
    URL (if any) so each renderer can format the final "PR Link" column in
    its own link syntax.
    """
    merged = (r["merged_on"] or "")[:10] if r["row_type"] == "pr" else ""
    title_or_file = r["file_path"] if r["row_type"] == "file" else r["title"]

    def s(v):
        return "" if v is None else str(v)

    cells = [
        r["user"],
        r["repo"],
        s(r["pr_id"]),
        s(title_or_file),
        s(r["file_status"]),
        merged,
        s(r.get("pr_state")),
        s(r.get("prs")),
        s(r["lines_added"]),
        s(r["lines_removed"]),
        s(r["lines_net"]),
        s(r["lines_total_change"]),
        s(r.get("lines_added_new")),
        s(r.get("lines_removed_new")),
        s(r.get("lines_added_modified")),
        s(r.get("lines_removed_modified")),
        s(r.get("comment_lines_added")),
        s(r.get("comment_lines_removed")),
        s(r.get("source_lines_added")),
        s(r.get("source_lines_removed")),
        s(r.get("blank_lines_added")),
        s(r.get("blank_lines_removed")),
    ]
    return cells, r.get("pr_url")


def _row_style_class(row_type):
    """CSS class for a row's styling, matching the XLSX fill colors
    (subtotal/total/grand_total shaded blue, file rows shaded grey). None
    for a plain "pr" row.
    """
    return {
        "subtotal": "subtotal",
        "total": "total",
        "grand_total": "grand-total",
        "file": "file-row",
    }.get(row_type)


def _delivered_summary_headers():
    """The 9 columns of the Delivered (Merged) Summary table, matching the
    XLSX Delivered sheet.
    """
    return [
        "User", "Delivered PRs", "Delivered Lines Added", "Delivered Lines Removed",
        "Delivered Lines Net", "Delivered Total Change",
        "Closed PRs", "New Lines Added", "Modified Lines Added",
    ]


def _delivered_summary_rows(rows):
    """One row per user's merged-only totals (pulled from each "total" row,
    same source data as the XLSX Delivered sheet), followed by a final
    "GRAND TOTAL" row summing every user. Shared by render_markdown and
    render_html.
    """
    result = []
    grand = [0, 0, 0, 0, 0, 0, 0, 0]
    for r in rows:
        if r["row_type"] != "total":
            continue
        values = [
            r["delivered_prs"] or 0,
            r["delivered_lines_added"] or 0,
            r["delivered_lines_removed"] or 0,
            r["delivered_lines_net"] or 0,
            r["delivered_lines_total_change"] or 0,
            r["closed_prs"] or 0,
            r["lines_added_new"] or 0,
            r["lines_added_modified"] or 0,
        ]
        for i, v in enumerate(values):
            grand[i] += v
        result.append((r["user"], *values))
    result.append(("GRAND TOTAL", *grand))
    return result


def _md_escape(s):
    """Escape a cell value for Markdown table syntax: backslash-escape
    literal pipes (which would otherwise split the cell) and collapse
    embedded newlines.
    """
    return s.replace("\\", "\\\\").replace("|", "\\|").replace("\r", "").replace("\n", " ")


def _md_table_header(headers):
    return "| " + " | ".join(headers) + " |\n|" + "---|" * len(headers) + "\n"


def render_markdown(rows):
    """Renders the same three sections as the XLSX workbook (main report
    table, Delivered Summary, Legend) as GitHub/Bitbucket-flavored
    Markdown, suitable for pasting into a wiki page or PR description.
    """
    out = ["# LOC Report\n\n"]

    out.append("## Report\n\n")
    out.append(_md_table_header(_main_table_headers()))
    for r in rows:
        cells, pr_url = _main_row_values(r)
        cell_strs = [_md_escape(c) for c in cells]
        cell_strs.append(f"[View PR]({pr_url})" if pr_url else "")
        out.append("| " + " | ".join(cell_strs) + " |\n")

    out.append("\n## Delivered (Merged) Summary\n\n")
    out.append(_md_table_header(_delivered_summary_headers()))
    for user, prs, added, removed, net, total_change, closed, new_added, mod_added in (
        _delivered_summary_rows(rows)
    ):
        user_cell = f"**{_md_escape(user)}**" if user == "GRAND TOTAL" else _md_escape(user)
        out.append(
            f"| {user_cell} | {prs} | {added} | {removed} | {net} | {total_change} | "
            f"{closed} | {new_added} | {mod_added} |\n"
        )

    out.append("\n## Legend\n\n")
    out.append(_md_table_header(["Column", "Meaning"]))
    for label, desc in _legend_columns():
        out.append(f"| {_md_escape(label)} | {_md_escape(desc)} |\n")

    return "".join(out)


def _html_escape(s):
    return (
        s.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace('"', "&quot;")
    )


_HTML_HEAD = """<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>LOC Report</title>
<style>
  body { font-family: sans-serif; }
  h1, h2 { font-family: sans-serif; }
  table { border-collapse: collapse; margin-bottom: 2em; }
  th, td { border: 1px solid #ccc; padding: 4px 8px; text-align: left; white-space: nowrap; }
  th { font-weight: bold; background-color: #f0f0f0; }
  tr.subtotal td { font-weight: bold; background-color: #DCE6F1; }
  tr.total td { font-weight: bold; background-color: #B8CCE4; }
  tr.grand-total td { font-weight: bold; background-color: #8EA9DB; }
  tr.file-row td { background-color: #F2F2F2; }
  a.pr-link { color: #0563C1; text-decoration: underline; }
  div.charts { display: flex; flex-wrap: wrap; gap: 1em; margin-bottom: 2em; }
  div.charts svg { border: 1px solid #ccc; }
</style>
</head>
"""

# Excel's default chart-theme accent colors (1 and 2 used for the two-
# series bar charts, the full set cycled through for the pie slices), kept
# in sync with what rust_xlsxwriter/openpyxl fall back to when no explicit
# series color is set, so the HTML charts look like the XLSX ones.
_CHART_COLORS = ["#4472C4", "#ED7D31", "#A5A5A5", "#FFC000", "#5B9BD5", "#70AD47"]


def _svg_bar_chart(title, categories, series, stacked=False):
    """A clustered (grouped) or stacked SVG bar chart: one group of bars
    per category, one color per series. Self-contained inline SVG (no JS,
    no external resources) so the HTML report stays a single file.
    """
    width, height = 640.0, 380.0
    margin_left, margin_right = 50.0, 20.0
    margin_top, margin_bottom = 40.0, 90.0
    plot_w = width - margin_left - margin_right
    plot_h = height - margin_top - margin_bottom

    n = max(len(categories), 1)
    if stacked:
        max_val = max(
            (sum(vals[i] if i < len(vals) else 0.0 for _, vals in series) for i in range(n)),
            default=0.0,
        )
    else:
        max_val = max((v for _, vals in series for v in vals), default=0.0)
    max_val = max_val if max_val > 0.0 else 1.0

    s = [
        f'<svg viewBox="0 0 {width} {height}" width="{width}" height="{height}" '
        f'xmlns="http://www.w3.org/2000/svg" font-family="sans-serif">\n'
    ]
    s.append(
        f'<text x="{width / 2}" y="20" text-anchor="middle" font-size="14" '
        f'font-weight="bold">{_html_escape(title)}</text>\n'
    )
    s.append(
        f'<line x1="{margin_left}" y1="{margin_top}" x2="{margin_left}" '
        f'y2="{margin_top + plot_h}" stroke="#888"/>\n'
    )
    s.append(
        f'<line x1="{margin_left}" y1="{margin_top + plot_h}" '
        f'x2="{margin_left + plot_w}" y2="{margin_top + plot_h}" stroke="#888"/>\n'
    )

    group_w = plot_w / n
    series_count = max(len(series), 1)
    for i, cat in enumerate(categories):
        group_x = margin_left + i * group_w
        if stacked:
            bar_w = group_w * 0.6
            bar_x = group_x + (group_w - bar_w) / 2
            y_cursor = margin_top + plot_h
            for si, (_, vals) in enumerate(series):
                v = vals[i] if i < len(vals) else 0.0
                bar_h = (v / max_val) * plot_h
                color = _CHART_COLORS[si % len(_CHART_COLORS)]
                s.append(
                    f'<rect x="{bar_x:.1f}" y="{y_cursor - bar_h:.1f}" '
                    f'width="{bar_w:.1f}" height="{bar_h:.1f}" fill="{color}"/>\n'
                )
                y_cursor -= bar_h
        else:
            bar_w = (group_w * 0.8) / series_count
            for si, (_, vals) in enumerate(series):
                v = vals[i] if i < len(vals) else 0.0
                bar_h = (v / max_val) * plot_h
                bar_x = group_x + group_w * 0.1 + si * bar_w
                color = _CHART_COLORS[si % len(_CHART_COLORS)]
                s.append(
                    f'<rect x="{bar_x:.1f}" y="{margin_top + plot_h - bar_h:.1f}" '
                    f'width="{max(bar_w, 1.0):.1f}" height="{bar_h:.1f}" fill="{color}"/>\n'
                )
        label_x = group_x + group_w / 2
        label_y = margin_top + plot_h + 14
        s.append(
            f'<text x="{label_x:.1f}" y="{label_y:.1f}" text-anchor="end" font-size="10" '
            f'transform="rotate(-30 {label_x:.1f},{label_y:.1f})">{_html_escape(cat)}</text>\n'
        )

    legend_y = height - 25
    legend_x = margin_left
    for si, (name, _) in enumerate(series):
        color = _CHART_COLORS[si % len(_CHART_COLORS)]
        s.append(
            f'<rect x="{legend_x:.1f}" y="{legend_y:.1f}" width="10" height="10" fill="{color}"/>\n'
        )
        s.append(
            f'<text x="{legend_x + 14:.1f}" y="{legend_y + 9:.1f}" font-size="11">'
            f'{_html_escape(name)}</text>\n'
        )
        legend_x += 20 + (len(name) * 6) + 20

    s.append("</svg>\n")
    return "".join(s)


def _svg_pie_chart(title, categories, values):
    """A pie chart as an inline SVG, with each slice labeled by its
    percentage share of the total (matching the XLSX pie chart's data
    labels).
    """
    import math

    width, height = 620.0, 340.0
    cx, cy, r = 190.0, 180.0, 130.0

    total = sum(values)
    total = total if total > 0.0 else 1.0

    s = [
        f'<svg viewBox="0 0 {width} {height}" width="{width}" height="{height}" '
        f'xmlns="http://www.w3.org/2000/svg" font-family="sans-serif">\n'
    ]
    s.append(
        f'<text x="{width / 2}" y="20" text-anchor="middle" font-size="14" '
        f'font-weight="bold">{_html_escape(title)}</text>\n'
    )

    # A slice spanning (close to) the full circle degenerates under the
    # "move-to-center, arc, close" path construction below, since its start
    # and end points coincide -- draw it as a plain circle instead.
    nonzero = [i for i, v in enumerate(values) if v > 0.0]
    if len(nonzero) == 1:
        color = _CHART_COLORS[nonzero[0] % len(_CHART_COLORS)]
        s.append(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r:.1f}" fill="{color}"/>\n')
        s.append(
            f'<text x="{cx:.1f}" y="{cy:.1f}" text-anchor="middle" font-size="11" '
            f'fill="#fff">100%</text>\n'
        )
    else:
        start_angle = -math.pi / 2
        for i, v in enumerate(values):
            frac = v / total
            sweep = frac * 2 * math.pi
            end_angle = start_angle + sweep
            x1 = cx + r * math.cos(start_angle)
            y1 = cy + r * math.sin(start_angle)
            x2 = cx + r * math.cos(end_angle)
            y2 = cy + r * math.sin(end_angle)
            large_arc = 1 if sweep > math.pi else 0
            color = _CHART_COLORS[i % len(_CHART_COLORS)]
            if v > 0.0:
                s.append(
                    f'<path d="M {cx:.1f},{cy:.1f} L {x1:.2f},{y1:.2f} '
                    f'A {r},{r} 0 {large_arc} 1 {x2:.2f},{y2:.2f} Z" fill="{color}"/>\n'
                )
                mid_angle = start_angle + sweep / 2
                label_r = r * 0.65
                lx = cx + label_r * math.cos(mid_angle)
                ly = cy + label_r * math.sin(mid_angle)
                pct = round(frac * 100)
                if pct > 0:
                    s.append(
                        f'<text x="{lx:.1f}" y="{ly:.1f}" text-anchor="middle" '
                        f'font-size="11" fill="#fff">{pct:.0f}%</text>\n'
                    )
            start_angle = end_angle

    legend_x = cx + r + 30
    legend_y = cy - r + 10
    for i, cat in enumerate(categories):
        color = _CHART_COLORS[i % len(_CHART_COLORS)]
        s.append(
            f'<rect x="{legend_x:.1f}" y="{legend_y:.1f}" width="10" height="10" fill="{color}"/>\n'
        )
        s.append(
            f'<text x="{legend_x + 14:.1f}" y="{legend_y + 9:.1f}" font-size="11">'
            f'{_html_escape(cat)}</text>\n'
        )
        legend_y += 16

    s.append("</svg>\n")
    return "".join(s)


def _render_delivered_charts_html(rows):
    """The same four charts as the XLSX Delivered sheet (see
    _write_delivered_charts), rendered as inline SVG instead of XLSX
    native charts: added-vs-removed volume, merged-vs-closed PR split,
    each user's share of total delivered effort, and a new-vs-modified
    breakdown. All exclude the GRAND TOTAL row, same as XLSX, so per-user
    bars/slices aren't dwarfed by the sum of everyone.
    """
    summary = _delivered_summary_rows(rows)
    if len(summary) <= 1:
        # Only the GRAND TOTAL row exists (no users) -- nothing to chart.
        return ""
    user_rows = summary[:-1]
    categories = [r[0] for r in user_rows]

    out = ["<h3>Charts</h3>\n<div class=\"charts\">\n"]

    out.append(
        _svg_bar_chart(
            "Delivered Lines Added vs Removed by User",
            categories,
            [
                ("Delivered Lines Added", [r[2] for r in user_rows]),
                ("Delivered Lines Removed", [r[3] for r in user_rows]),
            ],
        )
    )
    out.append(
        _svg_bar_chart(
            "Merged vs Closed PRs by User",
            categories,
            [
                ("Delivered (Merged) PRs", [r[1] for r in user_rows]),
                ("Closed PRs", [r[6] for r in user_rows]),
            ],
        )
    )
    out.append(
        _svg_pie_chart(
            "Share of Total Delivered Effort by User",
            categories,
            [r[5] for r in user_rows],
        )
    )
    out.append(
        _svg_bar_chart(
            "New vs Modified Lines Added by User",
            categories,
            [
                ("New Lines Added", [r[7] for r in user_rows]),
                ("Modified Lines Added", [r[8] for r in user_rows]),
            ],
            stacked=True,
        )
    )

    out.append("</div>\n")
    return "".join(out)


def render_html(rows, charts=False):
    """Renders the same three sections as the XLSX workbook (main report
    table, Delivered Summary, Legend) as a standalone HTML document, with
    the same shading/link colors as the XLSX output. With charts=True,
    also adds the same four charts as the XLSX Delivered sheet, as inline
    SVG so the HTML stays a single self-contained file.
    """
    out = [_HTML_HEAD, "<body>\n<h1>LOC Report</h1>\n"]

    out.append("<h2>Report</h2>\n<table>\n<thead><tr>")
    for h in _main_table_headers():
        out.append(f"<th>{_html_escape(h)}</th>")
    out.append("</tr></thead>\n<tbody>\n")
    for r in rows:
        cls = _row_style_class(r["row_type"])
        class_attr = f' class="{cls}"' if cls else ""
        out.append(f"<tr{class_attr}>")
        cells, pr_url = _main_row_values(r)
        for c in cells:
            out.append(f"<td>{_html_escape(c)}</td>")
        if pr_url:
            out.append(
                f'<td><a class="pr-link" href="{_html_escape(pr_url)}">View PR</a></td>'
            )
        else:
            out.append("<td></td>")
        out.append("</tr>\n")
    out.append("</tbody>\n</table>\n")

    out.append("<h2>Delivered (Merged) Summary</h2>\n<table>\n<thead><tr>")
    for h in _delivered_summary_headers():
        out.append(f"<th>{_html_escape(h)}</th>")
    out.append("</tr></thead>\n<tbody>\n")
    for user, prs, added, removed, net, total_change, closed, new_added, mod_added in (
        _delivered_summary_rows(rows)
    ):
        class_attr = ' class="grand-total"' if user == "GRAND TOTAL" else ""
        out.append(
            f"<tr{class_attr}><td>{_html_escape(user)}</td><td>{prs}</td><td>{added}</td>"
            f"<td>{removed}</td><td>{net}</td><td>{total_change}</td><td>{closed}</td>"
            f"<td>{new_added}</td><td>{mod_added}</td></tr>\n"
        )
    out.append("</tbody>\n</table>\n")

    if charts:
        out.append(_render_delivered_charts_html(rows))

    out.append(
        "<h2>Legend</h2>\n<table>\n<thead><tr><th>Column</th><th>Meaning</th></tr></thead>\n<tbody>\n"
    )
    for label, desc in _legend_columns():
        out.append(f"<tr><td>{_html_escape(label)}</td><td>{_html_escape(desc)}</td></tr>\n")
    out.append("</tbody>\n</table>\n</body>\n</html>\n")

    return "".join(out)


def emit(rows, fmt, outfile, charts=False):
    if fmt == "xlsx":
        if not outfile:
            print("ERROR: --outfile is required for --output xlsx", file=sys.stderr)
            sys.exit(1)
        write_xlsx(rows, outfile, charts)
        print(f"Written to {outfile}", file=sys.stderr)
        return
    if fmt == "json":
        text = json.dumps(rows, indent=2)
        _write(text, outfile)
    elif fmt == "csv":
        import io

        buf = io.StringIO()
        fieldnames = [
            "row_type", "user", "repo", "pr_id", "title", "merged_on", "pr_state", "pr_url",
            "file_path", "file_status",
            "prs", "lines_added", "lines_removed", "lines_net", "lines_total_change",
            "lines_added_new", "lines_removed_new",
            "lines_added_modified", "lines_removed_modified",
            "comment_lines_added", "comment_lines_removed",
            "source_lines_added", "source_lines_removed",
            "blank_lines_added", "blank_lines_removed",
            "delivered_prs", "delivered_lines_added", "delivered_lines_removed",
            "delivered_lines_net", "delivered_lines_total_change",
            "closed_prs", "closed_lines_added", "closed_lines_removed",
            "closed_lines_net", "closed_lines_total_change",
        ]
        writer = csv.DictWriter(buf, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(rows)
        _write(buf.getvalue(), outfile)
    elif fmt == "markdown":
        _write(render_markdown(rows), outfile)
    elif fmt == "html":
        _write(render_html(rows, charts), outfile)
    else:
        lines = []
        last_user = last_repo = None
        for r in rows:
            if r["row_type"] == "grand_total":
                lines.append("")
                lines.append(
                    f"GRAND TOTAL: {r['prs']} PR(s) (merged + closed), "
                    f"+{r['lines_added']} -{r['lines_removed']} net {r['lines_net']} "
                    f"total {r['lines_total_change']}  "
                    f"(new +{r['lines_added_new']}/-{r['lines_removed_new']}, "
                    f"mod +{r['lines_added_modified']}/-{r['lines_removed_modified']})"
                )
                if r.get("comment_lines_added") is not None:
                    lines.append(
                        f"  lines: comment +{r['comment_lines_added']}/-{r['comment_lines_removed']}, "
                        f"source +{r['source_lines_added']}/-{r['source_lines_removed']}, "
                        f"blank +{r['blank_lines_added']}/-{r['blank_lines_removed']}"
                    )
                lines.append(
                    f"  delivered (merged): {r['delivered_prs'] or 0} PR(s), "
                    f"+{r['delivered_lines_added'] or 0} -{r['delivered_lines_removed'] or 0} "
                    f"net {r['delivered_lines_net'] or 0} total {r['delivered_lines_total_change'] or 0}"
                )
                lines.append(
                    f"  closed: {r['closed_prs'] or 0} PR(s), "
                    f"+{r['closed_lines_added'] or 0} -{r['closed_lines_removed'] or 0} "
                    f"net {r['closed_lines_net'] or 0} total {r['closed_lines_total_change'] or 0}"
                )
                lines.append("")
                lines.extend(_legend_lines())
                continue
            if r["user"] != last_user:
                lines.append(f"\n{r['user']}")
                lines.append("=" * len(r["user"]))
                last_repo = None
            if r["row_type"] in ("pr", "subtotal") and r["repo"] != last_repo:
                lines.append(f"  [{r['repo']}]")
                lines.append(
                    f"    {'PR':<11} {'Merged':<12} {'Added':<9}{'Removed':<9} {'Net':>7}  Title"
                )
                last_repo = r["repo"]

            if r["row_type"] == "pr":
                merged = (r["merged_on"] or "")[:10]
                title = r["title"] or ""
                if len(title) > 60:
                    title = title[:57] + "..."
                state_tag = "[closed] " if r.get("pr_state") == "closed" else ""
                lines.append(
                    f"    PR #{r['pr_id']:<8} {merged:<12} "
                    f"+{r['lines_added']:<8}-{r['lines_removed']:<8} "
                    f"net {r['lines_net']:>7} total {r['lines_total_change']:<7}"
                    f"(new +{r['lines_added_new']}/-{r['lines_removed_new']}, "
                    f"mod +{r['lines_added_modified']}/-{r['lines_removed_modified']})  {state_tag}{title}"
                )
                if r.get("comment_lines_added") is not None:
                    lines.append(
                        f"        lines: comment +{r['comment_lines_added']}/-{r['comment_lines_removed']}, "
                        f"source +{r['source_lines_added']}/-{r['source_lines_removed']}, "
                        f"blank +{r['blank_lines_added']}/-{r['blank_lines_removed']}"
                    )
                if r.get("pr_url"):
                    lines.append(f"        {r['pr_url']}")
            elif r["row_type"] == "file":
                lines.append(
                    f"        {r['file_status']:<10} "
                    f"+{r['lines_added']:<6}-{r['lines_removed']:<6}  {r['file_path']}"
                )
            elif r["row_type"] == "subtotal":
                lines.append(
                    f"    subtotal: {r['prs']} PR(s) (merged + closed), "
                    f"+{r['lines_added']} -{r['lines_removed']} net {r['lines_net']} "
                    f"total {r['lines_total_change']}  "
                    f"(new +{r['lines_added_new']}/-{r['lines_removed_new']}, "
                    f"mod +{r['lines_added_modified']}/-{r['lines_removed_modified']})"
                )
                if r.get("comment_lines_added") is not None:
                    lines.append(
                        f"      lines: comment +{r['comment_lines_added']}/-{r['comment_lines_removed']}, "
                        f"source +{r['source_lines_added']}/-{r['source_lines_removed']}, "
                        f"blank +{r['blank_lines_added']}/-{r['blank_lines_removed']}"
                    )
                lines.append(
                    f"      delivered (merged): {r['delivered_prs']} PR(s), "
                    f"+{r['delivered_lines_added']} -{r['delivered_lines_removed']} "
                    f"net {r['delivered_lines_net']} total {r['delivered_lines_total_change']}"
                )
                if (r.get("closed_prs") or 0) > 0:
                    lines.append(
                        f"      closed: {r['closed_prs']} PR(s), "
                        f"+{r['closed_lines_added']} -{r['closed_lines_removed']} "
                        f"net {r['closed_lines_net']} total {r['closed_lines_total_change']}"
                    )
            else:  # total
                lines.append(
                    f"  TOTAL across repos: {r['prs']} PR(s) (merged + closed), "
                    f"+{r['lines_added']} -{r['lines_removed']} net {r['lines_net']} "
                    f"total {r['lines_total_change']}  "
                    f"(new +{r['lines_added_new']}/-{r['lines_removed_new']}, "
                    f"mod +{r['lines_added_modified']}/-{r['lines_removed_modified']})"
                )
                if r.get("comment_lines_added") is not None:
                    lines.append(
                        f"    lines: comment +{r['comment_lines_added']}/-{r['comment_lines_removed']}, "
                        f"source +{r['source_lines_added']}/-{r['source_lines_removed']}, "
                        f"blank +{r['blank_lines_added']}/-{r['blank_lines_removed']}"
                    )
                lines.append(
                    f"    delivered (merged): {r['delivered_prs'] or 0} PR(s), "
                    f"+{r['delivered_lines_added'] or 0} -{r['delivered_lines_removed'] or 0} "
                    f"net {r['delivered_lines_net'] or 0} total {r['delivered_lines_total_change'] or 0}"
                )
                lines.append(
                    f"    closed: {r['closed_prs'] or 0} PR(s), "
                    f"+{r['closed_lines_added'] or 0} -{r['closed_lines_removed'] or 0} "
                    f"net {r['closed_lines_net'] or 0} total {r['closed_lines_total_change'] or 0}"
                )
                last_user = last_repo = None
            last_user = r["user"]
        _write("\n".join(lines), outfile)


def _write(text, outfile):
    if outfile:
        with open(outfile, "w") as f:
            f.write(text + "\n")
        print(f"Written to {outfile}", file=sys.stderr)
    else:
        print(text)


if __name__ == "__main__":
    main()
