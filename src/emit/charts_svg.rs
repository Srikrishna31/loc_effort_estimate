//! Hand-rolled inline SVG bar/Pareto charts used by the HTML renderer (no
//! JS, no external resources, so the HTML report stays a single file),
//! mirroring the native XLSX charts in `xlsx_charts.rs` exactly (same
//! titles, same colors, same data).
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Formats a value for an axis tick or data label: thousands-separated
/// with no decimals when `decimals` is 0 (line counts, PR counts), or a
/// fixed number of decimal places otherwise (e.g. `Avg Delivered
/// Lines/PR`), matching the XLSX `ChartDataLabel`/axis `num_format`
/// strings ("#,##0" / "0.0") used for the same series in
/// `xlsx_charts.rs`.
fn format_scaled_value(v: f64, decimals: usize) -> String {
    if decimals == 0 {
        let n = v.round() as i64;
        let neg = n < 0;
        let digits = n.unsigned_abs().to_string();
        let mut grouped = String::new();
        for (i, c) in digits.chars().rev().enumerate() {
            if i > 0 && i % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(c);
        }
        let grouped: String = grouped.chars().rev().collect();
        if neg { format!("-{grouped}") } else { grouped }
    } else {
        format!("{v:.decimals$}")
    }
}

/// Picks a "nice" gridline step (1/2/5 x a power of ten) for at most
/// `max_ticks` gridlines spanning `[0, max_val]`, the same rounding
/// Excel's automatic axis scaling uses so the HTML y-axis reads like the
/// XLSX one.
fn nice_axis_step(max_val: f64, max_ticks: u32) -> f64 {
    if max_val <= 0.0 {
        return 1.0;
    }
    let raw_step = max_val / max_ticks as f64;
    let magnitude = 10f64.powf(raw_step.log10().floor());
    let normalized = raw_step / magnitude;
    let nice = if normalized <= 1.0 {
        1.0
    } else if normalized <= 2.0 {
        2.0
    } else if normalized <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * magnitude
}

/// Excel's default chart-theme accent colors (1 and 2 used for the two-
/// series bar charts, the full set cycled through for the pie slices),
/// kept in sync with what `rust_xlsxwriter`/`openpyxl` fall back to when
/// no explicit series color is set, so the HTML charts look like the
/// XLSX ones.
pub(super) const CHART_COLORS: [&str; 6] = [
    "#4472C4", "#ED7D31", "#A5A5A5", "#FFC000", "#5B9BD5", "#70AD47",
];

