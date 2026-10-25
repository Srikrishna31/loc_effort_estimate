"""Terminal progress-line helpers and elapsed-time formatting."""
import sys


def progress(msg: str):
    """Overwrite the current terminal line with a status message."""
    if sys.stderr.isatty():
        print(f"\r\033[K{msg}", end="", file=sys.stderr, flush=True)
    else:
        # non-interactive (redirected to a file/log): plain line, no carriage return
        print(msg, file=sys.stderr, flush=True)


def progress_done():
    if sys.stderr.isatty():
        print(file=sys.stderr)


def format_duration(seconds: float) -> str:
    minutes, secs = divmod(seconds, 60)
    hours, minutes = divmod(int(minutes), 60)
    if hours:
        return f"{hours}h {minutes}m {secs:.1f}s"
    if minutes:
        return f"{minutes}m {secs:.1f}s"
    return f"{secs:.2f}s"
