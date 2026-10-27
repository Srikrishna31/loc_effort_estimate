import json

import openpyxl

from bb_loc_report.emit import emit

from .emit_fixtures import sample_rows


class TestEmitDispatch:
    def test_json_to_stdout(self, capsys):
        emit(sample_rows(), "json", None)
        out = capsys.readouterr().out
        parsed = json.loads(out)
        assert parsed[0]["user"] == "Krishna Addepalli"

    def test_json_to_outfile(self, tmp_path, capsys):
        outfile = str(tmp_path / "report.json")
        emit(sample_rows(), "json", outfile)
        with open(outfile) as f:
            parsed = json.load(f)
        assert parsed[0]["user"] == "Krishna Addepalli"
        assert "Written to" in capsys.readouterr().err

    def test_csv_to_stdout_has_header_and_rows(self, capsys):
        emit(sample_rows(), "csv", None)
        out = capsys.readouterr().out
        lines = out.strip().splitlines()
        assert lines[0].startswith("row_type,user,repo")
        assert len(lines) == 1 + len(sample_rows())

    def test_csv_to_outfile(self, tmp_path):
        outfile = str(tmp_path / "report.csv")
        emit(sample_rows(), "csv", outfile)
        with open(outfile) as f:
            text = f.read()
        assert text.startswith("row_type,user,repo")

    def test_markdown_dispatch(self, capsys):
        emit(sample_rows(), "markdown", None)
        out = capsys.readouterr().out
        assert "## Report" in out

    def test_html_dispatch_passes_charts_flag(self, capsys):
        emit(sample_rows(), "html", None, charts=True)
        out = capsys.readouterr().out
        assert "<h3>Charts</h3>" in out

    def test_html_dispatch_charts_false_by_default(self, capsys):
        emit(sample_rows(), "html", None)
        out = capsys.readouterr().out
        assert "<h3>Charts</h3>" not in out

    def test_table_dispatch_is_default_for_unknown_format(self, capsys):
        emit(sample_rows(), "table", None)
        out = capsys.readouterr().out
        assert "GRAND TOTAL:" in out

    def test_xlsx_dispatch_writes_workbook_and_status(self, tmp_path, capsys):
        outfile = str(tmp_path / "report.xlsx")
        emit(sample_rows(), "xlsx", outfile)
        wb = openpyxl.load_workbook(outfile)
        assert wb.sheetnames == ["Delivered", "LOC Report", "Legend"]
        assert "Written to" in capsys.readouterr().err

    def test_write_to_outfile_appends_trailing_newline(self, tmp_path):
        outfile = str(tmp_path / "report.md")
        emit(sample_rows(), "markdown", outfile)
        with open(outfile) as f:
            text = f.read()
        assert text.endswith("\n")
