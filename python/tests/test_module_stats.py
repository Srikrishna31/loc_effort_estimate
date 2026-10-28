from bb_loc_report.filters import build_module_matchers
from bb_loc_report.module_stats import build_module_rows


def _file(path, added, removed):
    return {"path": path, "status": "modified", "lines_added": added, "lines_removed": removed}


def _pr(id_, state, files):
    return {
        "id": id_,
        "title": "x",
        "merged_on": "2026-01-01T00:00:00Z",
        "state": state,
        "url": "https://example.com",
        "added": sum(f["lines_added"] for f in files),
        "removed": sum(f["lines_removed"] for f in files),
        "net": 0,
        "added_new": 0, "removed_new": 0,
        "added_modified": 0, "removed_modified": 0,
        "added_test": 0, "removed_test": 0,
        "added_production": 0, "removed_production": 0,
        "files": files,
        "line_stats": None,
    }


class TestBuildModuleRows:
    def test_empty_matchers_yields_no_rows(self):
        assert build_module_rows({}, []) == []

    def test_aggregates_merged_and_closed_across_users_and_repos(self):
        rules = [{"name": "Comms", "patterns": ["src/comms/**"]}]
        matchers = build_module_matchers(rules)

        pr_rows = {
            "alice": {
                "eve": [
                    _pr(1, "merged", [_file("src/comms/handler.c", 10, 2)]),
                    _pr(2, "closed", [_file("src/comms/other.c", 99, 99)]),
                ]
            },
            "bob": {
                "eve2": [_pr(3, "merged", [_file("src/comms/radio.c", 5, 1)])]
            },
        }

        rows = build_module_rows(pr_rows, matchers)
        assert len(rows) == 1
        r = rows[0]
        assert r["row_type"] == "module"
        assert r["module"] == "Comms"
        assert r["module_delivered_prs"] == 2, "merged-only subset"
        assert r["module_delivered_file_count"] == 2
        assert r["module_delivered_lines_added"] == 15
        assert r["module_delivered_lines_removed"] == 3
        assert r["module_closed_prs"] == 1, "closed PR #2 must now be counted"
        assert r["module_closed_file_count"] == 1
        assert r["module_closed_lines_added"] == 99
        assert r["module_closed_lines_removed"] == 99
        assert r["module_prs"] == 3, "merged + closed combined"
        assert r["module_file_count"] == 3
        assert r["lines_added"] == 114
        assert r["lines_removed"] == 102
        assert r["lines_net"] == 12
        assert r["lines_total_change"] == 216

    def test_module_with_both_merged_and_closed_pr_splits_delivered_closed_total(self):
        rules = [{"name": "Comms", "patterns": ["src/comms/**"]}]
        matchers = build_module_matchers(rules)

        pr_rows = {
            "alice": {
                "eve": [
                    _pr(1, "merged", [_file("src/comms/handler.c", 10, 2)]),
                    _pr(2, "closed", [_file("src/comms/other.c", 7, 1)]),
                ]
            },
        }

        rows = build_module_rows(pr_rows, matchers)
        assert len(rows) == 1
        r = rows[0]
        assert r["module_delivered_prs"] == 1
        assert r["module_delivered_lines_added"] == 10
        assert r["module_delivered_lines_removed"] == 2
        assert r["module_delivered_lines_net"] == 8
        assert r["module_delivered_lines_total_change"] == 12
        assert r["module_closed_prs"] == 1
        assert r["module_closed_lines_added"] == 7
        assert r["module_closed_lines_removed"] == 1
        assert r["module_closed_lines_net"] == 6
        assert r["module_closed_lines_total_change"] == 8
        assert r["module_prs"] == 2
        assert r["lines_added"] == 17
        assert r["lines_removed"] == 3
        assert r["lines_net"] == 14
        assert r["lines_total_change"] == 20

    def test_unmatched_files_fall_into_other_bucket(self):
        rules = [{"name": "Comms", "patterns": ["src/comms/**"]}]
        matchers = build_module_matchers(rules)

        pr_rows = {"alice": {"eve": [_pr(1, "merged", [_file("src/misc/util.c", 7, 0)])]}}

        rows = build_module_rows(pr_rows, matchers)
        assert len(rows) == 1
        assert rows[0]["module"] == "(other)"
        assert rows[0]["lines_added"] == 7

    def test_other_bucket_always_sorts_last_even_when_encountered_first(self):
        rules = [
            {"name": "Comms", "patterns": ["src/comms/**"]},
            {"name": "Diagnostics", "patterns": ["src/diag/**"]},
        ]
        matchers = build_module_matchers(rules)

        pr_rows = {
            "alice": {
                "eve": [
                    # "(other)" file touched first, before either
                    # configured module, to prove ordering doesn't just
                    # fall out of first-seen order.
                    _pr(1, "merged", [_file("src/misc/util.c", 1, 0)]),
                    _pr(2, "merged", [_file("src/diag/report.c", 1, 0)]),
                    _pr(3, "merged", [_file("src/comms/handler.c", 1, 0)]),
                ]
            }
        }

        rows = build_module_rows(pr_rows, matchers)
        names = [r["module"] for r in rows]
        assert names == ["Diagnostics", "Comms", "(other)"]

    def test_same_pr_touching_two_files_in_one_module_counts_the_pr_once(self):
        rules = [{"name": "Comms", "patterns": ["src/comms/**"]}]
        matchers = build_module_matchers(rules)

        pr_rows = {
            "alice": {
                "eve": [
                    _pr(1, "merged", [_file("src/comms/a.c", 1, 0), _file("src/comms/b.c", 2, 0)])
                ]
            }
        }

        rows = build_module_rows(pr_rows, matchers)
        assert rows[0]["module_prs"] == 1
        assert rows[0]["module_file_count"] == 2
