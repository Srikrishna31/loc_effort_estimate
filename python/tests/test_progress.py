import pytest

from bb_loc_report import progress as progress_mod
from bb_loc_report.progress import format_duration, set_verbosity, status, verbose


class TestFormatDuration:
    def test_sub_minute_uses_two_decimal_seconds(self):
        assert format_duration(0.0) == "0.00s"
        assert format_duration(5.4321) == "5.43s"
        assert format_duration(59.99) == "59.99s"

    def test_minutes_range_uses_one_decimal_seconds(self):
        assert format_duration(60.0) == "1m 0.0s"
        assert format_duration(125.5) == "2m 5.5s"
        assert format_duration(3599.0) == "59m 59.0s"

    def test_hours_range_includes_hours_minutes_seconds(self):
        assert format_duration(3600.0) == "1h 0m 0.0s"
        assert format_duration(3661.5) == "1h 1m 1.5s"
        assert format_duration(7325.0) == "2h 2m 5.0s"


class TestSetVerbosity:
    def test_defaults_are_normal(self):
        set_verbosity(False, False)
        assert progress_mod._quiet is False
        assert progress_mod._verbose is False

    def test_quiet_sets_quiet_flag(self):
        set_verbosity(True, False)
        assert progress_mod._quiet is True
        assert progress_mod._verbose is False

    def test_verbose_sets_verbose_flag(self):
        set_verbosity(False, True)
        assert progress_mod._quiet is False
        assert progress_mod._verbose is True

    def test_quiet_wins_if_both_set(self):
        set_verbosity(True, True)
        assert progress_mod._quiet is True
        assert progress_mod._verbose is False


class TestStatusAndVerbose:
    def test_status_prints_at_normal_verbosity(self, capsys):
        set_verbosity(False, False)
        status("hello")
        captured = capsys.readouterr()
        assert "hello" in captured.err

    def test_status_suppressed_under_quiet(self, capsys):
        set_verbosity(True, False)
        status("hello")
        captured = capsys.readouterr()
        assert captured.err == ""

    def test_status_shown_under_verbose(self, capsys):
        set_verbosity(False, True)
        status("hello")
        captured = capsys.readouterr()
        assert "hello" in captured.err

    def test_verbose_hidden_at_normal_verbosity(self, capsys):
        set_verbosity(False, False)
        verbose("detail")
        captured = capsys.readouterr()
        assert captured.err == ""

    def test_verbose_hidden_under_quiet(self, capsys):
        set_verbosity(True, False)
        verbose("detail")
        captured = capsys.readouterr()
        assert captured.err == ""

    def test_verbose_shown_under_verbose(self, capsys):
        set_verbosity(False, True)
        verbose("detail")
        captured = capsys.readouterr()
        assert "detail" in captured.err


class TestProgressLine:
    def test_progress_suppressed_under_quiet(self, capsys):
        set_verbosity(True, False)
        progress_mod.progress("counting...")
        captured = capsys.readouterr()
        assert captured.err == ""

    def test_progress_non_tty_prints_plain_line(self, capsys, monkeypatch):
        set_verbosity(False, False)
        monkeypatch.setattr("sys.stderr.isatty", lambda: False)
        progress_mod.progress("counting...")
        captured = capsys.readouterr()
        assert "counting..." in captured.err

    def test_progress_tty_uses_carriage_return(self, capsys, monkeypatch):
        set_verbosity(False, False)
        monkeypatch.setattr("sys.stderr.isatty", lambda: True)
        progress_mod.progress("counting...")
        captured = capsys.readouterr()
        assert "\r" in captured.err
        assert "counting..." in captured.err

    def test_progress_done_quiet_prints_nothing(self, capsys):
        set_verbosity(True, False)
        progress_mod.progress_done()
        captured = capsys.readouterr()
        assert captured.err == ""

    def test_progress_done_tty_prints_newline(self, capsys, monkeypatch):
        set_verbosity(False, False)
        monkeypatch.setattr("sys.stderr.isatty", lambda: True)
        progress_mod.progress_done()
        captured = capsys.readouterr()
        assert captured.err == "\n"

    def test_progress_done_non_tty_prints_nothing(self, capsys, monkeypatch):
        set_verbosity(False, False)
        monkeypatch.setattr("sys.stderr.isatty", lambda: False)
        progress_mod.progress_done()
        captured = capsys.readouterr()
        assert captured.err == ""
