"""The .md/.markdown outfile renderer: GitHub/Bitbucket-flavored Markdown
mirroring the XLSX workbook's three sections (Report, Delivered Summary,
Legend). No chart support (Markdown has no inline-image-free way to draw
one).
"""
from .legend import legend_columns
from .shared import (
    compute_serial_numbers,
    delivered_summary_display_values,
    delivered_summary_headers,
    delivered_summary_rows,
    has_file_rows,
    main_row_values,
    main_table_headers,
)


def _md_escape(s):
    """Escape a cell value for Markdown table syntax: backslash-escape
    literal pipes (which would otherwise split the cell) and collapse
    embedded newlines.
    """
    return s.replace("\\", "\\\\").replace("|", "\\|").replace("\r", "").replace("\n", " ")


def _md_table_header(headers):
    return "| " + " | ".join(headers) + " |\n|" + "---|" * len(headers) + "\n"


def render_markdown(rows):
    """Renders the same three sections as the XLSX workbook (Delivered
    Summary, Report, Legend -- Delivered Summary leads, matching the XLSX
    sheet/HTML section order) as GitHub/Bitbucket-flavored Markdown,
    suitable for pasting into a wiki page or PR description.
    """
    out = ["# LOC Report\n\n"]
    include_file_status = has_file_rows(rows)
    serials = compute_serial_numbers(rows)

    out.append("## Delivered (Merged) Summary\n\n")
    out.append(_md_table_header(delivered_summary_headers()))
    for entry in delivered_summary_rows(rows):
        (
            user, prs, production_added, test_added, added, removed, net, total_change,
            avg_per_pr, closed,
        ) = delivered_summary_display_values(entry)
        user_cell = f"**{_md_escape(user)}**" if user == "GRAND TOTAL" else _md_escape(user)
        out.append(
            f"| {user_cell} | {prs} | {production_added} | {test_added} | {added} | "
            f"{removed} | {net} | {total_change} | {avg_per_pr:.1f} | {closed} |\n"
        )

    out.append("\n## Report\n\n")
    out.append(_md_table_header(main_table_headers(include_file_status)))
    for r, serial in zip(rows, serials):
        cells, pr_url = main_row_values(r, include_file_status, serial)
        cell_strs = [_md_escape(c) for c in cells]
        # "Title / File" is cell index 2; when a PR URL exists, make the
        # title itself the clickable link straight through to Bitbucket,
        # rather than a separate trailing link column.
        if pr_url:
            cell_strs[2] = f"[{cell_strs[2]}]({pr_url})"
        out.append("| " + " | ".join(cell_strs) + " |\n")

    out.append("\n## Legend\n\n")
    out.append(_md_table_header(["Column", "Meaning"]))
    for label, desc in legend_columns():
        out.append(f"| {_md_escape(label)} | {_md_escape(desc)} |\n")

    return "".join(out)
