"""The .xlsx outfile renderer: a workbook with one sheet per table
(Delivered, optionally Module Summary, LOC Report -- Delivered leads, per
the user's "first sheet" request, and Module Summary (when present)
follows it directly, ahead of LOC Report), optionally with the seven native
charts on the Delivered sheet. Each sheet carries its own "Legend" block
(covering only that sheet's columns) a few rows below and to the right of
its table, rather than a single combined "Legend" sheet covering every
column across every table. Requires openpyxl.
"""
import sys

from .legend import (
    delivered_legend_columns,
    module_legend_columns,
    open_prs_legend_columns,
    report_legend_columns,
)
from .shared import (
    compute_serial_numbers,
    has_file_rows,
    has_open_file_rows,
    module_summary_headers,
    module_summary_rows,
)

_OPEN_ROW_TYPES = ("open_pr", "open_file", "open_subtotal", "open_total", "open_grand_total")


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
            "ERROR: --outfile ending in .xlsx requires the 'openpyxl' package "
            "(pip install openpyxl)",
            file=sys.stderr,
        )
        sys.exit(1)

    wb = Workbook()
    subtotal_fill = PatternFill("solid", start_color="DCE6F1", end_color="DCE6F1")
    total_fill = PatternFill("solid", start_color="B8CCE4", end_color="B8CCE4")
    grand_total_fill = PatternFill("solid", start_color="8EA9DB", end_color="8EA9DB")
    file_fill = PatternFill("solid", start_color="F2F2F2", end_color="F2F2F2")
    module_no_activity_fill = PatternFill("solid", start_color="FDECEA", end_color="FDECEA")
    module_no_activity_font = Font(color="B00000")

    # Workbook() starts with one default active sheet; reuse it for
    # "Delivered" (rather than wb.create_sheet(), which would leave that
    # default sheet behind as a stray empty fourth one) so "Delivered" is
    # the first sheet in the workbook, per the user's request.
    delivered_ws = wb.active
    delivered_ws.title = "Delivered"
    _write_delivered_sheet(delivered_ws, rows, grand_total_fill, charts)

    _write_module_summary_sheet(
        wb, rows, Font, grand_total_fill, module_no_activity_fill, module_no_activity_font
    )

    ws = wb.create_sheet("LOC Report")

    # "File Status" is only ever populated on File rows (--file-details);
    # with no file rows it would be blank on every row, so drop the column
    # entirely rather than show empty noise.
    include_file_status = has_file_rows(rows)
    serials = compute_serial_numbers(rows)

    headers = ["S.No", "User", "Title / File"]
    if include_file_status:
        headers.append("File Status")
    headers += [
        "Merged On", "PR State",
        "Lines Added", "Lines Removed", "Lines Net", "Total Change",
        "Added (New Files)", "Removed (New Files)",
        "Added (Modified Files)", "Removed (Modified Files)",
        "Added (Test)", "Removed (Test)",
        "Added (Production)", "Removed (Production)",
        "Comment Lines Added", "Comment Lines Removed",
        "Source Lines Added", "Source Lines Removed",
        "Blank Lines Added", "Blank Lines Removed",
        "Repo",
    ]
    ws.append(headers)
    for cell in ws[1]:
        cell.font = Font(bold=True)

    link_font = Font(color="0563C1", underline="single")

    # "Title / File" is column 3 (1-indexed, after "S.No"/"User"); when a
    # PR URL exists, that cell itself becomes the clickable hyperlink
    # straight through to Bitbucket, rather than a separate trailing
    # "PR Link"/"PR #" column.
    title_col = 3

    for r, serial in zip(rows, serials):
        if r["row_type"] == "module" or r["row_type"] in _OPEN_ROW_TYPES:
            # Module rows have no user/repo/PR data -- they belong on
            # their own "Module Summary" sheet below, not this one.
            # Open* rows belong on the separate "Open-WIP PRs" sheet.
            continue
        merged = (r["merged_on"] or "")[:10] if r["row_type"] == "pr" else ""
        title_or_file = r["file_path"] if r["row_type"] == "file" else r["title"]
        row_values = [serial, r["user"], title_or_file]
        if include_file_status:
            row_values.append(r["file_status"])
        row_values += [
            merged,
            r.get("pr_state"),
            r["lines_added"],
            r["lines_removed"],
            r["lines_net"],
            r["lines_total_change"],
            r.get("lines_added_new"),
            r.get("lines_removed_new"),
            r.get("lines_added_modified"),
            r.get("lines_removed_modified"),
            r.get("lines_added_test"),
            r.get("lines_removed_test"),
            r.get("lines_added_production"),
            r.get("lines_removed_production"),
            r.get("comment_lines_added"),
            r.get("comment_lines_removed"),
            r.get("source_lines_added"),
            r.get("source_lines_removed"),
            r.get("blank_lines_added"),
            r.get("blank_lines_removed"),
            r["repo"],
        ]
        ws.append(row_values)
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
            title_cell = ws.cell(row=row_idx, column=title_col)
            title_cell.hyperlink = r["pr_url"]
            title_cell.font = link_font

    widths = [8, 20, 50]
    if include_file_status:
        widths.append(10)
    widths += [12, 10, 12, 14, 10, 12, 10, 10, 10, 10, 10, 10, 10, 10, 12, 12, 12, 12, 12, 12, 12]
    for i, w in enumerate(widths, start=1):
        ws.column_dimensions[ws.cell(row=1, column=i).column_letter].width = w

    # This sheet's own Legend block, offset a couple of blank rows below
    # the table and well to the right of every real data column (col 28
    # clears "Repo", the last of up to 25 columns, with room to spare) so
    # it never shares a column with (and can't have its width clobbered
    # by) the table itself.
    _write_xlsx_legend_block(ws, Font, ws.max_row + 3, 28, report_legend_columns())

    _write_open_prs_sheet(
        wb, rows, Font, subtotal_fill, total_fill, grand_total_fill, file_fill, link_font
    )

    wb.save(outfile)


