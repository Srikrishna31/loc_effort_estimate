"""Scan one repo's merged+closed pull requests for the tracked users: list
PRs (optionally server-side author-filtered), match them against tracked
UUIDs within the since/until window, then fetch diffstats (and optionally
full diffs for --line-stats) for every match. Mirrors the Rust
`scan.rs`/`fetch.rs` combined (concurrent fetch orchestration lives here
since Python's GIL-bound thread pool is cheap enough not to warrant its
own module split).
"""
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime

from .bitbucket import API_ROOT, BitbucketClient, PAGELEN
from .cache import cached_files, cached_line_stats, store_cache_files, store_cache_line_stats
from .dateutil_ import within_window
from .fetch import fetch_diffstat_entries, fetch_line_stats as fetch_line_stats_for_pr, pr_url, summarize_diffstat
from .comments import summarize_line_stats
from .filters import matches_branch
from .progress import format_duration, progress, progress_done, status, verbose

MAX_WORKERS = 8  # concurrent diffstat/diff fetches; keep modest to avoid tripping rate limits

# Bitbucket Cloud reports a PR's `state` as one of OPEN, MERGED, DECLINED,
# SUPERSEDED. `state=MERGED`/`state=DECLINED` are already sent as
# server-side filters, so only those two come back; map DECLINED to
# "closed" (our user-facing term) and skip anything else defensively.
_STATE_MAP = {"MERGED": "merged", "DECLINED": "closed"}


