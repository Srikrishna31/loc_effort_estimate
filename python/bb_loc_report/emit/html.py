"""The .html/.htm outfile renderer: a standalone HTML document mirroring the
XLSX workbook's sections (Delivered Summary, optional Module Summary,
Report), each with its own "<h3>Legend</h3>" sub-section right after it
rather than one combined Legend section at the end, plus the same seven
charts as the XLSX Delivered sheet (as inline SVG) when --charts is set.
"""
from .charts_svg import svg_bar_chart, svg_pie_chart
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
    module_cell,
    module_row_style_class,
    module_summary_headers,
    module_summary_rows,
    row_style_class,
)

_OPEN_ROW_TYPES = ("open_pr", "open_file", "open_subtotal", "open_total", "open_grand_total")


def _is_report_row(r):
    """True for any row belonging to the Report table proper (see
    markdown._is_report_row's mirror in this renderer).
    """
    return r["row_type"] != "module" and r["row_type"] not in _OPEN_ROW_TYPES


def _is_open_row(r):
    return r["row_type"] in _OPEN_ROW_TYPES


def _html_escape(s):
    return (
        s.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace('"', "&quot;")
    )


def _html_legend_section(columns):
    """Renders one table's own "Column | Meaning" legend as its own small
    "<h3>Legend</h3>" table immediately below it -- each of the three
    tables (Delivered (Merged) Summary, Report, Module Summary) gets its
    own legend covering only the columns it actually shows, instead of one
    combined legend at the end of the document covering every column
    across every table.
    """
    out = [
        "<h3>Legend</h3>\n<table>\n<thead><tr><th>Column</th><th>Meaning</th></tr></thead>\n<tbody>\n"
    ]
    for label, desc in columns:
        out.append(f"<tr><td>{_html_escape(label)}</td><td>{_html_escape(desc)}</td></tr>\n")
    out.append("</tbody>\n</table>\n")
    return "".join(out)


_HTML_HEAD = """<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>LOC Report</title>
<style>
  body { font-family: sans-serif; }
  h1, h2, h3 { font-family: sans-serif; }
  table { border-collapse: collapse; margin-bottom: 2em; }
  th, td { border: 1px solid #ccc; padding: 4px 8px; text-align: left; white-space: nowrap; }
  th { font-weight: bold; background-color: #f0f0f0; }
  tr.subtotal td { font-weight: bold; background-color: #DCE6F1; }
  tr.total td { font-weight: bold; background-color: #B8CCE4; }
  tr.grand-total td { font-weight: bold; background-color: #8EA9DB; }
  tr.file-row td { background-color: #F2F2F2; }
  tr.module-no-activity td { color: #B00000; background-color: #FDECEA; }
  a.pr-link { color: #0563C1; text-decoration: underline; }
  div.charts { display: flex; flex-wrap: wrap; gap: 1em; margin-bottom: 2em; }
  div.charts svg { border: 1px solid #ccc; }
</style>
</head>
"""


def _render_delivered_charts_html(rows):
    """The same seven charts as the XLSX Delivered sheet (see
    write_delivered_charts in xlsx.py), rendered as inline SVG instead of
    XLSX native charts: added-vs-removed volume, merged-vs-closed PR
    split, each user's share of total delivered effort, a
    new-vs-modified breakdown, and each user's share of total effort
    (merged + closed combined). All exclude the GRAND TOTAL row, same as
    XLSX, so per-user bars/slices aren't dwarfed by the sum of everyone.
    """
    summary = delivered_summary_rows(rows)
    if len(summary) <= 1:
        # Only the GRAND TOTAL row exists (no users) -- nothing to chart.
        return ""
    user_rows = summary[:-1]
    categories = [r[0] for r in user_rows]

    out = ["<h3>Charts</h3>\n<div class=\"charts\">\n"]

    out.append(
        svg_bar_chart(
            "Delivered Lines Added vs Removed by User",
            categories,
            [
                ("Delivered Lines Added", [r[2] for r in user_rows]),
                ("Delivered Lines Removed", [r[3] for r in user_rows]),
            ],
            y_axis_label="Lines of Code",
            decimals=0,
        )
    )
    out.append(
        svg_bar_chart(
            "Merged vs Closed PRs by User",
            categories,
            [
                ("Delivered (Merged) PRs", [r[1] for r in user_rows]),
                ("Closed PRs", [r[7] for r in user_rows]),
            ],
            y_axis_label="PR Count",
            decimals=0,
        )
    )
    out.append(
        svg_pie_chart(
            "Share of Total Delivered Effort by User",
            categories,
            [r[5] for r in user_rows],
        )
    )
    out.append(
        svg_bar_chart(
            "New vs Modified Lines Added by User",
            categories,
            [
                ("New Lines Added", [r[8] for r in user_rows]),
                ("Modified Lines Added", [r[9] for r in user_rows]),
            ],
            stacked=True,
            y_axis_label="Lines of Code",
            decimals=0,
        )
    )
    out.append(
        svg_bar_chart(
            "Average Delivered Lines per PR by User",
            categories,
            [("Avg Delivered Lines/PR", [r[6] for r in user_rows])],
            y_axis_label="Lines per PR",
            decimals=1,
        )
    )
    out.append(
        svg_bar_chart(
            "Test vs Production Lines Added by User",
            categories,
            [
                ("Test Lines Added", [r[10] for r in user_rows]),
                ("Production Lines Added", [r[11] for r in user_rows]),
            ],
            stacked=True,
            y_axis_label="Lines of Code",
            decimals=0,
        )
    )
    out.append(
        svg_pie_chart(
            "Share of Total Effort (Merged + Closed) by User",
            categories,
            [r[12] for r in user_rows],
        )
    )

    out.append("</div>\n")
    return "".join(out)


