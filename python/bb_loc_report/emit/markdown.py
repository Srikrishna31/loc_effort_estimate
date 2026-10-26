"""The .md/.markdown outfile renderer: GitHub/Bitbucket-flavored Markdown
mirroring the XLSX workbook's three sections (Report, Delivered Summary,
Legend). No chart support (Markdown has no inline-image-free way to draw
one).
"""
from .legend import legend_columns
from .shared import delivered_summary_headers, delivered_summary_rows, main_row_values, main_table_headers


def _md_escape(s):
    """Escape a cell value for Markdown table syntax: backslash-escape
    literal pipes (which would otherwise split the cell) and collapse
    embedded newlines.
    """
    return s.replace("\\", "\\\\").replace("|", "\\|").replace("\r", "").replace("\n", " ")


def _md_table_header(headers):
    return "| " + " | ".join(headers) + " |\n|" + "---|" * len(headers) + "\n"


def render_markdown(rows):
    """Renders the same three sections as the XLSX workbook (main report
    table, Delivered Summary, Legend) as GitHub/Bitbucket-flavored
    Markdown, suitable for pasting into a wiki page or PR description.
    """
    out = ["# LOC Report\n\n"]

    out.append("## Report\n\n")
    out.append(_md_table_header(main_table_headers()))
    for r in rows:
        cells, pr_url = main_row_values(r)
        cell_strs = [_md_escape(c) for c in cells]
        cell_strs.append(f"[View PR]({pr_url})" if pr_url else "")
        out.append("| " + " | ".join(cell_strs) + " |\n")

    out.append("\n## Delivered (Merged) Summary\n\n")
    out.append(_md_table_header(delivered_summary_headers()))
    for (
        user, prs, added, removed, net, total_change, avg_per_pr, closed, new_added, mod_added,
        test_added, production_added,
    ) in delivered_summary_rows(rows):
        user_cell = f"**{_md_escape(user)}**" if user == "GRAND TOTAL" else _md_escape(user)
        out.append(
            f"| {user_cell} | {prs} | {added} | {removed} | {net} | {total_change} | "
            f"{avg_per_pr:.1f} | {closed} | {new_added} | {mod_added} | "
            f"{test_added} | {production_added} |\n"
        )

    out.append("\n## Legend\n\n")
    out.append(_md_table_header(["Column", "Meaning"]))
    for label, desc in legend_columns():
        out.append(f"| {_md_escape(label)} | {_md_escape(desc)} |\n")

    return "".join(out)