def scan_repo(
    client: BitbucketClient,
    workspace: str,
    repo: str,
    tracked_uuids: list[str],
    uuid_to_name: dict,
    raw_uuid_idents: set,
    since,
    until,
    exclude_patterns: list[str],
    test_file_patterns: list[str],
    dest_branch_patterns: list[str],
    comment_styles,
    comment_special_filenames,
    cache: dict,
    results: dict,
    pr_rows: dict,
    file_details: bool,
    line_stats: bool,
):
    repo_start = time.perf_counter()
    status(f"Scanning repo {workspace}/{repo} ...")

    matched_prs = _match_prs_in_repo(
        client, workspace, repo, tracked_uuids, uuid_to_name, raw_uuid_idents, since, until,
        dest_branch_patterns,
    )

    progress_done()
    status(
        f"  [{repo}] {len(matched_prs)} matching PR(s) (merged + closed), fetching diffstats..."
    )

    pr_index = {}  # (author_uuid, pr_id) -> dict just appended to pr_rows[author_uuid][repo]

    def apply_pr(author_uuid, pr_id, title, merge_ts, pr_state, raw_files):
        summary = summarize_diffstat(raw_files, exclude_patterns, test_file_patterns)
        bucket = results[author_uuid][repo][pr_state]
        bucket["prs"] += 1
        for key in (
            "added", "removed", "added_new", "removed_new", "added_modified", "removed_modified",
            "added_test", "removed_test", "added_production", "removed_production",
        ):
            bucket[key] += summary[key]
        pr_rows[author_uuid][repo].append(
            {
                "id": pr_id,
                "title": title,
                "merged_on": merge_ts,
                "state": pr_state,
                "url": pr_url(workspace, repo, pr_id),
                "added": summary["added"],
                "removed": summary["removed"],
                "net": summary["added"] - summary["removed"],
                "added_new": summary["added_new"],
                "removed_new": summary["removed_new"],
                "added_modified": summary["added_modified"],
                "removed_modified": summary["removed_modified"],
                "added_test": summary["added_test"],
                "removed_test": summary["removed_test"],
                "added_production": summary["added_production"],
                "removed_production": summary["removed_production"],
                "files": summary["files"],
                # Filled in below by apply_line_stats when --line-stats is
                # set; stays None otherwise so output doesn't imply a real
                # (possibly zero) count was computed.
                "line_stats": None,
            }
        )
        pr_index[(author_uuid, pr_id)] = pr_rows[author_uuid][repo][-1]

    def apply_line_stats_result(author_uuid, pr_id, pr_state, raw_line_stats):
        summary = summarize_line_stats(raw_line_stats, exclude_patterns)
        bucket = results[author_uuid][repo][pr_state]
        for key in summary:
            bucket[key] += summary[key]
        pr_index[(author_uuid, pr_id)]["line_stats"] = summary

    # Diffstat fetches are independent HTTP calls, so run them concurrently.
    # The cache stores raw (unfiltered) per-file entries, so changing
    # --exclude/exclude_patterns between runs never requires a cache wipe:
    # filtering happens in apply_pr -> summarize_diffstat, after the read.
    to_fetch = []
    for author_uuid, pr_id, title, merge_ts, pr_state in matched_prs:
        cache_key = f"{workspace}/{repo}/{pr_id}"
        raw_files = cached_files(cache, cache_key)
        if raw_files is not None:
            apply_pr(author_uuid, pr_id, title, merge_ts, pr_state, raw_files)
        else:
            to_fetch.append((author_uuid, pr_id, title, merge_ts, pr_state, cache_key))

    done_count = 0

    def render_diffstat():
        progress(f"  [{repo}] diffstats fetched: {done_count}/{len(to_fetch)}")

    def _timed_fetch_diffstat(pr_id):
        fetch_start = time.perf_counter()
        result = fetch_diffstat_entries(client, workspace, repo, pr_id)
        return result, time.perf_counter() - fetch_start

    if to_fetch:
        with ThreadPoolExecutor(max_workers=MAX_WORKERS) as pool:
            futures = {
                pool.submit(_timed_fetch_diffstat, pr_id): (
                    author_uuid, pr_id, title, merge_ts, pr_state, cache_key,
                )
                for author_uuid, pr_id, title, merge_ts, pr_state, cache_key in to_fetch
            }
            for future in as_completed(futures):
                author_uuid, pr_id, title, merge_ts, pr_state, cache_key = futures[future]
                raw_files, elapsed = future.result()
                store_cache_files(cache, cache_key, raw_files)
                apply_pr(author_uuid, pr_id, title, merge_ts, pr_state, raw_files)
                done_count += 1
                verbose(f"  [{repo}] PR {pr_id} diffstat fetched in {elapsed:.2f}s")
                render_diffstat()
        progress_done()

    # Optional second pass: fetch each PR's full diff and classify its
    # added/removed lines as comment/source/blank. Independent of the
    # diffstat fetch above (different endpoint, its own cache entry), so
    # it's only done when --line-stats is requested.
    if line_stats:
        ls_to_fetch = []
        for author_uuid, pr_id, title, merge_ts, pr_state in matched_prs:
            cache_key = f"{workspace}/{repo}/{pr_id}"
            raw_line_stats = cached_line_stats(cache, cache_key)
            if raw_line_stats is not None:
                apply_line_stats_result(author_uuid, pr_id, pr_state, raw_line_stats)
            else:
                ls_to_fetch.append((author_uuid, pr_id, pr_state, cache_key))

        ls_done_count = 0

        def render_line_stats():
            progress(f"  [{repo}] diffs fetched: {ls_done_count}/{len(ls_to_fetch)}")

        def _timed_fetch_line_stats(pr_id):
            fetch_start = time.perf_counter()
            result = fetch_line_stats_for_pr(
                client, workspace, repo, pr_id, comment_styles, comment_special_filenames,
            )
            return result, time.perf_counter() - fetch_start

        if ls_to_fetch:
            with ThreadPoolExecutor(max_workers=MAX_WORKERS) as pool:
                futures = {
                    pool.submit(_timed_fetch_line_stats, pr_id): (
                        author_uuid, pr_id, pr_state, cache_key,
                    )
                    for author_uuid, pr_id, pr_state, cache_key in ls_to_fetch
                }
                for future in as_completed(futures):
                    author_uuid, pr_id, pr_state, cache_key = futures[future]
                    raw_line_stats, elapsed = future.result()
                    store_cache_line_stats(cache, cache_key, raw_line_stats)
                    apply_line_stats_result(author_uuid, pr_id, pr_state, raw_line_stats)
                    ls_done_count += 1
                    verbose(f"  [{repo}] PR {pr_id} diff fetched in {elapsed:.2f}s")
                    render_line_stats()
            progress_done()

    status(f"  [{repo}] done in {format_duration(time.perf_counter() - repo_start)}")


