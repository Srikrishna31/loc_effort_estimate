from bb_loc_report.emit.html import render_html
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


class TestRenderHtml:
    def test_is_valid_looking_html_document(self):
        html = render_html(sample_rows())
        assert html.startswith("<!DOCTYPE html>")
        assert "</html>" in html

    def test_has_three_sections(self):
        html = render_html(sample_rows())
        assert "<h2>Report</h2>" in html
        assert "<h2>Delivered (Merged) Summary</h2>" in html
        # No combined "<h2>Legend</h2>" section anymore -- each table gets
        # its own "<h3>Legend</h3>" sub-section right below it instead.
        assert "<h2>Legend</h2>" not in html
        assert html.count("<h3>Legend</h3>") == 2

    def test_delivered_summary_section_comes_first(self):
        html = render_html(sample_rows())
        summary_idx = html.index("<h2>Delivered (Merged) Summary</h2>")
        report_idx = html.index("<h2>Report</h2>")
        assert summary_idx < report_idx
        # The Delivered Summary's own legend sits between it and Report,
        # and must not contain Report-only columns like "Row types".
        delivered_legend_section = html[summary_idx:report_idx]
        assert "<h3>Legend</h3>" in delivered_legend_section
        assert "Avg Delivered Lines/PR" in delivered_legend_section
        assert "Row types" not in delivered_legend_section
        # The Report table's own legend trails it (no Module Summary here)
        # and covers only Report columns.
        report_legend_idx = html.rfind("<h3>Legend</h3>")
        assert report_legend_idx > report_idx
        report_legend_section = html[report_legend_idx:]
        assert "Row types" in report_legend_section
        assert "Avg Delivered Lines/PR" not in report_legend_section

    def test_delivered_summary_headers_reordered_and_no_new_modified(self):
        html = render_html(sample_rows())
        summary_idx = html.index("<h2>Delivered (Merged) Summary</h2>")
        report_idx = html.index("<h2>Report</h2>")
        summary_section = html[summary_idx:report_idx]
        assert (
            "<th>User</th><th>Delivered PRs</th><th>Production Lines Added</th>"
            "<th>Test Lines Added</th>" in summary_section
        )
        assert "New Lines Added" not in summary_section
        assert "Modified Lines Added" not in summary_section

    def test_pr_row_has_link(self):
        html = render_html(sample_rows())
        assert 'href="https://bitbucket.org/aevainc/eve/pull-requests/101"' in html
        assert "Fix sensor fusion race condition</a>" in html

    def test_subtotal_row_gets_css_class(self):
        html = render_html(sample_rows())
        assert 'class="subtotal"' in html

    def test_grand_total_row_gets_css_class(self):
        html = render_html(sample_rows())
        assert 'class="grand-total"' in html

    def test_file_row_gets_css_class(self):
        html = render_html(sample_rows())
        assert 'class="file-row"' in html

    def test_charts_false_omits_charts_section(self):
        html = render_html(sample_rows(), charts=False)
        assert "<h3>Charts</h3>" not in html

    def test_charts_true_includes_charts_section(self):
        html = render_html(sample_rows(), charts=True)
        assert "<h3>Charts</h3>" in html
        assert "<svg" in html
        assert "Share of Total Effort (Merged + Closed) by User" in html

    def test_html_special_chars_escaped(self):
        rows = sample_rows()
        rows[0]["title"] = "<script>alert(1)</script> & \"quoted\""
        html = render_html(rows)
        assert "<script>alert(1)</script>" not in html
        assert "&lt;script&gt;" in html
        assert "&amp;" in html
        assert "&quot;" in html

    def test_file_status_column_omitted_without_file_details(self):
        rows = [r for r in sample_rows() if r["row_type"] != "file"]
        html = render_html(rows)
        assert "<th>File Status</th>" not in html
        assert "<th>S.No</th><th>User</th><th>Title / File</th><th>Merged On</th>" in html

    def test_charts_with_no_users_renders_nothing(self):
        # Only a GRAND TOTAL row (len(summary) <= 1 branch in
        # _render_delivered_charts_html).
        from bb_loc_report.emit.shared import delivered_summary_rows

        rows = [r for r in sample_rows() if r["row_type"] not in ("total",)]
        # Confirm this scenario actually degenerates to <=1 summary rows
        # (just GRAND TOTAL), matching the no-users case.
        assert len(delivered_summary_rows(rows)) == 1
        html = render_html(rows, charts=True)
        assert "<h3>Charts</h3>" not in html

    def test_no_module_summary_without_module_rows(self):
        html = render_html(sample_rows())
        assert "<h2>Module Summary</h2>" not in html

    def test_module_summary_section_rendered_between_delivered_and_report(self):
        rows = sample_rows() + [_module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2)]
        html = render_html(rows)
        assert "<h2>Module Summary</h2>" in html
        # Module Summary now sits right after Delivered Summary, ahead of
        # Report -- not after it.
        summary_idx = html.index("<h2>Delivered (Merged) Summary</h2>")
        module_idx = html.index("<h2>Module Summary</h2>")
        report_idx = html.index("<h2>Report</h2>")
        assert summary_idx < module_idx
        assert module_idx < report_idx
        # Module rows must not leak into the main Report table.
        report_section = html[report_idx:]
        assert "Comms" not in report_section
        # The Module Summary's own legend sits between it and Report.
        module_legend_idx = html.index("<h3>Legend</h3>", module_idx)
        assert module_idx < module_legend_idx < report_idx
        module_legend_section = html[module_legend_idx:report_idx]
        assert "N/A row (no activity)" in module_legend_section
        assert "Row types" not in module_legend_section
        assert "<th>Module</th><th>Delivered PRs</th><th>Delivered Files</th>" in html
        assert "Worked On" not in html
        assert (
            "<td>Comms</td><td>2</td><td>3</td><td>40</td><td>5</td><td>35</td>"
            "<td>1</td><td>7</td><td>2</td><td>5</td>" in html
        )
        # A single module's totals equal the GRAND TOTAL row's, styled the
        # same as the main table's grand-total row.
        assert (
            '<tr class="grand-total"><td>GRAND TOTAL</td><td>2</td><td>3</td>'
            "<td>40</td><td>5</td><td>35</td><td>1</td><td>7</td><td>2</td><td>5</td>" in html
        )

    def test_module_row_excluded_from_report_table(self):
        rows = sample_rows() + [_module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2)]
        html = render_html(rows)
        report_section = html[html.index("<h2>Report</h2>"):]
        assert "Comms" not in report_section

    def test_renders_no_activity_module_as_na_with_red_class(self):
        rows = sample_rows() + [module_row_no_activity("Util")]
        html = render_html(rows)
        assert (
            '<tr class="module-no-activity"><td>Util</td><td>N/A</td><td>N/A</td>'
            "<td>N/A</td><td>N/A</td><td>N/A</td><td>N/A</td><td>N/A</td><td>N/A</td>"
            "<td>N/A</td></tr>" in html
        )
        assert "tr.module-no-activity" in html

    def test_omits_open_prs_section_when_absent(self):
        html = render_html(sample_rows())
        assert "<h2>Open/WIP PRs</h2>" not in html

    def test_renders_open_prs_section_after_report_when_present(self):
        rows = sample_rows() + sample_open_rows()
        html = render_html(rows)
        assert "<h2>Open/WIP PRs</h2>" in html
        assert 'href="https://bitbucket.org/aevainc/eve/pull-requests/202"' in html
        assert "WIP: refactor telemetry pipeline</a>" in html
        assert "src/telemetry.py" in html

        report_idx = html.index("<h2>Report</h2>")
        open_idx = html.index("<h2>Open/WIP PRs</h2>")
        assert open_idx > report_idx

        # Open rows must not leak into the main Report table.
        report_section = html[report_idx:open_idx]
        assert "refactor telemetry pipeline" not in report_section

        # The Open/WIP PRs section's own legend trails it (same "Row
        # types" content as the Report legend, since open PRs are
        # described by the same column layout).
        open_legend_idx = html.rfind("<h3>Legend</h3>")
        assert open_legend_idx > open_idx
        assert "Row types" in html[open_legend_idx:]
