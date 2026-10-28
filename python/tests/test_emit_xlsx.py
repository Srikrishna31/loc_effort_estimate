import sys

import openpyxl
import pytest

from bb_loc_report.emit.xlsx import write_xlsx
from bb_loc_report.row_builders import module_row_no_activity

from .emit_fixtures import base_row, sample_rows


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


class TestWriteXlsx:
    def test_creates_three_sheets(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        assert wb.sheetnames == ["Delivered", "LOC Report", "Legend"]

    def test_loc_report_header_row(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["LOC Report"]
        assert ws.cell(row=1, column=1).value == "S.No"
        assert ws.cell(row=1, column=2).value == "User"
        assert ws.cell(row=1, column=3).value == "Title / File"
        headers = [ws.cell(row=1, column=c).value for c in range(1, ws.max_column + 1)]
        assert "PR #" not in headers
        assert "PR Link" not in headers
        assert "PRs" not in headers
        assert headers[-1] == "Repo"

    def test_loc_report_data_rows_match_input(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["LOC Report"]
        # header + 6 sample rows
        assert ws.max_row == 1 + len(sample_rows())
        assert ws.cell(row=2, column=1).value == 1
        assert ws.cell(row=2, column=2).value == "Krishna Addepalli"
        assert ws.cell(row=2, column=3).value == "Fix sensor fusion race condition"
        assert ws.cell(row=2, column=ws.max_column).value == "eve"

    def test_pr_link_hyperlink_set(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["LOC Report"]
        # "Title / File" (column 3) is itself the hyperlink now, no
        # separate "PR Link" column.
        link_cell = ws.cell(row=2, column=3)
        assert link_cell.value == "Fix sensor fusion race condition"
        assert link_cell.hyperlink is not None
        assert link_cell.hyperlink.target == "https://bitbucket.org/aevainc/eve/pull-requests/101"

    def test_file_status_column_omitted_without_file_details(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        rows = [r for r in sample_rows() if r["row_type"] != "file"]
        write_xlsx(rows, outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["LOC Report"]
        headers = [ws.cell(row=1, column=c).value for c in range(1, ws.max_column + 1)]
        assert "File Status" not in headers
        assert headers[:4] == ["S.No", "User", "Title / File", "Merged On"]
        assert headers[-1] == "Repo"

    def test_legend_sheet_has_column_and_meaning_header(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        legend_ws = wb["Legend"]
        assert legend_ws.cell(row=1, column=1).value == "Column"
        assert legend_ws.cell(row=1, column=2).value == "Meaning"
        assert legend_ws.max_row > 1

    def test_delivered_sheet_has_per_user_rows_and_grand_total(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Delivered"]
        assert ws.cell(row=1, column=1).value == "User"
        names = [ws.cell(row=r, column=1).value for r in range(2, ws.max_row + 1)]
        assert "Krishna Addepalli" in names
        assert "Bhargav Nammi" in names
        assert names[-1] == "GRAND TOTAL"

    def test_delivered_sheet_header_order_production_test_after_prs(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Delivered"]
        headers = [ws.cell(row=1, column=c).value for c in range(1, ws.max_column + 1)]
        assert headers[:4] == ["User", "Delivered PRs", "Production Lines Added", "Test Lines Added"]
        # New/Modified Lines Added are chart-only now: present as hidden
        # trailing columns (K/L), not deleted outright.
        assert headers[-2:] == ["New Lines Added", "Modified Lines Added"]
        assert ws.column_dimensions["K"].hidden is True
        assert ws.column_dimensions["L"].hidden is True

    def test_delivered_sheet_production_and_test_values_match_input(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Delivered"]
        for r in range(2, ws.max_row + 1):
            if ws.cell(row=r, column=1).value == "Krishna Addepalli":
                assert ws.cell(row=r, column=3).value == 120  # Production Lines Added
                assert ws.cell(row=r, column=4).value == 30  # Test Lines Added

    def test_delivered_avg_lines_per_pr_computed(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Delivered"]
        for r in range(2, ws.max_row + 1):
            if ws.cell(row=r, column=1).value == "Krishna Addepalli":
                assert ws.cell(row=r, column=9).value == 75.0

    def test_delivered_zero_pr_user_avg_is_none(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Delivered"]
        for r in range(2, ws.max_row + 1):
            if ws.cell(row=r, column=1).value == "Bhargav Nammi":
                assert ws.cell(row=r, column=9).value is None

    def test_charts_true_adds_charts_to_delivered_sheet(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=True)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Delivered"]
        assert len(ws._charts) == 6

    def test_charts_false_adds_no_charts(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Delivered"]
        assert len(ws._charts) == 0

    def test_charts_with_zero_user_rows_skips_charts(self, tmp_path):
        # Only a GRAND TOTAL-producing input (no "total" rows at all) means
        # last_user_row < 2, so charts must not be added even if requested.
        rows = [r for r in sample_rows() if r["row_type"] not in ("total",)]
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(rows, outfile, charts=True)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Delivered"]
        assert len(ws._charts) == 0

    def test_missing_openpyxl_exits_with_error(self, tmp_path, monkeypatch, capsys):
        import builtins

        real_import = builtins.__import__

        def fake_import(name, *args, **kwargs):
            if name == "openpyxl":
                raise ImportError("no openpyxl")
            return real_import(name, *args, **kwargs)

        monkeypatch.setattr(builtins, "__import__", fake_import)
        outfile = str(tmp_path / "report.xlsx")
        with pytest.raises(SystemExit) as exc_info:
            write_xlsx(sample_rows(), outfile, charts=False)
        assert exc_info.value.code == 1
        assert "openpyxl" in capsys.readouterr().err

    def test_no_module_summary_sheet_without_module_rows(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        assert "Module Summary" not in wb.sheetnames

    def test_module_summary_sheet_added_when_module_rows_present(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        rows = sample_rows() + [_module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2)]
        write_xlsx(rows, outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        assert wb.sheetnames == ["Delivered", "LOC Report", "Module Summary", "Legend"]
        ws = wb["Module Summary"]
        assert [ws.cell(row=1, column=c).value for c in range(1, 11)] == [
            "Module", "Delivered PRs", "Delivered Files",
            "Delivered Lines Added", "Delivered Lines Removed", "Delivered Lines Net",
            "Closed PRs", "Closed Lines Added", "Closed Lines Removed", "Closed Lines Net",
        ]
        assert [ws.cell(row=2, column=c).value for c in range(1, 11)] == [
            "Comms", 2, 3, 40, 5, 35, 1, 7, 2, 5,
        ]
        # A single module's totals equal the trailing GRAND TOTAL row's.
        assert [ws.cell(row=3, column=c).value for c in range(1, 11)] == [
            "GRAND TOTAL", 2, 3, 40, 5, 35, 1, 7, 2, 5,
        ]
        assert ws.max_row == 3

    def test_module_rows_excluded_from_loc_report_sheet(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        rows = sample_rows() + [_module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2)]
        write_xlsx(rows, outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["LOC Report"]
        assert ws.max_row == 1 + len(sample_rows())

    def test_module_summary_sheet_renders_no_activity_module_as_na(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        rows = sample_rows() + [
            _module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2),
            module_row_no_activity("Util"),
        ]
        write_xlsx(rows, outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Module Summary"]
        assert [ws.cell(row=3, column=c).value for c in range(1, 11)] == [
            "Util", "N/A", "N/A", "N/A", "N/A", "N/A", "N/A", "N/A", "N/A", "N/A",
        ]
        util_cell = ws.cell(row=3, column=1)
        assert util_cell.font.color.rgb[-6:] == "B00000"
        assert util_cell.fill.start_color.rgb[-6:] == "FDECEA"
        # Util's zero activity doesn't corrupt GRAND TOTAL, which still
        # follows and equals Comms' totals alone.
        assert [ws.cell(row=4, column=c).value for c in range(1, 11)] == [
            "GRAND TOTAL", 2, 3, 40, 5, 35, 1, 7, 2, 5,
        ]
