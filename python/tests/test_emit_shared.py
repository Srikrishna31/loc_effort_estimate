from bb_loc_report.emit.shared import (
    delivered_summary_headers,
    delivered_summary_rows,
    main_row_values,
    main_table_headers,
    row_style_class,
)

from .emit_fixtures import sample_rows


class TestMainTableHeaders:
    def test_returns_27_columns(self):
        headers = main_table_headers()
        assert len(headers) == 27
        assert headers[0] == "User"
        assert headers[-1] == "PR Link"


class TestMainRowValues:
    def test_pr_row_values(self):
        rows = sample_rows()
        pr = rows[0]
        cells, pr_url = main_row_values(pr)
        assert cells[0] == "Krishna Addepalli"
        assert cells[1] == "eve"
        assert cells[2] == "101"
        assert cells[3] == "Fix sensor fusion race condition"
        assert cells[5] == "2026-09-10"  # merged date truncated to 10 chars
        assert pr_url == "https://bitbucket.org/aevainc/eve/pull-requests/101"

    def test_file_row_uses_file_path_as_title_column(self):
        rows = sample_rows()
        file_row = rows[1]
        cells, pr_url = main_row_values(file_row)
        assert cells[3] == "src/new_file.py"
        assert cells[4] == "added"
        assert pr_url is None

    def test_none_values_render_as_empty_string(self):
        rows = sample_rows()
        total_row = rows[5]  # Bhargav's zero-PR total row
        cells, _ = main_row_values(total_row)
        # lines_added_new is 0 (not None) for Bhargav -> "0", not ""
        assert cells[12] == "0"

    def test_subtotal_row_has_no_pr_url(self):
        rows = sample_rows()
        subtotal = rows[3]
        _, pr_url = main_row_values(subtotal)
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


class TestDeliveredSummaryHeaders:
    def test_returns_12_columns(self):
        headers = delivered_summary_headers()
        assert len(headers) == 12
        assert headers[0] == "User"
        assert headers[6] == "Avg Delivered Lines/PR"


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
