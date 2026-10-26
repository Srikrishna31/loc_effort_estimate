from bb_loc_report.emit.table import render_table

from .emit_fixtures import sample_rows


class TestRenderTable:
    def test_includes_user_header_and_underline(self):
        text = render_table(sample_rows())
        assert "Krishna Addepalli" in text
        assert "=" * len("Krishna Addepalli") in text

    def test_includes_pr_line_with_title(self):
        text = render_table(sample_rows())
        assert "Fix sensor fusion race condition" in text
        assert "PR #101" in text

    def test_includes_file_detail_rows(self):
        text = render_table(sample_rows())
        assert "src/new_file.py" in text
        assert "src/existing.py" in text

    def test_includes_test_production_split(self):
        text = render_table(sample_rows())
        assert "test +15/-1, production +45/-3" in text

    def test_includes_comment_source_blank_split(self):
        text = render_table(sample_rows())
        assert "comment +8/-1" in text

    def test_includes_subtotal_delivered_and_closed(self):
        text = render_table(sample_rows())
        assert "subtotal:" in text
        assert "delivered (merged):" in text
        assert "closed:" in text

    def test_includes_grand_total_and_legend(self):
        text = render_table(sample_rows())
        assert "GRAND TOTAL:" in text
        assert "Legend:" in text

    def test_zero_pr_user_total_rendered(self):
        text = render_table(sample_rows())
        assert "Bhargav Nammi" in text

    def test_closed_pr_tagged_in_table(self):
        rows = sample_rows()
        rows[0]["pr_state"] = "closed"
        text = render_table(rows)
        assert "[closed]" in text

    def test_long_title_truncated(self):
        rows = sample_rows()
        rows[0]["title"] = "x" * 100
        text = render_table(rows)
        assert "..." in text

    def test_pr_row_without_pr_url_omits_link_line(self):
        rows = sample_rows()
        rows[0]["pr_url"] = None
        text = render_table(rows)
        assert "https://" not in text

    def test_pr_row_without_test_split_omits_test_line(self):
        rows = sample_rows()
        rows[0]["lines_added_test"] = None
        text = render_table(rows)
        pr_block = text.split("PR #101")[1].split("subtotal:")[0]
        assert "test +" not in pr_block

    def test_subtotal_row_with_comment_split_renders_lines(self):
        rows = sample_rows()
        subtotal = next(r for r in rows if r["row_type"] == "subtotal")
        subtotal["comment_lines_added"] = 3
        subtotal["comment_lines_removed"] = 1
        subtotal["source_lines_added"] = 10
        subtotal["source_lines_removed"] = 2
        subtotal["blank_lines_added"] = 1
        subtotal["blank_lines_removed"] = 0
        text = render_table(rows)
        assert "lines: comment +3/-1" in text

    def test_total_row_with_comment_split_renders_lines(self):
        rows = sample_rows()
        total = next(r for r in rows if r["row_type"] == "total" and r["user"] == "Krishna Addepalli")
        total["comment_lines_added"] = 5
        total["comment_lines_removed"] = 2
        total["source_lines_added"] = 20
        total["source_lines_removed"] = 3
        total["blank_lines_added"] = 1
        total["blank_lines_removed"] = 0
        text = render_table(rows)
        assert "lines: comment +5/-2" in text
