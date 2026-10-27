from bb_loc_report.emit.html import render_html

from .emit_fixtures import sample_rows


class TestRenderHtml:
    def test_is_valid_looking_html_document(self):
        html = render_html(sample_rows())
        assert html.startswith("<!DOCTYPE html>")
        assert "</html>" in html

    def test_has_three_sections(self):
        html = render_html(sample_rows())
        assert "<h2>Report</h2>" in html
        assert "<h2>Delivered (Merged) Summary</h2>" in html
        assert "<h2>Legend</h2>" in html

    def test_delivered_summary_section_comes_first(self):
        html = render_html(sample_rows())
        summary_idx = html.index("<h2>Delivered (Merged) Summary</h2>")
        report_idx = html.index("<h2>Report</h2>")
        legend_idx = html.index("<h2>Legend</h2>")
        assert summary_idx < report_idx < legend_idx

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
