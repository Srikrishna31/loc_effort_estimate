"""Turn the per-user/repo running totals for still-open PRs
(open_results/open_pr_rows, scanned separately by scan.scan_repo_open)
into the flat rows list for the optional "Open/WIP PRs" table: "open_pr"
rows, optional file-detail rows, per-repo subtotals, per-user totals, and
a grand total -- the open-PR mirror of build_rows.build_rows. Unlike
build_rows, there's no merged/closed split to carry: every row's
headline figures are simply this user/repo's open-PR totals. Mirrors the
Rust `open_rows.rs`.
"""
from .row_builders import accumulate, new_bucket, open_file_row, open_pr_row, open_summary_row


def build_open_rows(uuid_to_name, open_results, open_pr_rows, file_details):
    rows = []
    for uuid, per_repo in open_results.items():
        name = uuid_to_name[uuid]
        total_open = new_bucket()

        # Same "only show a subtotal when more than one repo" rule as the
        # main Report table's subtotals.
        show_subtotals = len(per_repo) > 1
        for repo, repo_stats in per_repo.items():
            prs = sorted(
                open_pr_rows[uuid][repo],
                key=lambda p: p["merged_on"] or "",
                reverse=True,
            )
            for pr in prs:
                rows.append(open_pr_row(name, repo, pr))
                if file_details:
                    for f in pr["files"]:
                        rows.append(open_file_row(name, repo, pr["id"], f))
            if show_subtotals:
                rows.append(open_summary_row("open_subtotal", name, repo, repo_stats))
            total_open = accumulate(total_open, repo_stats)
        rows.append(open_summary_row("open_total", name, "TOTAL", total_open))

    # Users resolved but with zero matching open PRs still show up with a
    # TOTAL=0 row, matching the main Report table's convention.
    seen_users = {r["user"] for r in rows if r["row_type"] == "open_total"}
    for uuid, name in uuid_to_name.items():
        if name not in seen_users:
            rows.append(open_summary_row("open_total", name, "TOTAL", new_bucket()))

    # Grand total: sums every user's "open_total" row into one final row,
    # so the Open/WIP PRs table always ends with a single across-all-users
    # figure.
    grand = new_bucket()
    for r in rows:
        if r["row_type"] != "open_total":
            continue
        grand["prs"] += r["prs"] or 0
        grand["added"] += r["lines_added"]
        grand["removed"] += r["lines_removed"]
        grand["added_new"] += r["lines_added_new"] or 0
        grand["removed_new"] += r["lines_removed_new"] or 0
        grand["added_modified"] += r["lines_added_modified"] or 0
        grand["removed_modified"] += r["lines_removed_modified"] or 0
        grand["added_test"] += r["lines_added_test"] or 0
        grand["removed_test"] += r["lines_removed_test"] or 0
        grand["added_production"] += r["lines_added_production"] or 0
        grand["removed_production"] += r["lines_removed_production"] or 0
    rows.append(open_summary_row("open_grand_total", "GRAND TOTAL", "TOTAL", grand))

    return rows
