from datetime import datetime, timezone

from bb_loc_report.dateutil_ import to_utc_dt, within_window


class TestToUtcDt:
    def test_none_input_returns_none(self):
        assert to_utc_dt(None) is None

    def test_empty_string_returns_none(self):
        assert to_utc_dt("") is None

    def test_naive_date_gets_utc_tzinfo(self):
        d = to_utc_dt("2026-01-01")
        assert d.tzinfo == timezone.utc
        assert d.year == 2026 and d.month == 1 and d.day == 1

    def test_aware_datetime_keeps_its_tzinfo(self):
        d = to_utc_dt("2026-01-01T00:00:00+05:00")
        assert d.utcoffset().total_seconds() == 5 * 3600


class TestWithinWindow:
    def test_no_bounds_always_true(self):
        assert within_window("2026-06-15T00:00:00Z", None, None) is True

    def test_before_since_is_false(self):
        since = datetime(2026, 1, 1, tzinfo=timezone.utc)
        assert within_window("2025-12-31T00:00:00Z", since, None) is False

    def test_at_or_after_since_is_true(self):
        since = datetime(2026, 1, 1, tzinfo=timezone.utc)
        assert within_window("2026-01-01T00:00:00Z", since, None) is True
        assert within_window("2026-06-01T00:00:00Z", since, None) is True

    def test_after_until_is_false(self):
        until = datetime(2026, 6, 30, tzinfo=timezone.utc)
        assert within_window("2026-07-01T00:00:00Z", None, until) is False

    def test_at_or_before_until_is_true(self):
        until = datetime(2026, 6, 30, tzinfo=timezone.utc)
        assert within_window("2026-06-30T00:00:00Z", None, until) is True
        assert within_window("2026-01-01T00:00:00Z", None, until) is True

    def test_within_both_bounds(self):
        since = datetime(2026, 1, 1, tzinfo=timezone.utc)
        until = datetime(2026, 12, 31, tzinfo=timezone.utc)
        assert within_window("2026-06-15T00:00:00Z", since, until) is True
