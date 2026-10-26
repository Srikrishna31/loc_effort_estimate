import responses

from bb_loc_report.bitbucket import API_ROOT, BitbucketClient
from bb_loc_report.fetch import (
    extract_diffstat_file,
    fetch_diffstat_entries,
    fetch_line_stats,
    pr_url,
    summarize_diffstat,
)


class TestPrUrl:
    def test_builds_web_url(self):
        assert pr_url("aevainc", "eve", 101) == "https://bitbucket.org/aevainc/eve/pull-requests/101"


class TestExtractDiffstatFile:
    def test_normalizes_modified_entry(self):
        entry = {
            "status": "modified",
            "lines_added": 5,
            "lines_removed": 2,
            "old": {"path": "a.py"},
            "new": {"path": "a.py"},
        }
        result = extract_diffstat_file(entry)
        assert result == {"path": "a.py", "status": "modified", "lines_added": 5, "lines_removed": 2}

    def test_added_file_uses_new_path_only(self):
        entry = {"status": "added", "lines_added": 10, "lines_removed": 0, "new": {"path": "b.py"}}
        result = extract_diffstat_file(entry)
        assert result["path"] == "b.py"

    def test_removed_file_uses_old_path(self):
        entry = {"status": "removed", "lines_added": 0, "lines_removed": 8, "old": {"path": "c.py"}}
        result = extract_diffstat_file(entry)
        assert result["path"] == "c.py"

    def test_binary_file_null_counts_become_zero(self):
        entry = {"status": "modified", "lines_added": None, "lines_removed": None, "new": {"path": "img.png"}}
        result = extract_diffstat_file(entry)
        assert result["lines_added"] == 0
        assert result["lines_removed"] == 0

    def test_missing_status_defaults_to_modified(self):
        entry = {"lines_added": 1, "lines_removed": 1, "new": {"path": "a.py"}}
        assert extract_diffstat_file(entry)["status"] == "modified"

    def test_no_old_or_new_path_is_empty_string(self):
        entry = {"status": "modified", "lines_added": 0, "lines_removed": 0}
        assert extract_diffstat_file(entry)["path"] == ""


class TestFetchDiffstatEntries:
    @responses.activate
    def test_fetches_and_normalizes_all_entries(self):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests/1/diffstat",
            json={
                "values": [
                    {"status": "added", "lines_added": 5, "lines_removed": 0, "new": {"path": "a.py"}},
                ]
            },
            status=200,
        )
        result = fetch_diffstat_entries(client, "ws", "repo", 1)
        assert result == [{"path": "a.py", "status": "added", "lines_added": 5, "lines_removed": 0}]


class TestSummarizeDiffstat:
    def _files(self):
        return [
            {"path": "src/new.py", "status": "added", "lines_added": 50, "lines_removed": 0},
            {"path": "src/existing.py", "status": "modified", "lines_added": 10, "lines_removed": 4},
            {"path": "src/existing_test.py", "status": "modified", "lines_added": 5, "lines_removed": 1},
            {"path": "BUILD", "status": "modified", "lines_added": 100, "lines_removed": 100},
        ]

    def test_excludes_matching_patterns(self):
        summary = summarize_diffstat(self._files(), ["BUILD"], [])
        assert len(summary["files"]) == 3
        assert summary["added"] == 65
        assert summary["removed"] == 5

    def test_new_vs_modified_split(self):
        summary = summarize_diffstat(self._files(), [], [])
        assert summary["added_new"] == 50
        assert summary["added_modified"] == 115  # 10 + 5 + 100
        assert summary["removed_new"] == 0
        assert summary["removed_modified"] == 105

    def test_test_vs_production_split(self):
        summary = summarize_diffstat(self._files(), ["BUILD"], ["*_test.*"])
        assert summary["added_test"] == 5
        assert summary["added_production"] == 60
        assert summary["removed_test"] == 1
        assert summary["removed_production"] == 4

    def test_empty_files_list(self):
        summary = summarize_diffstat([], [], [])
        assert summary["added"] == 0
        assert summary["removed"] == 0
        assert summary["files"] == []

    def test_no_test_patterns_everything_is_production(self):
        summary = summarize_diffstat(self._files(), [], [])
        assert summary["added_test"] == 0
        assert summary["added_production"] == summary["added"]


class TestFetchLineStats:
    @responses.activate
    def test_fetches_and_parses_diff(self):
        client = BitbucketClient("tok")
        diff_text = (
            "diff --git a/f.py b/f.py\n"
            "--- a/f.py\n"
            "+++ b/f.py\n"
            "@@ -1,1 +1,2 @@\n"
            "+# comment\n"
            "+x = 1\n"
        )
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/ws/repo/pullrequests/1/diff",
            body=diff_text,
            status=200,
        )
        result = fetch_line_stats(client, "ws", "repo", 1)
        assert result[0]["path"] == "f.py"
        assert result[0]["comment_added"] == 1
        assert result[0]["source_added"] == 1
