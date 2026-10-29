"""Build a single output row dict for each of the three row shapes: one PR,
one file within a PR (--file-details), or a subtotal/total/grand_total
summary. Mirrors the Rust `row_builders.rs`.
"""


def pr_row(name: str, repo: str, pr: dict) -> dict:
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
        "lines_added_test": pr["added_test"],
        "lines_removed_test": pr["removed_test"],
        "lines_added_production": pr["added_production"],
        "lines_removed_production": pr["removed_production"],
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
        "module": None,
        "module_prs": None,
        "module_file_count": None,
        "module_delivered_prs": None,
        "module_delivered_file_count": None,
        "module_delivered_lines_added": None,
        "module_delivered_lines_removed": None,
        "module_delivered_lines_net": None,
        "module_delivered_lines_total_change": None,
        "module_closed_prs": None,
        "module_closed_file_count": None,
        "module_closed_lines_added": None,
        "module_closed_lines_removed": None,
        "module_closed_lines_net": None,
        "module_closed_lines_total_change": None,
        "module_no_activity": False,
    }


def file_row(name: str, repo: str, pr_id: int, pr_state: str, f: dict) -> dict:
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
        "lines_added_test": None,
        "lines_removed_test": None,
        "lines_added_production": None,
        "lines_removed_production": None,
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
        "module": None,
        "module_prs": None,
        "module_file_count": None,
        "module_delivered_prs": None,
        "module_delivered_file_count": None,
        "module_delivered_lines_added": None,
        "module_delivered_lines_removed": None,
        "module_delivered_lines_net": None,
        "module_delivered_lines_total_change": None,
        "module_closed_prs": None,
        "module_closed_file_count": None,
        "module_closed_lines_added": None,
        "module_closed_lines_removed": None,
        "module_closed_lines_net": None,
        "module_closed_lines_total_change": None,
        "module_no_activity": False,
    }


def summary_row(row_type: str, name: str, repo: str, merged: dict, closed: dict, line_stats: bool) -> dict:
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
        "lines_added_test": merged["added_test"],
        "lines_removed_test": merged["removed_test"],
        "lines_added_production": merged["added_production"],
        "lines_removed_production": merged["removed_production"],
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
        "module": None,
        "module_prs": None,
        "module_file_count": None,
        "module_delivered_prs": None,
        "module_delivered_file_count": None,
        "module_delivered_lines_added": None,
        "module_delivered_lines_removed": None,
        "module_delivered_lines_net": None,
        "module_delivered_lines_total_change": None,
        "module_closed_prs": None,
        "module_closed_file_count": None,
        "module_closed_lines_added": None,
        "module_closed_lines_removed": None,
        "module_closed_lines_net": None,
        "module_closed_lines_total_change": None,
        "module_no_activity": False,
    }


def module_row(
    module: str,
    delivered_prs: int,
    delivered_file_count: int,
    delivered_added: int,
    delivered_removed: int,
    closed_prs: int,
    closed_file_count: int,
    closed_added: int,
    closed_removed: int,
) -> dict:
    """Build one "module" row for the optional per-module LOC summary (see
    module_stats.build_module_rows): `delivered_*` is this module's
    merged-only totals across every matched PR, `closed_*` is the
    closed-only totals, mirroring the same merged/closed split
    `summary_row` already applies to subtotal/total/grand_total rows. The
    generic `lines_added`/`lines_removed`/`lines_net`/`lines_total_change`
    keys (reused from every other row type's headline figures) still carry
    this module's combined (delivered + closed) total internally -- used
    by CSV/JSON's flat column dump -- but the human-facing Module Summary
    renderers (table/Markdown/HTML/XLSX) only ever display the
    `module_delivered_*`/`module_closed_*` breakdown, not this combined
    figure, since it's always exactly their sum.
    """
    total_prs = delivered_prs + closed_prs
    total_file_count = delivered_file_count + closed_file_count
    total_added = delivered_added + closed_added
    total_removed = delivered_removed + closed_removed
    return {
        "row_type": "module",
        "user": "",
        "repo": "",
        "pr_id": None,
        "title": None,
        "merged_on": None,
        "pr_state": None,
        "pr_url": None,
        "file_path": None,
        "file_status": None,
        "prs": None,
        "lines_added": total_added,
        "lines_removed": total_removed,
        "lines_net": total_added - total_removed,
        "lines_total_change": total_added + total_removed,
        "lines_added_new": None,
        "lines_removed_new": None,
        "lines_added_modified": None,
        "lines_removed_modified": None,
        "lines_added_test": None,
        "lines_removed_test": None,
        "lines_added_production": None,
        "lines_removed_production": None,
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
        "module": module,
        "module_prs": total_prs,
        "module_file_count": total_file_count,
        "module_delivered_prs": delivered_prs,
        "module_delivered_file_count": delivered_file_count,
        "module_delivered_lines_added": delivered_added,
        "module_delivered_lines_removed": delivered_removed,
        "module_delivered_lines_net": delivered_added - delivered_removed,
        "module_delivered_lines_total_change": delivered_added + delivered_removed,
        "module_closed_prs": closed_prs,
        "module_closed_file_count": closed_file_count,
        "module_closed_lines_added": closed_added,
        "module_closed_lines_removed": closed_removed,
        "module_closed_lines_net": closed_added - closed_removed,
        "module_closed_lines_total_change": closed_added + closed_removed,
        "module_no_activity": False,
    }


