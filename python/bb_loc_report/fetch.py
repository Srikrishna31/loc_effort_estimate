"""Per-PR diffstat/line-stats fetch and summarization, mirroring the Rust
`summarize.rs` + the fetch half of `fetch.rs`.
"""
from .bitbucket import API_ROOT, BitbucketClient, PAGELEN
from .comments import parse_unified_diff_line_stats
from .filters import is_excluded, is_test_file


def pr_url(workspace: str, repo: str, pr_id: int) -> str:
    """Bitbucket Cloud's web (not API) URL for a pull request, so a reader
    can click straight through to it from the report."""
    return f"https://bitbucket.org/{workspace}/{repo}/pull-requests/{pr_id}"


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


def summarize_diffstat(files: list[dict], patterns: list[str], test_patterns: list[str]) -> dict:
    """Apply exclusion patterns, then total lines added/removed overall,
    split by whether the file is brand-new ("added" status) or an edit to
    an existing file (modified/removed/renamed), and independently split
    by whether the file's path matches a test-file pattern (test vs.
    production code). The new-vs-modified split and the test-vs-production
    split are orthogonal classifiers run over the same kept file list, not
    nested under each other.
    """
    kept = [f for f in files if not is_excluded(f["path"], patterns)]
    added = sum(f["lines_added"] for f in kept)
    removed = sum(f["lines_removed"] for f in kept)
    added_new = sum(f["lines_added"] for f in kept if f["status"] == "added")
    removed_new = sum(f["lines_removed"] for f in kept if f["status"] == "added")
    added_test = sum(f["lines_added"] for f in kept if is_test_file(f["path"], test_patterns))
    removed_test = sum(f["lines_removed"] for f in kept if is_test_file(f["path"], test_patterns))
    return {
        "files": kept,
        "added": added,
        "removed": removed,
        "added_new": added_new,
        "removed_new": removed_new,
        "added_modified": added - added_new,
        "removed_modified": removed - removed_new,
        "added_test": added_test,
        "removed_test": removed_test,
        "added_production": added - added_test,
        "removed_production": removed - removed_test,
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
