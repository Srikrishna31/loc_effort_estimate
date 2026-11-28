import sys

import pytest

from bb_loc_report.cli import parse_args, resolve_output_format


class TestResolveOutputFormat:
    def test_no_outfile_defaults_to_table(self):
        assert resolve_output_format(None) == "table"

    def test_empty_string_outfile_defaults_to_table(self):
        assert resolve_output_format("") == "table"

    @pytest.mark.parametrize(
        "path,expected",
        [
            ("report.csv", "csv"),
            ("report.json", "json"),
            ("report.xlsx", "xlsx"),
            ("report.md", "markdown"),
            ("report.markdown", "markdown"),
            ("report.html", "html"),
            ("report.htm", "html"),
            ("report.txt", "table"),
            ("report.text", "table"),
            ("REPORT.CSV", "csv"),
            ("dir/with.dots/report.XLSX", "xlsx"),
        ],
    )
    def test_known_extensions_resolve(self, path, expected):
        assert resolve_output_format(path) == expected

    def test_unknown_extension_raises(self):
        with pytest.raises(ValueError, match="unsupported"):
            resolve_output_format("report.yaml")

    def test_no_extension_raises(self):
        with pytest.raises(ValueError, match="no file extension"):
            resolve_output_format("report")


def _parse(args, monkeypatch):
    monkeypatch.setattr(sys, "argv", ["bb_loc_report"] + args)
    return parse_args()


class TestParseArgs:
    def test_defaults(self, monkeypatch):
        args = _parse([], monkeypatch)
        assert args.config == "report_settings.yaml"
        assert args.since is None
        assert args.until is None
        assert args.outfile is None
        assert args.list_members is False
        assert args.filter is None
        assert args.exclude is None
        assert args.test_pattern is None
        assert args.dest_branch is None
        assert args.file_details is False
        assert args.line_stats is False
        assert args.charts is False
        assert args.no_module_summary is False
        assert args.no_open_prs is False
        assert args.quiet is False
        assert args.verbose is False

    def test_all_simple_flags(self, monkeypatch):
        args = _parse(
            [
                "--config", "custom.yaml",
                "--since", "2026-01-01",
                "--until", "2026-06-30",
                "--outfile", "report.xlsx",
            ],
            monkeypatch,
        )
        assert args.config == "custom.yaml"
        assert args.since == "2026-01-01"
        assert args.until == "2026-06-30"
        assert args.outfile == "report.xlsx"

    @pytest.mark.parametrize("args", [["--cache", "old.json"], ["--no-cache"]])
    def test_cache_flags_are_not_accepted(self, args, monkeypatch):
        with pytest.raises(SystemExit) as exc:
            _parse(args, monkeypatch)
        assert exc.value.code == 2

    def test_list_members_and_filter(self, monkeypatch):
        args = _parse(["--list-members", "--filter", "bhargav"], monkeypatch)
        assert args.list_members is True
        assert args.filter == "bhargav"

    def test_repeated_exclude(self, monkeypatch):
        args = _parse(["--exclude", "BUILD", "--exclude", "*.generated.go"], monkeypatch)
        assert args.exclude == ["BUILD", "*.generated.go"]

    def test_repeated_test_pattern(self, monkeypatch):
        args = _parse(["--test-pattern", "*_itest.py", "--test-pattern", "fixtures/**"], monkeypatch)
        assert args.test_pattern == ["*_itest.py", "fixtures/**"]

    def test_repeated_dest_branch(self, monkeypatch):
        args = _parse(["--dest-branch", "main", "--dest-branch", "release/*"], monkeypatch)
        assert args.dest_branch == ["main", "release/*"]

    def test_file_details_and_line_stats(self, monkeypatch):
        args = _parse(["--file-details", "--line-stats"], monkeypatch)
        assert args.file_details is True
        assert args.line_stats is True

    def test_charts_flag(self, monkeypatch):
        args = _parse(["--charts"], monkeypatch)
        assert args.charts is True

    def test_no_module_summary_flag(self, monkeypatch):
        args = _parse(["--no-module-summary"], monkeypatch)
        assert args.no_module_summary is True

    def test_no_open_prs_flag(self, monkeypatch):
        args = _parse(["--no-open-prs"], monkeypatch)
        assert args.no_open_prs is True

    def test_quiet_flag(self, monkeypatch):
        args = _parse(["--quiet"], monkeypatch)
        assert args.quiet is True
        assert args.verbose is False

    def test_verbose_flag(self, monkeypatch):
        args = _parse(["--verbose"], monkeypatch)
        assert args.verbose is True
        assert args.quiet is False

    def test_quiet_and_verbose_mutually_exclusive(self, monkeypatch, capsys):
        monkeypatch.setattr(sys, "argv", ["bb_loc_report", "--quiet", "--verbose"])
        with pytest.raises(SystemExit):
            parse_args()
        captured = capsys.readouterr()
        assert "not allowed" in captured.err