def _write_xlsx_legend_block(sheet, Font, start_row, start_col, columns):
    """Writes one sheet's own "Legend" block: a bold "Legend" title
    followed by a "Column"/"Meaning" two-column table, starting at
    (start_row, start_col) -- a gap below and to the right of that same
    sheet's data table (see callers), rather than every sheet sharing one
    combined "Legend" sheet covering every column across every table.
    """
    from openpyxl.utils import get_column_letter

    bold = Font(bold=True)
    sheet.cell(row=start_row, column=start_col, value="Legend").font = bold
    sheet.cell(row=start_row + 1, column=start_col, value="Column").font = bold
    sheet.cell(row=start_row + 1, column=start_col + 1, value="Meaning").font = bold
    for i, (label, desc) in enumerate(columns):
        row = start_row + 2 + i
        sheet.cell(row=row, column=start_col, value=label).font = bold
        sheet.cell(row=row, column=start_col + 1, value=desc)
    sheet.column_dimensions[get_column_letter(start_col)].width = 42
    sheet.column_dimensions[get_column_letter(start_col + 1)].width = 110


def _write_open_prs_sheet(
    wb, rows, Font, subtotal_fill, total_fill, grand_total_fill, file_fill, link_font
):
    """The optional "Open-WIP PRs" sheet (only added when at least one
    open_* row is present, i.e. --no-open-prs was not set and some
    tracked user has open PRs): same column layout/formatting as the "LOC
    Report" sheet (see write_xlsx's main loop), but over open_pr/
    open_file/open_subtotal/open_total/open_grand_total rows only.
    (Excel sheet names can't contain "/", hence "Open-WIP PRs" rather than
    "Open/WIP PRs".)
    """
    open_rows_present = any(r["row_type"] in _OPEN_ROW_TYPES for r in rows)
    if not open_rows_present:
        return

    sheet = wb.create_sheet("Open-WIP PRs")

    include_file_status = has_open_file_rows(rows)
    serials = compute_serial_numbers(rows)

    headers = ["S.No", "User", "Title / File"]
    if include_file_status:
        headers.append("File Status")
    headers += [
        "Merged On", "PR State",
        "Lines Added", "Lines Removed", "Lines Net", "Total Change",
        "Added (New Files)", "Removed (New Files)",
        "Added (Modified Files)", "Removed (Modified Files)",
        "Added (Test)", "Removed (Test)",
        "Added (Production)", "Removed (Production)",
        "Comment Lines Added", "Comment Lines Removed",
        "Source Lines Added", "Source Lines Removed",
        "Blank Lines Added", "Blank Lines Removed",
        "Repo",
    ]
    sheet.append(headers)
    for cell in sheet[1]:
        cell.font = Font(bold=True)

    title_col = 3

    for r, serial in zip(rows, serials):
        if r["row_type"] not in _OPEN_ROW_TYPES:
            continue
        merged = (r["merged_on"] or "")[:10] if r["row_type"] == "open_pr" else ""
        title_or_file = r["file_path"] if r["row_type"] == "open_file" else r["title"]
        row_values = [serial, r["user"], title_or_file]
        if include_file_status:
            row_values.append(r["file_status"])
        row_values += [
            merged,
            r.get("pr_state"),
            r["lines_added"],
            r["lines_removed"],
            r["lines_net"],
            r["lines_total_change"],
            r.get("lines_added_new"),
            r.get("lines_removed_new"),
            r.get("lines_added_modified"),
            r.get("lines_removed_modified"),
            r.get("lines_added_test"),
            r.get("lines_removed_test"),
            r.get("lines_added_production"),
            r.get("lines_removed_production"),
            r.get("comment_lines_added"),
            r.get("comment_lines_removed"),
            r.get("source_lines_added"),
            r.get("source_lines_removed"),
            r.get("blank_lines_added"),
            r.get("blank_lines_removed"),
            r["repo"],
        ]
        sheet.append(row_values)
        row_idx = sheet.max_row
        if r["row_type"] in ("open_subtotal", "open_total", "open_grand_total"):
            fill = (
                grand_total_fill
                if r["row_type"] == "open_grand_total"
                else total_fill if r["row_type"] == "open_total" else subtotal_fill
            )
            for cell in sheet[row_idx]:
                cell.font = Font(bold=True)
                cell.fill = fill
        elif r["row_type"] == "open_file":
            for cell in sheet[row_idx]:
                cell.fill = file_fill
        if r.get("pr_url"):
            title_cell = sheet.cell(row=row_idx, column=title_col)
            title_cell.hyperlink = r["pr_url"]
            title_cell.font = link_font

    widths = [8, 20, 50]
    if include_file_status:
        widths.append(10)
    widths += [12, 10, 12, 14, 10, 12, 10, 10, 10, 10, 10, 10, 10, 10, 12, 12, 12, 12, 12, 12, 12]
    for i, w in enumerate(widths, start=1):
        sheet.column_dimensions[sheet.cell(row=1, column=i).column_letter].width = w

    _write_xlsx_legend_block(sheet, Font, sheet.max_row + 3, 28, open_prs_legend_columns())


