import sys

import openpyxl
import pytest

from bb_loc_report.emit.xlsx import write_xlsx

from .emit_fixtures import sample_rows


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
