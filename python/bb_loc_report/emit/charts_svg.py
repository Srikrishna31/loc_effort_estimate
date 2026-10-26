"""Hand-rolled inline SVG bar/pie charts used by the HTML renderer (no JS,
no external resources, so the HTML report stays a single file), mirroring
the native XLSX charts in xlsx.py exactly (same titles, same colors, same
data).
"""
import math


def _html_escape(s):
    return (
        s.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace('"', "&quot;")
    )


def _format_scaled_value(v, decimals):
    """Formats a value for an axis tick or data label: thousands-separated
    with no decimals when decimals is 0 (line counts, PR counts), or a
    fixed number of decimal places otherwise (e.g. Avg Delivered
    Lines/PR), matching the XLSX DataLabelList/axis numFmt strings
    ("#,##0" / "0.0") used for the same series in xlsx.py.
    """
    if decimals == 0:
        return f"{round(v):,}"
    return f"{v:.{decimals}f}"


def _nice_axis_step(max_val, max_ticks):
    """Picks a "nice" gridline step (1/2/5 x a power of ten) for at most
    max_ticks gridlines spanning [0, max_val], the same rounding Excel's
    automatic axis scaling uses so the HTML y-axis reads like the XLSX
    one.
    """
    if max_val <= 0.0:
        return 1.0
    raw_step = max_val / max_ticks
    magnitude = 10 ** math.floor(math.log10(raw_step))
    normalized = raw_step / magnitude
    if normalized <= 1.0:
        nice = 1.0
    elif normalized <= 2.0:
        nice = 2.0
    elif normalized <= 5.0:
        nice = 5.0
    else:
        nice = 10.0
    return nice * magnitude


# Excel's default chart-theme accent colors (1 and 2 used for the two-
# series bar charts, the full set cycled through for the pie slices), kept
# in sync with what rust_xlsxwriter/openpyxl fall back to when no explicit
# series color is set, so the HTML charts look like the XLSX ones.
CHART_COLORS = ["#4472C4", "#ED7D31", "#A5A5A5", "#FFC000", "#5B9BD5", "#70AD47"]