def _write_module_summary_sheet(
    wb, rows, Font, grand_total_fill, module_no_activity_fill, module_no_activity_font
):
    """The optional "Module Summary" sheet (only added when at least one
    "module" row is present, i.e. `modules:` was configured -- see
    config.load_config/module_stats.build_module_rows): one row per
    configured module (plus the built-in "(other)" catch-all, always
    last), with a delivered (merged-only)/closed breakdown, mirroring the
    "Delivered" sheet's merged/closed split, followed by a final
    "GRAND TOTAL" row summing every module (see module_summary_rows),
    same pattern as the "Delivered" sheet's trailing grand total. No
    "Worked On" column group: it's always exactly Delivered + Closed. A
    pre-seeded no-activity module (see row_builders.module_row_no_activity)
    writes literal "N/A" string cells for its 9 numeric columns and gets
    the red font/fill, overriding the grand-total styling (mutually
    exclusive anyway: a no-activity row is never the GRAND TOTAL row).
    """
    module_rows = module_summary_rows(rows)
    if not module_rows:
        return

    sheet = wb.create_sheet("Module Summary")
    headers = module_summary_headers()
    sheet.append(headers)
    for cell in sheet[1]:
        cell.font = Font(bold=True)

    fields = [
        "delivered_prs", "delivered_files", "delivered_added", "delivered_removed",
        "delivered_net", "closed_prs", "closed_added", "closed_removed", "closed_net",
    ]
    for entry in module_rows:
        # Real values stay native numbers (not stringified) so Excel still
        # treats them numerically; only a pre-seeded no-activity row's
        # `None` fields become the literal string "N/A" -- see module_cell.
        sheet.append(
            [entry["module"]]
            + [v if (v := entry[f]) is not None else "N/A" for f in fields]
        )
        if entry["no_activity"]:
            for cell in sheet[sheet.max_row]:
                cell.font = module_no_activity_font
                cell.fill = module_no_activity_fill
        elif entry["module"] == "GRAND TOTAL":
            for cell in sheet[sheet.max_row]:
                cell.font = Font(bold=True)
                cell.fill = grand_total_fill

    widths = [24, 14, 14, 16, 16, 14, 10, 16, 16, 14]
    for i, w in enumerate(widths, start=1):
        sheet.column_dimensions[sheet.cell(row=1, column=i).column_letter].width = w

    # This sheet's own Legend block, a couple of blank rows below the
    # table and a couple of columns to the right of it (the table only
    # uses columns 1-10).
    _write_xlsx_legend_block(sheet, Font, sheet.max_row + 3, 13, module_legend_columns())


