from bb_loc_report.emit.table import render_table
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
        # The Delivered/Closed legend is separate and trails the Report one.
        assert "Legend (Delivered/Closed Summary):" in text
        assert "Avg Delivered Lines/PR:" in text
        assert text.index("Legend:") < text.index("Legend (Delivered/Closed Summary):")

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

    def test_no_module_summary_without_module_rows(self):
        text = render_table(sample_rows())
        assert "MODULE SUMMARY" not in text

    def test_module_summary_rendered_after_grand_total(self):
        rows = sample_rows() + [_module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2)]
        text = render_table(rows)
        assert "MODULE SUMMARY" in text
        assert "Comms" in text
        assert "delivered (merged): 2 PR(s), 3 file(s), +40 -5 net 35 total 45" in text
        assert "closed: 1 PR(s), 1 file(s), +7 -2 net 5 total 9" in text
        assert "worked on" not in text
        assert text.index("GRAND TOTAL:") < text.index("MODULE SUMMARY")
        # A single module's totals equal the trailing module GRAND TOTAL's.
        # Restrict to the Module Summary section itself (up to its own
        # trailing legend), since the legend text also mentions
        # "GRAND TOTAL" in a column description.
        module_idx = text.index("MODULE SUMMARY")
        module_legend_idx = text.index("Legend (Module Summary):")
        module_section = text[module_idx:module_legend_idx]
        assert "GRAND TOTAL" in module_section
        assert module_section.count("delivered (merged): 2 PR(s), 3 file(s), +40 -5 net 35 total 45") == 2
        assert module_section.count("closed: 1 PR(s), 1 file(s), +7 -2 net 5 total 9") == 2
        assert module_section.index("Comms") < module_section.rindex("GRAND TOTAL")
        # The Module Summary's own legend follows the section.
        assert "Legend (Module Summary):" in text
        assert module_legend_idx > module_idx

    def test_renders_no_activity_module_as_na_with_tag(self):
        rows = sample_rows() + [module_row_no_activity("Util")]
        text = render_table(rows)
        assert (
            "Util                 delivered (merged): N/A PR(s), N/A file(s), "
            "+N/A -N/A net N/A total N/A  [NO ACTIVITY]" in text
        )
        assert "closed: N/A PR(s), N/A file(s), +N/A -N/A net N/A total N/A" in text

    def test_omits_open_prs_section_when_absent(self):
        text = render_table(sample_rows())
        assert "OPEN/WIP PRS" not in text

    def test_renders_open_prs_section_after_report_legend_when_present(self):
        rows = sample_rows() + sample_open_rows()
        text = render_table(rows)
        assert "OPEN/WIP PRS" in text
        assert "refactor telemetry pipeline" in text
        assert "src/telemetry.py" in text
        assert "Legend (Open/WIP PRs):" in text

        report_legend_idx = text.find("Legend:")
        open_idx = text.find("OPEN/WIP PRS")
        assert open_idx > report_legend_idx

        # Open PRs must not leak into the main Report section (before the
        # Report legend).
        report_section = text[:report_legend_idx]
        assert "refactor telemetry pipeline" not in report_section

        open_legend_idx = text.find("Legend (Open/WIP PRs):")
        assert open_legend_idx > open_idx

    def test_open_prs_multi_repo_renders_subtotal_row(self):
        open_rows = sample_open_rows()
        second_repo_pr = dict(open_rows[0])
        second_repo_pr["repo"] = "mars"
        open_rows.insert(1, second_repo_pr)
        rows = sample_rows() + open_rows
        text = render_table(rows)
        assert "subtotal: " in text
        assert "open PR(s)" in text

    def test_open_prs_subtotal_total_grand_total_with_comment_split(self):
        open_rows = sample_open_rows()
        second_repo_pr = dict(open_rows[0])
        second_repo_pr["repo"] = "mars"
        open_rows.insert(1, second_repo_pr)
        for r in open_rows:
            if r["row_type"] in ("open_total", "open_grand_total"):
                r["comment_lines_added"] = 3
                r["comment_lines_removed"] = 1
                r["source_lines_added"] = 20
                r["source_lines_removed"] = 2
                r["blank_lines_added"] = 1
                r["blank_lines_removed"] = 0
        rows = sample_rows() + open_rows
        text = render_table(rows)
        assert text.count("lines: comment +3/-1") >= 2
