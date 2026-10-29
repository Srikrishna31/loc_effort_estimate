"""The plain-text table renderer (the default, or .txt/.text outfile): one
indented block per user/repo/PR, ending with a grand total and the legend.
"""
from .legend import delivered_legend, module_legend, open_prs_legend, report_legend

_OPEN_ROW_TYPES = ("open_pr", "open_file", "open_subtotal", "open_total", "open_grand_total")


def _push_test_split(lines, indent, r):
    if r.get("lines_added_test") is not None:
        lines.append(
            f"{indent}test +{r['lines_added_test']}/-{r['lines_removed_test']}, "
            f"production +{r['lines_added_production']}/-{r['lines_removed_production']}"
        )


def _module_field(v):
    """Renders one numeric field for the plain-text Module Summary: the
    value if present, or "N/A" for a pre-seeded no-activity module (see
    row_builders.module_row_no_activity) -- this renderer has no color
    concept, so a "[NO ACTIVITY]" tag on the module's own line (see
    below) stands in for every other renderer's red highlight.
    """
    return "N/A" if v is None else str(v)


def _push_module_summary(lines, rows):
    module_rows = [r for r in rows if r["row_type"] == "module"]
    if not module_rows:
        return
    lines.append("")
    lines.append("MODULE SUMMARY")
    lines.append("=" * len("MODULE SUMMARY"))

    grand = {
        "delivered_prs": 0, "delivered_files": 0, "delivered_added": 0,
        "delivered_removed": 0, "delivered_net": 0, "delivered_total": 0,
        "closed_prs": 0, "closed_files": 0, "closed_added": 0,
        "closed_removed": 0, "closed_net": 0, "closed_total": 0,
    }
    for r in module_rows:
        no_activity_tag = "  [NO ACTIVITY]" if r["module_no_activity"] else ""
        lines.append(
            f"  {r['module'] or '':<20} "
            f"delivered (merged): {_module_field(r['module_delivered_prs'])} PR(s), "
            f"{_module_field(r['module_delivered_file_count'])} file(s), "
            f"+{_module_field(r['module_delivered_lines_added'])} -{_module_field(r['module_delivered_lines_removed'])} "
            f"net {_module_field(r['module_delivered_lines_net'])} total {_module_field(r['module_delivered_lines_total_change'])}"
            f"{no_activity_tag}"
        )
        lines.append(
            f"  {'':<20} closed: {_module_field(r['module_closed_prs'])} PR(s), "
            f"{_module_field(r['module_closed_file_count'])} file(s), "
            f"+{_module_field(r['module_closed_lines_added'])} -{_module_field(r['module_closed_lines_removed'])} "
            f"net {_module_field(r['module_closed_lines_net'])} total {_module_field(r['module_closed_lines_total_change'])}"
        )
        grand["delivered_prs"] += r["module_delivered_prs"] or 0
        grand["delivered_files"] += r["module_delivered_file_count"] or 0
        grand["delivered_added"] += r["module_delivered_lines_added"] or 0
        grand["delivered_removed"] += r["module_delivered_lines_removed"] or 0
        grand["delivered_net"] += r["module_delivered_lines_net"] or 0
        grand["delivered_total"] += r["module_delivered_lines_total_change"] or 0
        grand["closed_prs"] += r["module_closed_prs"] or 0
        grand["closed_files"] += r["module_closed_file_count"] or 0
        grand["closed_added"] += r["module_closed_lines_added"] or 0
        grand["closed_removed"] += r["module_closed_lines_removed"] or 0
        grand["closed_net"] += r["module_closed_lines_net"] or 0
        grand["closed_total"] += r["module_closed_lines_total_change"] or 0

    lines.append(
        f"  {'GRAND TOTAL':<20} "
        f"delivered (merged): {grand['delivered_prs']} PR(s), "
        f"{grand['delivered_files']} file(s), "
        f"+{grand['delivered_added']} -{grand['delivered_removed']} "
        f"net {grand['delivered_net']} total {grand['delivered_total']}"
    )
    lines.append(
        f"  {'':<20} closed: {grand['closed_prs']} PR(s), "
        f"{grand['closed_files']} file(s), "
        f"+{grand['closed_added']} -{grand['closed_removed']} "
        f"net {grand['closed_net']} total {grand['closed_total']}"
    )
    lines.append("")
    lines.extend(module_legend())