def module_row_no_activity(module: str) -> dict:
    """Build one "module" row for a configured module (see config's
    `modules:`) that matched zero files anywhere in the scanned data --
    pre-seeded by module_stats.build_module_rows so every configured
    module always appears in the Module Summary output, rather than
    silently vanishing when no tracked user happened to touch it. Every
    numeric field is None (rendered as "N/A", not 0, by every renderer)
    and `module_no_activity` is True, which renderers also use to
    highlight the row in red.
    """
    return {
        "row_type": "module",
        "user": "",
        "repo": "",
        "pr_id": None,
        "title": None,
        "merged_on": None,
        "pr_state": None,
        "pr_url": None,
        "file_path": None,
        "file_status": None,
        "prs": None,
        "lines_added": 0,
        "lines_removed": 0,
        "lines_net": 0,
        "lines_total_change": 0,
        "lines_added_new": None,
        "lines_removed_new": None,
        "lines_added_modified": None,
        "lines_removed_modified": None,
        "lines_added_test": None,
        "lines_removed_test": None,
        "lines_added_production": None,
        "lines_removed_production": None,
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
        "module": module,
        "module_prs": None,
        "module_file_count": None,
        "module_delivered_prs": None,
        "module_delivered_file_count": None,
        "module_delivered_lines_added": None,
        "module_delivered_lines_removed": None,
        "module_delivered_lines_net": None,
        "module_delivered_lines_total_change": None,
        "module_closed_prs": None,
        "module_closed_file_count": None,
        "module_closed_lines_added": None,
        "module_closed_lines_removed": None,
        "module_closed_lines_net": None,
        "module_closed_lines_total_change": None,
        "module_no_activity": True,
    }


def open_pr_row(name: str, repo: str, pr: dict) -> dict:
    """Same shape as `pr_row`, but `row_type: "open_pr"` for the separate
    "Open/WIP PRs" table (see `open_rows.build_open_rows`) -- a distinct
    row_type (rather than reusing "pr") so every renderer can tell the
    Open/WIP PRs table's rows apart from the main Report table's, even
    though every field means exactly what it means on a "pr" row.
    """
    row = pr_row(name, repo, pr)
    row["row_type"] = "open_pr"
    return row


def open_file_row(name: str, repo: str, pr_id: int, f: dict) -> dict:
    """Same shape as `file_row`, but `row_type: "open_file"`, mirroring
    `open_pr_row`. The PR this file belongs to is always open, so there's
    no separate `pr_state` argument (unlike `file_row`): pass "open"
    through unconditionally.
    """
    row = file_row(name, repo, pr_id, "open", f)
    row["row_type"] = "open_file"
    return row


def open_summary_row(row_type: str, name: str, repo: str, bucket: dict) -> dict:
    """Build an "open_subtotal"/"open_total"/"open_grand_total" row:
    simpler than `summary_row`, since open PRs are a single bucket with no
    merged/closed split to report -- `delivered_*`/`closed_*` stay None,
    and the headline prs/lines_* fields carry the only numbers that
    matter.
    """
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
        "prs": bucket["prs"],
        "lines_added": bucket["added"],
        "lines_removed": bucket["removed"],
        "lines_net": bucket["added"] - bucket["removed"],
        "lines_total_change": bucket["added"] + bucket["removed"],
        "lines_added_new": bucket["added_new"],
        "lines_removed_new": bucket["removed_new"],
        "lines_added_modified": bucket["added_modified"],
        "lines_removed_modified": bucket["removed_modified"],
        "lines_added_test": bucket["added_test"],
        "lines_removed_test": bucket["removed_test"],
        "lines_added_production": bucket["added_production"],
        "lines_removed_production": bucket["removed_production"],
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
        "module": None,
        "module_prs": None,
        "module_file_count": None,
        "module_delivered_prs": None,
        "module_delivered_file_count": None,
        "module_delivered_lines_added": None,
        "module_delivered_lines_removed": None,
        "module_delivered_lines_net": None,
        "module_delivered_lines_total_change": None,
        "module_closed_prs": None,
        "module_closed_file_count": None,
        "module_closed_lines_added": None,
        "module_closed_lines_removed": None,
        "module_closed_lines_net": None,
        "module_closed_lines_total_change": None,
        "module_no_activity": False,
    }


def new_bucket() -> dict:
    """A fresh zeroed running-totals bucket (one per user+repo+state)."""
    return {
        "prs": 0, "added": 0, "removed": 0,
        "added_new": 0, "removed_new": 0,
        "added_modified": 0, "removed_modified": 0,
        "added_test": 0, "removed_test": 0,
        "added_production": 0, "removed_production": 0,
        "comment_added": 0, "comment_removed": 0,
        "source_added": 0, "source_removed": 0,
        "blank_added": 0, "blank_removed": 0,
    }


def accumulate(acc: dict, bucket: dict) -> dict:
    """Fold `bucket` into a running accumulator, field by field."""
    for key in acc:
        acc[key] += bucket[key]
    return acc
