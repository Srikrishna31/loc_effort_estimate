"""The .md/.markdown outfile renderer: GitHub/Bitbucket-flavored Markdown
mirroring the XLSX workbook's sections (Delivered Summary, optional
Module Summary, Report), each with its own "### Legend" sub-section
right after it rather than one combined Legend section at the end. No
chart support (Markdown has no inline-image-free way to draw one).
"""
from .legend import (
    delivered_legend_columns,
    module_legend_columns,
    open_prs_legend_columns,
    report_legend_columns,
)
from .shared import (
    compute_serial_numbers,
    delivered_summary_display_values,
    delivered_summary_headers,
    delivered_summary_rows,
    has_file_rows,
    has_open_file_rows,
    main_row_values,
    main_table_headers,
    module_cell as _module_cell,
    module_summary_headers,
    module_summary_rows,
)

_OPEN_ROW_TYPES = ("open_pr", "open_file", "open_subtotal", "open_total", "open_grand_total")


def _is_report_row(r):
    """True for any row belonging to the Report table proper, i.e. not a
    "module" row (own section) nor an "open_*" row (own "Open/WIP PRs"
    section below it).
    """
    return r["row_type"] != "module" and r["row_type"] not in _OPEN_ROW_TYPES


def _md_escape(s):
    """Escape a cell value for Markdown table syntax: backslash-escape
    literal pipes (which would otherwise split the cell) and collapse
    embedded newlines.
    """
    return s.replace("\\", "\\\\").replace("|", "\\|").replace("\r", "").replace("\n", " ")


def _md_table_header(headers):
    return "| " + " | ".join(headers) + " |\n|" + "---|" * len(headers) + "\n"


def _md_legend_section(columns):
    """Renders one table's own "Column | Meaning" legend as its own small
    "### Legend" sub-section immediately below it -- each of the three
    tables (Delivered (Merged) Summary, Report, Module Summary) gets its
    own legend covering only the columns it actually shows, instead of one
    combined legend at the end of the document covering every column
    across every table.
    """
    out = ["\n### Legend\n\n"]
    out.append(_md_table_header(["Column", "Meaning"]))
    for label, desc in columns:
        out.append(f"| {_md_escape(label)} | {_md_escape(desc)} |\n")
    return "".join(out)


def render_markdown(rows):
    """Renders the same sections as the XLSX workbook (Delivered Summary,
    optional Module Summary, Report -- Delivered Summary leads and Module
    Summary (when present) follows it directly, ahead of Report, matching
    the XLSX sheet/HTML section order) as GitHub/Bitbucket-flavored
    Markdown, suitable for pasting into a wiki page or PR description.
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
    out.append(_md_legend_section(delivered_legend_columns()))

    module_rows = module_summary_rows(rows)
    if module_rows:
        out.append("\n## Module Summary\n\n")
        out.append(_md_table_header(module_summary_headers()))
        for entry in module_rows:
            # GFM tables allow raw inline HTML in a cell; there's no plain
            # Markdown syntax for color, so a pre-seeded no-activity module
            # (see row_builders.module_row_no_activity) gets a red <span>
            # around its name instead, the same "red highlight" request as
            # every other renderer.
            if entry["no_activity"]:
                module_cell = f'<span style="color:red">{_md_escape(entry["module"])}</span>'
            elif entry["module"] == "GRAND TOTAL":
                module_cell = f"**{_md_escape(entry['module'])}**"
            else:
                module_cell = _md_escape(entry["module"])
            out.append(
                f"| {module_cell} | {_module_cell(entry['delivered_prs'])} | "
                f"{_module_cell(entry['delivered_files'])} | {_module_cell(entry['delivered_added'])} | "
                f"{_module_cell(entry['delivered_removed'])} | {_module_cell(entry['delivered_net'])} | "
                f"{_module_cell(entry['closed_prs'])} | {_module_cell(entry['closed_added'])} | "
                f"{_module_cell(entry['closed_removed'])} | {_module_cell(entry['closed_net'])} |\n"
            )
        out.append(_md_legend_section(module_legend_columns()))

    out.append("\n## Report\n\n")
    out.append(_md_table_header(main_table_headers(include_file_status)))
    for r, serial in zip(rows, serials):
        if not _is_report_row(r):
            continue
        cells, pr_url = main_row_values(r, include_file_status, serial)
        cell_strs = [_md_escape(c) for c in cells]
        # "Title / File" is cell index 2; when a PR URL exists, make the
        # title itself the clickable link straight through to Bitbucket,
        # rather than a separate trailing link column.
        if pr_url:
            cell_strs[2] = f"[{cell_strs[2]}]({pr_url})"
        out.append("| " + " | ".join(cell_strs) + " |\n")
    out.append(_md_legend_section(report_legend_columns()))

    open_include_file_status = has_open_file_rows(rows)
    open_rows = [r for r in rows if r["row_type"] in _OPEN_ROW_TYPES]
    if open_rows:
        out.append("\n## Open/WIP PRs\n\n")
        out.append(_md_table_header(main_table_headers(open_include_file_status)))
        for r, serial in zip(rows, serials):
            if r["row_type"] not in _OPEN_ROW_TYPES:
                continue
            cells, pr_url = main_row_values(r, open_include_file_status, serial)
            cell_strs = [_md_escape(c) for c in cells]
            if pr_url:
                cell_strs[2] = f"[{cell_strs[2]}]({pr_url})"
            out.append("| " + " | ".join(cell_strs) + " |\n")
        out.append(_md_legend_section(open_prs_legend_columns()))

    return "".join(out)