def svg_bar_chart(title, categories, series, stacked=False, y_axis_label="", decimals=0):
    """A clustered (grouped) or stacked SVG bar chart: one group of bars
    per category, one color per series. Self-contained inline SVG (no JS,
    no external resources) so the HTML report stays a single file.

    y_axis_label and decimals set the value-axis scale unit (e.g. "Lines
    of Code"/0 decimals, "Lines per PR"/1 decimal, "PR Count"/0 decimals)
    and tick/data-label formatting, matching the XLSX chart's axis
    title/number_format in xlsx.py for the same series.
    """
    width = 640.0
    margin_left, margin_right = 70.0, 20.0
    margin_top, base_margin_bottom = 40.0, 90.0
    plot_w = width - margin_left - margin_right
    # The drawable bar area height is fixed regardless of label length; a
    # long category name only grows the bottom whitespace below it (see
    # margin_bottom below), never shrinks the chart itself.
    plot_h = 380.0 - margin_top - base_margin_bottom

    # Category labels are rotated -30deg and anchored just below the axis
    # (see label_y below), so a long name's far end swings further *down*
    # from that anchor, not just sideways -- for long user names this used
    # to reach past a fixed-height legend row and overlap it. Size the
    # bottom margin to the longest label so that never happens, growing
    # the whole chart downward (rather than shrinking the plot area) when
    # needed; base_margin_bottom is kept as a floor so short labels render
    # exactly as before.
    longest_label_chars = max((len(cat) for cat in categories), default=0)
    approx_label_px = longest_label_chars * 6.5  # ~6.5px/char average glyph advance at font-size 10
    rotated_label_drop = approx_label_px * math.sin(math.radians(30))
    margin_bottom = max(
        base_margin_bottom,
        14.0 + rotated_label_drop + 6.0 + 10.0 + 20.0 + 8.0,
    )
    height = margin_top + plot_h + margin_bottom

    n = max(len(categories), 1)
    if stacked:
        raw_max_val = max(
            (sum(vals[i] if i < len(vals) else 0.0 for _, vals in series) for i in range(n)),
            default=0.0,
        )
    else:
        raw_max_val = max((v for _, vals in series for v in vals), default=0.0)
    raw_max_val = raw_max_val if raw_max_val > 0.0 else 1.0
    # Extend the axis to the next gridline above the tallest bar/stack, the
    # same "nice round number" scaling Excel applies automatically, so a
    # bar never touches the chart's top edge.
    step = _nice_axis_step(raw_max_val, 5)
    axis_max = math.ceil(raw_max_val / step) * step
    tick_count = round(axis_max / step)

    s = [
        f'<svg viewBox="0 0 {width} {height}" width="{width}" height="{height}" '
        f'xmlns="http://www.w3.org/2000/svg" font-family="sans-serif">\n'
    ]
    s.append(
        f'<text x="{width / 2}" y="20" text-anchor="middle" font-size="14" '
        f'font-weight="bold">{_html_escape(title)}</text>\n'
    )

    # Gridlines and y-axis tick labels, in the chosen scale unit.
    for tick in range(tick_count + 1):
        val = tick * step
        y = margin_top + plot_h - (val / axis_max) * plot_h
        s.append(
            f'<line x1="{margin_left}" y1="{y:.1f}" x2="{margin_left + plot_w}" '
            f'y2="{y:.1f}" stroke="#e0e0e0"/>\n'
        )
        s.append(
            f'<text x="{margin_left - 6:.1f}" y="{y + 3:.1f}" text-anchor="end" '
            f'font-size="10">{_format_scaled_value(val, decimals)}</text>\n'
        )
    s.append(
        f'<line x1="{margin_left}" y1="{margin_top}" x2="{margin_left}" '
        f'y2="{margin_top + plot_h}" stroke="#888"/>\n'
    )
    s.append(
        f'<line x1="{margin_left}" y1="{margin_top + plot_h}" '
        f'x2="{margin_left + plot_w}" y2="{margin_top + plot_h}" stroke="#888"/>\n'
    )
    if y_axis_label:
        tx, ty = 14.0, margin_top + plot_h / 2
        s.append(
            f'<text x="{tx:.1f}" y="{ty:.1f}" text-anchor="middle" font-size="10" '
            f'transform="rotate(-90 {tx:.1f},{ty:.1f})">{_html_escape(y_axis_label)}</text>\n'
        )

    group_w = plot_w / n
    series_count = max(len(series), 1)
    for i, cat in enumerate(categories):
        group_x = margin_left + i * group_w
        if stacked:
            bar_w = group_w * 0.6
            bar_x = group_x + (group_w - bar_w) / 2
            y_cursor = margin_top + plot_h
            for si, (_, vals) in enumerate(series):
                v = vals[i] if i < len(vals) else 0.0
                bar_h = (v / axis_max) * plot_h
                color = CHART_COLORS[si % len(CHART_COLORS)]
                bar_top = y_cursor - bar_h
                s.append(
                    f'<rect x="{bar_x:.1f}" y="{bar_top:.1f}" '
                    f'width="{bar_w:.1f}" height="{bar_h:.1f}" fill="{color}"/>\n'
                )
                if v > 0.0:
                    s.append(
                        f'<text x="{bar_x + bar_w / 2:.1f}" y="{bar_top + bar_h / 2 + 3:.1f}" '
                        f'text-anchor="middle" font-size="9" fill="#fff">'
                        f'{_format_scaled_value(v, decimals)}</text>\n'
                    )
                y_cursor -= bar_h
        else:
            bar_w = (group_w * 0.8) / series_count
            for si, (_, vals) in enumerate(series):
                v = vals[i] if i < len(vals) else 0.0
                bar_h = (v / axis_max) * plot_h
                bar_x = group_x + group_w * 0.1 + si * bar_w
                color = CHART_COLORS[si % len(CHART_COLORS)]
                bar_top = margin_top + plot_h - bar_h
                s.append(
                    f'<rect x="{bar_x:.1f}" y="{bar_top:.1f}" '
                    f'width="{max(bar_w, 1.0):.1f}" height="{bar_h:.1f}" fill="{color}"/>\n'
                )
                s.append(
                    f'<text x="{bar_x + max(bar_w, 1.0) / 2:.1f}" y="{bar_top - 3:.1f}" '
                    f'text-anchor="middle" font-size="9">{_format_scaled_value(v, decimals)}</text>\n'
                )
        label_x = group_x + group_w / 2
        label_y = margin_top + plot_h + 14
        s.append(
            f'<text x="{label_x:.1f}" y="{label_y:.1f}" text-anchor="end" font-size="10" '
            f'transform="rotate(-30 {label_x:.1f},{label_y:.1f})">{_html_escape(cat)}</text>\n'
        )

    legend_y = height - 25
    legend_x = margin_left
    for si, (name, _) in enumerate(series):
        color = CHART_COLORS[si % len(CHART_COLORS)]
        s.append(
            f'<rect x="{legend_x:.1f}" y="{legend_y:.1f}" width="10" height="10" fill="{color}"/>\n'
        )
        s.append(
            f'<text x="{legend_x + 14:.1f}" y="{legend_y + 9:.1f}" font-size="11">'
            f'{_html_escape(name)}</text>\n'
        )
        legend_x += 20 + (len(name) * 6) + 20

    s.append("</svg>\n")
    return "".join(s)


