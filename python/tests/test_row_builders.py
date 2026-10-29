from bb_loc_report.row_builders import (
    accumulate,
    file_row,
    module_row,
    new_bucket,
    open_file_row,
    open_pr_row,
    open_summary_row,
    pr_row,
    summary_row,
)


def _sample_pr(line_stats=None):
    return {
        "id": 101,
        "title": "Fix sensor fusion race condition",
        "merged_on": "2026-09-10T12:00:00Z",
        "state": "merged",
        "url": "https://bitbucket.org/aevainc/eve/pull-requests/101",
        "added": 60,
        "removed": 4,
        "net": 56,
        "added_new": 50,
        "removed_new": 0,
        "added_modified": 10,
        "removed_modified": 4,
        "added_test": 15,
        "removed_test": 1,
        "added_production": 45,
        "removed_production": 3,
        "files": [{"path": "src/new_file.py", "status": "added", "lines_added": 50, "lines_removed": 0}],
        "line_stats": line_stats,
    }


class TestPrRow:
    def test_basic_fields(self):
        row = pr_row("Krishna Addepalli", "eve", _sample_pr())
        assert row["row_type"] == "pr"
        assert row["user"] == "Krishna Addepalli"
        assert row["repo"] == "eve"
        assert row["pr_id"] == 101
        assert row["title"] == "Fix sensor fusion race condition"
        assert row["pr_state"] == "merged"
        assert row["lines_added"] == 60
        assert row["lines_removed"] == 4
        assert row["lines_net"] == 56
        assert row["lines_total_change"] == 64

    def test_new_modified_test_production_split(self):
        row = pr_row("U", "eve", _sample_pr())
        assert row["lines_added_new"] == 50
        assert row["lines_added_modified"] == 10
        assert row["lines_added_test"] == 15
        assert row["lines_added_production"] == 45

    def test_no_line_stats_yields_none_fields(self):
        row = pr_row("U", "eve", _sample_pr(line_stats=None))
        assert row["comment_lines_added"] is None
        assert row["source_lines_added"] is None
        assert row["blank_lines_added"] is None

    def test_line_stats_populates_fields(self):
        ls = {
            "comment_added": 8, "comment_removed": 1,
            "source_added": 45, "source_removed": 3,
            "blank_added": 7, "blank_removed": 0,
        }
        row = pr_row("U", "eve", _sample_pr(line_stats=ls))
        assert row["comment_lines_added"] == 8
        assert row["source_lines_removed"] == 3
        assert row["blank_lines_added"] == 7

    def test_delivered_and_closed_fields_blank_on_pr_row(self):
        row = pr_row("U", "eve", _sample_pr())
        assert row["delivered_prs"] is None
        assert row["closed_prs"] is None
        assert row["file_path"] is None


class TestFileRow:
    def test_basic_fields(self):
        f = {"path": "src/new_file.py", "status": "added", "lines_added": 50, "lines_removed": 0}
        row = file_row("U", "eve", 101, "merged", f)
        assert row["row_type"] == "file"
        assert row["pr_id"] == 101
        assert row["file_path"] == "src/new_file.py"
        assert row["file_status"] == "added"
        assert row["lines_added"] == 50
        assert row["lines_removed"] == 0
        assert row["lines_net"] == 50
        assert row["lines_total_change"] == 50

    def test_net_can_be_negative(self):
        f = {"path": "x", "status": "modified", "lines_added": 2, "lines_removed": 10}
        row = file_row("U", "eve", 1, "merged", f)
        assert row["lines_net"] == -8

    def test_title_and_pr_fields_blank(self):
        f = {"path": "x", "status": "removed", "lines_added": 0, "lines_removed": 5}
        row = file_row("U", "eve", 1, "closed", f)
        assert row["title"] is None
        assert row["pr_url"] is None
        assert row["pr_state"] == "closed"


