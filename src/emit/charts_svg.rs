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

/// Builds the hover-tooltip text for one bar: `"<category> — <series>:
/// <value>"` when the chart has more than one series (so the segment's
/// own name disambiguates which one is under the cursor), or just
/// `"<category>: <value>"` for a single-series chart where the category
/// alone already identifies the bar. `value` is always the real,
/// unclamped number (matching the data label, not whatever a log/
/// stacked axis clamps the bar's drawn height to).
fn bar_tooltip_text(category: &str, series_name: &str, value: f64, decimals: usize, multi_series: bool) -> String {
    let val = format_scaled_value(value, decimals);
    if multi_series {
        format!("{category} \u{2014} {series_name}: {val}")
    } else {
        format!("{category}: {val}")
    }
}

/// Wraps `text` in a native SVG `<title>` element -- the browser's own
/// hover-tooltip mechanism, needing no JS and no external resources, so
/// it fits this module's "single self-contained file" constraint (see
/// the module doc comment). Nest the result as a shape's child (between
/// its opening and closing tag) to give that shape a tooltip.
fn tooltip_elem(text: &str) -> String {
    format!("<title>{}</title>", html_escape(text))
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
/// plus the two "25% darker" shades Office itself falls back to once a
/// chart has more series than base accents (Accent1 Darker 25%, Accent2
/// Darker 25%) -- so an 8-segment stacked chart (e.g. the weighted-loc
/// Novelty breakdown) still gets 8 *distinct* colors instead of index 6/7
/// silently repeating index 0/1 (`si % CHART_COLORS.len()` wrapping with
/// only 6 entries used to alias "Copy"/"New" onto "Formatting"/"Low",
/// making a stacked segment unreadable against the legend). Kept in sync
/// with what `rust_xlsxwriter`/`openpyxl` fall back to when no explicit
/// series color is set, so the HTML charts look like the XLSX ones;
/// `write_weighted_loc_breakdown_charts` in `xlsx_charts.rs` pins its
/// series to these same 8 values explicitly (rather than relying on
/// Excel's own auto-theming) so the two renderers can't drift apart.
pub(super) const CHART_COLORS: [&str; 8] = [
    "#4472C4", "#ED7D31", "#A5A5A5", "#FFC000", "#5B9BD5", "#70AD47", "#264478", "#9E480E",
];

/// Vertical gap between wrapped legend rows (`render_legend`'s own
/// previous/first row sits at whatever `start_y` the caller passes; each
/// wrap below that adds exactly this much).
const LEGEND_ROW_HEIGHT: f64 = 18.0;

/// Estimated on-screen width (px) of one legend entry (swatch + gap +
/// name text + trailing gap before the next entry), matching the
/// `~6px/char` advance `render_legend` actually draws at font-size 11.
/// Shared by `legend_row_count` (layout pass, before any SVG text is
/// emitted, so the final chart `height` can include however many rows
/// result) and `render_legend` (the real wrapping render), so the two
/// never disagree about where a row breaks.
fn legend_item_width(name: &str) -> f64 {
    40.0 + name.len() as f64 * 6.0
}

/// How many rows `render_legend` will wrap `series`'s names onto within
/// `available_w` px -- callers need this *before* rendering so the
/// chart's total `height` (fixed in the `viewBox` up front) leaves room
/// for every row rather than clipping the last one. This is the actual
/// fix for "the color legend runs off screen"/"the last series' label
/// isn't visible": with a fixed single legend row (the original
/// behavior) and no wrapping, a series list wide enough to overflow the
/// chart's own width (e.g. 8 Novelty segments including "Medium-Low"/
/// "Medium-High") pushed its later entries past the SVG's right edge,
/// where the `viewBox` clips anything outside `[0, width]` -- so the
/// last series ("New") simply never appeared, legend swatch or label.
fn legend_row_count(series: &[(&str, Vec<f64>)], available_w: f64) -> usize {
    let mut rows = 1usize;
    let mut row_x = 0.0_f64;
    for (name, _) in series {
        let w = legend_item_width(name);
        if row_x > 0.0 && row_x + w > available_w {
            rows += 1;
            row_x = 0.0;
        }
        row_x += w;
    }
    rows
}

/// Renders `series`' legend (swatch + name per entry) left-to-right
/// starting at `(margin_left, start_y)`, wrapping to a new row every
/// `LEGEND_ROW_HEIGHT` px down whenever the next entry would cross
/// `margin_left + available_w` -- see `legend_row_count`'s doc comment
/// for why this wrapping exists. Uses the exact same `legend_item_width`
/// estimate as `legend_row_count`, so the row count the caller already
/// reserved height for and the rows actually drawn here always match.
fn render_legend(
    s: &mut String,
    series: &[(&str, Vec<f64>)],
    margin_left: f64,
    available_w: f64,
    start_y: f64,
) {
    let mut legend_x = margin_left;
    let mut legend_y = start_y;
    let mut row_x = 0.0_f64;
    for (si, (name, _)) in series.iter().enumerate() {
        let color = CHART_COLORS[si % CHART_COLORS.len()];
        let w = legend_item_width(name);
        if row_x > 0.0 && row_x + w > available_w {
            row_x = 0.0;
            legend_x = margin_left;
            legend_y += LEGEND_ROW_HEIGHT;
        }
        s.push_str(&format!(
            "<rect x=\"{legend_x:.1}\" y=\"{legend_y:.1}\" width=\"10\" height=\"10\" fill=\"{color}\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{tx:.1}\" y=\"{ty:.1}\" font-size=\"11\">{name}</text>\n",
            tx = legend_x + 14.0,
            ty = legend_y + 9.0,
            name = html_escape(name)
        ));
        legend_x += w;
        row_x += w;
    }
}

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
    // `base_margin_bottom`'s `14+...+10+20+8` already reserves space for
    // exactly one legend row (see its own comment above); a series list
    // wide enough to wrap onto more rows needs that much extra height on
    // top, or the lower rows render past the chart's own bottom edge.
    let extra_legend_rows = legend_row_count(series, plot_w).saturating_sub(1);
    let margin_bottom = (base_margin_bottom).max(14.0 + rotated_label_drop + 6.0 + 10.0 + 20.0 + 8.0)
        + extra_legend_rows as f64 * LEGEND_ROW_HEIGHT;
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
            for (si, (name, vals)) in series.iter().enumerate() {
                let v = vals.get(i).copied().unwrap_or(0.0);
                let bar_h = (v / axis_max) * plot_h;
                let color = CHART_COLORS[si % CHART_COLORS.len()];
                let bar_top = y_cursor - bar_h;
                let tooltip =
                    tooltip_elem(&bar_tooltip_text(cat, name, v, decimals, series_count > 1));
                s.push_str(&format!(
                    "<rect x=\"{bar_x:.1}\" y=\"{bar_top:.1}\" width=\"{bar_w:.1}\" height=\"{bar_h:.1}\" fill=\"{color}\">{tooltip}</rect>\n"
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
            for (si, (name, vals)) in series.iter().enumerate() {
                let v = vals.get(i).copied().unwrap_or(0.0);
                let bar_h = (v / axis_max) * plot_h;
                let bar_x = group_x + group_w * 0.1 + si as f64 * bar_w;
                let color = CHART_COLORS[si % CHART_COLORS.len()];
                let bar_top = margin_top + plot_h - bar_h;
                let tooltip =
                    tooltip_elem(&bar_tooltip_text(cat, name, v, decimals, series_count > 1));
                s.push_str(&format!(
                    "<rect x=\"{bar_x:.1}\" y=\"{bar_top:.1}\" width=\"{w:.1}\" height=\"{bar_h:.1}\" fill=\"{color}\">{tooltip}</rect>\n",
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

    let legend_y = height - 25.0 - extra_legend_rows as f64 * LEGEND_ROW_HEIGHT;
    render_legend(&mut s, series, margin_left, plot_w, legend_y);

    s.push_str("</svg>\n");
    s
}

/// Smallest value the log-scale y-axis in `svg_bar_chart_log` represents
/// (the axis's bottom gridline, "10^0"). Chosen as `1.0` rather than
/// something smaller since every series this chart draws is either a
/// line count or an effort-points total -- a nonzero value below `1.0`
/// is noise at this chart's scale, so it's clamped up to this floor for
/// *plotting* purposes only (see `svg_bar_chart_log`'s `effective_v`);
/// the printed data label always shows the real, unclamped value.
const LOG_AXIS_FLOOR: f64 = 1.0;

/// Minimum visible bar height in pixels, applied *after* the log-scale
/// calculation. A value sitting exactly on `LOG_AXIS_FLOOR` (or a literal
/// `0.0`, which has no position on a log scale at all) would otherwise
/// compute to a `0.0`-height bar -- invisible, exactly the "can't see the
/// small category" problem this chart exists to fix (see
/// `svg_bar_chart_log`'s own doc comment). A thin but real rect at least
/// shows every category is present, with its exact value still in the
/// data label above it.
const LOG_MIN_BAR_PX: f64 = 2.0;

/// The smallest power-of-ten at or above `max_val` (and always at least
/// `floor * 10`) -- the log-scale y-axis's top gridline, nice-round the
/// same way `nice_axis_step` rounds a linear axis's step, just in
/// decades instead of 1/2/5 multiples.
fn nice_log_ceiling(max_val: f64, floor: f64) -> f64 {
    let mut ceiling = floor * 10.0;
    while ceiling < max_val {
        ceiling *= 10.0;
    }
    ceiling
}

/// A clustered (grouped, never stacked -- stacking bars on a log axis
/// can't represent a meaningful total height) SVG bar chart with a
/// logarithmic value axis, for series whose values span several orders
/// of magnitude (e.g. the weighted-LOC Novelty breakdown's "Low" at
/// ~970 points next to "New" at ~110,000 -- on a linear axis, or stacked,
/// the small category is a sub-2px sliver invisible next to the large
/// one; see the regression this chart replaces). Every category gets
/// real, readable bar height regardless of magnitude: a value below
/// `LOG_AXIS_FLOOR` (including a literal `0.0`, which has no position on
/// a log scale) is drawn as a minimum-height `LOG_MIN_BAR_PX` sliver
/// rather than disappearing, while its data label still prints the exact
/// underlying value. Mirrors `svg_bar_chart`'s layout/legend/category-
/// label conventions so it drops into the same chart gallery
/// seamlessly; only the axis and per-bar math differ.
pub(super) fn svg_bar_chart_log(
    title: &str,
    categories: &[String],
    series: &[(&str, Vec<f64>)],
    y_axis_label: &str,
    decimals: usize,
) -> String {
    let width = 640.0_f64;
    let margin_left = 70.0_f64;
    let margin_right = 20.0_f64;
    let margin_top = 40.0_f64;
    let base_margin_bottom = 90.0_f64;
    let plot_w = width - margin_left - margin_right;
    let plot_h = 380.0_f64 - margin_top - base_margin_bottom;

    let longest_label_chars = categories
        .iter()
        .map(|c| c.chars().count())
        .max()
        .unwrap_or(0);
    let approx_label_px = longest_label_chars as f64 * 6.5;
    let rotated_label_drop = approx_label_px * 30f64.to_radians().sin();
    // See the matching comment in `svg_bar_chart`: a series list (e.g.
    // Novelty's 8 segments, including "Medium-High"/"Medium-Low") wide
    // enough to wrap onto more than one legend row needs that much extra
    // height reserved, or the wrapped rows -- down to and including the
    // last series' own entry -- render past the chart's bottom edge.
    let extra_legend_rows = legend_row_count(series, plot_w).saturating_sub(1);
    let margin_bottom = (base_margin_bottom).max(14.0 + rotated_label_drop + 6.0 + 10.0 + 20.0 + 8.0)
        + extra_legend_rows as f64 * LEGEND_ROW_HEIGHT;
    let height = margin_top + plot_h + margin_bottom;

    let n = categories.len().max(1);
    let raw_max_val = series
        .iter()
        .flat_map(|(_, vals)| vals.iter().copied())
        .fold(0.0_f64, f64::max);
    let axis_max = nice_log_ceiling(raw_max_val.max(LOG_AXIS_FLOOR), LOG_AXIS_FLOOR);
    let log_floor = LOG_AXIS_FLOOR.log10();
    let log_span = axis_max.log10() - log_floor;
    let tick_count = (axis_max.log10() - log_floor).round() as u32;

    // `v_to_bar_h` is shared by the tick gridlines (whole decades) and the
    // per-bar rendering below, so both read off the exact same log-scale
    // math -- a gridline at "100,000" must line up with a bar whose real
    // value is 100,000.
    let v_to_frac = |v: f64| -> f64 {
        let effective = v.max(LOG_AXIS_FLOOR);
        ((effective.log10() - log_floor) / log_span).clamp(0.0, 1.0)
    };

    let mut s = String::new();
    s.push_str(&format!(
        "<svg viewBox=\"0 0 {width} {height}\" width=\"100%\" xmlns=\"http://www.w3.org/2000/svg\" font-family=\"sans-serif\">\n"
    ));
    s.push_str(&format!(
        "<text x=\"{cx}\" y=\"20\" text-anchor=\"middle\" font-size=\"14\" font-weight=\"bold\">{title}</text>\n",
        cx = width / 2.0,
        title = html_escape(title)
    ));

    for tick in 0..=tick_count {
        let val = LOG_AXIS_FLOOR * 10f64.powi(tick as i32);
        let y = margin_top + plot_h - v_to_frac(val) * plot_h;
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
    // The axis's actual bottom (y=0 on screen) sits below the
    // `LOG_AXIS_FLOOR` gridline -- there is no finite position for "0" on
    // a log scale -- so every bar's baseline is drawn from here, not from
    // the floor gridline, same as a linear chart's x-axis line.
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
            "<text x=\"{tx:.1}\" y=\"{ty:.1}\" text-anchor=\"middle\" font-size=\"10\" transform=\"rotate(-90 {tx:.1},{ty:.1})\">{label} (log scale)</text>\n",
            tx = 14.0,
            ty = margin_top + plot_h / 2.0,
            label = html_escape(y_axis_label)
        ));
    }

    let group_w = plot_w / n as f64;
    let series_count = series.len().max(1);
    for (i, cat) in categories.iter().enumerate() {
        let group_x = margin_left + i as f64 * group_w;
        let bar_w = (group_w * 0.8) / series_count as f64;
        for (si, (name, vals)) in series.iter().enumerate() {
            let v = vals.get(i).copied().unwrap_or(0.0);
            let bar_h = (v_to_frac(v) * plot_h).max(LOG_MIN_BAR_PX);
            let bar_x = group_x + group_w * 0.1 + si as f64 * bar_w;
            let color = CHART_COLORS[si % CHART_COLORS.len()];
            let bar_top = margin_top + plot_h - bar_h;
            let tooltip =
                tooltip_elem(&bar_tooltip_text(cat, name, v, decimals, series_count > 1));
            s.push_str(&format!(
                "<rect x=\"{bar_x:.1}\" y=\"{bar_top:.1}\" width=\"{w:.1}\" height=\"{bar_h:.1}\" fill=\"{color}\">{tooltip}</rect>\n",
                w = bar_w.max(1.0)
            ));
            s.push_str(&format!(
                "<text x=\"{lx:.1}\" y=\"{ly:.1}\" text-anchor=\"middle\" font-size=\"9\">{label}</text>\n",
                lx = bar_x + bar_w.max(1.0) / 2.0,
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
    }

    let legend_y = height - 25.0 - extra_legend_rows as f64 * LEGEND_ROW_HEIGHT;
    render_legend(&mut s, series, margin_left, plot_w, legend_y);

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
    // Computed here (rather than down by the legend, where this used to
    // live) since the bar loop's own tooltips need it too.
    let bar_series_name = if y_axis_label.is_empty() {
        "Value"
    } else {
        y_axis_label
    };
    let mut points: Vec<(f64, f64)> = Vec::with_capacity(categories.len());
    for (i, cat) in categories.iter().enumerate() {
        let group_x = margin_left + i as f64 * group_w;
        let v = values.get(i).copied().unwrap_or(0.0);
        let bar_h = (v / axis_max) * plot_h;
        let bar_x = group_x + (group_w - bar_w) / 2.0;
        let bar_top = margin_top + plot_h - bar_h;
        let tooltip = tooltip_elem(&bar_tooltip_text(cat, bar_series_name, v, decimals, true));
        s.push_str(&format!(
            "<rect x=\"{bar_x:.1}\" y=\"{bar_top:.1}\" width=\"{bar_w:.1}\" height=\"{bar_h:.1}\" fill=\"{color}\">{tooltip}</rect>\n",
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
    // Hover text for a cumulative-% marker at `points[i]`: its category
    // plus the running share of the total it closes out at, e.g. "Alice
    // — Cumulative: 42%".
    let marker_tooltip = |i: usize| -> String {
        let pct = cumulative_fractions.get(i).copied().unwrap_or(0.0) * 100.0;
        let cat = categories.get(i).map(String::as_str).unwrap_or("");
        tooltip_elem(&format!("{cat} \u{2014} Cumulative: {pct:.0}%"))
    };
    if points.len() == 1 {
        let tooltip = marker_tooltip(0);
        s.push_str(&format!(
            "<circle class=\"chart-pareto-marker\" cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"3\" fill=\"{PARETO_LINE_COLOR}\">{tooltip}</circle>\n",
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
        for (i, (px, py)) in points.iter().enumerate() {
            let tooltip = marker_tooltip(i);
            s.push_str(&format!(
                "<circle class=\"chart-pareto-marker\" cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"3\" fill=\"{PARETO_LINE_COLOR}\">{tooltip}</circle>\n"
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
    fn chart_colors_has_at_least_eight_unique_entries() {
        // Regression test for the Novelty breakdown chart (8 stacked
        // segments) silently aliasing "Copy"/"New" onto "Formatting"/
        // "Low"'s colors via `si % CHART_COLORS.len()` wrapping on a
        // 6-color palette -- see `render_weighted_loc_breakdown_charts_html`'s
        // Novelty series. Any future dimension needing more than 8 segments
        // must extend this palette rather than let the modulo silently wrap.
        let unique: std::collections::HashSet<&str> = CHART_COLORS.iter().copied().collect();
        assert_eq!(
            unique.len(),
            CHART_COLORS.len(),
            "CHART_COLORS must have no duplicate entries"
        );
        assert!(CHART_COLORS.len() >= 8);
    }

    #[test]
    fn svg_bar_chart_stacked_eight_segments_use_eight_distinct_fill_colors() {
        let cats = vec!["Merged PRs".to_string()];
        let svg = svg_bar_chart(
            "Effort by Novelty (Merged PRs)",
            &cats,
            &[
                ("Formatting", vec![1.0]),
                ("Low", vec![2.0]),
                ("Medium-Low", vec![3.0]),
                ("Medium-High", vec![4.0]),
                ("High", vec![5.0]),
                ("Move", vec![6.0]),
                ("Copy", vec![7.0]),
                ("New", vec![8.0]),
            ],
            true,
            "Points",
            2,
        );
        let fills: std::collections::HashSet<&str> = svg
            .match_indices("fill=\"#")
            .filter_map(|(i, _)| svg[i + 6..].split('"').next())
            // `fill="#fff"` (white data-label text) isn't one of the
            // 6-hex-digit bar/legend swatch colors under test; only keep
            // `#RRGGBB`-shaped matches.
            .filter(|s| s.len() == 7)
            .collect();
        assert_eq!(
            fills.len(),
            8,
            "expected 8 distinct bar fill colors for 8 Novelty segments, got {fills:?}"
        );
    }

    #[test]
    fn format_scaled_value_groups_thousands_and_respects_decimals() {
        assert_eq!(format_scaled_value(1234567.0, 0), "1,234,567");
        assert_eq!(format_scaled_value(42.0, 0), "42");
        assert_eq!(format_scaled_value(12.5, 1), "12.5");
        assert_eq!(format_scaled_value(-1500.0, 0), "-1,500");
    }

    #[test]
    fn svg_bar_chart_log_small_value_renders_a_visible_bar_next_to_a_much_larger_one() {
        // The whole point of this chart: "Low" at 970.35 next to "New" at
        // 109581.08 (two real orders of magnitude apart) must both draw a
        // rect with real, nonzero height -- not one bar and one invisible
        // sliver, which is what a linear or stacked chart does here.
        let cats = vec!["Merged PRs".to_string()];
        let svg = svg_bar_chart_log(
            "Effort by Novelty (Merged PRs)",
            &cats,
            &[("Low", vec![970.35]), ("New", vec![109581.08])],
            "Points",
            2,
        );
        let heights: Vec<f64> = svg
            .match_indices("height=\"")
            .filter_map(|(i, _)| svg[i + 8..].split('"').next())
            .filter_map(|s| s.parse::<f64>().ok())
            // Exclude the 10px legend swatches, which aren't bar rects.
            .filter(|h| *h != 10.0)
            .collect();
        assert_eq!(heights.len(), 2, "expected one bar rect per series: {heights:?}");
        assert!(
            heights.iter().all(|h| *h >= LOG_MIN_BAR_PX),
            "every bar must be at least the minimum visible height: {heights:?}"
        );
        // The much larger value's bar must still be visibly taller than
        // the small one's -- the log scale compresses the *range*, it
        // doesn't erase the ordering.
        assert!(heights[1] > heights[0]);
        assert!(svg.contains("970.35"));
        assert!(svg.contains("109581.08"));
    }

    #[test]
    fn svg_bar_chart_log_zero_value_renders_minimum_height_sliver_not_a_missing_bar() {
        // A literal 0.0 (e.g. a Novelty bucket with no PRs in it this
        // period) has no position on a log scale; it must still draw a
        // thin sliver rather than vanish, so every category stays visibly
        // present in the chart.
        let cats = vec!["Merged PRs".to_string()];
        let svg = svg_bar_chart_log(
            "Effort by Novelty (Merged PRs)",
            &cats,
            &[("Formatting", vec![0.0]), ("New", vec![100.0])],
            "Points",
            2,
        );
        let heights: Vec<f64> = svg
            .match_indices("height=\"")
            .filter_map(|(i, _)| svg[i + 8..].split('"').next())
            .filter_map(|s| s.parse::<f64>().ok())
            .filter(|h| *h != 10.0)
            .collect();
        assert_eq!(heights.len(), 2);
        assert_eq!(heights[0], LOG_MIN_BAR_PX);
        assert!(svg.contains("0.00"));
    }

    #[test]
    fn svg_bar_chart_log_groups_series_side_by_side_not_stacked() {
        // Grouped, not stacked: each series gets its own rect at a
        // distinct x-offset within the category's group, rather than
        // being stacked on top of each other at the same x. Distinguish
        // this from a stacked layout by checking the two rects' x
        // positions differ.
        let cats = vec!["Merged PRs".to_string()];
        let svg = svg_bar_chart_log(
            "Effort by Novelty (Merged PRs)",
            &cats,
            &[("Low", vec![970.35]), ("New", vec![109581.08])],
            "Points",
            2,
        );
        // The bar rects are emitted before the legend swatch rects, so
        // the first two `<rect x="...">` matches are the two bars.
        let xs: Vec<f64> = svg
            .match_indices("<rect x=\"")
            .take(2)
            .filter_map(|(i, _)| svg[i + 9..].split('"').next())
            .filter_map(|s| s.parse::<f64>().ok())
            .collect();
        assert_eq!(xs.len(), 2);
        assert_ne!(xs[0], xs[1], "grouped bars must sit at different x offsets");
    }

    #[test]
    fn svg_bar_chart_log_y_axis_label_notes_log_scale() {
        let cats = vec!["Merged PRs".to_string()];
        let svg = svg_bar_chart_log(
            "Effort by Novelty (Merged PRs)",
            &cats,
            &[("Low", vec![1.0])],
            "Points",
            2,
        );
        assert!(svg.contains("Points (log scale)"));
    }

    /// The exact 8-series shape that triggered the user-reported "legend
    /// running off screen"/"New's text not visible" bug: a single-row,
    /// no-wrap legend pushed later entries' `legend_x` past the chart's
    /// own `width` (640px), where they were silently clipped by the SVG
    /// `viewBox` -- the last series ("New") lost both its swatch and its
    /// label text entirely.
    fn novelty_like_series() -> Vec<(&'static str, Vec<f64>)> {
        vec![
            ("Formatting", vec![12.0]),
            ("Low", vec![970.35]),
            ("Medium-Low", vec![1500.0]),
            ("Medium-High", vec![3200.0]),
            ("High", vec![8400.0]),
            ("Move", vec![500.0]),
            ("Copy", vec![200.0]),
            ("New", vec![109581.08]),
        ]
    }

    #[test]
    fn legend_row_count_wraps_once_available_width_is_exceeded() {
        let series = novelty_like_series();
        // A generous width fits everything on one row; a chart-realistic
        // width (plot_w ~= 550px, as `svg_bar_chart_log` actually uses)
        // does not fit all 8 Novelty-length names on one row and must
        // wrap to more than one.
        assert_eq!(legend_row_count(&series, 10_000.0), 1);
        assert!(legend_row_count(&series, 550.0) > 1);
    }

    #[test]
    fn svg_bar_chart_log_wraps_an_eight_series_legend_instead_of_clipping_it() {
        let cats = vec!["Merged PRs".to_string()];
        let svg = svg_bar_chart_log(
            "Effort by Novelty (Merged PRs)",
            &cats,
            &novelty_like_series(),
            "Points",
            2,
        );
        // Every series name must appear in the rendered SVG at all --
        // the original bug clipped "New" (and its neighbors) out of the
        // document entirely once `legend_x` ran past `width`.
        for (name, _) in novelty_like_series() {
            assert!(
                svg.contains(&format!(">{name}<")),
                "legend entry {name:?} must be present in the SVG, not clipped off screen"
            );
        }
        // No legend swatch/text may sit beyond the chart's own `width`
        // (640, per `svg_bar_chart_log`'s `width` constant) -- that is
        // exactly the "running off screen" bug.
        let width = 640.0_f64;
        for (i, _) in svg.match_indices("<rect x=\"") {
            let x: f64 = svg[i + 9..].split('"').next().unwrap().parse().unwrap();
            assert!(x < width, "a rect at x={x} sits off the {width}px canvas");
        }
        for (i, _) in svg.match_indices("<text x=\"") {
            let x: f64 = svg[i + 9..].split('"').next().unwrap().parse().unwrap();
            assert!(x < width, "a text at x={x} sits off the {width}px canvas");
        }
    }

    #[test]
    fn svg_bar_chart_wraps_an_eight_series_legend_instead_of_clipping_it() {
        // Same fix, same regression shape, for the stacked/clustered
        // `svg_bar_chart` (not just the log-scale variant) since both
        // share the same legend-rendering code path.
        let cats = vec!["Merged PRs".to_string()];
        let svg = svg_bar_chart(
            "Effort by Novelty (Merged PRs)",
            &cats,
            &novelty_like_series(),
            true,
            "Points",
            2,
        );
        for (name, _) in novelty_like_series() {
            assert!(
                svg.contains(&format!(">{name}<")),
                "legend entry {name:?} must be present in the SVG, not clipped off screen"
            );
        }
    }

    #[test]
    fn bar_tooltip_text_uses_category_only_for_a_single_series_chart() {
        assert_eq!(
            bar_tooltip_text("Alice", "Added", 1234.0, 0, false),
            "Alice: 1,234"
        );
    }

    #[test]
    fn bar_tooltip_text_adds_series_name_for_a_multi_series_chart() {
        assert_eq!(
            bar_tooltip_text("Alice", "Added", 1234.0, 0, true),
            "Alice \u{2014} Added: 1,234"
        );
    }

    #[test]
    fn tooltip_elem_wraps_and_escapes_text_in_a_title_element() {
        assert_eq!(tooltip_elem("A & B"), "<title>A &amp; B</title>");
    }

    #[test]
    fn svg_bar_chart_single_series_bars_carry_a_category_value_tooltip() {
        let svg = svg_bar_chart(
            "Lines Added",
            &["Alice".to_string(), "Bob".to_string()],
            &[("Added", vec![1234.0, 500.0])],
            false,
            "Lines of Code",
            0,
        );
        assert!(svg.contains("<rect"));
        assert!(
            svg.contains("<title>Alice: 1,234</title>"),
            "every bar must carry a <title> tooltip giving its category and value"
        );
        assert!(svg.contains("<title>Bob: 500</title>"));
    }

    #[test]
    fn svg_bar_chart_multi_series_bars_disambiguate_tooltip_with_series_name() {
        let cats = vec!["Merged PRs".to_string()];
        let svg = svg_bar_chart(
            "Effort by Novelty (Merged PRs)",
            &cats,
            &[("Low", vec![970.35]), ("New", vec![109581.08])],
            true,
            "Points",
            2,
        );
        assert!(svg.contains("<title>Merged PRs \u{2014} Low: 970.35</title>"));
        assert!(svg.contains("<title>Merged PRs \u{2014} New: 109581.08</title>"));
    }

    #[test]
    fn svg_bar_chart_log_bars_carry_a_tooltip_with_the_real_unclamped_value() {
        // The log-scale bar height is floored to `LOG_MIN_BAR_PX` for tiny
        // values, but the tooltip must still report the real number, same
        // as the data label does -- not whatever height the bar was
        // clamped to for visibility.
        let cats = vec!["Merged PRs".to_string()];
        let svg = svg_bar_chart_log(
            "Effort by Novelty (Merged PRs)",
            &cats,
            &[("Low", vec![970.35]), ("New", vec![109581.08])],
            "Points",
            2,
        );
        assert!(svg.contains("<title>Merged PRs \u{2014} Low: 970.35</title>"));
        assert!(svg.contains("<title>Merged PRs \u{2014} New: 109581.08</title>"));
    }

    #[test]
    fn svg_pareto_chart_bars_and_markers_carry_category_and_cumulative_tooltips() {
        let svg = svg_pareto_chart(
            "Share",
            &["B".to_string(), "A".to_string()],
            &[75.0, 25.0],
            &[0.75, 1.0],
            "Lines of Code",
            0,
        );
        // The bar's own tooltip is tagged with the value-axis name (here
        // "Lines of Code") the same way `svg_bar_chart`'s legend labels
        // its single series, since a Pareto chart always pairs the bar
        // with a second (cumulative-%) series on the same canvas.
        assert!(svg.contains("<title>B \u{2014} Lines of Code: 75</title>"));
        assert!(svg.contains("<title>A \u{2014} Lines of Code: 25</title>"));
        assert!(svg.contains("<title>B \u{2014} Cumulative: 75%</title>"));
        assert!(svg.contains("<title>A \u{2014} Cumulative: 100%</title>"));
    }
}
