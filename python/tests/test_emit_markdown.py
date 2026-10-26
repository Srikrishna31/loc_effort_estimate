from bb_loc_report.emit.markdown import render_markdown

from .emit_fixtures import sample_rows


class TestRenderMarkdown:
    def test_has_three_sections(self):
        text = render_markdown(sample_rows())
        assert "## Report" in text
        assert "## Delivered (Merged) Summary" in text
        assert "## Legend" in text

    def test_report_table_header_row(self):
        text = render_markdown(sample_rows())
        assert "| User | Repo | PR #" in text

    def test_pr_row_rendered_with_link(self):
        text = render_markdown(sample_rows())
        assert "[View PR](https://bitbucket.org/aevainc/eve/pull-requests/101)" in text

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