def svg_pie_chart(title, categories, values):
    """A pie chart as an inline SVG, with each slice labeled by its
    percentage share of the total and its absolute value (matching the
    XLSX pie chart's showPercent + showVal data labels).
    """
    width, height = 620.0, 340.0
    cx, cy, r = 190.0, 180.0, 130.0

    total = sum(values)
    total = total if total > 0.0 else 1.0

    s = [
        f'<svg viewBox="0 0 {width} {height}" width="{width}" height="{height}" '
        f'xmlns="http://www.w3.org/2000/svg" font-family="sans-serif">\n'
    ]
    s.append(
        f'<text x="{width / 2}" y="20" text-anchor="middle" font-size="14" '
        f'font-weight="bold">{_html_escape(title)}</text>\n'
    )

    # A slice spanning (close to) the full circle degenerates under the
    # "move-to-center, arc, close" path construction below, since its start
    # and end points coincide -- draw it as a plain circle instead.
    nonzero = [i for i, v in enumerate(values) if v > 0.0]
    if len(nonzero) == 1:
        slice_idx = nonzero[0]
        color = CHART_COLORS[slice_idx % len(CHART_COLORS)]
        s.append(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r:.1f}" fill="{color}"/>\n')
        s.append(
            f'<text x="{cx:.1f}" y="{cy:.1f}" text-anchor="middle" font-size="11" '
            f'fill="#fff">100% ({_format_scaled_value(values[slice_idx], 0)})</text>\n'
        )
    else:
        start_angle = -math.pi / 2
        for i, v in enumerate(values):
            frac = v / total
            sweep = frac * 2 * math.pi
            end_angle = start_angle + sweep
            x1 = cx + r * math.cos(start_angle)
            y1 = cy + r * math.sin(start_angle)
            x2 = cx + r * math.cos(end_angle)
            y2 = cy + r * math.sin(end_angle)
            large_arc = 1 if sweep > math.pi else 0
            color = CHART_COLORS[i % len(CHART_COLORS)]
            if v > 0.0:
                s.append(
                    f'<path d="M {cx:.1f},{cy:.1f} L {x1:.2f},{y1:.2f} '
                    f'A {r},{r} 0 {large_arc} 1 {x2:.2f},{y2:.2f} Z" fill="{color}"/>\n'
                )
                mid_angle = start_angle + sweep / 2
                label_r = r * 0.65
                lx = cx + label_r * math.cos(mid_angle)
                ly = cy + label_r * math.sin(mid_angle)
                pct = round(frac * 100)
                if pct > 0:
                    s.append(
                        f'<text x="{lx:.1f}" y="{ly:.1f}" text-anchor="middle" '
                        f'font-size="11" fill="#fff">{pct:.0f}% ({_format_scaled_value(v, 0)})</text>\n'
                    )
            start_angle = end_angle

    legend_x = cx + r + 30
    legend_y = cy - r + 10
    for i, cat in enumerate(categories):
        color = CHART_COLORS[i % len(CHART_COLORS)]
        s.append(
            f'<rect x="{legend_x:.1f}" y="{legend_y:.1f}" width="10" height="10" fill="{color}"/>\n'
        )
        s.append(
            f'<text x="{legend_x + 14:.1f}" y="{legend_y + 9:.1f}" font-size="11">'
            f'{_html_escape(cat)}</text>\n'
        )
        legend_y += 16

    s.append("</svg>\n")
    return "".join(s)