def _push_open_pr_row(lines, r):
    merged = (r["merged_on"] or "")[:10]
    title = r["title"] or ""
    if len(title) > 60:
        title = title[:57] + "..."
    lines.append(
        f"    PR #{r['pr_id']:<8} {merged:<12} "
        f"+{r['lines_added']:<8}-{r['lines_removed']:<8} "
        f"net {r['lines_net']:>7} total {r['lines_total_change']:<7}"
        f"(new +{r['lines_added_new']}/-{r['lines_removed_new']}, "
        f"mod +{r['lines_added_modified']}/-{r['lines_removed_modified']})  {title}"
    )
    _push_test_split(lines, "        ", r)
    if r.get("comment_lines_added") is not None:
        lines.append(
            f"        lines: comment +{r['comment_lines_added']}/-{r['comment_lines_removed']}, "
            f"source +{r['source_lines_added']}/-{r['source_lines_removed']}, "
            f"blank +{r['blank_lines_added']}/-{r['blank_lines_removed']}"
        )
    if r.get("pr_url"):
        lines.append(f"        {r['pr_url']}")


def _push_open_file_row(lines, r):
    lines.append(
        f"        {r['file_status']:<10} "
        f"+{r['lines_added']:<6}-{r['lines_removed']:<6}  {r['file_path']}"
    )


def _push_open_subtotal_row(lines, r):
    lines.append(
        f"    subtotal: {r['prs']} open PR(s), "
        f"+{r['lines_added']} -{r['lines_removed']} net {r['lines_net']} "
        f"total {r['lines_total_change']}  "
        f"(new +{r['lines_added_new']}/-{r['lines_removed_new']}, "
        f"mod +{r['lines_added_modified']}/-{r['lines_removed_modified']})"
    )
    _push_test_split(lines, "      ", r)
    if r.get("comment_lines_added") is not None:
        lines.append(
            f"      lines: comment +{r['comment_lines_added']}/-{r['comment_lines_removed']}, "
            f"source +{r['source_lines_added']}/-{r['source_lines_removed']}, "
            f"blank +{r['blank_lines_added']}/-{r['blank_lines_removed']}"
        )


def _push_open_total_row(lines, r):
    lines.append(
        f"  TOTAL across repos: {r['prs']} open PR(s), "
        f"+{r['lines_added']} -{r['lines_removed']} net {r['lines_net']} "
        f"total {r['lines_total_change']}  "
        f"(new +{r['lines_added_new']}/-{r['lines_removed_new']}, "
        f"mod +{r['lines_added_modified']}/-{r['lines_removed_modified']})"
    )
    _push_test_split(lines, "    ", r)
    if r.get("comment_lines_added") is not None:
        lines.append(
            f"    lines: comment +{r['comment_lines_added']}/-{r['comment_lines_removed']}, "
            f"source +{r['source_lines_added']}/-{r['source_lines_removed']}, "
            f"blank +{r['blank_lines_added']}/-{r['blank_lines_removed']}"
        )


def _push_open_grand_total(lines, r):
    lines.append("")
    lines.append(
        f"GRAND TOTAL: {r['prs']} open PR(s), "
        f"+{r['lines_added']} -{r['lines_removed']} net {r['lines_net']} "
        f"total {r['lines_total_change']}  "
        f"(new +{r['lines_added_new']}/-{r['lines_removed_new']}, "
        f"mod +{r['lines_added_modified']}/-{r['lines_removed_modified']})"
    )
    _push_test_split(lines, "  ", r)
    if r.get("comment_lines_added") is not None:
        lines.append(
            f"  lines: comment +{r['comment_lines_added']}/-{r['comment_lines_removed']}, "
            f"source +{r['source_lines_added']}/-{r['source_lines_removed']}, "
            f"blank +{r['blank_lines_added']}/-{r['blank_lines_removed']}"
        )
    lines.append("")
    lines.extend(open_prs_legend())


