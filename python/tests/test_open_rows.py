from bb_loc_report.open_rows import build_open_rows
from bb_loc_report.stats import new_open_pr_rows, new_open_results


def _open_pr(id_, title, updated_on, added, removed):
    return {
        "id": id_,
        "title": title,
        "merged_on": updated_on,
        "state": "open",
        "url": f"https://bitbucket.org/ws/repo/pull-requests/{id_}",
        "added": added,
        "removed": removed,
        "net": added - removed,
        "added_new": added,
        "removed_new": 0,
        "added_modified": 0,
        "removed_modified": removed,
        "added_test": 0,
        "removed_test": 0,
        "added_production": added,
        "removed_production": removed,
        "files": [],
        "line_stats": None,
    }


def _build_scenario():
    open_results = new_open_results()
    open_pr_rows = new_open_pr_rows()

    uuid_to_name = {"uuid-1": "Alice", "uuid-2": "Bob"}

    pr = _open_pr(201, "WIP: do the thing", "2026-01-02T00:00:00Z", 20, 5)
    open_pr_rows["uuid-1"]["eve"].append(pr)

    bucket = open_results["uuid-1"]["eve"]
    bucket["prs"] = 1
    bucket["added"] = 20
    bucket["removed"] = 5
    bucket["added_new"] = 20
    bucket["added_production"] = 20
    bucket["removed_production"] = 5

    # Bob: resolved, but zero open PRs (should still show a TOTAL=0 row).
    open_results["uuid-2"]

    return uuid_to_name, open_results, open_pr_rows


class TestBuildOpenRows:
    def test_open_pr_rows_included(self):
        uuid_to_name, open_results, open_pr_rows = _build_scenario()
        rows = build_open_rows(uuid_to_name, open_results, open_pr_rows, file_details=False)
        open_pr_types = [r for r in rows if r["row_type"] == "open_pr"]
        assert len(open_pr_types) == 1
        assert open_pr_types[0]["pr_state"] == "open"
        assert open_pr_types[0]["title"] == "WIP: do the thing"

    def test_single_repo_user_gets_no_subtotal_row(self):
        uuid_to_name, open_results, open_pr_rows = _build_scenario()
        rows = build_open_rows(uuid_to_name, open_results, open_pr_rows, file_details=False)
        assert all(r["row_type"] != "open_subtotal" for r in rows)
        total = next(r for r in rows if r["row_type"] == "open_total" and r["user"] == "Alice")
        assert total["repo"] == "TOTAL"
        assert total["prs"] == 1
        assert total["lines_added"] == 20

    def test_zero_pr_user_still_gets_total_row(self):
        uuid_to_name, open_results, open_pr_rows = _build_scenario()
        rows = build_open_rows(uuid_to_name, open_results, open_pr_rows, file_details=False)
        bob_total = next(r for r in rows if r["row_type"] == "open_total" and r["user"] == "Bob")
        assert bob_total["prs"] == 0
        assert bob_total["lines_added"] == 0

    def test_grand_total_sums_every_user(self):
        uuid_to_name, open_results, open_pr_rows = _build_scenario()
        rows = build_open_rows(uuid_to_name, open_results, open_pr_rows, file_details=False)
        grand = rows[-1]
        assert grand["row_type"] == "open_grand_total"
        assert grand["user"] == "GRAND TOTAL"
        assert grand["prs"] == 1
        assert grand["lines_added"] == 20

    def test_file_details_adds_file_rows_after_pr(self):
        uuid_to_name, open_results, open_pr_rows = _build_scenario()
        open_pr_rows["uuid-1"]["eve"][0]["files"] = [
            {"path": "a.py", "status": "added", "lines_added": 20, "lines_removed": 0}
        ]
        rows = build_open_rows(uuid_to_name, open_results, open_pr_rows, file_details=True)
        pr_idx = next(i for i, r in enumerate(rows) if r["row_type"] == "open_pr")
        assert rows[pr_idx + 1]["row_type"] == "open_file"
        assert rows[pr_idx + 1]["file_path"] == "a.py"

    def test_no_file_details_omits_file_rows(self):
        uuid_to_name, open_results, open_pr_rows = _build_scenario()
        open_pr_rows["uuid-1"]["eve"][0]["files"] = [
            {"path": "a.py", "status": "added", "lines_added": 20, "lines_removed": 0}
        ]
        rows = build_open_rows(uuid_to_name, open_results, open_pr_rows, file_details=False)
        assert all(r["row_type"] != "open_file" for r in rows)

    def test_multiple_repos_both_get_subtotals_and_sum_into_total(self):
        open_results = new_open_results()
        open_pr_rows = new_open_pr_rows()
        uuid_to_name = {"uuid-1": "Alice"}
        open_pr_rows["uuid-1"]["repo-a"].append(_open_pr(1, "x", "2026-01-01T00:00:00Z", 10, 0))
        open_pr_rows["uuid-1"]["repo-b"].append(_open_pr(2, "y", "2026-01-01T00:00:00Z", 20, 0))
        open_results["uuid-1"]["repo-a"]["prs"] = 1
        open_results["uuid-1"]["repo-a"]["added"] = 10
        open_results["uuid-1"]["repo-b"]["prs"] = 1
        open_results["uuid-1"]["repo-b"]["added"] = 20
        rows = build_open_rows(uuid_to_name, open_results, open_pr_rows, file_details=False)
        subtotals = [r for r in rows if r["row_type"] == "open_subtotal"]
        assert {s["repo"] for s in subtotals} == {"repo-a", "repo-b"}
        total = next(r for r in rows if r["row_type"] == "open_total")
        assert total["prs"] == 2
        assert total["lines_added"] == 30

    def test_no_merged_closed_split_on_rows(self):
        uuid_to_name, open_results, open_pr_rows = _build_scenario()
        rows = build_open_rows(uuid_to_name, open_results, open_pr_rows, file_details=False)
        for r in rows:
            assert r["delivered_prs"] is None
            assert r["closed_prs"] is None
