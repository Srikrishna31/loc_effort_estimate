use std::io::{self, IsTerminal, Write};
use std::sync::atomic::{AtomicU8, Ordering};

const QUIET: u8 = 0;
const NORMAL: u8 = 1;
const VERBOSE: u8 = 2;

/// Process-wide verbosity level, set once from `--quiet`/`--verbose` at
/// startup (before any progress output or worker thread is spawned) and
/// read from everywhere that prints progress/status noise. A global
/// atomic is used instead of threading a parameter through every
/// function's signature (scan/fetch/resolve_users/retry/...), since those
/// calls include worker-thread closures where plumbing an extra argument
/// would be far more invasive than this one-writer-many-readers flag.
static VERBOSITY: AtomicU8 = AtomicU8::new(NORMAL);

/// Set the process-wide verbosity from parsed CLI flags. Call once, before
/// any progress/status output or worker threads start.
pub fn set_verbosity(quiet: bool, verbose: bool) {
    let level = if quiet {
        QUIET
    } else if verbose {
        VERBOSE
    } else {
        NORMAL
    };
    VERBOSITY.store(level, Ordering::Relaxed);
}

fn is_quiet() -> bool {
    VERBOSITY.load(Ordering::Relaxed) == QUIET
}

fn is_verbose() -> bool {
    VERBOSITY.load(Ordering::Relaxed) == VERBOSE
}

/// Overwrite the current terminal line with a status message, mirroring the
/// Python script's TTY-aware progress() helper: carriage-return overwrite
/// when interactive, plain appended lines when redirected to a file/log.
/// Suppressed entirely under `--quiet`.
pub fn progress(msg: &str) {
    if is_quiet() {
        return;
    }
    if io::stderr().is_terminal() {
        eprint!("\r\x1b[K{msg}");
        let _ = io::stderr().flush();
    } else {
        eprintln!("{msg}");
    }
}

pub fn progress_done() {
    if is_quiet() {
        return;
    }
    if io::stderr().is_terminal() {
        eprintln!();
    }
}

/// A one-off informational line (as opposed to `progress`'s repeated
/// counter) — e.g. "Scanning repo...", "Written to...", "Total time...".
/// Suppressed under `--quiet`; shown in both Normal and Verbose. Fatal
/// errors and warnings are printed directly with `eprintln!` instead, so
/// they're never accidentally silenced by `--quiet`.
pub fn status(msg: &str) {
    if is_quiet() {
        return;
    }
    eprintln!("{msg}");
}

/// Extra detail only shown under `--verbose` (e.g. per-PR fetch timing),
/// never shown at Normal or Quiet verbosity.
pub fn verbose(msg: &str) {
    if is_verbose() {
        eprintln!("{msg}");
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

    #[test]
    fn set_verbosity_maps_flags_to_the_expected_level() {
        set_verbosity(false, false);
        assert!(!is_quiet());
        assert!(!is_verbose());

        set_verbosity(true, false);
        assert!(is_quiet());
        assert!(!is_verbose());

        set_verbosity(false, true);
        assert!(!is_quiet());
        assert!(is_verbose());

        // --quiet wins if both are somehow set.
        set_verbosity(true, true);
        assert!(is_quiet());
        assert!(!is_verbose());

        // restore the default so later tests in this binary (if any ever
        // call progress()/progress_done()) aren't affected by this test's
        // use of the shared process-wide static.
        set_verbosity(false, false);
    }
}
