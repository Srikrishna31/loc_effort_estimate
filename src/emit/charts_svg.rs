//! Hand-rolled inline SVG bar/pie charts used by the HTML renderer (no JS,
//! no external resources, so the HTML report stays a single file), mirroring
//! the native XLSX charts in `xlsx_charts.rs` exactly (same titles, same
//! colors, same data).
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
    s.push_str(&format!(
        "<svg viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" xmlns=\"http://www.w3.org/2000/svg\" font-family=\"sans-serif\">\n"
    ));
    s.push_str(&format!(
        "<text x=\"{cx}\" y=\"20\" text-anchor=\"middle\" font-size=\"14\" font-weight=\"bold\">{title}</text>\n",
        cx = width / 2.0,
        title = html_escape(title)
    ));

    // Gridlines and y-axis tick labels, in the chosen scale unit.
    for tick in 0..=tick_count {
        let val = tick as f64 * step;
        let y = margin_top + plot_h - (val / axis_max) * plot_h;
        s.push_str(&format!(
            "<line x1=\"{margin_left}\" y1=\"{y:.1}\" x2=\"{x2}\" y2=\"{y:.1}\" stroke=\"#e0e0e0\"/>\n",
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
        "<line x1=\"{x}\" y1=\"{top}\" x2=\"{x}\" y2=\"{bottom}\" stroke=\"#888\"/>\n",
        x = margin_left,
        top = margin_top,
        bottom = margin_top + plot_h
    ));
    s.push_str(&format!(
        "<line x1=\"{x1}\" y1=\"{y}\" x2=\"{x2}\" y2=\"{y}\" stroke=\"#888\"/>\n",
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
                        "<text x=\"{lx:.1}\" y=\"{ly:.1}\" text-anchor=\"middle\" font-size=\"9\" fill=\"#fff\">{label}</text>\n",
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

/// A pie chart as an inline SVG, with each slice labeled by its percentage
/// share of the total and its absolute value (matching the XLSX pie
/// chart's `show_percentage()` + `show_value()` data labels).
pub(super) fn svg_pie_chart(title: &str, categories: &[String], values: &[f64]) -> String {
    let width = 620.0_f64;
    let height = 340.0_f64;
    let cx = 190.0_f64;
    let cy = 180.0_f64;
    let r = 130.0_f64;

    let total: f64 = values.iter().sum();
    let total = if total <= 0.0 { 1.0 } else { total };

    let mut s = String::new();
    s.push_str(&format!(
        "<svg viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" xmlns=\"http://www.w3.org/2000/svg\" font-family=\"sans-serif\">\n"
    ));
    s.push_str(&format!(
        "<text x=\"{tx}\" y=\"20\" text-anchor=\"middle\" font-size=\"14\" font-weight=\"bold\">{title}</text>\n",
        tx = width / 2.0,
        title = html_escape(title)
    ));

    // A slice spanning (close to) the full circle degenerates under the
    // "move-to-center, arc, close" path below, since its start and end
    // points coincide -- draw it as a plain circle instead.
    let full_circle_count = values.iter().filter(|v| **v > 0.0).count();
    if full_circle_count == 1 {
        let slice_idx = values.iter().position(|v| *v > 0.0).unwrap_or(0);
        let color = CHART_COLORS[slice_idx % CHART_COLORS.len()];
        s.push_str(&format!(
            "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r:.1}\" fill=\"{color}\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{cx:.1}\" y=\"{cy:.1}\" text-anchor=\"middle\" font-size=\"11\" fill=\"#fff\">100% ({value})</text>\n",
            value = format_scaled_value(values[slice_idx], 0)
        ));
    } else {
        let mut start_angle = -std::f64::consts::FRAC_PI_2;
        for (i, v) in values.iter().enumerate() {
            let frac = v / total;
            let sweep = frac * std::f64::consts::TAU;
            let end_angle = start_angle + sweep;
            let x1 = cx + r * start_angle.cos();
            let y1 = cy + r * start_angle.sin();
            let x2 = cx + r * end_angle.cos();
            let y2 = cy + r * end_angle.sin();
            let large_arc = if sweep > std::f64::consts::PI { 1 } else { 0 };
            let color = CHART_COLORS[i % CHART_COLORS.len()];
            if *v > 0.0 {
                s.push_str(&format!(
                    "<path d=\"M {cx:.1},{cy:.1} L {x1:.2},{y1:.2} A {r},{r} 0 {large_arc} 1 {x2:.2},{y2:.2} Z\" fill=\"{color}\"/>\n"
                ));
                let mid_angle = start_angle + sweep / 2.0;
                let label_r = r * 0.65;
                let lx = cx + label_r * mid_angle.cos();
                let ly = cy + label_r * mid_angle.sin();
                let pct = (frac * 100.0).round();
                if pct > 0.0 {
                    s.push_str(&format!(
                        "<text x=\"{lx:.1}\" y=\"{ly:.1}\" text-anchor=\"middle\" font-size=\"11\" fill=\"#fff\">{pct:.0}% ({value})</text>\n",
                        value = format_scaled_value(*v, 0)
                    ));
                }
            }
            start_angle = end_angle;
        }
    }

    let legend_x = cx + r + 30.0;
    let mut legend_y = cy - r + 10.0;
    for (i, cat) in categories.iter().enumerate() {
        let color = CHART_COLORS[i % CHART_COLORS.len()];
        s.push_str(&format!(
            "<rect x=\"{legend_x:.1}\" y=\"{legend_y:.1}\" width=\"10\" height=\"10\" fill=\"{color}\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{tx:.1}\" y=\"{ty:.1}\" font-size=\"11\">{cat}</text>\n",
            tx = legend_x + 14.0,
            ty = legend_y + 9.0,
            cat = html_escape(cat)
        ));
        legend_y += 16.0;
    }

    s.push_str("</svg>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_pie_chart_single_nonzero_slice_draws_a_full_circle() {
        // A single user with 100% of the total is the degenerate case for
        // the "move-to-center, arc, close" path construction (start and end
        // points of the arc coincide) -- must fall back to a plain <circle>
        // instead of silently rendering nothing.
        let svg = svg_pie_chart(
            "Share",
            &["Only User".to_string(), "Zero User".to_string()],
            &[100.0, 0.0],
        );
        assert!(svg.contains("<circle"));
        assert!(!svg.contains("<path"));
        assert!(svg.contains("100%"));
    }

    #[test]
    fn svg_pie_chart_multiple_slices_draws_paths() {
        let svg = svg_pie_chart("Share", &["A".to_string(), "B".to_string()], &[75.0, 25.0]);
        assert!(svg.contains("<path"));
        assert!(!svg.contains("<circle"));
        assert!(svg.contains("75%"));
        assert!(svg.contains("25%"));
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
