from datetime import datetime, timezone
from unittest.mock import MagicMock

import responses

from bb_loc_report.bitbucket import API_ROOT, BitbucketClient
from bb_loc_report.scan import _match_open_prs_in_repo, _match_prs_in_repo, scan_repo, scan_repo_open
from bb_loc_report.stats import new_open_pr_rows, new_open_results, new_pr_rows, new_results


def _pr_json(id_, state, author_uuid, author_name, updated_on, dest_branch="main"):
    return {
        "id": id_,
        "state": state,
        "updated_on": updated_on,
        "title": f"PR {id_}",
        "author": {"uuid": author_uuid, "display_name": author_name},
        "destination": {"branch": {"name": dest_branch}},
    }


class TestMatchPrsInRepo:
    def test_filters_by_tracked_uuid(self):
        client = MagicMock()
        client.supports_author_query.return_value = False
        client.paginate.return_value = iter([
            _pr_json(1, "MERGED", "{a}", "Alice", "2026-01-01T00:00:00Z"),
            _pr_json(2, "MERGED", "{other}", "Stranger", "2026-01-01T00:00:00Z"),
        ])
        uuid_to_name = {"{a}": "Alice"}
        matched = _match_prs_in_repo(
            client, "ws", "repo", ["{a}"], uuid_to_name, set(), None, None, [],
        )
        assert [m[1] for m in matched] == [1]

    def test_declined_state_mapped_to_closed(self):
        client = MagicMock()
        client.supports_author_query.return_value = False
        client.paginate.return_value = iter([
            _pr_json(1, "DECLINED", "{a}", "Alice", "2026-01-01T00:00:00Z"),
        ])
        matched = _match_prs_in_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(), None, None, [],
        )
        assert matched[0][4] == "closed"

    def test_unknown_state_skipped(self):
        client = MagicMock()
        client.supports_author_query.return_value = False
        client.paginate.return_value = iter([
            _pr_json(1, "OPEN", "{a}", "Alice", "2026-01-01T00:00:00Z"),
        ])
        matched = _match_prs_in_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(), None, None, [],
        )
        assert matched == []

    def test_dest_branch_filter_keeps_only_matching(self):
        client = MagicMock()
        client.supports_author_query.return_value = False
        client.paginate.return_value = iter([
            _pr_json(1, "MERGED", "{a}", "Alice", "2026-01-01T00:00:00Z", dest_branch="main"),
            _pr_json(2, "MERGED", "{a}", "Alice", "2026-01-01T00:00:00Z", dest_branch="feature/x"),
            _pr_json(3, "MERGED", "{a}", "Alice", "2026-01-01T00:00:00Z", dest_branch="release/2026.1"),
        ])
        matched = _match_prs_in_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(), None, None,
            ["main", "release/*"],
        )
        assert [m[1] for m in matched] == [1, 3]

    def test_no_dest_branch_filter_matches_everything(self):
        client = MagicMock()
        client.supports_author_query.return_value = False
        client.paginate.return_value = iter([
            _pr_json(1, "MERGED", "{a}", "Alice", "2026-01-01T00:00:00Z", dest_branch="main"),
            _pr_json(2, "MERGED", "{a}", "Alice", "2026-01-01T00:00:00Z", dest_branch="feature/x"),
        ])
        matched = _match_prs_in_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(), None, None, [],
        )
        assert [m[1] for m in matched] == [1, 2]

    def test_since_until_window_filters_out_of_range_prs(self):
        client = MagicMock()
        client.supports_author_query.return_value = False
        client.paginate.return_value = iter([
            _pr_json(1, "MERGED", "{a}", "Alice", "2026-06-01T00:00:00Z"),
            _pr_json(2, "MERGED", "{a}", "Alice", "2025-01-01T00:00:00Z"),
        ])
        since = datetime(2026, 1, 1, tzinfo=timezone.utc)
        matched = _match_prs_in_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(), since, None, [],
        )
        assert [m[1] for m in matched] == [1]

    def test_raw_uuid_ident_without_display_name_keeps_placeholder(self):
        # author object missing display_name entirely -> stays in
        # raw_uuid_idents so the outer best-effort lookup still runs later.
        client = MagicMock()
        client.supports_author_query.return_value = False
        pr = _pr_json(1, "MERGED", "{a}", "Alice", "2026-01-01T00:00:00Z")
        del pr["author"]["display_name"]
        client.paginate.return_value = iter([pr])
        uuid_to_name = {"{a}": "{a}"}
        raw_uuid_idents = {"{a}"}
        _match_prs_in_repo(
            client, "ws", "repo", ["{a}"], uuid_to_name, raw_uuid_idents, None, None, [],
        )
        assert uuid_to_name["{a}"] == "{a}"
        assert "{a}" in raw_uuid_idents

    def test_until_cutoff_excludes_pr_but_continues_scanning(self):
        # A PR newer than `until` is out of window but not older than
        # `since`, so it's skipped with `continue` (not the early `break`
        # reserved for the since-cutoff case) and scanning carries on.
        client = MagicMock()
        client.supports_author_query.return_value = False
        client.paginate.return_value = iter([
            _pr_json(1, "MERGED", "{a}", "Alice", "2026-09-01T00:00:00Z"),
            _pr_json(2, "MERGED", "{a}", "Alice", "2026-01-01T00:00:00Z"),
        ])
        until = datetime(2026, 6, 1, tzinfo=timezone.utc)
        matched = _match_prs_in_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(), None, until, [],
        )
        assert [m[1] for m in matched] == [2]

    def test_since_cutoff_breaks_pagination_early(self):
        client = MagicMock()
        client.supports_author_query.return_value = False
        client.paginate.return_value = iter([
            _pr_json(1, "MERGED", "{a}", "Alice", "2025-01-01T00:00:00Z"),
            _pr_json(2, "MERGED", "{a}", "Alice", "2020-01-01T00:00:00Z"),
        ])
        since = datetime(2026, 1, 1, tzinfo=timezone.utc)
        matched = _match_prs_in_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(), since, None, [],
        )
        assert matched == []

    def test_raw_uuid_ident_gets_real_display_name_on_first_sighting(self):
        client = MagicMock()
        client.supports_author_query.return_value = False
        client.paginate.return_value = iter([
            _pr_json(1, "MERGED", "{a}", "Alice Real Name", "2026-01-01T00:00:00Z"),
        ])
        uuid_to_name = {"{a}": "{a}"}
        raw_uuid_idents = {"{a}"}
        _match_prs_in_repo(
            client, "ws", "repo", ["{a}"], uuid_to_name, raw_uuid_idents, None, None, [],
        )
        assert uuid_to_name["{a}"] == "Alice Real Name"
        assert "{a}" not in raw_uuid_idents

    def test_server_side_author_query_used_when_supported(self):
        client = MagicMock()
        client.supports_author_query.return_value = True
        client.paginate.return_value = iter([])
        _match_prs_in_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(), None, None, [],
        )
        _, kwargs_or_args = client.paginate.call_args, None
        params = client.paginate.call_args[0][1]
        assert "q" in params


