"""Calculate lines-of-code changed from merged Bitbucket Cloud PRs, for a given
list of users across a given list of repos.

Auth: set BB_API_TOKEN in the environment. The token is sent as a Bearer
token (scope needed: `pullrequest`, read-only).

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
import os
import sys
import time
from pathlib import Path

import requests

from .bitbucket import BitbucketClient
from .build_rows import build_rows
from .cache import load_cache, path_for_config, save_cache
from .cli import parse_args, resolve_output_format
from .comments import build_comment_style_tables
from .config import load_config
from .dateutil_ import to_utc_dt
from .emit import emit
from .filters import (
    build_module_matchers,
    resolve_dest_branch_patterns,
    resolve_exclude_patterns,
    resolve_test_file_patterns,
)
from .list_members import list_members
from .module_stats import build_module_rows
from .open_rows import build_open_rows
from .progress import format_duration, set_verbosity, status
from .resolve_users import resolve_users
from .scan import scan_repo, scan_repo_open
from .stats import new_open_pr_rows, new_open_results, new_pr_rows, new_results

__all__ = ["main"]


def main():
    start = time.perf_counter()
    args = parse_args()
    set_verbosity(args.quiet, args.verbose)

    try:
        output_format = resolve_output_format(args.outfile)
    except ValueError as e:
        print(f"ERROR: {e}", file=sys.stderr)
        sys.exit(1)

    config = load_config(args.config)

    token = os.environ.get("BB_API_TOKEN")
    if not token:
        print("ERROR: set BB_API_TOKEN in the environment", file=sys.stderr)
        sys.exit(1)

    workspace = config["workspace"]
    repos = config["repos"]
    user_identifiers = config["users"]
    exclude_patterns = resolve_exclude_patterns(config, args.exclude)
    test_file_patterns = resolve_test_file_patterns(config, args.test_pattern)
    dest_branch_patterns = resolve_dest_branch_patterns(config, args.dest_branch)
    try:
        comment_styles, comment_special_filenames = build_comment_style_tables(config)
    except ValueError as e:
        print(f"ERROR: invalid config: {e}", file=sys.stderr)
        sys.exit(1)

    client = BitbucketClient(token)

    if args.list_members:
        list_members(client, workspace, args.filter)
        return

    since = to_utc_dt(args.since or config.get("since"))
    until = to_utc_dt(args.until or config.get("until"))

    cache_path = path_for_config(args.config)
    if args.outfile and Path(args.outfile).resolve() == cache_path:
        print(f"ERROR: output path '{args.outfile}' is reserved for the automatic cache", file=sys.stderr)
        sys.exit(1)
    cache = load_cache(cache_path)

    # Step 1: resolve users to stable UUIDs so we match PR authors
    # reliably (needs the `account` scope on the token).
    uuid_to_name, raw_uuid_idents = resolve_users(client, workspace, user_identifiers)
    if not uuid_to_name:
        print("ERROR: no users could be resolved, aborting", file=sys.stderr)
        sys.exit(1)
    if not cache_path.exists():
        save_cache(cache_path, cache)

    results = new_results()
    pr_rows = new_pr_rows()
    tracked_uuids = list(uuid_to_name.keys())

    for repo in repos:
        try:
            scan_repo(
                client,
                workspace,
                repo,
                tracked_uuids,
                uuid_to_name,
                raw_uuid_idents,
                since,
                until,
                exclude_patterns,
                test_file_patterns,
                dest_branch_patterns,
                comment_styles,
                comment_special_filenames,
                cache,
                results,
                pr_rows,
                args.file_details,
                args.line_stats,
            )
        finally:
            # Flush whatever was fetched so far immediately after every
            # repo, success or failure -- not just once at the very end --
            # so a crash partway through a multi-repo scan (network error,
            # a repo that fails outright) never discards completed repos'
            # (or a failed repo's already-fetched PRs') diffstats, which
            # were already paid for with real API calls.
            save_cache(cache_path, cache)

    open_results = new_open_results()
    open_pr_rows = new_open_pr_rows()
    if not args.no_open_prs:
        # Open PRs change and may later merge. Do not reuse or persist
        # their diffs in the finished-PR cache.
        open_cache = {}
        for repo in repos:
            scan_repo_open(
                client,
                workspace,
                repo,
                tracked_uuids,
                uuid_to_name,
                raw_uuid_idents,
                since,
                until,
                exclude_patterns,
                test_file_patterns,
                dest_branch_patterns,
                comment_styles,
                comment_special_filenames,
                open_cache,
                open_results,
                open_pr_rows,
                args.file_details,
                args.line_stats,
            )

    # Any UUID with zero matching merged PRs never got a display_name from
    # an author object. Try one best-effort lookup (needs the 'account'
    # scope); if that fails too, fall back to showing the UUID as-is.
    for uuid in list(raw_uuid_idents):
        try:
            acct = client.resolve_user(uuid)
            uuid_to_name[uuid] = acct.get("display_name", uuid)
        except requests.HTTPError:
            pass  # keep showing the UUID; not worth failing the whole report over

    rows = build_rows(uuid_to_name, results, pr_rows, args.file_details, args.line_stats)

    if not args.no_module_summary:
        module_matchers = build_module_matchers(config.get("modules"))
        rows.extend(build_module_rows(pr_rows, module_matchers))

    if not args.no_open_prs:
        rows.extend(build_open_rows(uuid_to_name, open_results, open_pr_rows, args.file_details))

    elapsed = time.perf_counter() - start
    status(f"Total time: {format_duration(elapsed)}")

    emit(rows, output_format, args.outfile, args.charts)


if __name__ == "__main__":
    main()