def _push_open_prs_section(lines, rows):
    """Renders the separate "Open/WIP PRs" section (on by default;
    --no-open-prs disables it entirely), after the main Report section's
    grand total/legend and the optional Module Summary. Mirrors
    render_table's main loop, but over open_pr/open_file/open_subtotal/
    open_total/open_grand_total rows only.
    """
    open_rows = [r for r in rows if r["row_type"] in _OPEN_ROW_TYPES]
    if not open_rows:
        return

    lines.append("")
    lines.append("OPEN/WIP PRS")
    lines.append("=" * len("OPEN/WIP PRS"))

    last_user = last_repo = None
    for r in open_rows:
        if r["row_type"] == "open_grand_total":
            _push_open_grand_total(lines, r)
            continue
        if r["user"] != last_user:
            lines.append("")
            lines.append(r["user"])
            lines.append("=" * len(r["user"]))
            last_repo = None
        if r["row_type"] in ("open_pr", "open_subtotal") and r["repo"] != last_repo:
            lines.append(f"  [{r['repo']}]")
            lines.append(
                f"    {'PR':<11} {'Updated':<12} {'Added':<9}{'Removed':<9} {'Net':>7}  Title"
            )
            last_repo = r["repo"]

        if r["row_type"] == "open_pr":
            _push_open_pr_row(lines, r)
        elif r["row_type"] == "open_file":
            _push_open_file_row(lines, r)
        elif r["row_type"] == "open_subtotal":
            _push_open_subtotal_row(lines, r)
        else:  # open_total
            _push_open_total_row(lines, r)
            last_repo = None
        last_user = r["user"]