def scan_repo_open(
    client: BitbucketClient,
    workspace: str,
    repo: str,
    tracked_uuids: list[str],
    uuid_to_name: dict,
    raw_uuid_idents: set,
    since,
    until,
    exclude_patterns: list[str],
    test_file_patterns: list[str],
    dest_branch_patterns: list[str],
    comment_styles,
    comment_special_filenames,
    cache: dict,
    open_results: dict,
    open_pr_rows: dict,
    file_details: bool,
    line_stats: bool,
):
    """Scan one repo's still-open (not merged, not closed) pull requests
    for the tracked users -- a wholly separate pass from `scan_repo`'s
    merged+closed scan, sharing only the diffstat/line-stats fetch helpers
    and the cache (cache key is state-agnostic: "{workspace}/{repo}/
    {pr_id}", so a PR already cached from the merged+closed pass, or vice
    versa, never needs refetching). Mirrors the Rust
    `scan::scan_all_open_repos`.
    """
    repo_start = time.perf_counter()
    status(f"Scanning repo {workspace}/{repo} for open/WIP PRs ...")

    matched_prs = _match_open_prs_in_repo(
        client, workspace, repo, tracked_uuids, uuid_to_name, raw_uuid_idents, since, until,
        dest_branch_patterns,
    )

    progress_done()
    status(f"  [{repo}] {len(matched_prs)} matching open PR(s), fetching diffstats...")

    pr_index = {}

    def apply_pr(author_uuid, pr_id, title, updated_ts, raw_files):
        summary = summarize_diffstat(raw_files, exclude_patterns, test_file_patterns)
        bucket = open_results[author_uuid][repo]
        bucket["prs"] += 1
        for key in (
            "added", "removed", "added_new", "removed_new", "added_modified", "removed_modified",
            "added_test", "removed_test", "added_production", "removed_production",
        ):
            bucket[key] += summary[key]
        open_pr_rows[author_uuid][repo].append(
            {
                "id": pr_id,
                "title": title,
                "merged_on": updated_ts,
                "state": "open",
                "url": pr_url(workspace, repo, pr_id),
                "added": summary["added"],
                "removed": summary["removed"],
                "net": summary["added"] - summary["removed"],
                "added_new": summary["added_new"],
                "removed_new": summary["removed_new"],
                "added_modified": summary["added_modified"],
                "removed_modified": summary["removed_modified"],
                "added_test": summary["added_test"],
                "removed_test": summary["removed_test"],
                "added_production": summary["added_production"],
                "removed_production": summary["removed_production"],
                "files": summary["files"],
                "line_stats": None,
            }
        )
        pr_index[(author_uuid, pr_id)] = open_pr_rows[author_uuid][repo][-1]

    def apply_line_stats_result(author_uuid, pr_id, raw_line_stats):
        summary = summarize_line_stats(raw_line_stats, exclude_patterns)
        bucket = open_results[author_uuid][repo]
        for key in summary:
            bucket[key] += summary[key]
        pr_index[(author_uuid, pr_id)]["line_stats"] = summary

    to_fetch = []
    for author_uuid, pr_id, title, updated_ts in matched_prs:
        cache_key = f"{workspace}/{repo}/{pr_id}"
        raw_files = cached_files(cache, cache_key)
        if raw_files is not None:
            apply_pr(author_uuid, pr_id, title, updated_ts, raw_files)
        else:
            to_fetch.append((author_uuid, pr_id, title, updated_ts, cache_key))

    done_count = 0

    def render_diffstat():
        progress(f"  [{repo}] diffstats fetched: {done_count}/{len(to_fetch)}")

    def _timed_fetch_diffstat(pr_id):
        fetch_start = time.perf_counter()
        result = fetch_diffstat_entries(client, workspace, repo, pr_id)
        return result, time.perf_counter() - fetch_start

    if to_fetch:
        with ThreadPoolExecutor(max_workers=MAX_WORKERS) as pool:
            futures = {
                pool.submit(_timed_fetch_diffstat, pr_id): (
                    author_uuid, pr_id, title, updated_ts, cache_key,
                )
                for author_uuid, pr_id, title, updated_ts, cache_key in to_fetch
            }
            for future in as_completed(futures):
                author_uuid, pr_id, title, updated_ts, cache_key = futures[future]
                raw_files, elapsed = future.result()
                store_cache_files(cache, cache_key, raw_files)
                apply_pr(author_uuid, pr_id, title, updated_ts, raw_files)
                done_count += 1
                verbose(f"  [{repo}] PR {pr_id} diffstat fetched in {elapsed:.2f}s")
                render_diffstat()
        progress_done()

    if line_stats:
        ls_to_fetch = []
        for author_uuid, pr_id, title, updated_ts in matched_prs:
            cache_key = f"{workspace}/{repo}/{pr_id}"
            raw_line_stats = cached_line_stats(cache, cache_key)
            if raw_line_stats is not None:
                apply_line_stats_result(author_uuid, pr_id, raw_line_stats)
            else:
                ls_to_fetch.append((author_uuid, pr_id, cache_key))

        ls_done_count = 0

        def render_line_stats():
            progress(f"  [{repo}] diffs fetched: {ls_done_count}/{len(ls_to_fetch)}")

        def _timed_fetch_line_stats(pr_id):
            fetch_start = time.perf_counter()
            result = fetch_line_stats_for_pr(
                client, workspace, repo, pr_id, comment_styles, comment_special_filenames,
            )
            return result, time.perf_counter() - fetch_start

        if ls_to_fetch:
            with ThreadPoolExecutor(max_workers=MAX_WORKERS) as pool:
                futures = {
                    pool.submit(_timed_fetch_line_stats, pr_id): (
                        author_uuid, pr_id, cache_key,
                    )
                    for author_uuid, pr_id, cache_key in ls_to_fetch
                }
                for future in as_completed(futures):
                    author_uuid, pr_id, cache_key = futures[future]
                    raw_line_stats, elapsed = future.result()
                    store_cache_line_stats(cache, cache_key, raw_line_stats)
                    apply_line_stats_result(author_uuid, pr_id, raw_line_stats)
                    ls_done_count += 1
                    verbose(f"  [{repo}] PR {pr_id} diff fetched in {elapsed:.2f}s")
                    render_line_stats()
            progress_done()

    status(f"  [{repo}] done in {format_duration(time.perf_counter() - repo_start)}")