/// A clustered (grouped) or stacked SVG bar chart: one group of bars per
/// category, one color per series. Self-contained inline SVG (no JS, no
/// external resources) so the HTML report stays a single file.
///
/// `y_axis_label` and `decimals` set the value-axis scale unit (e.g.
/// "Lines of Code"/0 decimals, "Lines per PR"/1 decimal, "PR Count"/0
/// decimals) and tick/data-label formatting, matching the XLSX chart's
/// `y_axis().set_name(...)`/`set_num_format(...)` in `xlsx_charts.rs`
/// for the same series.
pub(super) fn svg_bar_chart(
    title: &str,
    categories: &[String],
    series: &[(&str, Vec<f64>)],
    stacked: bool,
    y_axis_label: &str,
    decimals: usize,
) -> String {
    let width = 640.0_f64;
    let margin_left = 70.0_f64;
    let margin_right = 20.0_f64;
    let margin_top = 40.0_f64;
    let base_margin_bottom = 90.0_f64;
    let plot_w = width - margin_left - margin_right;
    // The drawable bar area height is fixed regardless of label length; a
    // long category name only grows the bottom whitespace below it (see
    // margin_bottom below), never shrinks the chart itself.
    let plot_h = 380.0_f64 - margin_top - base_margin_bottom;

    // Category labels are rotated -30deg and anchored just below the axis
    // (see label_y below), so a long name's far end swings further *down*
    // from that anchor, not just sideways -- for long user names this used
    // to reach past a fixed-height legend row and overlap it. Size the
    // bottom margin to the longest label so that never happens, growing
    // the whole chart downward (rather than shrinking the plot area) when
    // needed; base_margin_bottom is kept as a floor so short labels render
    // exactly as before.
    let longest_label_chars = categories
        .iter()
        .map(|c| c.chars().count())
        .max()
        .unwrap_or(0);
    // ~6.5px/char average glyph advance at font-size 10
    let approx_label_px = longest_label_chars as f64 * 6.5;
    let rotated_label_drop = approx_label_px * 30f64.to_radians().sin();
    let margin_bottom =
        (base_margin_bottom).max(14.0 + rotated_label_drop + 6.0 + 10.0 + 20.0 + 8.0);
    let height = margin_top + plot_h + margin_bottom;

    let n = categories.len().max(1);
    let raw_max_val = if stacked {
        (0..n)
            .map(|i| {
                series
                    .iter()
                    .map(|(_, vals)| vals.get(i).copied().unwrap_or(0.0))
                    .sum::<f64>()
            })
            .fold(0.0_f64, f64::max)
    } else {
        series
            .iter()
            .flat_map(|(_, vals)| vals.iter().copied())
            .fold(0.0_f64, f64::max)
    };
    let raw_max_val = if raw_max_val <= 0.0 { 1.0 } else { raw_max_val };
    // Extend the axis to the next gridline above the tallest bar/stack, the
    // same "nice round number" scaling Excel applies automatically, so a
    // bar never touches the chart's top edge.
    let step = nice_axis_step(raw_max_val, 5);
    let axis_max = (raw_max_val / step).ceil() * step;
    let tick_count = (axis_max / step).round() as u32;

    let mut s = String::new();
    // `width="100%"` with no `height` attribute lets the browser derive the
    // rendered height from the viewBox's aspect ratio, so the chart scales
    // to whatever its flex container (`div.charts`, see html.rs) gives it
    // instead of staying a fixed 640px wide regardless of viewport/print
    // size. The internal coordinate system (and all the math below) is
    // untouched -- only the outer, CSS-visible size is now fluid.
    s.push_str(&format!(
        "<svg viewBox=\"0 0 {width} {height}\" width=\"100%\" xmlns=\"http://www.w3.org/2000/svg\" font-family=\"sans-serif\">\n"
    ));
    s.push_str(&format!(
        "<text x=\"{cx}\" y=\"20\" text-anchor=\"middle\" font-size=\"14\" font-weight=\"bold\">{title}</text>\n",
        cx = width / 2.0,
        title = html_escape(title)
    ));

    // Gridlines and y-axis tick labels, in the chosen scale unit. The
    // `chart-grid`/`chart-axis` classes (and every other `chart-*` class
    // in this file) exist purely so `html.rs`'s stylesheet can retheme
    // this inline SVG's stroke/fill colors on a dark-mode toggle without
    // touching the fallback presentation attribute alongside each one --
    // see that stylesheet's `div.charts svg ...` rules for what each
    // class maps to.
    for tick in 0..=tick_count {
        let val = tick as f64 * step;
        let y = margin_top + plot_h - (val / axis_max) * plot_h;
        s.push_str(&format!(
            "<line class=\"chart-grid\" x1=\"{margin_left}\" y1=\"{y:.1}\" x2=\"{x2}\" y2=\"{y:.1}\" stroke=\"#e0e0e0\"/>\n",
            x2 = margin_left + plot_w
        ));
        s.push_str(&format!(
            "<text x=\"{tx}\" y=\"{ty:.1}\" text-anchor=\"end\" font-size=\"10\">{label}</text>\n",
            tx = margin_left - 6.0,
            ty = y + 3.0,
            label = format_scaled_value(val, decimals)
        ));
    }
    s.push_str(&format!(
        "<line class=\"chart-axis\" x1=\"{x}\" y1=\"{top}\" x2=\"{x}\" y2=\"{bottom}\" stroke=\"#888\"/>\n",
        x = margin_left,
        top = margin_top,
        bottom = margin_top + plot_h
    ));
    s.push_str(&format!(
        "<line class=\"chart-axis\" x1=\"{x1}\" y1=\"{y}\" x2=\"{x2}\" y2=\"{y}\" stroke=\"#888\"/>\n",
        x1 = margin_left,
        x2 = margin_left + plot_w,
        y = margin_top + plot_h
    ));
    if !y_axis_label.is_empty() {
        s.push_str(&format!(
            "<text x=\"{tx:.1}\" y=\"{ty:.1}\" text-anchor=\"middle\" font-size=\"10\" transform=\"rotate(-90 {tx:.1},{ty:.1})\">{label}</text>\n",
            tx = 14.0,
            ty = margin_top + plot_h / 2.0,
            label = html_escape(y_axis_label)
        ));
    }

    let group_w = plot_w / n as f64;
    let series_count = series.len().max(1);
    for (i, cat) in categories.iter().enumerate() {
        let group_x = margin_left + i as f64 * group_w;
        if stacked {
            let bar_w = group_w * 0.6;
            let bar_x = group_x + (group_w - bar_w) / 2.0;
            let mut y_cursor = margin_top + plot_h;
            for (si, (_, vals)) in series.iter().enumerate() {
                let v = vals.get(i).copied().unwrap_or(0.0);
                let bar_h = (v / axis_max) * plot_h;
                let color = CHART_COLORS[si % CHART_COLORS.len()];
                let bar_top = y_cursor - bar_h;
                s.push_str(&format!(
                    "<rect x=\"{bar_x:.1}\" y=\"{bar_top:.1}\" width=\"{bar_w:.1}\" height=\"{bar_h:.1}\" fill=\"{color}\"/>\n"
                ));
                if v > 0.0 {
                    s.push_str(&format!(
                        "<text class=\"chart-bar-label\" x=\"{lx:.1}\" y=\"{ly:.1}\" text-anchor=\"middle\" font-size=\"9\" fill=\"#fff\">{label}</text>\n",
                        lx = bar_x + bar_w / 2.0,
                        ly = bar_top + bar_h / 2.0 + 3.0,
                        label = format_scaled_value(v, decimals)
                    ));
                }
                y_cursor -= bar_h;
            }
        } else {
            let bar_w = (group_w * 0.8) / series_count as f64;
            for (si, (_, vals)) in series.iter().enumerate() {
                let v = vals.get(i).copied().unwrap_or(0.0);
                let bar_h = (v / axis_max) * plot_h;
                let bar_x = group_x + group_w * 0.1 + si as f64 * bar_w;
                let color = CHART_COLORS[si % CHART_COLORS.len()];
                let bar_top = margin_top + plot_h - bar_h;
                s.push_str(&format!(
                    "<rect x=\"{bar_x:.1}\" y=\"{bar_top:.1}\" width=\"{w:.1}\" height=\"{bar_h:.1}\" fill=\"{color}\"/>\n",
                    w = bar_w.max(1.0)
                ));
                s.push_str(&format!(
                    "<text x=\"{lx:.1}\" y=\"{ly:.1}\" text-anchor=\"middle\" font-size=\"9\">{label}</text>\n",
                    lx = bar_x + bar_w.max(1.0) / 2.0,
                    ly = bar_top - 3.0,
                    label = format_scaled_value(v, decimals)
                ));
            }
        }
        let label_x = group_x + group_w / 2.0;
        let label_y = margin_top + plot_h + 14.0;
        s.push_str(&format!(
            "<text x=\"{label_x:.1}\" y=\"{label_y:.1}\" text-anchor=\"end\" font-size=\"10\" transform=\"rotate(-30 {label_x:.1},{label_y:.1})\">{cat}</text>\n",
            cat = html_escape(cat)
        ));
    }

    let legend_y = height - 25.0;
    let mut legend_x = margin_left;
    for (si, (name, _)) in series.iter().enumerate() {
        let color = CHART_COLORS[si % CHART_COLORS.len()];
        s.push_str(&format!(
            "<rect x=\"{legend_x:.1}\" y=\"{legend_y:.1}\" width=\"10\" height=\"10\" fill=\"{color}\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{tx:.1}\" y=\"{ty:.1}\" font-size=\"11\">{name}</text>\n",
            tx = legend_x + 14.0,
            ty = legend_y + 9.0,
            name = html_escape(name)
        ));
        legend_x += 20.0 + (name.len() as f64 * 6.0) + 20.0;
    }

    s.push_str("</svg>\n");
    s
}

