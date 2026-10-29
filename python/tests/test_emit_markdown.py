from bb_loc_report.emit.markdown import render_markdown
from bb_loc_report.row_builders import module_row_no_activity

from .emit_fixtures import base_row, sample_open_rows, sample_rows


def _module_row(
    module, delivered_prs, delivered_files, delivered_added, delivered_removed,
    closed_prs=0, closed_files=0, closed_added=0, closed_removed=0,
):
    row = base_row("module", "")
    row["module"] = module
    row["module_delivered_prs"] = delivered_prs
    row["module_delivered_file_count"] = delivered_files
    row["module_delivered_lines_added"] = delivered_added
    row["module_delivered_lines_removed"] = delivered_removed
    row["module_delivered_lines_net"] = delivered_added - delivered_removed
    row["module_delivered_lines_total_change"] = delivered_added + delivered_removed
    row["module_closed_prs"] = closed_prs
    row["module_closed_file_count"] = closed_files
    row["module_closed_lines_added"] = closed_added
    row["module_closed_lines_removed"] = closed_removed
    row["module_closed_lines_net"] = closed_added - closed_removed
    row["module_closed_lines_total_change"] = closed_added + closed_removed
    row["module_prs"] = delivered_prs + closed_prs
    row["module_file_count"] = delivered_files + closed_files
    total_added = delivered_added + closed_added
    total_removed = delivered_removed + closed_removed
    row["lines_added"] = total_added
    row["lines_removed"] = total_removed
    row["lines_net"] = total_added - total_removed
    row["lines_total_change"] = total_added + total_removed
    return row


