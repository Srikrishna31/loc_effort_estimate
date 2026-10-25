"""The --output xlsx renderer: a three-sheet workbook (LOC Report, Legend,
Delivered), optionally with the five native charts on the Delivered sheet.
Requires openpyxl.
"""
import sys

from .legend import legend_columns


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
        20, 12, 8, 50, 10, 12, 10, 6, 12, 14, 10, 12, 10, 10, 10, 10, 12, 12, 12, 12, 12, 12,
        40,
    ]
    for i, w in enumerate(widths, start=1):
        ws.column_dimensions[ws.cell(row=1, column=i).column_letter].width = w

    legend_ws = wb.create_sheet("Legend")
    legend_ws.column_dimensions["A"].width = 42
    legend_ws.column_dimensions["B"].width = 110
    legend_ws.append(["Column", "Meaning"])
    for cell in legend_ws[1]:
        cell.font = Font(bold=True)
    for label, desc in legend_columns():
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
        "Delivered Lines Net", "Delivered Total Change", "Avg Delivered Lines/PR",
        "Closed PRs", "New Lines Added", "Modified Lines Added",
    ]
    ws.append(headers)
    for cell in ws[1]:
        cell.font = Font(bold=True)

    grand = [0, 0, 0, 0, 0, 0, 0, 0]
    for r in rows:
        if r["row_type"] != "total":
            continue
        delivered_prs = r["delivered_prs"] or 0
        delivered_lines_added = r["delivered_lines_added"] or 0
        avg_delivered_lines_per_pr = (
            delivered_lines_added / delivered_prs if delivered_prs > 0 else None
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
        ]
        ws.append([r["user"], *summable[:5], avg_delivered_lines_per_pr, *summable[5:]])
        for i, v in enumerate(summable):
            grand[i] += v

    # Capture the per-user row range before appending GRAND TOTAL below, so
    # charts compare users against each other without the grand total's
    # much larger bar/slice distorting the scale.
    last_user_row = ws.max_row

    grand_avg = grand[1] / grand[0] if grand[0] > 0 else None
    ws.append(["GRAND TOTAL", *grand[:5], grand_avg, *grand[5:]])
    for cell in ws[ws.max_row]:
        cell.font = Font(bold=True)
        cell.fill = grand_total_fill

    widths = [20, 14, 18, 18, 16, 18, 18, 12, 16, 18]
    for i, w in enumerate(widths, start=1):
        ws.column_dimensions[ws.cell(row=1, column=i).column_letter].width = w

    if charts and last_user_row >= 2:
        _write_delivered_charts(ws, last_user_row)


def _write_delivered_charts(ws, last_user_row):
    """Five charts covering different aspects of the same per-user
    Delivered data, stacked vertically starting at column K: added-vs-
    removed volume, merged-vs-closed PR split, each user's share of total
    delivered effort, a new-vs-modified breakdown of what they added, and
    average delivered lines per PR (reviewer-workload signal). All exclude
    the GRAND TOTAL row so per-user bars/slices aren't dwarfed by the sum
    of everyone.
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
    closed_prs = Reference(ws, min_col=8, min_row=1, max_row=last_user_row)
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
    new_added = Reference(ws, min_col=9, min_row=1, max_row=last_user_row)
    modified_added = Reference(ws, min_col=10, min_row=1, max_row=last_user_row)
    new_vs_modified.add_data(new_added, titles_from_data=True)
    new_vs_modified.add_data(modified_added, titles_from_data=True)
    new_vs_modified.set_categories(categories)
    ws.add_chart(new_vs_modified, "K49")

    avg_lines_per_pr = BarChart()
    avg_lines_per_pr.type = "col"
    avg_lines_per_pr.title = "Average Delivered Lines per PR by User"
    avg_lines_per_pr.legend.position = "b"
    avg_col = Reference(ws, min_col=7, min_row=1, max_row=last_user_row)
    avg_lines_per_pr.add_data(avg_col, titles_from_data=True)
    avg_lines_per_pr.set_categories(categories)
    ws.add_chart(avg_lines_per_pr, "K65")