/// Excel's typical cumulative-line color for a Pareto chart (a dark red),
/// deliberately distinct from `CHART_COLORS[0]` (used for the bars) so the
/// line reads clearly against them.
const PARETO_LINE_COLOR: &str = "#C00000";

/// A Pareto chart as an inline SVG: one bar per category against a
/// primary (left) value axis, plus a cumulative-percentage line against a
/// secondary (right) 0-100% axis, connecting each category's running
/// share of the total and closing out at exactly 100% on the last bar.
/// `categories`/`values`/`cumulative_fractions` must already be sorted
/// descending by value with cumulative shares computed -- see
/// `shared::pareto_sort_and_accumulate`, which both this and the XLSX
/// combo chart in `xlsx_charts.rs` are built from, so the two stay in
/// sync. Replaces the old one-slice-per-user pie chart: unlike a pie this
/// scales to any number of users (the chart just gets taller, not more
/// crowded) and the line additionally answers "how many people account
/// for N% of the total", which a pie can't show at all.
pub(super) fn svg_pareto_chart(
    title: &str,
    categories: &[String],
    values: &[f64],
    cumulative_fractions: &[f64],
    y_axis_label: &str,
    decimals: usize,
) -> String {
    let width = 640.0_f64;
    let margin_left = 70.0_f64;
    let margin_right = 55.0_f64;
    let margin_top = 40.0_f64;
    let base_margin_bottom = 90.0_f64;
    let plot_w = width - margin_left - margin_right;
    let plot_h = 380.0_f64 - margin_top - base_margin_bottom;

    // Same long-label accommodation as svg_bar_chart: grow the bottom
    // margin (not the plot area) to fit a rotated long category name.
    let longest_label_chars = categories
        .iter()
        .map(|c| c.chars().count())
        .max()
        .unwrap_or(0);
    let approx_label_px = longest_label_chars as f64 * 6.5;
    let rotated_label_drop = approx_label_px * 30f64.to_radians().sin();
    let margin_bottom = base_margin_bottom.max(14.0 + rotated_label_drop + 6.0 + 10.0 + 20.0 + 8.0);
    let height = margin_top + plot_h + margin_bottom;

    let n = categories.len().max(1);
    let raw_max_val = values.iter().copied().fold(0.0_f64, f64::max);
    let raw_max_val = if raw_max_val <= 0.0 { 1.0 } else { raw_max_val };
    let step = nice_axis_step(raw_max_val, 5);
    let axis_max = (raw_max_val / step).ceil() * step;
    let tick_count = (axis_max / step).round() as u32;

    let mut s = String::new();
    // See svg_bar_chart's matching comment: fluid width, aspect-preserving
    // height, same internal coordinate system.
    s.push_str(&format!(
        "<svg viewBox=\"0 0 {width} {height}\" width=\"100%\" xmlns=\"http://www.w3.org/2000/svg\" font-family=\"sans-serif\">\n"
    ));
    s.push_str(&format!(
        "<text x=\"{cx}\" y=\"20\" text-anchor=\"middle\" font-size=\"14\" font-weight=\"bold\">{title}</text>\n",
        cx = width / 2.0,
        title = html_escape(title)
    ));

    // Left (primary) axis: gridlines + value tick labels for the bars.
    // See `svg_bar_chart`'s matching comment: every `chart-*` class here
    // is purely a theming hook for `html.rs`'s stylesheet.
    for tick in 0..=tick_count {
        let val = tick as f64 * step;
        let y = margin_top + plot_h - (val / axis_max) * plot_h;
        s.push_str(&format!(
            "<line class=\"chart-grid\" x1=\"{margin_left}\" y1=\"{y:.1}\" x2=\"{x2}\" y2=\"{y:.1}\" stroke=\"#e0e0e0\"/>\n",
            x2 = margin_left + plot_w
        ));
        s.push_str(&format!(
            "<text x=\"{tx}\" y=\"{ty:.1}\" text-anchor=\"end\" font-size=\"10\">{label}</text>\n",
            tx = margin_left - 6.0,
            ty = y + 3.0,
            label = format_scaled_value(val, decimals)
        ));
    }
    // Right (secondary) axis: fixed 0/20/40/60/80/100% ticks for the
    // cumulative line -- no gridlines of its own, to avoid doubling up
    // with the primary axis's.
    for pct_tick in 0..=5 {
        let frac = pct_tick as f64 * 0.2;
        let y = margin_top + plot_h - frac * plot_h;
        s.push_str(&format!(
            "<text x=\"{tx:.1}\" y=\"{ty:.1}\" text-anchor=\"start\" font-size=\"10\">{label:.0}%</text>\n",
            tx = margin_left + plot_w + 6.0,
            ty = y + 3.0,
            label = frac * 100.0
        ));
    }

    s.push_str(&format!(
        "<line class=\"chart-axis\" x1=\"{x}\" y1=\"{top}\" x2=\"{x}\" y2=\"{bottom}\" stroke=\"#888\"/>\n",
        x = margin_left,
        top = margin_top,
        bottom = margin_top + plot_h
    ));
    s.push_str(&format!(
        "<line class=\"chart-axis\" x1=\"{x:.1}\" y1=\"{top}\" x2=\"{x:.1}\" y2=\"{bottom}\" stroke=\"#888\"/>\n",
        x = margin_left + plot_w,
        top = margin_top,
        bottom = margin_top + plot_h
    ));
    s.push_str(&format!(
        "<line class=\"chart-axis\" x1=\"{x1}\" y1=\"{y}\" x2=\"{x2}\" y2=\"{y}\" stroke=\"#888\"/>\n",
        x1 = margin_left,
        x2 = margin_left + plot_w,
        y = margin_top + plot_h
    ));
    if !y_axis_label.is_empty() {
        s.push_str(&format!(
            "<text x=\"{tx:.1}\" y=\"{ty:.1}\" text-anchor=\"middle\" font-size=\"10\" transform=\"rotate(-90 {tx:.1},{ty:.1})\">{label}</text>\n",
            tx = 14.0,
            ty = margin_top + plot_h / 2.0,
            label = html_escape(y_axis_label)
        ));
    }
    s.push_str(&format!(
        "<text x=\"{tx:.1}\" y=\"{ty:.1}\" text-anchor=\"middle\" font-size=\"10\" transform=\"rotate(90 {tx:.1},{ty:.1})\">Cumulative %</text>\n",
        tx = width - 12.0,
        ty = margin_top + plot_h / 2.0
    ));

    let group_w = plot_w / n as f64;
    let bar_w = group_w * 0.6;
    let mut points: Vec<(f64, f64)> = Vec::with_capacity(categories.len());
    for (i, cat) in categories.iter().enumerate() {
        let group_x = margin_left + i as f64 * group_w;
        let v = values.get(i).copied().unwrap_or(0.0);
        let bar_h = (v / axis_max) * plot_h;
        let bar_x = group_x + (group_w - bar_w) / 2.0;
        let bar_top = margin_top + plot_h - bar_h;
        s.push_str(&format!(
            "<rect x=\"{bar_x:.1}\" y=\"{bar_top:.1}\" width=\"{bar_w:.1}\" height=\"{bar_h:.1}\" fill=\"{color}\"/>\n",
            color = CHART_COLORS[0]
        ));
        if v > 0.0 {
            s.push_str(&format!(
                "<text x=\"{lx:.1}\" y=\"{ly:.1}\" text-anchor=\"middle\" font-size=\"9\">{label}</text>\n",
                lx = bar_x + bar_w / 2.0,
                ly = bar_top - 3.0,
                label = format_scaled_value(v, decimals)
            ));
        }
        let label_x = group_x + group_w / 2.0;
        let label_y = margin_top + plot_h + 14.0;
        s.push_str(&format!(
            "<text x=\"{label_x:.1}\" y=\"{label_y:.1}\" text-anchor=\"end\" font-size=\"10\" transform=\"rotate(-30 {label_x:.1},{label_y:.1})\">{cat}</text>\n",
            cat = html_escape(cat)
        ));

        let frac = cumulative_fractions
            .get(i)
            .copied()
            .unwrap_or(0.0)
            .clamp(0.0, 1.0);
        points.push((group_x + group_w / 2.0, margin_top + plot_h - frac * plot_h));
    }

    // Cumulative-% line + point markers, drawn after the bars so the line
    // reads on top of them rather than being occluded by a tall bar.
    if points.len() == 1 {
        s.push_str(&format!(
            "<circle class=\"chart-pareto-marker\" cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"3\" fill=\"{PARETO_LINE_COLOR}\"/>\n",
            px = points[0].0,
            py = points[0].1
        ));
    } else if !points.is_empty() {
        let poly = points
            .iter()
            .map(|(x, y)| format!("{x:.1},{y:.1}"))
            .collect::<Vec<_>>()
            .join(" ");
        s.push_str(&format!(
            "<polyline class=\"chart-pareto-line\" points=\"{poly}\" fill=\"none\" stroke=\"{PARETO_LINE_COLOR}\" stroke-width=\"2\"/>\n"
        ));
        for (px, py) in &points {
            s.push_str(&format!(
                "<circle class=\"chart-pareto-marker\" cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"3\" fill=\"{PARETO_LINE_COLOR}\"/>\n"
            ));
        }
    }
    for (i, (px, py)) in points.iter().enumerate() {
        let pct = cumulative_fractions.get(i).copied().unwrap_or(0.0) * 100.0;
        s.push_str(&format!(
            "<text class=\"chart-pareto-label\" x=\"{px:.1}\" y=\"{ly:.1}\" text-anchor=\"middle\" font-size=\"9\" fill=\"{PARETO_LINE_COLOR}\">{pct:.0}%</text>\n",
            ly = py - 8.0
        ));
    }

    // Legend: the bar series (named after the value axis) and the
    // cumulative-% line.
    let legend_y = height - 25.0;
    let mut legend_x = margin_left;
    let bar_series_name = if y_axis_label.is_empty() {
        "Value"
    } else {
        y_axis_label
    };
    s.push_str(&format!(
        "<rect x=\"{legend_x:.1}\" y=\"{legend_y:.1}\" width=\"10\" height=\"10\" fill=\"{color}\"/>\n",
        color = CHART_COLORS[0]
    ));
    s.push_str(&format!(
        "<text x=\"{tx:.1}\" y=\"{ty:.1}\" font-size=\"11\">{name}</text>\n",
        tx = legend_x + 14.0,
        ty = legend_y + 9.0,
        name = html_escape(bar_series_name)
    ));
    legend_x += 20.0 + (bar_series_name.len() as f64 * 6.0) + 20.0;
    s.push_str(&format!(
        "<line class=\"chart-pareto-line\" x1=\"{x1:.1}\" y1=\"{y:.1}\" x2=\"{x2:.1}\" y2=\"{y:.1}\" stroke=\"{PARETO_LINE_COLOR}\" stroke-width=\"2\"/>\n",
        x1 = legend_x,
        x2 = legend_x + 10.0,
        y = legend_y + 5.0
    ));
    s.push_str(&format!(
        "<text x=\"{tx:.1}\" y=\"{ty:.1}\" font-size=\"11\">Cumulative %</text>\n",
        tx = legend_x + 14.0,
        ty = legend_y + 9.0
    ));

    s.push_str("</svg>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_pareto_chart_single_category_draws_a_single_point() {
        let svg = svg_pareto_chart(
            "Share",
            &["Only User".to_string()],
            &[100.0],
            &[1.0],
            "Lines of Code",
            0,
        );
        assert!(svg.contains("<circle"));
        assert!(!svg.contains("<polyline"));
        assert!(svg.contains("100%"));
    }

    #[test]
    fn svg_pareto_chart_sorts_and_draws_cumulative_line_reaching_100_percent() {
        let svg = svg_pareto_chart(
            "Share",
            &["B".to_string(), "A".to_string()],
            &[75.0, 25.0],
            &[0.75, 1.0],
            "Lines of Code",
            0,
        );
        assert!(svg.contains("<rect"));
        assert!(svg.contains("<polyline"));
        assert!(svg.contains("75%"));
        assert!(svg.contains("100%"));
        assert!(svg.contains("Cumulative %"));
    }

    #[test]
    fn svg_bar_chart_shows_axis_label_scale_unit_and_value_labels() {
        let svg = svg_bar_chart(
            "Lines Added",
            &["Alice".to_string(), "Bob".to_string()],
            &[("Added", vec![1234.0, 500.0])],
            false,
            "Lines of Code",
            0,
        );
        // Rotated y-axis label and thousands-separated tick/data labels.
        assert!(svg.contains("Lines of Code"));
        assert!(svg.contains("1,234"));
        // A nice round gridline value above the max (1234) should appear,
        // e.g. 1,400 for a 200-wide step, proving the axis isn't clipped
        // to the raw data max.
        assert!(svg.contains(">1,500<") || svg.contains(">1,400<") || svg.contains(">2,000<"));
    }

    #[test]
    fn svg_bar_chart_formats_decimal_values_for_averages() {
        let svg = svg_bar_chart(
            "Average",
            &["Alice".to_string()],
            &[("Avg", vec![12.5])],
            false,
            "Lines per PR",
            1,
        );
        assert!(svg.contains("Lines per PR"));
        assert!(svg.contains("12.5"));
    }

    #[test]
    fn format_scaled_value_groups_thousands_and_respects_decimals() {
        assert_eq!(format_scaled_value(1234567.0, 0), "1,234,567");
        assert_eq!(format_scaled_value(42.0, 0), "42");
        assert_eq!(format_scaled_value(12.5, 1), "12.5");
        assert_eq!(format_scaled_value(-1500.0, 0), "-1,500");
    }
}