class TestSummaryRow:
    def _merged_bucket(self):
        b = new_bucket()
        b.update(
            prs=2, added=150, removed=45,
            added_new=50, removed_new=0,
            added_modified=100, removed_modified=45,
            added_test=30, removed_test=3,
            added_production=120, removed_production=42,
            comment_added=8, comment_removed=1,
            source_added=130, source_removed=40,
            blank_added=12, blank_removed=4,
        )
        return b

    def _closed_bucket(self):
        b = new_bucket()
        b.update(prs=1, added=5, removed=2)
        return b

    def test_headline_is_merged_plus_closed(self):
        row = summary_row("subtotal", "U", "eve", self._merged_bucket(), self._closed_bucket(), False)
        assert row["prs"] == 3
        assert row["lines_added"] == 155
        assert row["lines_removed"] == 47
        assert row["lines_net"] == 108
        assert row["lines_total_change"] == 202

    def test_delivered_is_merged_only(self):
        row = summary_row("subtotal", "U", "eve", self._merged_bucket(), self._closed_bucket(), False)
        assert row["delivered_prs"] == 2
        assert row["delivered_lines_added"] == 150
        assert row["delivered_lines_removed"] == 45
        assert row["delivered_lines_net"] == 105
        assert row["delivered_lines_total_change"] == 195

    def test_closed_is_closed_only(self):
        row = summary_row("subtotal", "U", "eve", self._merged_bucket(), self._closed_bucket(), False)
        assert row["closed_prs"] == 1
        assert row["closed_lines_added"] == 5
        assert row["closed_lines_removed"] == 2
        assert row["closed_lines_net"] == 3
        assert row["closed_lines_total_change"] == 7

    def test_line_stats_false_blanks_comment_source_blank(self):
        row = summary_row("subtotal", "U", "eve", self._merged_bucket(), self._closed_bucket(), False)
        assert row["comment_lines_added"] is None
        assert row["source_lines_added"] is None
        assert row["blank_lines_added"] is None

    def test_line_stats_true_populates_comment_source_blank(self):
        row = summary_row("subtotal", "U", "eve", self._merged_bucket(), self._closed_bucket(), True)
        assert row["comment_lines_added"] == 8
        assert row["source_lines_removed"] == 40
        assert row["blank_lines_added"] == 12

    def test_new_modified_test_production_always_merged_only(self):
        row = summary_row("total", "U", "TOTAL", self._merged_bucket(), self._closed_bucket(), False)
        assert row["lines_added_new"] == 50
        assert row["lines_added_modified"] == 100
        assert row["lines_added_test"] == 30
        assert row["lines_added_production"] == 120

    def test_row_type_and_identity_fields(self):
        row = summary_row("grand_total", "GRAND TOTAL", "TOTAL", new_bucket(), new_bucket(), False)
        assert row["row_type"] == "grand_total"
        assert row["user"] == "GRAND TOTAL"
        assert row["repo"] == "TOTAL"
        assert row["pr_id"] is None

    def test_zero_buckets_produce_zeroed_row(self):
        row = summary_row("total", "U", "TOTAL", new_bucket(), new_bucket(), False)
        assert row["prs"] == 0
        assert row["lines_added"] == 0
        assert row["delivered_prs"] == 0


class TestModuleRow:
    def test_basic_fields(self):
        row = module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2)
        assert row["row_type"] == "module"
        assert row["module"] == "Comms"
        assert row["module_prs"] == 3
        assert row["module_file_count"] == 4
        assert row["lines_added"] == 47
        assert row["lines_removed"] == 7
        assert row["lines_net"] == 40
        assert row["lines_total_change"] == 54

    def test_delivered_closed_split(self):
        row = module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2)
        assert row["module_delivered_prs"] == 2
        assert row["module_delivered_file_count"] == 3
        assert row["module_delivered_lines_added"] == 40
        assert row["module_delivered_lines_removed"] == 5
        assert row["module_delivered_lines_net"] == 35
        assert row["module_delivered_lines_total_change"] == 45
        assert row["module_closed_prs"] == 1
        assert row["module_closed_file_count"] == 1
        assert row["module_closed_lines_added"] == 7
        assert row["module_closed_lines_removed"] == 2
        assert row["module_closed_lines_net"] == 5
        assert row["module_closed_lines_total_change"] == 9

    def test_other_fields_blank(self):
        row = module_row("(other)", 0, 0, 0, 0, 0, 0, 0, 0)
        assert row["user"] == ""
        assert row["repo"] == ""
        assert row["pr_id"] is None
        assert row["delivered_prs"] is None
        assert row["closed_prs"] is None


class TestOpenPrRow:
    def test_same_fields_as_pr_row_but_open_row_type(self):
        row = open_pr_row("Krishna Addepalli", "eve", _sample_pr())
        assert row["row_type"] == "open_pr"
        assert row["user"] == "Krishna Addepalli"
        assert row["pr_id"] == 101
        assert row["lines_added"] == 60
        assert row["lines_added_new"] == 50


class TestOpenFileRow:
    def test_hardcodes_open_state(self):
        f = {"path": "src/wip.py", "status": "added", "lines_added": 5, "lines_removed": 0}
        row = open_file_row("U", "eve", 202, f)
        assert row["row_type"] == "open_file"
        assert row["pr_state"] == "open"
        assert row["file_path"] == "src/wip.py"
        assert row["lines_net"] == 5


class TestOpenSummaryRow:
    def _bucket(self):
        b = new_bucket()
        b.update(
            prs=1, added=30, removed=2,
            added_new=25, removed_new=0,
            added_modified=5, removed_modified=2,
            added_test=5, removed_test=0,
            added_production=25, removed_production=2,
        )
        return b

    def test_headline_matches_bucket(self):
        row = open_summary_row("open_subtotal", "U", "eve", self._bucket())
        assert row["row_type"] == "open_subtotal"
        assert row["prs"] == 1
        assert row["lines_added"] == 30
        assert row["lines_removed"] == 2
        assert row["lines_net"] == 28
        assert row["lines_total_change"] == 32

    def test_no_merged_closed_split(self):
        row = open_summary_row("open_total", "U", "TOTAL", self._bucket())
        assert row["delivered_prs"] is None
        assert row["closed_prs"] is None

    def test_new_modified_test_production_populated(self):
        row = open_summary_row("open_total", "U", "TOTAL", self._bucket())
        assert row["lines_added_new"] == 25
        assert row["lines_added_modified"] == 5
        assert row["lines_added_test"] == 5
        assert row["lines_added_production"] == 25

    def test_grand_total_row_type_and_identity(self):
        row = open_summary_row("open_grand_total", "GRAND TOTAL", "TOTAL", new_bucket())
        assert row["row_type"] == "open_grand_total"
        assert row["user"] == "GRAND TOTAL"
        assert row["repo"] == "TOTAL"
        assert row["prs"] == 0
        assert row["lines_added"] == 0