class TestScanRepoIntegration:
    @responses.activate
    def test_scan_repo_fetches_diffstats_and_populates_results(self):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests",
            json={
                "values": [
                    {
                        "id": 1, "state": "MERGED", "updated_on": "2026-01-01T00:00:00Z",
                        "title": "Add feature",
                        "author": {"uuid": "{a}", "display_name": "Alice"},
                        "destination": {"branch": {"name": "main"}},
                    }
                ]
            },
            status=200,
        )
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests/1/diffstat",
            json={
                "values": [
                    {"status": "added", "lines_added": 20, "lines_removed": 0, "new": {"path": "a.py"}},
                ]
            },
            status=200,
        )

        uuid_to_name = {"{a}": "Alice"}
        raw_uuid_idents = set()
        results = new_results()
        pr_rows = new_pr_rows()
        cache = {}

        scan_repo(
            client, "ws", "repo", ["{a}"], uuid_to_name, raw_uuid_idents,
            None, None, [], [], [], {}, {}, cache, results, pr_rows,
            file_details=False, line_stats=False,
        )

        assert results["{a}"]["repo"]["merged"]["prs"] == 1
        assert results["{a}"]["repo"]["merged"]["added"] == 20
        assert pr_rows["{a}"]["repo"][0]["title"] == "Add feature"
        assert cache["ws/repo/1"]["v"] == 2

    @responses.activate
    def test_scan_repo_uses_cache_on_second_call(self):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests",
            json={
                "values": [
                    {
                        "id": 1, "state": "MERGED", "updated_on": "2026-01-01T00:00:00Z",
                        "title": "Add feature",
                        "author": {"uuid": "{a}", "display_name": "Alice"},
                        "destination": {"branch": {"name": "main"}},
                    }
                ]
            },
            status=200,
        )
        # Pre-populate the cache so no diffstat HTTP call is registered/needed.
        cache = {"ws/repo/1": {"v": 2, "files": [
            {"path": "a.py", "status": "added", "lines_added": 20, "lines_removed": 0}
        ]}}
        results = new_results()
        pr_rows = new_pr_rows()

        scan_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(),
            None, None, [], [], [], {}, {}, cache, results, pr_rows,
            file_details=False, line_stats=False,
        )

        assert results["{a}"]["repo"]["merged"]["added"] == 20

    @responses.activate
    def test_scan_repo_with_file_details_true_includes_files(self):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests",
            json={
                "values": [
                    {
                        "id": 1, "state": "MERGED", "updated_on": "2026-01-01T00:00:00Z",
                        "title": "Add feature",
                        "author": {"uuid": "{a}", "display_name": "Alice"},
                        "destination": {"branch": {"name": "main"}},
                    }
                ]
            },
            status=200,
        )
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests/1/diffstat",
            json={"values": [{"status": "added", "lines_added": 20, "lines_removed": 0, "new": {"path": "a.py"}}]},
            status=200,
        )
        results = new_results()
        pr_rows = new_pr_rows()
        scan_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(),
            None, None, [], [], [], {}, {}, {}, results, pr_rows,
            file_details=True, line_stats=False,
        )
        assert pr_rows["{a}"]["repo"][0]["files"] == [
            {"path": "a.py", "status": "added", "lines_added": 20, "lines_removed": 0}
        ]

    @responses.activate
    def test_scan_repo_with_line_stats_true_fetches_diff(self):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests",
            json={
                "values": [
                    {
                        "id": 1, "state": "MERGED", "updated_on": "2026-01-01T00:00:00Z",
                        "title": "Add feature",
                        "author": {"uuid": "{a}", "display_name": "Alice"},
                        "destination": {"branch": {"name": "main"}},
                    }
                ]
            },
            status=200,
        )
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests/1/diffstat",
            json={"values": [{"status": "added", "lines_added": 2, "lines_removed": 0, "new": {"path": "a.py"}}]},
            status=200,
        )
        diff_text = (
            "diff --git a/a.py b/a.py\n"
            "--- /dev/null\n"
            "+++ b/a.py\n"
            "@@ -0,0 +1,2 @@\n"
            "+# a comment\n"
            "+x = 1\n"
        )
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests/1/diff",
            body=diff_text,
            status=200,
        )
        results = new_results()
        pr_rows = new_pr_rows()
        cache = {}
        scan_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(),
            None, None, [], [], [], None, None, cache, results, pr_rows,
            file_details=False, line_stats=True,
        )
        assert results["{a}"]["repo"]["merged"]["comment_added"] == 1
        assert results["{a}"]["repo"]["merged"]["source_added"] == 1
        assert pr_rows["{a}"]["repo"][0]["line_stats"]["comment_added"] == 1
        assert cache["ws/repo/1"]["line_stats"][0]["comment_added"] == 1

    @responses.activate
    def test_scan_repo_with_line_stats_true_uses_cache_no_diff_fetch(self):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests",
            json={
                "values": [
                    {
                        "id": 1, "state": "MERGED", "updated_on": "2026-01-01T00:00:00Z",
                        "title": "Add feature",
                        "author": {"uuid": "{a}", "display_name": "Alice"},
                        "destination": {"branch": {"name": "main"}},
                    }
                ]
            },
            status=200,
        )
        cache = {
            "ws/repo/1": {
                "v": 2,
                "files": [{"path": "a.py", "status": "added", "lines_added": 2, "lines_removed": 0}],
                "line_stats": [
                    {"path": "a.py", "comment_added": 1, "comment_removed": 0,
                     "source_added": 1, "source_removed": 0, "blank_added": 0, "blank_removed": 0}
                ],
            }
        }
        results = new_results()
        pr_rows = new_pr_rows()
        # No diff endpoint registered at all: if the code tried to fetch it
        # despite the cache hit, `responses` would raise ConnectionError.
        scan_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(),
            None, None, [], [], [], None, None, cache, results, pr_rows,
            file_details=False, line_stats=True,
        )
        assert results["{a}"]["repo"]["merged"]["comment_added"] == 1
        assert pr_rows["{a}"]["repo"][0]["line_stats"]["comment_added"] == 1

    @responses.activate
    def test_scan_repo_no_matching_prs_leaves_results_empty(self):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests",
            json={"values": []},
            status=200,
        )
        results = new_results()
        pr_rows = new_pr_rows()
        scan_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(),
            None, None, [], [], [], {}, {}, {}, results, pr_rows,
            file_details=False, line_stats=False,
        )
        assert results["{a}"]["repo"]["merged"]["prs"] == 0


