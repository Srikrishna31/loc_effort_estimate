use std::io::{self, IsTerminal, Write};

/// Overwrite the current terminal line with a status message, mirroring the
/// Python script's TTY-aware progress() helper: carriage-return overwrite
/// when interactive, plain appended lines when redirected to a file/log.
pub fn progress(msg: &str) {
    if io::stderr().is_terminal() {
        eprint!("\r\x1b[K{msg}");
        let _ = io::stderr().flush();
    } else {
        eprintln!("{msg}");
    }
}

pub fn progress_done() {
    if io::stderr().is_terminal() {
        eprintln!();
    }
}

pub fn format_duration(seconds: f64) -> String {
    let total_secs = seconds;
    let minutes_total = (total_secs / 60.0).floor();
    let secs = total_secs - minutes_total * 60.0;
    let hours = (minutes_total / 60.0).floor() as i64;
    let minutes = (minutes_total as i64) % 60;
    if hours > 0 {
        format!("{hours}h {minutes}m {secs:.1}s")
    } else if minutes > 0 {
        format!("{minutes}m {secs:.1}s")
    } else {
        format!("{secs:.2}s")
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn under_a_minute_uses_seconds_with_two_decimals() {
        assert_eq!(format_duration(0.0), "0.00s");
        assert_eq!(format_duration(5.4321), "5.43s");
        assert_eq!(format_duration(59.99), "59.99s");
    }

    #[test]
    fn minutes_range_uses_one_decimal_seconds() {
        assert_eq!(format_duration(60.0), "1m 0.0s");
        assert_eq!(format_duration(125.5), "2m 5.5s");
        assert_eq!(format_duration(3599.0), "59m 59.0s");
    }

    #[test]
    fn hours_range_includes_hours_minutes_and_seconds() {
        assert_eq!(format_duration(3600.0), "1h 0m 0.0s");
        assert_eq!(format_duration(3661.5), "1h 1m 1.5s");
        assert_eq!(format_duration(7325.0), "2h 2m 5.0s");
    }
}
