from bb_loc_report.emit.legend import (
    delivered_legend,
    delivered_legend_columns,
    module_legend,
    module_legend_columns,
    report_legend,
    report_legend_columns,
)


class TestLegendColumnSets:
    def test_each_set_returns_label_description_pairs(self):
        for columns in (
            report_legend_columns(),
            delivered_legend_columns(),
            module_legend_columns(),
        ):
            assert len(columns) > 0
            for label, desc in columns:
                assert isinstance(label, str) and label
                assert isinstance(desc, str) and desc

    def test_report_columns_cover_report_only(self):
        labels = [label for label, _ in report_legend_columns()]
        assert "Row types" in labels
        assert "PR Link" in labels
        assert "Avg Delivered Lines/PR" not in labels
        assert "N/A row (no activity)" not in labels

    def test_delivered_columns_cover_delivered_only(self):
        labels = [label for label, _ in delivered_legend_columns()]
        assert "Avg Delivered Lines/PR" in labels
        assert "Closed PRs" in labels
        assert "Row types" not in labels
        assert "PR Link" not in labels

    def test_module_columns_cover_module_only(self):
        labels = [label for label, _ in module_legend_columns()]
        assert "N/A row (no activity)" in labels
        assert "Row types" not in labels
        assert "PR Link" not in labels


class TestLegendLineBuilders:
    def test_report_legend_starts_with_plain_header(self):
        lines = report_legend()
        assert lines[0] == "Legend:"
        assert len(lines) == len(report_legend_columns()) + 1
        assert any(line.startswith("  User:") for line in lines)

    def test_delivered_legend_has_disambiguating_header(self):
        lines = delivered_legend()
        assert lines[0] == "Legend (Delivered/Closed Summary):"
        assert len(lines) == len(delivered_legend_columns()) + 1

    def test_module_legend_has_disambiguating_header(self):
        lines = module_legend()
        assert lines[0] == "Legend (Module Summary):"
        assert len(lines) == len(module_legend_columns()) + 1