def _write_delivered_sheet(ws, rows, grand_total_fill, charts=False):
    """A one-row-per-user table of delivered (merged-only) totals, pulled
    from each user's existing "total" row (which already carries
    `delivered_*`, `closed_prs`, and the merged-only new/modified split).
    Lets a reader see "what shipped" per person at a glance, without
    wading through the merged+closed headline or per-repo subtotals. With
    charts=True, also adds a handful of charts covering different aspects
    of the same per-user data (see `_write_delivered_charts`). "Production
    Lines Added"/"Test Lines Added" (Production first) sit right after
    "Delivered PRs", per the user's requested order. "New Lines
    Added"/"Modified Lines Added" are written as two trailing *hidden*
    columns (K/L) rather than dropped outright: they aren't a visible
    table column anymore, but the "New vs Modified Lines Added by User"
    chart still needs a cell range to read from. A third trailing *hidden*
    column (M) carries each user's **total effort** `lines_total_change`
    (merged + closed combined, the same "total" row's headline figure, not
    the merged-only `delivered_lines_total_change`), feeding the "Share of
    Total Effort (Merged + Closed) by User" chart. `ws` is the worksheet to
    write into (already created/titled by the caller, so "Delivered" can
    be the workbook's first sheet).
    """
    from openpyxl.styles import Font

    headers = [
        "User", "Delivered PRs", "Production Lines Added", "Test Lines Added",
        "Delivered Lines Added", "Delivered Lines Removed",
        "Delivered Lines Net", "Delivered Total Change",
        "Avg Delivered Lines/PR", "Closed PRs",
        "New Lines Added", "Modified Lines Added",
        "Total Change (Merged + Closed)",
    ]
    ws.append(headers)
    for cell in ws[1]:
        cell.font = Font(bold=True)

    grand = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    for r in rows:
        if r["row_type"] != "total":
            continue
        delivered_prs = r["delivered_prs"] or 0
        delivered_lines_added = r["delivered_lines_added"] or 0
        avg_delivered_lines_per_pr = (
            delivered_lines_added / delivered_prs if delivered_prs > 0 else None
        )
        production_added = r.get("lines_added_production") or 0
        test_added = r.get("lines_added_test") or 0
        new_added = r["lines_added_new"] or 0
        mod_added = r["lines_added_modified"] or 0
        delivered_lines_removed = r["delivered_lines_removed"] or 0
        delivered_lines_net = r["delivered_lines_net"] or 0
        delivered_total_change = r["delivered_lines_total_change"] or 0
        closed_prs = r["closed_prs"] or 0
        total_effort_change = r["lines_total_change"] or 0
        ws.append([
            r["user"], delivered_prs, production_added, test_added,
            delivered_lines_added, delivered_lines_removed, delivered_lines_net,
            delivered_total_change, avg_delivered_lines_per_pr, closed_prs,
            new_added, mod_added, total_effort_change,
        ])
        summable = [
            delivered_prs, production_added, test_added, delivered_lines_added,
            delivered_lines_removed, delivered_lines_net, delivered_total_change,
            closed_prs, new_added, mod_added, total_effort_change,
        ]
        for i, v in enumerate(summable):
            grand[i] += v

    # Capture the per-user row range before appending GRAND TOTAL below, so
    # charts compare users against each other without the grand total's
    # much larger bar/slice distorting the scale.
    last_user_row = ws.max_row

    grand_avg = grand[3] / grand[0] if grand[0] > 0 else None
    ws.append([
        "GRAND TOTAL", grand[0], grand[1], grand[2], grand[3], grand[4], grand[5],
        grand[6], grand_avg, grand[7], grand[8], grand[9], grand[10],
    ])
    for cell in ws[ws.max_row]:
        cell.font = Font(bold=True)
        cell.fill = grand_total_fill

    widths = [20, 14, 18, 16, 18, 18, 16, 18, 18, 12, 16, 18, 22]
    for i, w in enumerate(widths, start=1):
        ws.column_dimensions[ws.cell(row=1, column=i).column_letter].width = w
    # "New Lines Added"/"Modified Lines Added"/"Total Change (Merged +
    # Closed)" are chart-only now (see delivered_summary_display_values in
    # shared.py, which the Markdown/HTML renderers use to drop them from
    # display); hide the columns here too rather than deleting them, so
    # write_delivered_charts below still has real cells to point its
    # series at.
    ws.column_dimensions["K"].hidden = True
    ws.column_dimensions["L"].hidden = True
    ws.column_dimensions["M"].hidden = True

    if charts and last_user_row >= 2:
        _write_delivered_charts(ws, last_user_row)

    # This sheet's own Legend block, a couple of blank rows below the
    # GRAND TOTAL row and well to the right of both the data columns (1-13)
    # and the native charts (which float over columns K-R, i.e. 11-18,
    # when `charts` is set) so it never visually collides with either.
    _write_xlsx_legend_block(ws, Font, ws.max_row + 3, 25, delivered_legend_columns())


