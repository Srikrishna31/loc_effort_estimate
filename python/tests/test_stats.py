from bb_loc_report.row_builders import accumulate, new_bucket
from bb_loc_report.stats import new_open_pr_rows, new_open_results, new_pr_rows, new_repo_stats, new_results


class TestNewBucket:
    def test_all_fields_start_at_zero(self):
        bucket = new_bucket()
        assert all(v == 0 for v in bucket.values())

    def test_expected_keys_present(self):
        bucket = new_bucket()
        for key in (
            "prs", "added", "removed", "added_new", "removed_new",
            "added_modified", "removed_modified", "added_test", "removed_test",
            "added_production", "removed_production",
            "comment_added", "comment_removed",
            "source_added", "source_removed",
            "blank_added", "blank_removed",
        ):
            assert key in bucket


class TestAccumulate:
    def test_folds_bucket_into_accumulator(self):
        acc = new_bucket()
        bucket = new_bucket()
        bucket["prs"] = 1
        bucket["added"] = 10
        bucket["removed"] = 2
        result = accumulate(acc, bucket)
        assert result["prs"] == 1
        assert result["added"] == 10
        assert result["removed"] == 2

    def test_accumulates_across_multiple_calls(self):
        acc = new_bucket()
        b1 = new_bucket()
        b1["prs"] = 1
        b2 = new_bucket()
        b2["prs"] = 2
        accumulate(acc, b1)
        accumulate(acc, b2)
        assert acc["prs"] == 3

    def test_returns_same_object_mutated(self):
        acc = new_bucket()
        result = accumulate(acc, new_bucket())
        assert result is acc


class TestNewRepoStats:
    def test_has_merged_and_closed_buckets(self):
        stats = new_repo_stats()
        assert set(stats.keys()) == {"merged", "closed"}
        assert stats["merged"]["prs"] == 0
        assert stats["closed"]["prs"] == 0

    def test_merged_and_closed_are_independent_objects(self):
        stats = new_repo_stats()
        stats["merged"]["prs"] = 5
        assert stats["closed"]["prs"] == 0


class TestNewResults:
    def test_auto_vivifies_uuid_and_repo(self):
        results = new_results()
        bucket = results["uuid-1"]["repo-a"]
        assert bucket["merged"]["prs"] == 0
        assert bucket["closed"]["prs"] == 0

    def test_different_repos_get_independent_stats(self):
        results = new_results()
        results["uuid-1"]["repo-a"]["merged"]["prs"] = 1
        assert results["uuid-1"]["repo-b"]["merged"]["prs"] == 0


class TestNewPrRows:
    def test_auto_vivifies_to_empty_list(self):
        pr_rows = new_pr_rows()
        assert pr_rows["uuid-1"]["repo-a"] == []

    def test_can_append(self):
        pr_rows = new_pr_rows()
        pr_rows["uuid-1"]["repo-a"].append({"id": 1})
        assert pr_rows["uuid-1"]["repo-a"] == [{"id": 1}]


class TestNewOpenResults:
    def test_auto_vivifies_to_a_single_bucket(self):
        results = new_open_results()
        bucket = results["uuid-1"]["repo-a"]
        assert bucket["prs"] == 0

    def test_different_repos_get_independent_buckets(self):
        results = new_open_results()
        results["uuid-1"]["repo-a"]["prs"] = 1
        assert results["uuid-1"]["repo-b"]["prs"] == 0


class TestNewOpenPrRows:
    def test_auto_vivifies_to_empty_list(self):
        open_pr_rows = new_open_pr_rows()
        assert open_pr_rows["uuid-1"]["repo-a"] == []

    def test_can_append(self):
        open_pr_rows = new_open_pr_rows()
        open_pr_rows["uuid-1"]["repo-a"].append({"id": 1})
        assert open_pr_rows["uuid-1"]["repo-a"] == [{"id": 1}]
