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
        header_line = next(l for l in text.splitlines() if l.startswith("| S.No |"))
        assert header_line == "| S.No | User | Title / File | File Status | Merged On | PR State | Lines Added | Lines Removed | Lines Net | Total Change | Added (New Files) | Removed (New Files) | Added (Modified Files) | Removed (Modified Files) | Added (Test) | Removed (Test) | Added (Production) | Removed (Production) | Comment Lines Added | Comment Lines Removed | Source Lines Added | Source Lines Removed | Blank Lines Added | Blank Lines Removed | Repo |"
        assert "PR #" not in header_line
        assert "PR Link" not in header_line
        assert "| PRs |" not in header_line

    def test_sections_appear_delivered_summary_first(self):
        text = render_markdown(sample_rows())
        summary_idx = text.index("## Delivered (Merged) Summary")
        report_idx = text.index("## Report")
        legend_idx = text.index("## Legend")
        assert summary_idx < report_idx < legend_idx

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
