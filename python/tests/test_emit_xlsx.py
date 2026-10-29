import sys

import openpyxl
import pytest

from bb_loc_report.emit.xlsx import write_xlsx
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


def _trimmed_header(ws):
    """Row 1 of `ws`, trimmed of the trailing `None` cells that appear
    once a sheet's own Legend block (written many columns to the right,
    see _write_xlsx_legend_block) widens `ws.max_column`.
    """
    headers = [ws.cell(row=1, column=c).value for c in range(1, ws.max_column + 1)]
    while headers and headers[-1] is None:
        headers.pop()
    return headers


def _table_max_row(ws, col=1):
    """The real last data row of `ws`'s table, trimmed of the trailing
    blank/legend rows that appear below it once a sheet's own Legend
    block (written below and to the right, see _write_xlsx_legend_block)
    widens `ws.max_row`. Column `col` is assumed to hold real data for
    every table row and nothing for the legend block's own (far to the
    right) rows.
    """
    r = ws.max_row
    while r > 1 and ws.cell(row=r, column=col).value is None:
        r -= 1
    return r


class TestWriteXlsx:
    def test_creates_expected_sheets(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        # No more standalone "Legend" sheet -- each sheet now carries its
        # own legend block, offset below and to the right of its own table.
        assert wb.sheetnames == ["Delivered", "LOC Report"]

    def test_loc_report_header_row(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["LOC Report"]
        assert ws.cell(row=1, column=1).value == "S.No"
        assert ws.cell(row=1, column=2).value == "User"
        assert ws.cell(row=1, column=3).value == "Title / File"
        headers = _trimmed_header(ws)
        assert "PR #" not in headers
        assert "PR Link" not in headers
        assert "PRs" not in headers
        assert headers[-1] == "Repo"

    def test_loc_report_data_rows_match_input(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["LOC Report"]
        # header + 6 sample rows (the sheet's own Legend block trails
        # further down and to the right -- see _write_xlsx_legend_block --
        # so the real table's last row is found via _table_max_row, not
        # ws.max_row directly).
        assert _table_max_row(ws, col=2) == 1 + len(sample_rows())
        assert ws.cell(row=2, column=1).value == 1
        assert ws.cell(row=2, column=2).value == "Krishna Addepalli"
        assert ws.cell(row=2, column=3).value == "Fix sensor fusion race condition"
        assert ws.cell(row=2, column=len(_trimmed_header(ws))).value == "eve"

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
        headers = _trimmed_header(ws)
        assert "File Status" not in headers
        assert headers[:4] == ["S.No", "User", "Title / File", "Merged On"]
        assert headers[-1] == "Repo"

    def _find_legend_block(self, ws):
        """Scans `ws` for the cell containing the literal text "Legend"
        (the bold title each sheet's own legend block starts with -- see
        _write_xlsx_legend_block) and returns its (row, column).
        """
        for row in ws.iter_rows():
            for cell in row:
                if cell.value == "Legend":
                    return cell.row, cell.column
        raise AssertionError(f"sheet {ws.title!r} must have its own Legend block")

    def test_report_sheet_legend_covers_report_columns_only(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["LOC Report"]
        row, col = self._find_legend_block(ws)
        assert ws.cell(row=row + 1, column=col).value == "Column"
        assert ws.cell(row=row + 1, column=col + 1).value == "Meaning"
        labels = []
        r = row + 2
        while ws.cell(row=r, column=col).value:
            labels.append(ws.cell(row=r, column=col).value)
            r += 1
        assert any(l.startswith("PR Link") for l in labels)
        assert any(l == "Row types" for l in labels)
        assert not any("Avg Delivered" in l for l in labels)

    def test_delivered_sheet_legend_covers_delivered_columns_only(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Delivered"]
        row, col = self._find_legend_block(ws)
        labels = []
        r = row + 2
        while ws.cell(row=r, column=col).value:
            labels.append(ws.cell(row=r, column=col).value)
            r += 1
        assert any("Avg Delivered Lines/PR" in l for l in labels)
        assert any(l == "Closed PRs" for l in labels)
        assert not any(l == "Row types" for l in labels)
        assert not any(l.startswith("PR Link") for l in labels)

    def test_delivered_sheet_has_per_user_rows_and_grand_total(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Delivered"]
        assert ws.cell(row=1, column=1).value == "User"
        # Column 1 only carries real data rows (the sheet's own Legend
        # block sits many columns to the right -- see
        # _write_xlsx_legend_block), so None-padding below the data is
        # dropped rather than tripping up names[-1].
        names = [
            ws.cell(row=r, column=1).value
            for r in range(2, ws.max_row + 1)
            if ws.cell(row=r, column=1).value is not None
        ]
        assert "Krishna Addepalli" in names
        assert "Bhargav Nammi" in names
        assert names[-1] == "GRAND TOTAL"

    def test_delivered_sheet_header_order_production_test_after_prs(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Delivered"]
        headers = _trimmed_header(ws)
        assert headers[:4] == ["User", "Delivered PRs", "Production Lines Added", "Test Lines Added"]
        # New/Modified Lines Added/Total Change (Merged + Closed) are
        # chart-only now: present as hidden trailing columns (K/L/M), not
        # deleted outright.
        assert headers[-3:] == [
            "New Lines Added", "Modified Lines Added", "Total Change (Merged + Closed)",
        ]
        assert ws.column_dimensions["K"].hidden is True
        assert ws.column_dimensions["L"].hidden is True
        assert ws.column_dimensions["M"].hidden is True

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
        assert len(ws._charts) == 7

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
        assert wb.sheetnames == ["Delivered", "Module Summary", "LOC Report"]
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
        # Row 3 (GRAND TOTAL) is this sheet's last *data* row; its own
        # Legend block (see _write_xlsx_legend_block) follows further
        # down and to the right, so max_row now extends past 3.
        assert ws.max_row > 3

    def test_module_summary_sheet_legend_covers_module_columns_only(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        rows = sample_rows() + [_module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2)]
        write_xlsx(rows, outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Module Summary"]
        row, col = self._find_legend_block(ws)
        labels = []
        r = row + 2
        while ws.cell(row=r, column=col).value:
            labels.append(ws.cell(row=r, column=col).value)
            r += 1
        assert any(l == "N/A row (no activity)" for l in labels)
        assert not any(l == "Row types" for l in labels)
        assert not any(l.startswith("PR Link") for l in labels)

    def test_module_rows_excluded_from_loc_report_sheet(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        rows = sample_rows() + [_module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2)]
        write_xlsx(rows, outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["LOC Report"]
        assert _table_max_row(ws, col=2) == 1 + len(sample_rows())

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

    def test_no_open_prs_sheet_without_open_rows(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        write_xlsx(sample_rows(), outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        assert "Open-WIP PRs" not in wb.sheetnames

    def test_open_prs_sheet_added_when_open_rows_present(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        rows = sample_rows() + sample_open_rows()
        write_xlsx(rows, outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        assert wb.sheetnames == ["Delivered", "LOC Report", "Open-WIP PRs"]
        ws = wb["Open-WIP PRs"]
        assert ws.cell(row=1, column=1).value == "S.No"
        assert ws.cell(row=1, column=2).value == "User"
        assert ws.cell(row=1, column=3).value == "Title / File"
        assert ws.cell(row=2, column=2).value == "Krishna Addepalli"
        assert ws.cell(row=2, column=3).value == "WIP: refactor telemetry pipeline"

    def test_open_prs_sheet_hyperlink_set(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        rows = sample_rows() + sample_open_rows()
        write_xlsx(rows, outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Open-WIP PRs"]
        link_cell = ws.cell(row=2, column=3)
        assert link_cell.hyperlink is not None
        assert link_cell.hyperlink.target == "https://bitbucket.org/aevainc/eve/pull-requests/202"

    def test_open_prs_sheet_legend_covers_open_prs_columns_only(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        rows = sample_rows() + sample_open_rows()
        write_xlsx(rows, outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["Open-WIP PRs"]
        row, col = self._find_legend_block(ws)
        labels = []
        r = row + 2
        while ws.cell(row=r, column=col).value:
            labels.append(ws.cell(row=r, column=col).value)
            r += 1
        assert any(l == "Row types" for l in labels)
        assert not any("Avg Delivered" in l for l in labels)

    def test_open_rows_excluded_from_loc_report_sheet(self, tmp_path):
        outfile = str(tmp_path / "report.xlsx")
        rows = sample_rows() + sample_open_rows()
        write_xlsx(rows, outfile, charts=False)
        wb = openpyxl.load_workbook(outfile)
        ws = wb["LOC Report"]
        assert _table_max_row(ws, col=2) == 1 + len(sample_rows())
