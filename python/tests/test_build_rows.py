from bb_loc_report.build_rows import build_rows
from bb_loc_report.row_builders import accumulate
from bb_loc_report.stats import new_pr_rows, new_results


def _pr(id_, title, merged_on, state, added, removed):
    return {
        "id": id_,
        "title": title,
        "merged_on": merged_on,
        "state": state,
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
    results = new_results()
    pr_rows = new_pr_rows()

    uuid_to_name = {"uuid-1": "Alice", "uuid-2": "Bob"}

    # Alice: one merged, one closed PR in repo "eve".
    merged_pr = _pr(1, "Add feature", "2026-01-02T00:00:00Z", "merged", 100, 10)
    closed_pr = _pr(2, "Declined attempt", "2026-01-01T00:00:00Z", "closed", 5, 1)
    pr_rows["uuid-1"]["eve"].append(merged_pr)
    pr_rows["uuid-1"]["eve"].append(closed_pr)

    merged_bucket = results["uuid-1"]["eve"]["merged"]
    merged_bucket["prs"] = 1
    merged_bucket["added"] = 100
    merged_bucket["removed"] = 10
    merged_bucket["added_new"] = 100
    merged_bucket["added_production"] = 100
    merged_bucket["removed_production"] = 10

    closed_bucket = results["uuid-1"]["eve"]["closed"]
    closed_bucket["prs"] = 1
    closed_bucket["added"] = 5
    closed_bucket["removed"] = 1

    # Bob: resolved, but zero matching PRs (should still show a TOTAL=0 row).
    results["uuid-2"]  # touch to auto-vivify, but leave empty

    return uuid_to_name, results, pr_rows


class TestBuildRows:
    def test_pr_rows_are_included_merged_before_closed(self):
        uuid_to_name, results, pr_rows = _build_scenario()
        rows = build_rows(uuid_to_name, results, pr_rows, file_details=False, line_stats=False)
        pr_row_types = [r for r in rows if r["row_type"] == "pr"]
        assert len(pr_row_types) == 2
        assert pr_row_types[0]["pr_state"] == "merged"
        assert pr_row_types[1]["pr_state"] == "closed"

    def test_single_repo_user_gets_no_subtotal_row(self):
        # With only one repo, "subtotal" and "TOTAL across repos" would
        # carry identical numbers, so the subtotal row is skipped entirely
        # to avoid showing what looks like a duplicated total row.
        uuid_to_name, results, pr_rows = _build_scenario()
        rows = build_rows(uuid_to_name, results, pr_rows, file_details=False, line_stats=False)
        assert all(r["row_type"] != "subtotal" for r in rows)
        total = next(r for r in rows if r["row_type"] == "total" and r["user"] == "Alice")
        assert total["repo"] == "TOTAL"
        assert total["prs"] == 2  # merged + closed
        assert total["lines_added"] == 105

    def test_total_row_present_per_user(self):
        uuid_to_name, results, pr_rows = _build_scenario()
        rows = build_rows(uuid_to_name, results, pr_rows, file_details=False, line_stats=False)
        totals = [r for r in rows if r["row_type"] == "total" and r["user"] == "Alice"]
        assert len(totals) == 1
        assert totals[0]["repo"] == "TOTAL"
        assert totals[0]["prs"] == 2

    def test_zero_pr_user_still_gets_total_row(self):
        uuid_to_name, results, pr_rows = _build_scenario()
        rows = build_rows(uuid_to_name, results, pr_rows, file_details=False, line_stats=False)
        bob_total = next(r for r in rows if r["row_type"] == "total" and r["user"] == "Bob")
        assert bob_total["prs"] == 0
        assert bob_total["lines_added"] == 0

    def test_grand_total_sums_every_user(self):
        uuid_to_name, results, pr_rows = _build_scenario()
        rows = build_rows(uuid_to_name, results, pr_rows, file_details=False, line_stats=False)
        grand = rows[-1]
        assert grand["row_type"] == "grand_total"
        assert grand["user"] == "GRAND TOTAL"
        assert grand["prs"] == 2
        assert grand["lines_added"] == 105
        assert grand["closed_prs"] == 1
        assert grand["closed_lines_added"] == 5

    def test_grand_total_sums_test_and_production_columns(self):
        # Regression test: the grand total must sum each user's
        # test/production split, not leave it at 0.
        results = new_results()
        pr_rows = new_pr_rows()
        uuid_to_name = {"uuid-1": "Alice", "uuid-2": "Bob"}

        alice_pr = _pr(1, "x", "2026-01-01T00:00:00Z", "merged", 100, 10)
        pr_rows["uuid-1"]["eve"].append(alice_pr)
        alice_bucket = results["uuid-1"]["eve"]["merged"]
        alice_bucket["prs"] = 1
        alice_bucket["added"] = 100
        alice_bucket["removed"] = 10
        alice_bucket["added_test"] = 30
        alice_bucket["removed_test"] = 3
        alice_bucket["added_production"] = 70
        alice_bucket["removed_production"] = 7

        bob_pr = _pr(2, "y", "2026-01-01T00:00:00Z", "merged", 50, 5)
        pr_rows["uuid-2"]["eve"].append(bob_pr)
        bob_bucket = results["uuid-2"]["eve"]["merged"]
        bob_bucket["prs"] = 1
        bob_bucket["added"] = 50
        bob_bucket["removed"] = 5
        bob_bucket["added_test"] = 20
        bob_bucket["removed_test"] = 2
        bob_bucket["added_production"] = 30
        bob_bucket["removed_production"] = 3

        rows = build_rows(uuid_to_name, results, pr_rows, file_details=False, line_stats=False)
        grand = rows[-1]
        assert grand["row_type"] == "grand_total"
        assert grand["lines_added_test"] == 50  # 30 (Alice) + 20 (Bob)
        assert grand["lines_removed_test"] == 5  # 3 (Alice) + 2 (Bob)
        assert grand["lines_added_production"] == 100  # 70 (Alice) + 30 (Bob)
        assert grand["lines_removed_production"] == 10  # 7 (Alice) + 3 (Bob)
        # Cross-check: test + production must equal the plain added/removed
        # total on every row, including GRAND TOTAL.
        assert grand["lines_added_test"] + grand["lines_added_production"] == grand["lines_added"]
        assert grand["lines_removed_test"] + grand["lines_removed_production"] == grand["lines_removed"]

    def test_file_details_adds_file_rows_after_pr(self):
        uuid_to_name, results, pr_rows = _build_scenario()
        pr_rows["uuid-1"]["eve"][0]["files"] = [
            {"path": "a.py", "status": "added", "lines_added": 100, "lines_removed": 0}
        ]
        rows = build_rows(uuid_to_name, results, pr_rows, file_details=True, line_stats=False)
        # First row is the PR, second should be its file row.
        pr_idx = next(i for i, r in enumerate(rows) if r["row_type"] == "pr")
        assert rows[pr_idx + 1]["row_type"] == "file"
        assert rows[pr_idx + 1]["file_path"] == "a.py"

    def test_no_file_details_omits_file_rows(self):
        uuid_to_name, results, pr_rows = _build_scenario()
        pr_rows["uuid-1"]["eve"][0]["files"] = [
            {"path": "a.py", "status": "added", "lines_added": 100, "lines_removed": 0}
        ]
        rows = build_rows(uuid_to_name, results, pr_rows, file_details=False, line_stats=False)
        assert all(r["row_type"] != "file" for r in rows)

    def test_line_stats_flag_populates_comment_fields_on_grand_total(self):
        uuid_to_name, results, pr_rows = _build_scenario()
        merged_bucket = results["uuid-1"]["eve"]["merged"]
        merged_bucket["comment_added"] = 3
        merged_bucket["source_added"] = 90
        merged_bucket["blank_added"] = 7
        rows = build_rows(uuid_to_name, results, pr_rows, file_details=False, line_stats=True)
        grand = rows[-1]
        assert grand["comment_lines_added"] == 3
        assert grand["source_lines_added"] == 90
        assert grand["blank_lines_added"] == 7

    def test_multiple_repos_both_get_subtotals_and_sum_into_total(self):
        results = new_results()
        pr_rows = new_pr_rows()
        uuid_to_name = {"uuid-1": "Alice"}
        pr_rows["uuid-1"]["repo-a"].append(_pr(1, "x", "2026-01-01T00:00:00Z", "merged", 10, 0))
        pr_rows["uuid-1"]["repo-b"].append(_pr(2, "y", "2026-01-01T00:00:00Z", "merged", 20, 0))
        results["uuid-1"]["repo-a"]["merged"]["prs"] = 1
        results["uuid-1"]["repo-a"]["merged"]["added"] = 10
        results["uuid-1"]["repo-b"]["merged"]["prs"] = 1
        results["uuid-1"]["repo-b"]["merged"]["added"] = 20
        rows = build_rows(uuid_to_name, results, pr_rows, file_details=False, line_stats=False)
        subtotals = [r for r in rows if r["row_type"] == "subtotal"]
        assert {s["repo"] for s in subtotals} == {"repo-a", "repo-b"}
        total = next(r for r in rows if r["row_type"] == "total")
        assert total["prs"] == 2
        assert total["lines_added"] == 30
