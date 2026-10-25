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


# Excel's default chart-theme accent colors (1 and 2 used for the two-
# series bar charts, the full set cycled through for the pie slices), kept
# in sync with what rust_xlsxwriter/openpyxl fall back to when no explicit
# series color is set, so the HTML charts look like the XLSX ones.
CHART_COLORS = ["#4472C4", "#ED7D31", "#A5A5A5", "#FFC000", "#5B9BD5", "#70AD47"]


def svg_bar_chart(title, categories, series, stacked=False):
    """A clustered (grouped) or stacked SVG bar chart: one group of bars
    per category, one color per series. Self-contained inline SVG (no JS,
    no external resources) so the HTML report stays a single file.
    """
    width, height = 640.0, 380.0
    margin_left, margin_right = 50.0, 20.0
    margin_top, margin_bottom = 40.0, 90.0
    plot_w = width - margin_left - margin_right
    plot_h = height - margin_top - margin_bottom

    n = max(len(categories), 1)
    if stacked:
        max_val = max(
            (sum(vals[i] if i < len(vals) else 0.0 for _, vals in series) for i in range(n)),
            default=0.0,
        )
    else:
        max_val = max((v for _, vals in series for v in vals), default=0.0)
    max_val = max_val if max_val > 0.0 else 1.0

    s = [
        f'<svg viewBox="0 0 {width} {height}" width="{width}" height="{height}" '
        f'xmlns="http://www.w3.org/2000/svg" font-family="sans-serif">\n'
    ]
    s.append(
        f'<text x="{width / 2}" y="20" text-anchor="middle" font-size="14" '
        f'font-weight="bold">{_html_escape(title)}</text>\n'
    )
    s.append(
        f'<line x1="{margin_left}" y1="{margin_top}" x2="{margin_left}" '
        f'y2="{margin_top + plot_h}" stroke="#888"/>\n'
    )
    s.append(
        f'<line x1="{margin_left}" y1="{margin_top + plot_h}" '
        f'x2="{margin_left + plot_w}" y2="{margin_top + plot_h}" stroke="#888"/>\n'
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
                bar_h = (v / max_val) * plot_h
                color = CHART_COLORS[si % len(CHART_COLORS)]
                s.append(
                    f'<rect x="{bar_x:.1f}" y="{y_cursor - bar_h:.1f}" '
                    f'width="{bar_w:.1f}" height="{bar_h:.1f}" fill="{color}"/>\n'
                )
                y_cursor -= bar_h
        else:
            bar_w = (group_w * 0.8) / series_count
            for si, (_, vals) in enumerate(series):
                v = vals[i] if i < len(vals) else 0.0
                bar_h = (v / max_val) * plot_h
                bar_x = group_x + group_w * 0.1 + si * bar_w
                color = CHART_COLORS[si % len(CHART_COLORS)]
                s.append(
                    f'<rect x="{bar_x:.1f}" y="{margin_top + plot_h - bar_h:.1f}" '
                    f'width="{max(bar_w, 1.0):.1f}" height="{bar_h:.1f}" fill="{color}"/>\n'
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
    percentage share of the total (matching the XLSX pie chart's data
    labels).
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
        color = CHART_COLORS[nonzero[0] % len(CHART_COLORS)]
        s.append(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r:.1f}" fill="{color}"/>\n')
        s.append(
            f'<text x="{cx:.1f}" y="{cy:.1f}" text-anchor="middle" font-size="11" '
            f'fill="#fff">100%</text>\n'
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
                        f'font-size="11" fill="#fff">{pct:.0f}%</text>\n'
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
