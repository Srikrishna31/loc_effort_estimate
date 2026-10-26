"""Terminal progress-line helpers and elapsed-time formatting."""
import sys

# Process-wide verbosity, set once from --quiet/--verbose at startup (see
# set_verbosity) and read from everywhere that prints progress/status
# noise. A module-level flag rather than a parameter threaded through
# every function's signature (scan/fetch/resolve_users/bitbucket/...),
# since several of those calls are from thread-pool workers where
# plumbing an extra argument would be far more invasive than this one.
_quiet = False
_verbose = False


def set_verbosity(quiet: bool, verbose: bool):
    """Set the process-wide verbosity from parsed CLI flags. Call once,
    before any progress/status output or worker threads start. --quiet
    wins if both are somehow set (mirrors argparse's mutually exclusive
    group, which already prevents that in practice).
    """
    global _quiet, _verbose
    _quiet = bool(quiet)
    _verbose = bool(verbose) and not _quiet


def progress(msg: str):
    """Overwrite the current terminal line with a status message.
    Suppressed entirely under --quiet.
    """
    if _quiet:
        return
    if sys.stderr.isatty():
        print(f"\r\033[K{msg}", end="", file=sys.stderr, flush=True)
    else:
        # non-interactive (redirected to a file/log): plain line, no carriage return
        print(msg, file=sys.stderr, flush=True)


def progress_done():
    if _quiet:
        return
    if sys.stderr.isatty():
        print(file=sys.stderr)


def status(msg: str):
    """A one-off informational line (as opposed to progress()'s repeated
    counter) -- e.g. "Scanning repo...", "Written to...", "Total time...".
    Suppressed under --quiet; shown in both Normal and Verbose. Fatal
    errors and warnings are printed directly with print(..., file=sys.stderr)
    instead, so they're never accidentally silenced by --quiet.
    """
    if _quiet:
        return
    print(msg, file=sys.stderr)


def verbose(msg: str):
    """Extra detail only shown under --verbose (e.g. per-PR fetch timing),
    never shown at Normal or Quiet verbosity.
    """
    if _verbose:
        print(msg, file=sys.stderr)


def format_duration(seconds: float) -> str:
    minutes, secs = divmod(seconds, 60)
    hours, minutes = divmod(int(minutes), 60)
    if hours:
        return f"{hours}h {minutes}m {secs:.1f}s"
    if minutes:
        return f"{minutes}m {secs:.1f}s"
    return f"{secs:.2f}s"
