from bb_loc_report.emit.shared import (
    compute_serial_numbers,
    delivered_summary_display_values,
    delivered_summary_headers,
    delivered_summary_rows,
    has_file_rows,
    has_open_file_rows,
    main_row_values,
    main_table_headers,
    module_cell,
    module_row_style_class,
    module_summary_headers,
    module_summary_rows,
    row_style_class,
)
from bb_loc_report.row_builders import module_row_no_activity

from .emit_fixtures import base_row, sample_open_rows, sample_rows


def _module_row(
    module, delivered_prs, delivered_files, delivered_added, delivered_removed,
    closed_prs=0, closed_files=0, closed_added=0, closed_removed=0,
):
    row = base_row("module", "")
    row["module"] = module
    row["module_delivered_prs"] = delivered_prs
    row["module_delivered_file_count"] = delivered_files
    row["module_delivered_lines_added"] = delivered_added
    row["module_delivered_lines_removed"] = delivered_removed
    row["module_delivered_lines_net"] = delivered_added - delivered_removed
    row["module_delivered_lines_total_change"] = delivered_added + delivered_removed
    row["module_closed_prs"] = closed_prs
    row["module_closed_file_count"] = closed_files
    row["module_closed_lines_added"] = closed_added
    row["module_closed_lines_removed"] = closed_removed
    row["module_closed_lines_net"] = closed_added - closed_removed
    row["module_closed_lines_total_change"] = closed_added + closed_removed
    row["module_prs"] = delivered_prs + closed_prs
    row["module_file_count"] = delivered_files + closed_files
    total_added = delivered_added + closed_added
    total_removed = delivered_removed + closed_removed
    row["lines_added"] = total_added
    row["lines_removed"] = total_removed
    row["lines_net"] = total_added - total_removed
    row["lines_total_change"] = total_added + total_removed
    return row


class TestHasFileRows:
    def test_true_when_file_rows_present(self):
        assert has_file_rows(sample_rows()) is True

    def test_false_when_no_file_rows(self):
        rows = [r for r in sample_rows() if r["row_type"] != "file"]
        assert has_file_rows(rows) is False


class TestHasOpenFileRows:
    def test_true_when_open_file_rows_present(self):
        assert has_open_file_rows(sample_open_rows()) is True

    def test_false_when_no_open_file_rows(self):
        rows = [r for r in sample_open_rows() if r["row_type"] != "open_file"]
        assert has_open_file_rows(rows) is False

    def test_false_for_plain_sample_rows(self):
        assert has_open_file_rows(sample_rows()) is False


class TestComputeSerialNumbers:
    def test_restarts_per_user_and_counts_pr_rows_only(self):
        rows = sample_rows()
        # rows: [pr(Krishna), file, file, subtotal, total(Krishna),
        #        total(Bhargav), grand_total(GRAND TOTAL)]
        serials = compute_serial_numbers(rows)
        assert serials == [1, None, None, None, None, None, None]

    def test_second_pr_for_same_user_increments(self):
        rows = sample_rows()
        extra_pr = dict(rows[0])
        rows.insert(1, extra_pr)
        serials = compute_serial_numbers(rows)
        assert serials[0] == 1
        assert serials[1] == 2

    def test_new_user_restarts_at_one(self):
        rows = sample_rows()
        serials = compute_serial_numbers(rows)
        # Bhargav's total row (index 5) has no PRs in the fixture, so
        # nothing to assert a serial on there; confirm a PR row added for
        # Bhargav would restart at 1 regardless of Krishna's count.
        bhargav_pr = dict(rows[0])
        bhargav_pr["user"] = "Bhargav Nammi"
        rows.append(bhargav_pr)
        serials = compute_serial_numbers(rows)
        assert serials[-1] == 1

    def test_open_pr_rows_also_counted(self):
        rows = sample_rows() + sample_open_rows()
        serials = compute_serial_numbers(rows)
        # Krishna's open_pr row (index 7: pr, file, file, subtotal, total,
        # total(Bhargav), grand_total, open_pr) restarts her counter at 1
        # again, since the user changed to Bhargav and back... actually
        # Krishna's open_pr row immediately follows GRAND TOTAL's row
        # (user="GRAND TOTAL"), so it's a brand-new user and restarts at 1.
        open_pr_idx = next(i for i, r in enumerate(rows) if r["row_type"] == "open_pr")
        assert serials[open_pr_idx] == 1


class TestMainTableHeaders:
    def test_returns_25_columns(self):
        headers = main_table_headers()
        assert len(headers) == 25
        assert headers[0] == "S.No"
        assert headers[1] == "User"
        assert headers[2] == "Title / File"
        assert headers[3] == "File Status"
        assert headers[-1] == "Repo"
        assert "PRs" not in headers
        assert "PR #" not in headers
        assert "PR Link" not in headers

    def test_omits_file_status_when_requested(self):
        headers = main_table_headers(include_file_status=False)
        assert len(headers) == 24
        assert "File Status" not in headers
        assert headers[2] == "Title / File"
        assert headers[3] == "Merged On"
        assert headers[-1] == "Repo"


