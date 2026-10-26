from bb_loc_report.emit.legend import legend_columns, legend_lines


class TestLegendColumns:
    def test_returns_label_description_pairs(self):
        columns = legend_columns()
        assert len(columns) > 0
        for label, desc in columns:
            assert isinstance(label, str) and label
            assert isinstance(desc, str) and desc

    def test_includes_key_columns(self):
        labels = [label for label, _ in legend_columns()]
        assert "User" in labels
        assert "PR Link" in labels
        assert "Avg Delivered Lines/PR" in labels


class TestLegendLines:
    def test_starts_with_legend_header(self):
        lines = legend_lines()
        assert lines[0] == "Legend:"

    def test_one_line_per_column_plus_header(self):
        lines = legend_lines()
        assert len(lines) == len(legend_columns()) + 1

    def test_lines_are_label_colon_description(self):
        lines = legend_lines()
        assert any(line.startswith("User:") for line in lines)
