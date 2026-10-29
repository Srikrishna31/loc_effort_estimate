"""Argument parsing."""
import argparse
import os

from .filters import DEFAULT_EXCLUDE_PATTERNS, DEFAULT_TEST_FILE_PATTERNS

_EXTENSION_TO_FORMAT = {
    "csv": "csv",
    "json": "json",
    "xlsx": "xlsx",
    "md": "markdown",
    "markdown": "markdown",
    "html": "html",
    "htm": "html",
    "txt": "table",
    "text": "table",
}


def resolve_output_format(outfile):
    """Decipher the output format from `outfile`'s extension: no `outfile`
    defaults to the plain-text table on stdout; a recognized extension picks
    that format; an unrecognized or missing extension raises ValueError so a
    typo never silently produces the wrong file shape.
    """
    if not outfile:
        return "table"

    _, ext = os.path.splitext(outfile)
    ext = ext[1:].lower()  # drop the leading "."

    if not ext:
        raise ValueError(
            f"--outfile '{outfile}' has no file extension, so the output "
            "format can't be determined (expected one of: .csv, .json, "
            ".xlsx, .md/.markdown, .html/.htm, .txt)"
        )

    fmt = _EXTENSION_TO_FORMAT.get(ext)
    if fmt is None:
        raise ValueError(
            f"unsupported --outfile extension '.{ext}' (expected one of: "
            ".csv, .json, .xlsx, .md/.markdown, .html/.htm, .txt)"
        )
    return fmt


_DOC = """
Calculate lines-of-code changed from merged Bitbucket Cloud PRs, for a given
list of users across a given list of repos.

Auth: set BB_API_TOKEN in the environment. The token is sent as a Bearer
token (scope needed: `pullrequest`, read-only).

The output format is deciphered from --outfile's extension (.csv, .json,
.xlsx, .md/.markdown, .html/.htm, .txt); with no --outfile, the plain
table format is printed to stdout.

Usage:
    export BB_API_TOKEN=xxxxx
    python3 -m bb_loc_report --config report_settings.yaml --outfile report.csv

    # resolve usernames to UUIDs for report_settings.yaml (needs 'account' scope)
    python3 -m bb_loc_report --config report_settings.yaml --list-members --filter bhargav

    # export to Excel (needs the 'openpyxl' package: pip install openpyxl)
    python3 -m bb_loc_report --config report_settings.yaml --outfile report.xlsx

    # include per-file rows, with extra build-system patterns excluded
    python3 -m bb_loc_report --config report_settings.yaml --file-details --exclude "*.generated.go"
"""


def parse_args():
    p = argparse.ArgumentParser(description=_DOC)
    p.add_argument("--config", default="report_settings.yaml")
    p.add_argument("--since", default=None, help="ISO date, overrides config")
    p.add_argument("--until", default=None, help="ISO date, overrides config")
    p.add_argument(
        "--outfile",
        default=None,
        help="write output to this file; its extension picks the format "
        "(.csv, .json, .xlsx, .md/.markdown, .html/.htm, .txt); with no "
        "--outfile, the plain table format is printed to stdout",
    )
    p.add_argument(
        "--cache", default=None, help="path to a JSON cache file for PR diffstats"
    )
    p.add_argument(
        "--list-members",
        action="store_true",
        help="list workspace members (display_name + uuid) and exit; "
        "requires the 'account' scope on BB_API_TOKEN",
    )
    p.add_argument(
        "--filter",
        default=None,
        help="with --list-members, only show members whose display_name or "
        "username contains this substring (case-insensitive)",
    )
    p.add_argument(
        "--exclude",
        action="append",
        default=None,
        metavar="PATTERN",
        help="glob pattern of file paths to exclude from LOC totals (repeatable); "
        "added on top of exclude_patterns from config, which itself defaults to "
        f"{DEFAULT_EXCLUDE_PATTERNS!r}",
    )
    p.add_argument(
        "--test-pattern",
        action="append",
        default=None,
        dest="test_pattern",
        metavar="PATTERN",
        help="glob pattern of file paths to classify as test files (repeatable); "
        "added on top of test_file_patterns from config, which itself defaults to "
        f"{DEFAULT_TEST_FILE_PATTERNS!r}",
    )
    p.add_argument(
        "--dest-branch",
        action="append",
        default=None,
        dest="dest_branch",
        metavar="PATTERN",
        help="glob pattern restricting matched PRs to those merged/declined into a "
        "matching destination branch (repeatable; e.g. \"main\" or \"release/*\"); "
        "added on top of dest_branch_patterns from config. No default: with "
        "neither given, every destination branch is matched (fully backward "
        "compatible)",
    )
    p.add_argument(
        "--file-details",
        action="store_true",
        help="include one row per changed file (path, status, lines added/removed) "
        "under each PR, in addition to the PR/subtotal/total rows",
    )
    p.add_argument(
        "--line-stats",
        action="store_true",
        help="additionally classify added/removed lines as comment/source/blank "
        "(heuristic, per-file-extension) by fetching each PR's full diff; "
        "slower than the default diffstat-only totals (one extra API call per PR)",
    )
    p.add_argument(
        "--charts",
        action="store_true",
        help="add charts (lines added/removed, PR split, contribution share, "
        "new-vs-modified, avg lines/PR) to an .xlsx outfile's Delivered "
        "sheet or an .html outfile's report; off by default since charts "
        "increase file size and generation time",
    )
    p.add_argument(
        "--no-module-summary",
        action="store_true",
        dest="no_module_summary",
        help="skip the \"Module Summary\" section/sheet even when `modules:` "
        "is configured; the module summary is built and rendered by "
        "default whenever `modules:` is present, so this is the opt-out",
    )
    p.add_argument(
        "--no-open-prs",
        action="store_true",
        dest="no_open_prs",
        help="skip scanning/reporting still-open (work-in-progress) PRs; "
        "the \"Open/WIP PRs\" section/sheet is built and rendered by "
        "default, so this is the opt-out",
    )
    verbosity = p.add_mutually_exclusive_group()
    verbosity.add_argument(
        "--quiet",
        action="store_true",
        help="suppress progress/status output on stderr (fatal errors and "
        "warnings are still shown); the report itself (stdout, or --outfile) "
        "is unaffected either way",
    )
    verbosity.add_argument(
        "--verbose",
        action="store_true",
        help="show extra detail on stderr beyond the default progress output "
        "(currently: per-PR fetch timing)",
    )
    return p.parse_args()
