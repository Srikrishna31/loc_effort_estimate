use anyhow::{Result, anyhow};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};

/// Parse an ISO-ish date/datetime string as a UTC instant, mirroring the
/// Python script's `to_utc_dt`: accepts full RFC3339 timestamps (with or
/// without an offset) as well as bare "YYYY-MM-DD" dates, defaulting to UTC
/// when no offset/timezone is present.
pub fn to_utc_dt(s: Option<&str>) -> Result<Option<DateTime<Utc>>> {
    let Some(s) = s else { return Ok(None) };
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Ok(Some(dt.with_timezone(&Utc)));
    }
    if let Ok(date) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        let dt = date
            .and_hms_opt(0, 0, 0)
            .ok_or_else(|| anyhow!("invalid date {s}"))?;
        return Ok(Some(Utc.from_utc_datetime(&dt)));
    }
    Err(anyhow!("could not parse date '{s}'"))
}

/// Parse a Bitbucket timestamp (RFC3339, e.g. "2024-05-01T12:34:56.789012+00:00")
pub fn parse_bb_ts(s: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|e| anyhow!("could not parse timestamp '{s}': {e}"))
}

pub fn within_window(
    ts: &str,
    since: Option<DateTime<Utc>>,
    until: Option<DateTime<Utc>>,
) -> Result<bool> {
    let ts = parse_bb_ts(ts)?;
    if let Some(since) = since
        && ts < since
    {
        return Ok(false);
    }
    if let Some(until) = until
        && ts > until
    {
        return Ok(false);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn parses_bare_date_as_utc_midnight() {
        let dt = to_utc_dt(Some("2026-01-15")).unwrap().unwrap();
        assert_eq!(dt.to_rfc3339(), "2026-01-15T00:00:00+00:00");
    }

    #[test]
    fn parses_rfc3339_with_offset() {
        let dt = to_utc_dt(Some("2026-01-15T10:00:00+05:00"))
            .unwrap()
            .unwrap();
        assert_eq!(dt.to_rfc3339(), "2026-01-15T05:00:00+00:00");
    }

    #[test]
    fn none_input_gives_none() {
        assert!(to_utc_dt(None).unwrap().is_none());
    }

    #[test]
    fn within_window_respects_since_and_until() {
        let since = to_utc_dt(Some("2026-01-01")).unwrap();
        let until = to_utc_dt(Some("2026-12-31")).unwrap();
        assert!(within_window("2026-06-01T00:00:00Z", since, until).unwrap());
        assert!(!within_window("2025-06-01T00:00:00Z", since, until).unwrap());
        assert!(!within_window("2027-06-01T00:00:00Z", since, until).unwrap());
    }

    #[test]
    fn parse_bb_ts_handles_microseconds() {
        let dt = parse_bb_ts("2024-05-01T12:34:56.789012+00:00").unwrap();
        assert_eq!(dt.to_rfc3339(), "2024-05-01T12:34:56.789012+00:00");
    }
}