def render_html(rows, charts=False):
    """Renders the same sections as the XLSX workbook (Delivered Summary,
    optional Module Summary, Report -- Delivered Summary leads and Module
    Summary (when present) follows it directly, ahead of Report, matching
    the XLSX sheet order) as a standalone HTML document, with the same
    shading/link colors as the XLSX output. With charts=True, also adds
    the same seven charts as the XLSX Delivered sheet (right after the
    Delivered Summary table, still ahead of Module Summary/Report), as
    inline SVG so the HTML stays a single self-contained file.
    """
    out = [_HTML_HEAD, "<body>\n<h1>LOC Report</h1>\n"]
    include_file_status = has_file_rows(rows)
    serials = compute_serial_numbers(rows)

    out.append("<h2>Delivered (Merged) Summary</h2>\n<table>\n<thead><tr>")
    for h in delivered_summary_headers():
        out.append(f"<th>{_html_escape(h)}</th>")
    out.append("</tr></thead>\n<tbody>\n")
    for entry in delivered_summary_rows(rows):
        (
            user, prs, production_added, test_added, added, removed, net, total_change,
            avg_per_pr, closed,
        ) = delivered_summary_display_values(entry)
        class_attr = ' class="grand-total"' if user == "GRAND TOTAL" else ""
        out.append(
            f"<tr{class_attr}><td>{_html_escape(user)}</td><td>{prs}</td>"
            f"<td>{production_added}</td><td>{test_added}</td><td>{added}</td>"
            f"<td>{removed}</td><td>{net}</td><td>{total_change}</td><td>{avg_per_pr:.1f}</td>"
            f"<td>{closed}</td></tr>\n"
        )
    out.append("</tbody>\n</table>\n")
    out.append(_html_legend_section(delivered_legend_columns()))

    if charts:
        out.append(_render_delivered_charts_html(rows))

    module_rows = module_summary_rows(rows)
    if module_rows:
        out.append("<h2>Module Summary</h2>\n<table>\n<thead><tr>")
        for h in module_summary_headers():
            out.append(f"<th>{_html_escape(h)}</th>")
        out.append("</tr></thead>\n<tbody>\n")
        for entry in module_rows:
            cls = module_row_style_class(entry)
            class_attr = f' class="{cls}"' if cls else ""
            out.append(
                f"<tr{class_attr}><td>{_html_escape(entry['module'])}</td>"
                f"<td>{module_cell(entry['delivered_prs'])}</td>"
                f"<td>{module_cell(entry['delivered_files'])}</td>"
                f"<td>{module_cell(entry['delivered_added'])}</td>"
                f"<td>{module_cell(entry['delivered_removed'])}</td>"
                f"<td>{module_cell(entry['delivered_net'])}</td>"
                f"<td>{module_cell(entry['closed_prs'])}</td>"
                f"<td>{module_cell(entry['closed_added'])}</td>"
                f"<td>{module_cell(entry['closed_removed'])}</td>"
                f"<td>{module_cell(entry['closed_net'])}</td></tr>\n"
            )
        out.append("</tbody>\n</table>\n")
        out.append(_html_legend_section(module_legend_columns()))

    out.append("<h2>Report</h2>\n<table>\n<thead><tr>")
    for h in main_table_headers(include_file_status):
        out.append(f"<th>{_html_escape(h)}</th>")
    out.append("</tr></thead>\n<tbody>\n")
    for r, serial in zip(rows, serials):
        if not _is_report_row(r):
            continue
        cls = row_style_class(r["row_type"])
        class_attr = f' class="{cls}"' if cls else ""
        out.append(f"<tr{class_attr}>")
        cells, pr_url = main_row_values(r, include_file_status, serial)
        for i, c in enumerate(cells):
            # "Title / File" is cell index 2; when a PR URL exists, make
            # the title itself the clickable link straight through to
            # Bitbucket, rather than a separate trailing link column.
            if i == 2 and pr_url:
                out.append(
                    f'<td><a class="pr-link" href="{_html_escape(pr_url)}">'
                    f"{_html_escape(c)}</a></td>"
                )
            else:
                out.append(f"<td>{_html_escape(c)}</td>")
        out.append("</tr>\n")
    out.append("</tbody>\n</table>\n")
    out.append(_html_legend_section(report_legend_columns()))

    if any(_is_open_row(r) for r in rows):
        open_include_file_status = has_open_file_rows(rows)
        out.append("<h2>Open/WIP PRs</h2>\n<table>\n<thead><tr>")
        for h in main_table_headers(open_include_file_status):
            out.append(f"<th>{_html_escape(h)}</th>")
        out.append("</tr></thead>\n<tbody>\n")
        for r, serial in zip(rows, serials):
            if not _is_open_row(r):
                continue
            cls = row_style_class(r["row_type"])
            class_attr = f' class="{cls}"' if cls else ""
            out.append(f"<tr{class_attr}>")
            cells, pr_url = main_row_values(r, open_include_file_status, serial)
            for i, c in enumerate(cells):
                if i == 2 and pr_url:
                    out.append(
                        f'<td><a class="pr-link" href="{_html_escape(pr_url)}">'
                        f"{_html_escape(c)}</a></td>"
                    )
                else:
                    out.append(f"<td>{_html_escape(c)}</td>")
            out.append("</tr>\n")
        out.append("</tbody>\n</table>\n")
        out.append(_html_legend_section(open_prs_legend_columns()))

    out.append("</body>\n</html>\n")

    return "".join(out)
