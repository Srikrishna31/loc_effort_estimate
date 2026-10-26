"""Argument parsing."""
import argparse

from .filters import DEFAULT_EXCLUDE_PATTERNS, DEFAULT_TEST_FILE_PATTERNS

_DOC = """
Calculate lines-of-code changed from merged Bitbucket Cloud PRs, for a given
list of users across a given list of repos.

Auth: set BB_API_TOKEN in the environment. The token is sent as a Bearer
token (scope needed: `pullrequest`, read-only).

Usage:
    export BB_API_TOKEN=xxxxx
    python3 -m bb_loc_report --config report_settings.yaml --output csv

    # resolve usernames to UUIDs for report_settings.yaml (needs 'account' scope)
    python3 -m bb_loc_report --config report_settings.yaml --list-members --filter bhargav

    # export to Excel (needs the 'openpyxl' package: pip install openpyxl)
    python3 -m bb_loc_report --config report_settings.yaml --output xlsx --outfile report.xlsx

    # include per-file rows, with extra build-system patterns excluded
    python3 -m bb_loc_report --config report_settings.yaml --file-details --exclude "*.generated.go"
"""


def parse_args():
    p = argparse.ArgumentParser(description=_DOC)
    p.add_argument("--config", default="report_settings.yaml")
    p.add_argument("--since", default=None, help="ISO date, overrides config")
    p.add_argument("--until", default=None, help="ISO date, overrides config")
    p.add_argument(
        "--output",
        choices=["table", "csv", "json", "xlsx", "markdown", "html"],
        default="table",
    )
    p.add_argument(
        "--outfile",
        default=None,
        help="write output to this file (required for --output xlsx)",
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
        "new-vs-modified, avg lines/PR) to --output xlsx's Delivered sheet or "
        "--output html's report; off by default since charts increase file "
        "size and generation time",
    )
    return p.parse_args()
