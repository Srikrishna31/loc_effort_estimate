"""Small date/time helpers (module named dateutil_ to avoid shadowing the
third-party `dateutil` package some environments have installed)."""
from datetime import datetime, timezone


def within_window(iso_ts: str, since: datetime | None, until: datetime | None) -> bool:
    ts = datetime.fromisoformat(iso_ts.replace("Z", "+00:00"))
    if since and ts < since:
        return False
    if until and ts > until:
        return False
    return True


def to_utc_dt(s: str | None) -> datetime | None:
    if not s:
        return None
    d = datetime.fromisoformat(s)
    if d.tzinfo is None:
        d = d.replace(tzinfo=timezone.utc)
    return d
