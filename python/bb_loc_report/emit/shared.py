"""Row-formatting helpers and constants shared across every renderer
(table/CSV/Markdown/HTML/XLSX): the main report table's header/cell
layout, the row-type -> CSS/fill-color mapping, and the Delivered (Merged)
Summary table rows.
"""


def main_table_headers():
    """The 27 columns of the main report table, in the same order as the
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
        "Added (Test)", "Removed (Test)",
        "Added (Production)", "Removed (Production)",
        "Comment Lines Added", "Comment Lines Removed",
        "Source Lines Added", "Source Lines Removed",
        "Blank Lines Added", "Blank Lines Removed",
        "PR Link",
    ]


def main_row_values(r):
    """The 26 non-link cell values for one row of the main report table (as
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
        s(r.get("lines_added_test")),
        s(r.get("lines_removed_test")),
        s(r.get("lines_added_production")),
        s(r.get("lines_removed_production")),
        s(r.get("comment_lines_added")),
        s(r.get("comment_lines_removed")),
        s(r.get("source_lines_added")),
        s(r.get("source_lines_removed")),
        s(r.get("blank_lines_added")),
        s(r.get("blank_lines_removed")),
    ]
    return cells, r.get("pr_url")


def row_style_class(row_type):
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


def delivered_summary_headers():
    """The 12 columns of the Delivered (Merged) Summary table, matching the
    XLSX Delivered sheet.
    """
    return [
        "User", "Delivered PRs", "Delivered Lines Added", "Delivered Lines Removed",
        "Delivered Lines Net", "Delivered Total Change", "Avg Delivered Lines/PR",
        "Closed PRs", "New Lines Added", "Modified Lines Added",
        "Test Lines Added", "Production Lines Added",
    ]


def delivered_summary_rows(rows):
    """One row per user's merged-only totals (pulled from each "total" row,
    same source data as the XLSX Delivered sheet), followed by a final
    "GRAND TOTAL" row summing every user. "Avg Delivered Lines/PR" is
    derived here (not stored on the row dict) as delivered_lines_added /
    delivered_prs, guarding divide-by-zero -- a reviewer-workload signal,
    since the same total delivered LOC spread across fewer, larger PRs is
    harder to review than many small ones. Shared by render_markdown and
    render_html.
    """
    result = []
    # [prs, added, removed, net, total_change, closed, new_added, mod_added,
    # test_added, production_added]; avg_delivered_lines_per_pr is derived
    # from grand[0]/grand[1] afterwards, not accumulated directly (summing
    # per-user averages would be wrong).
    grand = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    for r in rows:
        if r["row_type"] != "total":
            continue
        delivered_prs = r["delivered_prs"] or 0
        delivered_lines_added = r["delivered_lines_added"] or 0
        avg_delivered_lines_per_pr = (
            delivered_lines_added / delivered_prs if delivered_prs > 0 else 0.0
        )
        summable = [
            delivered_prs,
            delivered_lines_added,
            r["delivered_lines_removed"] or 0,
            r["delivered_lines_net"] or 0,
            r["delivered_lines_total_change"] or 0,
            r["closed_prs"] or 0,
            r["lines_added_new"] or 0,
            r["lines_added_modified"] or 0,
            r.get("lines_added_test") or 0,
            r.get("lines_added_production") or 0,
        ]
        for i, v in enumerate(summable):
            grand[i] += v
        result.append((
            r["user"], *summable[:5], avg_delivered_lines_per_pr, *summable[5:],
        ))
    grand_avg = grand[1] / grand[0] if grand[0] > 0 else 0.0
    result.append(("GRAND TOTAL", *grand[:5], grand_avg, *grand[5:]))
    return result