class TestMatchOpenPrsInRepo:
    def test_filters_by_tracked_uuid(self):
        client = MagicMock()
        client.supports_author_query.return_value = False
        client.paginate.return_value = iter([
            _pr_json(1, "OPEN", "{a}", "Alice", "2026-01-01T00:00:00Z"),
            _pr_json(2, "OPEN", "{other}", "Stranger", "2026-01-01T00:00:00Z"),
        ])
        uuid_to_name = {"{a}": "Alice"}
        matched = _match_open_prs_in_repo(
            client, "ws", "repo", ["{a}"], uuid_to_name, set(), None, None, [],
        )
        assert [m[1] for m in matched] == [1]

    def test_non_open_state_skipped(self):
        client = MagicMock()
        client.supports_author_query.return_value = False
        client.paginate.return_value = iter([
            _pr_json(1, "MERGED", "{a}", "Alice", "2026-01-01T00:00:00Z"),
        ])
        matched = _match_open_prs_in_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(), None, None, [],
        )
        assert matched == []

    def test_dest_branch_filter_keeps_only_matching(self):
        client = MagicMock()
        client.supports_author_query.return_value = False
        client.paginate.return_value = iter([
            _pr_json(1, "OPEN", "{a}", "Alice", "2026-01-01T00:00:00Z", dest_branch="main"),
            _pr_json(2, "OPEN", "{a}", "Alice", "2026-01-01T00:00:00Z", dest_branch="feature/x"),
        ])
        matched = _match_open_prs_in_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(), None, None, ["main"],
        )
        assert [m[1] for m in matched] == [1]

    def test_since_until_window_filters_out_of_range_prs(self):
        client = MagicMock()
        client.supports_author_query.return_value = False
        client.paginate.return_value = iter([
            _pr_json(1, "OPEN", "{a}", "Alice", "2026-06-01T00:00:00Z"),
            _pr_json(2, "OPEN", "{a}", "Alice", "2025-01-01T00:00:00Z"),
        ])
        since = datetime(2026, 1, 1, tzinfo=timezone.utc)
        matched = _match_open_prs_in_repo(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(), since, None, [],
        )
        assert [m[1] for m in matched] == [1]