def _match_open_prs_in_repo(
    client, workspace, repo, tracked_uuids, uuid_to_name, raw_uuid_idents, since, until,
    dest_branch_patterns,
):
    """List a repo's open PRs (narrowed server-side to the tracked authors
    wherever the instance accepts a BBQL `q` filter) and match them
    against tracked UUIDs within the since/until window -- the
    `state="OPEN"` mirror of `_match_prs_in_repo`. `since`/`until` apply
    to the PR's `updated_on` (an open PR has no merge date yet), same as
    the merged+closed pass.
    """
    url = f"{API_ROOT}/repositories/{workspace}/{repo}/pullrequests"
    params = {
        "state": "OPEN",
        "pagelen": PAGELEN,
        "sort": "-updated_on",
    }

    if client.supports_author_query(workspace, repo, tracked_uuids):
        author_q = " OR ".join(f'author.uuid="{u}"' for u in tracked_uuids)
        params["q"] = author_q
        status(f"  [{repo}] using server-side author filter (open PRs)")
    else:
        status(f"  [{repo}] author filter not supported here; scanning all open PRs")

    state = {"pr_fetched": 0, "total": None, "matched": 0}

    def render():
        total_str = state["total"] if state["total"] is not None else "?"
        progress(
            f"  [{repo}] open PRs scanned: {state['pr_fetched']}/{total_str} | "
            f"matched: {state['matched']}"
        )

    def on_page(pr_fetched, total):
        state["pr_fetched"] = pr_fetched
        state["total"] = total
        render()

    matched_prs = []  # (author_uuid, pr_id, title, updated_on)
    for pr in client.paginate(url, params, on_page=on_page):
        if pr.get("state") != "OPEN":
            continue

        if dest_branch_patterns:
            dest_branch = ((pr.get("destination") or {}).get("branch") or {}).get("name", "")
            if not matches_branch(dest_branch, dest_branch_patterns):
                continue

        author = pr.get("author") or {}
        author_uuid = author.get("uuid")
        if author_uuid not in uuid_to_name:
            continue

        if author_uuid in raw_uuid_idents:
            real_name = author.get("display_name")
            if real_name:
                uuid_to_name[author_uuid] = real_name
                raw_uuid_idents.discard(author_uuid)

        updated_ts = pr.get("updated_on")
        if updated_ts and not within_window(updated_ts, since, until):
            if since and datetime.fromisoformat(updated_ts.replace("Z", "+00:00")) < since:
                break
            continue

        state["matched"] += 1
        render()
        matched_prs.append((author_uuid, pr["id"], pr.get("title", ""), updated_ts))

    return matched_prs


