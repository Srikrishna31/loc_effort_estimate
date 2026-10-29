"""Per-user/repo running totals (dict "buckets", keyed merged/closed) and
the fold-in helpers that populate them while scanning. Mirrors the Rust
`stats.rs`.
"""
from collections import defaultdict

from .row_builders import accumulate, new_bucket


def new_repo_stats() -> dict:
    """A fresh {"merged": bucket, "closed": bucket} pair for one user+repo."""
    return {"merged": new_bucket(), "closed": new_bucket()}


def new_results() -> dict:
    """results[uuid][repo] = new_repo_stats(), a running total post-
    exclusion, split by whether the file was brand-new ("added" status) or
    an edit to an existing file. Merged and closed (declined) PRs are
    tracked separately so existing merged-only totals stay unchanged;
    combined "effort" figures are derived at row-build time by summing the
    two.
    """
    return defaultdict(lambda: defaultdict(new_repo_stats))


def new_pr_rows() -> dict:
    """pr_rows[uuid][repo] = [{"id", "title", "merged_on", "state",
    "added", "removed", "net", "added_new", "removed_new",
    "added_modified", "removed_modified", "files", "line_stats"}, ...]
    """
    return defaultdict(lambda: defaultdict(list))


def new_open_results() -> dict:
    """open_results[uuid][repo] = new_bucket(), a running total for still-
    open (not merged, not closed) PRs -- a wholly separate scan pass/data
    structure from `new_results()`'s merged/closed buckets (see
    `scan.scan_repo_open`), since open PRs are a single bucket with no
    merged/closed split to track.
    """
    return defaultdict(lambda: defaultdict(new_bucket))


def new_open_pr_rows() -> dict:
    """Same shape as `new_pr_rows()`, but for still-open PRs (see
    `scan.scan_repo_open`/`open_rows.build_open_rows`).
    """
    return defaultdict(lambda: defaultdict(list))


__all__ = [
    "accumulate",
    "new_bucket",
    "new_repo_stats",
    "new_results",
    "new_pr_rows",
    "new_open_results",
    "new_open_pr_rows",
]