class TestScanRepoOpenIntegration:
    @responses.activate
    def test_scan_repo_open_fetches_diffstats_and_populates_results(self):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests",
            json={
                "values": [
                    {
                        "id": 1, "state": "OPEN", "updated_on": "2026-01-01T00:00:00Z",
                        "title": "WIP: do the thing",
                        "author": {"uuid": "{a}", "display_name": "Alice"},
                        "destination": {"branch": {"name": "main"}},
                    }
                ]
            },
            status=200,
        )
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests/1/diffstat",
            json={
                "values": [
                    {"status": "added", "lines_added": 20, "lines_removed": 0, "new": {"path": "a.py"}},
                ]
            },
            status=200,
        )

        uuid_to_name = {"{a}": "Alice"}
        raw_uuid_idents = set()
        open_results = new_open_results()
        open_pr_rows = new_open_pr_rows()
        cache = {}

        scan_repo_open(
            client, "ws", "repo", ["{a}"], uuid_to_name, raw_uuid_idents,
            None, None, [], [], [], {}, {}, cache, open_results, open_pr_rows,
            file_details=False, line_stats=False,
        )

        assert open_results["{a}"]["repo"]["prs"] == 1
        assert open_results["{a}"]["repo"]["added"] == 20
        assert open_pr_rows["{a}"]["repo"][0]["title"] == "WIP: do the thing"
        assert open_pr_rows["{a}"]["repo"][0]["state"] == "open"
        assert cache["ws/repo/1"]["v"] == 2

    @responses.activate
    def test_scan_repo_open_uses_cache_on_second_call(self):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests",
            json={
                "values": [
                    {
                        "id": 1, "state": "OPEN", "updated_on": "2026-01-01T00:00:00Z",
                        "title": "WIP: do the thing",
                        "author": {"uuid": "{a}", "display_name": "Alice"},
                        "destination": {"branch": {"name": "main"}},
                    }
                ]
            },
            status=200,
        )
        cache = {"ws/repo/1": {"v": 2, "files": [
            {"path": "a.py", "status": "added", "lines_added": 20, "lines_removed": 0}
        ]}}
        open_results = new_open_results()
        open_pr_rows = new_open_pr_rows()

        scan_repo_open(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(),
            None, None, [], [], [], {}, {}, cache, open_results, open_pr_rows,
            file_details=False, line_stats=False,
        )

        assert open_results["{a}"]["repo"]["added"] == 20

    @responses.activate
    def test_scan_repo_open_with_file_details_true_includes_files(self):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests",
            json={
                "values": [
                    {
                        "id": 1, "state": "OPEN", "updated_on": "2026-01-01T00:00:00Z",
                        "title": "WIP: do the thing",
                        "author": {"uuid": "{a}", "display_name": "Alice"},
                        "destination": {"branch": {"name": "main"}},
                    }
                ]
            },
            status=200,
        )
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests/1/diffstat",
            json={"values": [{"status": "added", "lines_added": 20, "lines_removed": 0, "new": {"path": "a.py"}}]},
            status=200,
        )
        open_results = new_open_results()
        open_pr_rows = new_open_pr_rows()
        scan_repo_open(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(),
            None, None, [], [], [], {}, {}, {}, open_results, open_pr_rows,
            file_details=True, line_stats=False,
        )
        assert open_pr_rows["{a}"]["repo"][0]["files"] == [
            {"path": "a.py", "status": "added", "lines_added": 20, "lines_removed": 0}
        ]

    @responses.activate
    def test_scan_repo_open_no_matching_prs_leaves_results_empty(self):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests",
            json={"values": []},
            status=200,
        )
        open_results = new_open_results()
        open_pr_rows = new_open_pr_rows()
        scan_repo_open(
            client, "ws", "repo", ["{a}"], {"{a}": "Alice"}, set(),
            None, None, [], [], [], {}, {}, {}, open_results, open_pr_rows,
            file_details=False, line_stats=False,
        )
        assert open_results["{a}"]["repo"]["prs"] == 0