def render_table(rows):
    lines = []
    last_user = last_repo = None
    for r in rows:
        if r["row_type"] == "module" or r["row_type"] in _OPEN_ROW_TYPES:
            # Module rows carry no user/repo and are rendered as their own
            # section after the grand total/legend instead of being
            # interleaved into the per-user blocks above; Open* rows
            # belong to the separate "Open/WIP PRs" section, rendered by
            # _push_open_prs_section after that.
            continue
        if r["row_type"] == "grand_total":
            lines.append("")
            lines.append(
                f"GRAND TOTAL: {r['prs']} PR(s) (merged + closed), "
                f"+{r['lines_added']} -{r['lines_removed']} net {r['lines_net']} "
                f"total {r['lines_total_change']}  "
                f"(new +{r['lines_added_new']}/-{r['lines_removed_new']}, "
                f"mod +{r['lines_added_modified']}/-{r['lines_removed_modified']})"
            )
            _push_test_split(lines, "  ", r)
            if r.get("comment_lines_added") is not None:
                lines.append(
                    f"  lines: comment +{r['comment_lines_added']}/-{r['comment_lines_removed']}, "
                    f"source +{r['source_lines_added']}/-{r['source_lines_removed']}, "
                    f"blank +{r['blank_lines_added']}/-{r['blank_lines_removed']}"
                )
            lines.append(
                f"  delivered (merged): {r['delivered_prs'] or 0} PR(s), "
                f"+{r['delivered_lines_added'] or 0} -{r['delivered_lines_removed'] or 0} "
                f"net {r['delivered_lines_net'] or 0} total {r['delivered_lines_total_change'] or 0}"
            )
            lines.append(
                f"  closed: {r['closed_prs'] or 0} PR(s), "
                f"+{r['closed_lines_added'] or 0} -{r['closed_lines_removed'] or 0} "
                f"net {r['closed_lines_net'] or 0} total {r['closed_lines_total_change'] or 0}"
            )
            lines.append("")
            lines.extend(report_legend())
            lines.append("")
            lines.extend(delivered_legend())
            continue
        if r["user"] != last_user:
            lines.append(f"\n{r['user']}")
            lines.append("=" * len(r["user"]))
            last_repo = None
        if r["row_type"] in ("pr", "subtotal") and r["repo"] != last_repo:
            lines.append(f"  [{r['repo']}]")
            lines.append(
                f"    {'PR':<11} {'Merged':<12} {'Added':<9}{'Removed':<9} {'Net':>7}  Title"
            )
            last_repo = r["repo"]

        if r["row_type"] == "pr":
            merged = (r["merged_on"] or "")[:10]
            title = r["title"] or ""
            if len(title) > 60:
                title = title[:57] + "..."
            state_tag = "[closed] " if r.get("pr_state") == "closed" else ""
            lines.append(
                f"    PR #{r['pr_id']:<8} {merged:<12} "
                f"+{r['lines_added']:<8}-{r['lines_removed']:<8} "
                f"net {r['lines_net']:>7} total {r['lines_total_change']:<7}"
                f"(new +{r['lines_added_new']}/-{r['lines_removed_new']}, "
                f"mod +{r['lines_added_modified']}/-{r['lines_removed_modified']})  {state_tag}{title}"
            )
            _push_test_split(lines, "        ", r)
            if r.get("comment_lines_added") is not None:
                lines.append(
                    f"        lines: comment +{r['comment_lines_added']}/-{r['comment_lines_removed']}, "
                    f"source +{r['source_lines_added']}/-{r['source_lines_removed']}, "
                    f"blank +{r['blank_lines_added']}/-{r['blank_lines_removed']}"
                )
            if r.get("pr_url"):
                lines.append(f"        {r['pr_url']}")
        elif r["row_type"] == "file":
            lines.append(
                f"        {r['file_status']:<10} "
                f"+{r['lines_added']:<6}-{r['lines_removed']:<6}  {r['file_path']}"
            )
        elif r["row_type"] == "subtotal":
            lines.append(
                f"    subtotal: {r['prs']} PR(s) (merged + closed), "
                f"+{r['lines_added']} -{r['lines_removed']} net {r['lines_net']} "
                f"total {r['lines_total_change']}  "
                f"(new +{r['lines_added_new']}/-{r['lines_removed_new']}, "
                f"mod +{r['lines_added_modified']}/-{r['lines_removed_modified']})"
            )
            _push_test_split(lines, "      ", r)
            if r.get("comment_lines_added") is not None:
                lines.append(
                    f"      lines: comment +{r['comment_lines_added']}/-{r['comment_lines_removed']}, "
                    f"source +{r['source_lines_added']}/-{r['source_lines_removed']}, "
                    f"blank +{r['blank_lines_added']}/-{r['blank_lines_removed']}"
                )
            lines.append(
                f"      delivered (merged): {r['delivered_prs']} PR(s), "
                f"+{r['delivered_lines_added']} -{r['delivered_lines_removed']} "
                f"net {r['delivered_lines_net']} total {r['delivered_lines_total_change']}"
            )
            if (r.get("closed_prs") or 0) > 0:
                lines.append(
                    f"      closed: {r['closed_prs']} PR(s), "
                    f"+{r['closed_lines_added']} -{r['closed_lines_removed']} "
                    f"net {r['closed_lines_net']} total {r['closed_lines_total_change']}"
                )
        else:  # total
            lines.append(
                f"  TOTAL across repos: {r['prs']} PR(s) (merged + closed), "
                f"+{r['lines_added']} -{r['lines_removed']} net {r['lines_net']} "
                f"total {r['lines_total_change']}  "
                f"(new +{r['lines_added_new']}/-{r['lines_removed_new']}, "
                f"mod +{r['lines_added_modified']}/-{r['lines_removed_modified']})"
            )
            _push_test_split(lines, "    ", r)
            if r.get("comment_lines_added") is not None:
                lines.append(
                    f"    lines: comment +{r['comment_lines_added']}/-{r['comment_lines_removed']}, "
                    f"source +{r['source_lines_added']}/-{r['source_lines_removed']}, "
                    f"blank +{r['blank_lines_added']}/-{r['blank_lines_removed']}"
                )
            lines.append(
                f"    delivered (merged): {r['delivered_prs'] or 0} PR(s), "
                f"+{r['delivered_lines_added'] or 0} -{r['delivered_lines_removed'] or 0} "
                f"net {r['delivered_lines_net'] or 0} total {r['delivered_lines_total_change'] or 0}"
            )
            lines.append(
                f"    closed: {r['closed_prs'] or 0} PR(s), "
                f"+{r['closed_lines_added'] or 0} -{r['closed_lines_removed'] or 0} "
                f"net {r['closed_lines_net'] or 0} total {r['closed_lines_total_change'] or 0}"
            )
            last_user = last_repo = None
        last_user = r["user"]
    _push_module_summary(lines, rows)
    _push_open_prs_section(lines, rows)
    return "\n".join(lines)
