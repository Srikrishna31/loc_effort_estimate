"""Turn the per-user/repo running totals (results/pr_rows) into the final
flat rows list: PR rows, optional file-detail rows, per-repo subtotals,
per-user totals (including zero-PR users), and a grand total. Mirrors the
Rust `build_rows.rs`.
"""
from .row_builders import accumulate, file_row, new_bucket, pr_row, summary_row


def build_rows(uuid_to_name, results, pr_rows, file_details, line_stats):
    rows = []
    for uuid, per_repo in results.items():
        name = uuid_to_name[uuid]
        total_merged = new_bucket()
        total_closed = new_bucket()
        # A per-repo "subtotal" row only earns its keep when a user touched
        # more than one repo -- with exactly one, "subtotal" and "TOTAL
        # across repos" would carry identical numbers, showing up as a
        # seemingly duplicated total row.
        show_subtotals = len(per_repo) > 1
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
                rows.append(pr_row(name, repo, pr))
                if file_details:
                    for f in pr["files"]:
                        rows.append(file_row(name, repo, pr["id"], pr["state"], f))
            if show_subtotals:
                rows.append(
                    summary_row("subtotal", name, repo, repo_stats["merged"], repo_stats["closed"], line_stats)
                )
            total_merged = accumulate(total_merged, repo_stats["merged"])
            total_closed = accumulate(total_closed, repo_stats["closed"])
        rows.append(summary_row("total", name, "TOTAL", total_merged, total_closed, line_stats))

    # Users resolved but with zero matching merged PRs still show up with a TOTAL=0 row.
    seen_users = {r["user"] for r in rows if r["row_type"] == "total"}
    for uuid, name in uuid_to_name.items():
        if name not in seen_users:
            rows.append(summary_row("total", name, "TOTAL", new_bucket(), new_bucket(), line_stats))

    # Grand total: sums every user's "total" row into one final row, so
    # the report always ends with a single across-all-users figure.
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
            grand_merged["added_test"] += r["lines_added_test"]
            grand_merged["removed_test"] += r["lines_removed_test"]
            grand_merged["added_production"] += r["lines_added_production"]
            grand_merged["removed_production"] += r["lines_removed_production"]
            if line_stats:
                grand_merged["comment_added"] += r["comment_lines_added"] or 0
                grand_merged["comment_removed"] += r["comment_lines_removed"] or 0
                grand_merged["source_added"] += r["source_lines_added"] or 0
                grand_merged["source_removed"] += r["source_lines_removed"] or 0
                grand_merged["blank_added"] += r["blank_lines_added"] or 0
                grand_merged["blank_removed"] += r["blank_lines_removed"] or 0
            grand_closed["prs"] += r["closed_prs"] or 0
            grand_closed["added"] += r["closed_lines_added"] or 0
            grand_closed["removed"] += r["closed_lines_removed"] or 0
    rows.append(summary_row("grand_total", "GRAND TOTAL", "TOTAL", grand_merged, grand_closed, line_stats))

    return rows