def _match_prs_in_repo(
    client, workspace, repo, tracked_uuids, uuid_to_name, raw_uuid_idents, since, until,
    dest_branch_patterns,
):
    """List a repo's merged+closed PRs (narrowed server-side to the
    tracked authors wherever the instance accepts a BBQL `q` filter) and
    match them against tracked UUIDs within the since/until window.
    """
    url = f"{API_ROOT}/repositories/{workspace}/{repo}/pullrequests"
    # Bitbucket Cloud's pullrequests endpoint accepts a repeated `state`
    # query param to match more than one state in a single call, so merged
    # and closed (declined) PRs come back interleaved, sorted together by
    # -updated_on, in one pass. `requests` serializes a list value as
    # repeated params automatically.
    params = {
        "state": ["MERGED", "DECLINED"],
        "pagelen": PAGELEN,
        "sort": "-updated_on",
    }

    if client.supports_author_query(workspace, repo, tracked_uuids):
        author_q = " OR ".join(f'author.uuid="{u}"' for u in tracked_uuids)
        params["q"] = author_q
        status(f"  [{repo}] using server-side author filter")
    else:
        status(f"  [{repo}] author filter not supported here; scanning all merged PRs")

    state = {"pr_fetched": 0, "total": None, "matched": 0}

    def render():
        total_str = state["total"] if state["total"] is not None else "?"
        progress(
            f"  [{repo}] PRs scanned: {state['pr_fetched']}/{total_str} | "
            f"matched: {state['matched']}"
        )

    def on_page(pr_fetched, total):
        state["pr_fetched"] = pr_fetched
        state["total"] = total
        render()

    matched_prs = []  # (author_uuid, pr_id, title, merged_on, state)
    for pr in client.paginate(url, params, on_page=on_page):
        pr_state = _STATE_MAP.get(pr.get("state"))
        if pr_state is None:
            continue

        # Bitbucket Cloud's PR objects already include the destination
        # branch in the same response used for state/author/etc, so
        # --dest-branch costs no extra API call -- just one more field
        # read and filter condition here.
        if dest_branch_patterns:
            dest_branch = ((pr.get("destination") or {}).get("branch") or {}).get("name", "")
            if not matches_branch(dest_branch, dest_branch_patterns):
                continue

        author = pr.get("author") or {}
        author_uuid = author.get("uuid")
        if author_uuid not in uuid_to_name:
            continue

        # Fill in the real display_name the first time we see this
        # author, for users whose config entry was a bare UUID.
        if author_uuid in raw_uuid_idents:
            real_name = author.get("display_name")
            if real_name:
                uuid_to_name[author_uuid] = real_name
                raw_uuid_idents.discard(author_uuid)

        merge_ts = pr.get("updated_on")
        if merge_ts and not within_window(merge_ts, since, until):
            # results are sorted by -updated_on, so once we're older than
            # `since` for this repo we can stop early. Only safe when we
            # are not also filtering by author server-side, since that
            # changes the ordering semantics minimally but updated_on sort
            # still holds either way.
            if since and datetime.fromisoformat(merge_ts.replace("Z", "+00:00")) < since:
                break
            continue

        state["matched"] += 1
        render()
        matched_prs.append((author_uuid, pr["id"], pr.get("title", ""), merge_ts, pr_state))

    return matched_prs
