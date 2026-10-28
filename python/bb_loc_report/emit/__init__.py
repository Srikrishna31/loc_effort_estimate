"""Render output rows into any of the supported output formats and write
them to stdout or --outfile (the format is deciphered from --outfile's
extension by cli.resolve_output_format; no --outfile means plain table on
stdout). Each format has its own submodule; shared.py/legend.py hold the
layout data every renderer draws from so headers/columns/descriptions stay
in sync across formats.
"""
import csv
import io
import json

from ..progress import status
from .html import render_html
from .markdown import render_markdown
from .table import render_table
from .xlsx import write_xlsx


def emit(rows, fmt, outfile, charts=False):
    if fmt == "xlsx":
        # cli.resolve_output_format only ever returns "xlsx" when outfile
        # has a .xlsx extension, so outfile is always set here.
        write_xlsx(rows, outfile, charts)
        status(f"Written to {outfile}")
        return
    if fmt == "json":
        text = json.dumps(rows, indent=2)
        _write(text, outfile)
    elif fmt == "csv":
        buf = io.StringIO()
        fieldnames = [
            "row_type", "user", "repo", "pr_id", "title", "merged_on", "pr_state", "pr_url",
            "file_path", "file_status",
            "prs", "lines_added", "lines_removed", "lines_net", "lines_total_change",
            "lines_added_new", "lines_removed_new",
            "lines_added_modified", "lines_removed_modified",
            "lines_added_test", "lines_removed_test",
            "lines_added_production", "lines_removed_production",
            "comment_lines_added", "comment_lines_removed",
            "source_lines_added", "source_lines_removed",
            "blank_lines_added", "blank_lines_removed",
            "delivered_prs", "delivered_lines_added", "delivered_lines_removed",
            "delivered_lines_net", "delivered_lines_total_change",
            "closed_prs", "closed_lines_added", "closed_lines_removed",
            "closed_lines_net", "closed_lines_total_change",
            "module", "module_prs", "module_file_count",
            "module_delivered_prs", "module_delivered_file_count",
            "module_delivered_lines_added", "module_delivered_lines_removed",
            "module_delivered_lines_net", "module_delivered_lines_total_change",
            "module_closed_prs", "module_closed_file_count",
            "module_closed_lines_added", "module_closed_lines_removed",
            "module_closed_lines_net", "module_closed_lines_total_change",
        ]
        # extrasaction="ignore": row dicts carry internal-only fields (e.g.
        # module_no_activity) that aren't part of this flat CSV dump --
        # mirrors Rust's csv.rs, which only ever writes this fixed column
        # list regardless of what else `Row` carries.
        writer = csv.DictWriter(buf, fieldnames=fieldnames, extrasaction="ignore")
        writer.writeheader()
        writer.writerows(rows)
        _write(buf.getvalue(), outfile)
    elif fmt == "markdown":
        _write(render_markdown(rows), outfile)
    elif fmt == "html":
        _write(render_html(rows, charts), outfile)
    else:
        _write(render_table(rows), outfile)


def _write(text, outfile):
    if outfile:
        with open(outfile, "w") as f:
            f.write(text + "\n")
        status(f"Written to {outfile}")
    else:
        print(text)