class TestMainRowValues:
    def test_pr_row_values(self):
        rows = sample_rows()
        pr = rows[0]
        cells, pr_url = main_row_values(pr, serial=1)
        assert cells[0] == "1"
        assert cells[1] == "Krishna Addepalli"
        assert cells[2] == "Fix sensor fusion race condition"
        assert cells[4] == "2026-09-10"  # merged date truncated to 10 chars
        assert cells[-1] == "eve"
        assert pr_url == "https://bitbucket.org/aevainc/eve/pull-requests/101"

    def test_serial_none_renders_as_empty_string(self):
        rows = sample_rows()
        cells, _ = main_row_values(rows[3], serial=None)  # subtotal row
        assert cells[0] == ""

    def test_file_row_uses_file_path_as_title_column(self):
        rows = sample_rows()
        file_row = rows[1]
        cells, pr_url = main_row_values(file_row)
        assert cells[2] == "src/new_file.py"
        assert cells[3] == "added"
        assert pr_url is None

    def test_none_values_render_as_empty_string(self):
        rows = sample_rows()
        total_row = rows[5]  # Bhargav's zero-PR total row
        cells, _ = main_row_values(total_row)
        # lines_added_new is 0 (not None) for Bhargav -> "0", not ""
        assert cells[10] == "0"

    def test_subtotal_row_has_no_pr_url(self):
        rows = sample_rows()
        subtotal = rows[3]
        _, pr_url = main_row_values(subtotal)
        assert pr_url is None

    def test_omits_file_status_cell_when_requested(self):
        rows = sample_rows()
        pr = rows[0]
        cells, _ = main_row_values(pr, include_file_status=False)
        assert len(cells) == 24
        assert cells[2] == "Fix sensor fusion race condition"
        assert cells[3] == "2026-09-10"  # merged date, not file status
        assert cells[-1] == "eve"

    def test_open_pr_row_values(self):
        open_pr = sample_open_rows()[0]
        cells, pr_url = main_row_values(open_pr, serial=1)
        assert cells[1] == "Krishna Addepalli"
        assert cells[2] == "WIP: refactor telemetry pipeline"
        assert cells[4] == "2026-10-01"
        assert pr_url == "https://bitbucket.org/aevainc/eve/pull-requests/202"

    def test_open_file_row_uses_file_path_as_title_column(self):
        open_file = sample_open_rows()[1]
        cells, pr_url = main_row_values(open_file)
        assert cells[2] == "src/telemetry.py"
        assert cells[3] == "modified"
        assert pr_url is None


class TestRowStyleClass:
    def test_subtotal(self):
        assert row_style_class("subtotal") == "subtotal"

    def test_total(self):
        assert row_style_class("total") == "total"

    def test_grand_total(self):
        assert row_style_class("grand_total") == "grand-total"

    def test_file(self):
        assert row_style_class("file") == "file-row"

    def test_plain_pr_row_has_no_class(self):
        assert row_style_class("pr") is None

    def test_open_subtotal(self):
        assert row_style_class("open_subtotal") == "subtotal"

    def test_open_total(self):
        assert row_style_class("open_total") == "total"

    def test_open_grand_total(self):
        assert row_style_class("open_grand_total") == "grand-total"

    def test_open_file(self):
        assert row_style_class("open_file") == "file-row"

    def test_plain_open_pr_row_has_no_class(self):
        assert row_style_class("open_pr") is None


class TestDeliveredSummaryHeaders:
    def test_returns_10_columns(self):
        headers = delivered_summary_headers()
        assert len(headers) == 10
        assert headers[0] == "User"
        assert headers[1] == "Delivered PRs"
        assert headers[2] == "Production Lines Added"
        assert headers[3] == "Test Lines Added"
        assert headers[8] == "Avg Delivered Lines/PR"
        assert "New Lines Added" not in headers
        assert "Modified Lines Added" not in headers


class TestDeliveredSummaryRows:
    def test_one_row_per_user_plus_grand_total(self):
        rows = sample_rows()
        summary = delivered_summary_rows(rows)
        # Krishna + Bhargav + GRAND TOTAL
        assert len(summary) == 3
        assert summary[-1][0] == "GRAND TOTAL"

    def test_avg_delivered_lines_per_pr_computed(self):
        rows = sample_rows()
        summary = delivered_summary_rows(rows)
        krishna = next(r for r in summary if r[0] == "Krishna Addepalli")
        # delivered_lines_added=150, delivered_prs=2 -> avg 75.0
        assert krishna[6] == 75.0

    def test_zero_delivered_prs_avg_is_zero_not_error(self):
        rows = sample_rows()
        summary = delivered_summary_rows(rows)
        bhargav = next(r for r in summary if r[0] == "Bhargav Nammi")
        assert bhargav[6] == 0.0

    def test_grand_total_sums_all_users(self):
        rows = sample_rows()
        summary = delivered_summary_rows(rows)
        grand = summary[-1]
        assert grand[1] == 2  # delivered_prs: 2 + 0
        assert grand[2] == 150  # delivered_lines_added

    def test_grand_total_avg_computed_from_grand_sums_not_summed_averages(self):
        rows = sample_rows()
        summary = delivered_summary_rows(rows)
        grand = summary[-1]
        # grand delivered_lines_added=150, grand delivered_prs=2 -> 75.0,
        # NOT the sum of each user's own average.
        assert grand[6] == 75.0

    def test_trailing_field_is_headline_total_effort_change_not_delivered_only(self):
        rows = sample_rows()
        summary = delivered_summary_rows(rows)
        krishna = next(r for r in summary if r[0] == "Krishna Addepalli")
        # sample_rows()'s Krishna "total" row headline (merged + closed
        # combined) lines_total_change is 202, distinct from the
        # merged-only delivered_lines_total_change (195, index 5).
        assert krishna[5] == 195
        assert krishna[12] == 202
        grand = summary[-1]
        assert grand[12] == 202