class TestRenderMarkdown:
    def test_has_three_sections(self):
        text = render_markdown(sample_rows())
        assert "## Report" in text
        assert "## Delivered (Merged) Summary" in text
        # No combined "## Legend" heading anymore -- each table gets its
        # own "### Legend" sub-section right below it instead. (Checking
        # for the line itself rather than the substring "## Legend",
        # since "### Legend" also contains "## Legend" one character in.)
        assert not any(l == "## Legend" for l in text.splitlines())
        assert text.count("### Legend") == 2

    def test_report_table_header_row(self):
        text = render_markdown(sample_rows())
        header_line = next(l for l in text.splitlines() if l.startswith("| S.No |"))
        assert header_line == "| S.No | User | Title / File | File Status | Merged On | PR State | Lines Added | Lines Removed | Lines Net | Total Change | Added (New Files) | Removed (New Files) | Added (Modified Files) | Removed (Modified Files) | Added (Test) | Removed (Test) | Added (Production) | Removed (Production) | Comment Lines Added | Comment Lines Removed | Source Lines Added | Source Lines Removed | Blank Lines Added | Blank Lines Removed | Repo |"
        assert "PR #" not in header_line
        assert "PR Link" not in header_line
        assert "| PRs |" not in header_line

    def test_sections_appear_delivered_summary_first(self):
        text = render_markdown(sample_rows())
        summary_idx = text.index("## Delivered (Merged) Summary")
        report_idx = text.index("## Report")
        assert summary_idx < report_idx
        # The Delivered Summary's own legend sits between it and Report,
        # and must not contain Report-only columns like "Row types".
        delivered_legend_section = text[summary_idx:report_idx]
        assert "### Legend" in delivered_legend_section
        assert "Avg Delivered Lines/PR" in delivered_legend_section
        assert "Row types" not in delivered_legend_section
        # The Report table's own legend is between the Report table and
        # the end of the document (no Module Summary here), and covers
        # only Report columns.
        report_legend_idx = text.rfind("### Legend")
        assert report_legend_idx > report_idx
        report_legend_section = text[report_legend_idx:]
        assert "Row types" in report_legend_section
        assert "Avg Delivered Lines/PR" not in report_legend_section

    def test_delivered_summary_header_order_and_no_new_modified(self):
        text = render_markdown(sample_rows())
        header_line = next(l for l in text.splitlines() if l.startswith("| User |"))
        assert header_line == "| User | Delivered PRs | Production Lines Added | Test Lines Added | Delivered Lines Added | Delivered Lines Removed | Delivered Lines Net | Delivered Total Change | Avg Delivered Lines/PR | Closed PRs |"
        assert "New Lines Added" not in header_line
        assert "Modified Lines Added" not in header_line

    def test_pr_row_rendered_with_link(self):
        text = render_markdown(sample_rows())
        assert (
            "[Fix sensor fusion race condition]"
            "(https://bitbucket.org/aevainc/eve/pull-requests/101)" in text
        )

    def test_file_row_has_no_link(self):
        text = render_markdown(sample_rows())
        lines = [l for l in text.splitlines() if "src/new_file.py" in l]
        assert lines
        assert lines[0].rstrip().endswith("|")

    def test_grand_total_bolded_in_summary(self):
        text = render_markdown(sample_rows())
        assert "**GRAND TOTAL**" in text

    def test_pipe_in_title_escaped(self):
        rows = sample_rows()
        rows[0]["title"] = "Fix a | pipe issue"
        text = render_markdown(rows)
        assert "Fix a \\| pipe issue" in text

    def test_newline_in_title_collapsed(self):
        rows = sample_rows()
        rows[0]["title"] = "Multi\nline\ntitle"
        text = render_markdown(rows)
        assert "Multi line title" in text

    def test_file_status_column_omitted_without_file_details(self):
        rows = [r for r in sample_rows() if r["row_type"] != "file"]
        text = render_markdown(rows)
        header_line = next(l for l in text.splitlines() if l.startswith("| S.No |"))
        assert "File Status" not in header_line
        assert "| S.No | User | Title / File | Merged On |" in header_line

    def test_no_module_summary_without_module_rows(self):
        text = render_markdown(sample_rows())
        assert "## Module Summary" not in text

    def test_module_summary_section_rendered_between_delivered_and_report(self):
        rows = sample_rows() + [_module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2)]
        text = render_markdown(rows)
        assert "## Module Summary" in text
        # Module Summary now sits right after Delivered Summary, ahead of
        # Report -- not after it.
        summary_idx = text.index("## Delivered (Merged) Summary")
        module_idx = text.index("## Module Summary")
        report_idx = text.index("## Report")
        assert summary_idx < module_idx
        assert module_idx < report_idx
        # The Module Summary's own legend sits between it and Report.
        module_legend_idx = text.index("### Legend", module_idx)
        assert module_idx < module_legend_idx < report_idx
        module_legend_section = text[module_legend_idx:report_idx]
        assert "N/A row (no activity)" in module_legend_section
        assert "Row types" not in module_legend_section
        header_line = next(l for l in text.splitlines() if l.startswith("| Module |"))
        assert header_line == (
            "| Module | Delivered PRs | Delivered Files | Delivered Lines Added | "
            "Delivered Lines Removed | Delivered Lines Net | Closed PRs | "
            "Closed Lines Added | Closed Lines Removed | Closed Lines Net |"
        )
        assert "| Comms | 2 | 3 | 40 | 5 | 35 | 1 | 7 | 2 | 5 |" in text
        # A single module's totals equal the GRAND TOTAL row's.
        assert "| **GRAND TOTAL** | 2 | 3 | 40 | 5 | 35 | 1 | 7 | 2 | 5 |" in text

    def test_module_row_excluded_from_report_table(self):
        rows = sample_rows() + [_module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2)]
        text = render_markdown(rows)
        report_section = text[text.index("## Report"):]
        assert "Comms" not in report_section

    def test_renders_no_activity_module_as_na_with_red_span(self):
        rows = sample_rows() + [module_row_no_activity("Util")]
        text = render_markdown(rows)
        assert (
            '| <span style="color:red">Util</span> | N/A | N/A | N/A | N/A | N/A | '
            "N/A | N/A | N/A | N/A |" in text
        )

    def test_omits_open_prs_section_when_absent(self):
        text = render_markdown(sample_rows())
        assert "## Open/WIP PRs" not in text

    def test_renders_open_prs_section_after_report_when_present(self):
        rows = sample_rows() + sample_open_rows()
        text = render_markdown(rows)
        assert "## Open/WIP PRs" in text
        assert (
            "[WIP: refactor telemetry pipeline]"
            "(https://bitbucket.org/aevainc/eve/pull-requests/202)" in text
        )
        assert "src/telemetry.py" in text

        report_idx = text.index("## Report")
        open_idx = text.index("## Open/WIP PRs")
        assert open_idx > report_idx

        # The Open/WIP PRs section's own legend trails it (same "Row
        # types" content as the Report legend, since open PRs are
        # described by the same column layout), and does not leak into
        # the Report section's legend.
        open_legend_idx = text.rfind("### Legend")
        assert open_legend_idx > open_idx
        assert "Row types" in text[open_legend_idx:]

        # Open rows must not leak into the main Report table.
        report_section = text[report_idx:open_idx]
        assert "refactor telemetry pipeline" not in report_section