def _write_delivered_charts(ws, last_user_row):
    """Seven charts covering different aspects of the same per-user
    Delivered data, stacked vertically starting at column K: added-vs-
    removed volume, merged-vs-closed PR split, each user's share of total
    delivered effort, a new-vs-modified breakdown of what they added,
    average delivered lines per PR (reviewer-workload signal), a
    test-vs-production breakdown of what they added, and each user's
    share of total effort (merged + closed combined). All exclude the
    GRAND TOTAL row so per-user bars/slices aren't dwarfed by the sum of
    everyone.
    """
    from openpyxl.chart import BarChart, PieChart, Reference
    from openpyxl.chart.label import DataLabelList

    categories = Reference(ws, min_col=1, min_row=2, max_row=last_user_row)

    def _data_labels(num_format):
        # openpyxl leaves showCatName/showSerName/showLegendKey as None
        # (unset), which some viewers (Excel/LibreOffice) then render as
        # "category; value"-style labels instead of the bare value --
        # pin them to False so only the (numFmt-formatted) value shows.
        labels = DataLabelList()
        labels.showVal = True
        labels.showCatName = False
        labels.showSerName = False
        labels.showLegendKey = False
        labels.showBubbleSize = False
        labels.numFmt = num_format
        return labels

    def _set_axes(chart, x_title, y_title, y_num_format):
        chart.x_axis.title = x_title
        chart.y_axis.title = y_title
        chart.y_axis.number_format = y_num_format

    added_vs_removed = BarChart()
    added_vs_removed.type = "col"
    added_vs_removed.title = "Delivered Lines Added vs Removed by User"
    added_vs_removed.legend.position = "b"
    added = Reference(ws, min_col=5, min_row=1, max_row=last_user_row)
    removed = Reference(ws, min_col=6, min_row=1, max_row=last_user_row)
    added_vs_removed.add_data(added, titles_from_data=True)
    added_vs_removed.add_data(removed, titles_from_data=True)
    added_vs_removed.set_categories(categories)
    added_vs_removed.dataLabels = _data_labels("#,##0")
    _set_axes(added_vs_removed, "User", "Lines of Code", "#,##0")
    ws.add_chart(added_vs_removed, "K1")

    pr_split = BarChart()
    pr_split.type = "col"
    pr_split.title = "Merged vs Closed PRs by User"
    pr_split.legend.position = "b"
    delivered_prs = Reference(ws, min_col=2, min_row=1, max_row=last_user_row)
    closed_prs = Reference(ws, min_col=10, min_row=1, max_row=last_user_row)
    pr_split.add_data(delivered_prs, titles_from_data=True)
    pr_split.add_data(closed_prs, titles_from_data=True)
    pr_split.set_categories(categories)
    pr_split.dataLabels = _data_labels("0")
    _set_axes(pr_split, "User", "PR Count", "0")
    ws.add_chart(pr_split, "K17")

    contribution_share = PieChart()
    contribution_share.title = "Share of Total Delivered Effort by User"
    total_change = Reference(ws, min_col=8, min_row=1, max_row=last_user_row)
    contribution_share.add_data(total_change, titles_from_data=True)
    contribution_share.set_categories(categories)
    # No numFmt here: Excel/LibreOffice apply a data label's numFmt to BOTH
    # showVal and showPercent, so a plain "#,##0" format mangles the 0-1
    # percentage fraction (e.g. 0.75 rounds down to "1") instead of leaving
    # the percentage in its own default "0%"-style format.
    contribution_share.dataLabels = DataLabelList()
    contribution_share.dataLabels.showPercent = True
    contribution_share.dataLabels.showVal = True
    contribution_share.dataLabels.showCatName = False
    contribution_share.dataLabels.showSerName = False
    contribution_share.dataLabels.showLegendKey = False
    contribution_share.dataLabels.showBubbleSize = False
    ws.add_chart(contribution_share, "K33")

    new_vs_modified = BarChart()
    new_vs_modified.type = "col"
    new_vs_modified.grouping = "stacked"
    new_vs_modified.overlap = 100
    new_vs_modified.title = "New vs Modified Lines Added by User"
    new_vs_modified.legend.position = "b"
    new_added = Reference(ws, min_col=11, min_row=1, max_row=last_user_row)
    modified_added = Reference(ws, min_col=12, min_row=1, max_row=last_user_row)
    new_vs_modified.add_data(new_added, titles_from_data=True)
    new_vs_modified.add_data(modified_added, titles_from_data=True)
    new_vs_modified.set_categories(categories)
    new_vs_modified.dataLabels = _data_labels("#,##0")
    _set_axes(new_vs_modified, "User", "Lines of Code", "#,##0")
    ws.add_chart(new_vs_modified, "K49")

    avg_lines_per_pr = BarChart()
    avg_lines_per_pr.type = "col"
    avg_lines_per_pr.title = "Average Delivered Lines per PR by User"
    avg_lines_per_pr.legend.position = "b"
    avg_col = Reference(ws, min_col=9, min_row=1, max_row=last_user_row)
    avg_lines_per_pr.add_data(avg_col, titles_from_data=True)
    avg_lines_per_pr.set_categories(categories)
    avg_lines_per_pr.dataLabels = _data_labels("0.0")
    _set_axes(avg_lines_per_pr, "User", "Lines per PR", "0.0")
    ws.add_chart(avg_lines_per_pr, "K65")

    test_vs_production = BarChart()
    test_vs_production.type = "col"
    test_vs_production.grouping = "stacked"
    test_vs_production.overlap = 100
    test_vs_production.title = "Test vs Production Lines Added by User"
    test_vs_production.legend.position = "b"
    test_added = Reference(ws, min_col=4, min_row=1, max_row=last_user_row)
    production_added = Reference(ws, min_col=3, min_row=1, max_row=last_user_row)
    test_vs_production.add_data(test_added, titles_from_data=True)
    test_vs_production.add_data(production_added, titles_from_data=True)
    test_vs_production.set_categories(categories)
    test_vs_production.dataLabels = _data_labels("#,##0")
    _set_axes(test_vs_production, "User", "Lines of Code", "#,##0")
    ws.add_chart(test_vs_production, "K81")

    total_effort_share = PieChart()
    total_effort_share.title = "Share of Total Effort (Merged + Closed) by User"
    total_effort_change = Reference(ws, min_col=13, min_row=1, max_row=last_user_row)
    total_effort_share.add_data(total_effort_change, titles_from_data=True)
    total_effort_share.set_categories(categories)
    # Same no-numFmt caveat as contribution_share above: a data label's
    # numFmt applies to both showVal and showPercent.
    total_effort_share.dataLabels = DataLabelList()
    total_effort_share.dataLabels.showPercent = True
    total_effort_share.dataLabels.showVal = True
    total_effort_share.dataLabels.showCatName = False
    total_effort_share.dataLabels.showSerName = False
    total_effort_share.dataLabels.showLegendKey = False
    total_effort_share.dataLabels.showBubbleSize = False
    ws.add_chart(total_effort_share, "K97")