class TestDeliveredSummaryDisplayValues:
    def test_projects_onto_10_visible_columns_in_header_order(self):
        rows = sample_rows()
        krishna = next(r for r in delivered_summary_rows(rows) if r[0] == "Krishna Addepalli")
        (
            user, prs, production_added, test_added, added, removed, net, total_change,
            avg_per_pr, closed,
        ) = delivered_summary_display_values(krishna)
        assert user == "Krishna Addepalli"
        assert prs == 2
        assert production_added == 120
        assert test_added == 30
        assert added == 150
        assert avg_per_pr == 75.0
        assert closed == 1
        # New/Modified Lines Added/total-effort change are dropped from
        # the display tuple entirely -- confirm the remaining values
        # don't silently include them (10 fields, not 13).
        assert len((user, prs, production_added, test_added, added, removed, net, total_change, avg_per_pr, closed)) == 10


class TestModuleSummaryHeaders:
    def test_returns_ten_columns(self):
        headers = module_summary_headers()
        assert headers == [
            "Module", "Delivered PRs", "Delivered Files",
            "Delivered Lines Added", "Delivered Lines Removed", "Delivered Lines Net",
            "Closed PRs", "Closed Lines Added", "Closed Lines Removed", "Closed Lines Net",
        ]
        assert not any("Worked On" in h for h in headers)


class TestModuleSummaryRows:
    def test_empty_without_module_rows(self):
        assert module_summary_rows(sample_rows()) == []

    def test_projects_module_rows_in_order(self):
        rows = sample_rows() + [
            _module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2),
            _module_row("(other)", 1, 1, 7, 0),
        ]
        result = module_summary_rows(rows)
        assert result == [
            {
                "module": "Comms", "no_activity": False,
                "delivered_prs": 2, "delivered_files": 3, "delivered_added": 40,
                "delivered_removed": 5, "delivered_net": 35,
                "closed_prs": 1, "closed_added": 7, "closed_removed": 2, "closed_net": 5,
            },
            {
                "module": "(other)", "no_activity": False,
                "delivered_prs": 1, "delivered_files": 1, "delivered_added": 7,
                "delivered_removed": 0, "delivered_net": 7,
                "closed_prs": 0, "closed_added": 0, "closed_removed": 0, "closed_net": 0,
            },
            {
                "module": "GRAND TOTAL", "no_activity": False,
                "delivered_prs": 3, "delivered_files": 4, "delivered_added": 47,
                "delivered_removed": 5, "delivered_net": 42,
                "closed_prs": 1, "closed_added": 7, "closed_removed": 2, "closed_net": 5,
            },
        ]

    def test_no_activity_row_excluded_from_grand_total(self):
        rows = sample_rows() + [
            _module_row("Comms", 2, 3, 40, 5, 1, 1, 7, 2),
            module_row_no_activity("Util"),
        ]
        result = module_summary_rows(rows)
        assert result[1]["module"] == "Util"
        assert result[1]["no_activity"] is True
        assert result[1]["delivered_prs"] is None
        grand = result[-1]
        assert grand["module"] == "GRAND TOTAL"
        assert grand["no_activity"] is False
        # The no-activity row contributes nothing (None, not 0) to the
        # grand total -- it should equal Comms' totals alone.
        assert grand["delivered_prs"] == 2
        assert grand["delivered_added"] == 40


class TestModuleCell:
    def test_renders_value_when_present(self):
        assert module_cell(5) == "5"
        assert module_cell(0) == "0"

    def test_renders_na_when_none(self):
        assert module_cell(None) == "N/A"


class TestModuleRowStyleClass:
    def test_no_activity_row_is_red_class(self):
        entry = {"module": "Util", "no_activity": True}
        assert module_row_style_class(entry) == "module-no-activity"

    def test_grand_total_row_is_grand_total_class(self):
        entry = {"module": "GRAND TOTAL", "no_activity": False}
        assert module_row_style_class(entry) == "grand-total"

    def test_plain_module_row_has_no_class(self):
        entry = {"module": "Comms", "no_activity": False}
        assert module_row_style_class(entry) is None
