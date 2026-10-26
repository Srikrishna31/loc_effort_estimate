from bb_loc_report.emit.charts_svg import (
    _format_scaled_value,
    _nice_axis_step,
    svg_bar_chart,
    svg_pie_chart,
)


class TestFormatScaledValue:
    def test_zero_decimals_uses_thousands_separator(self):
        assert _format_scaled_value(12345, 0) == "12,345"

    def test_nonzero_decimals_uses_fixed_point(self):
        assert _format_scaled_value(12.3456, 1) == "12.3"
        assert _format_scaled_value(5, 2) == "5.00"


class TestNiceAxisStep:
    def test_zero_or_negative_max_returns_one(self):
        assert _nice_axis_step(0.0, 5) == 1.0
        assert _nice_axis_step(-5.0, 5) == 1.0

    def test_picks_a_round_step(self):
        step = _nice_axis_step(47.0, 5)
        assert step in (1.0, 2.0, 5.0, 10.0, 20.0, 50.0)

    def test_larger_max_gives_larger_or_equal_step(self):
        small = _nice_axis_step(10.0, 5)
        large = _nice_axis_step(10000.0, 5)
        assert large >= small

    def test_normalized_between_one_and_two_picks_step_two(self):
        # raw_step = 15/5 = 3, magnitude = 1, normalized = 3 -> actually
        # picks 5; use max_val chosen so normalized lands in (1, 2].
        assert _nice_axis_step(6.0, 5) == 2.0

    def test_normalized_at_or_below_one_picks_step_one(self):
        assert _nice_axis_step(5.0, 5) == 1.0

    def test_normalized_between_two_and_five_picks_step_five(self):
        assert _nice_axis_step(200.0, 5) == 50.0

    def test_normalized_above_five_picks_step_ten(self):
        assert _nice_axis_step(450.0, 5) == 100.0


class TestSvgBarChart:
    def test_returns_valid_svg_wrapper(self):
        svg = svg_bar_chart("Title", ["A", "B"], [("Series1", [10.0, 20.0])])
        assert svg.startswith("<svg")
        assert svg.rstrip().endswith("</svg>")

    def test_title_escaped_and_present(self):
        svg = svg_bar_chart("A & B <Title>", ["X"], [("S", [1.0])])
        assert "A &amp; B &lt;Title&gt;" in svg

    def test_stacked_mode_renders(self):
        svg = svg_bar_chart(
            "T", ["A", "B"], [("S1", [1.0, 2.0]), ("S2", [3.0, 4.0])], stacked=True,
        )
        assert "<rect" in svg

    def test_empty_categories_does_not_crash(self):
        svg = svg_bar_chart("T", [], [("S", [])])
        assert svg.startswith("<svg")

    def test_all_zero_values_does_not_crash(self):
        svg = svg_bar_chart("T", ["A"], [("S", [0.0])])
        assert svg.startswith("<svg")

    def test_decimals_param_affects_labels(self):
        svg = svg_bar_chart("T", ["A"], [("S", [12.345])], decimals=1)
        assert "12.3" in svg


class TestSvgPieChart:
    def test_returns_valid_svg_wrapper(self):
        svg = svg_pie_chart("Title", ["A", "B"], [30.0, 70.0])
        assert svg.startswith("<svg")
        assert svg.rstrip().endswith("</svg>")

    def test_single_nonzero_slice_renders_as_circle(self):
        svg = svg_pie_chart("T", ["A", "B"], [100.0, 0.0])
        assert "<circle" in svg
        assert "100%" in svg

    def test_multi_slice_renders_paths(self):
        svg = svg_pie_chart("T", ["A", "B", "C"], [10.0, 20.0, 30.0])
        assert svg.count("<path") >= 2

    def test_all_zero_values_does_not_crash(self):
        svg = svg_pie_chart("T", ["A"], [0.0])
        assert svg.startswith("<svg")

    def test_title_escaped(self):
        svg = svg_pie_chart("A & B", ["X"], [1.0])
        assert "A &amp; B" in svg

    def test_tiny_slice_rounding_to_zero_percent_omits_label(self):
        # A slice so small its rounded percentage is 0% still gets its
        # wedge path, but no (illegible) label text for it.
        svg = svg_pie_chart("T", ["A", "B"], [1.0, 999.0])
        assert svg.count("<path") == 2
        assert "0% (1)" not in svg
