"""The plain-text table renderer (the default, or .txt/.text outfile): one
indented block per user/repo/PR, ending with a grand total and the legend.
"""
from .legend import legend_lines


def _push_test_split(lines, indent, r):
    if r.get("lines_added_test") is not None:
        lines.append(
            f"{indent}test +{r['lines_added_test']}/-{r['lines_removed_test']}, "
            f"production +{r['lines_added_production']}/-{r['lines_removed_production']}"
        )


def render_table(rows):
    lines = []
    last_user = last_repo = None
    for r in rows:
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
            lines.extend(legend_lines())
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
    return "\n".join(lines)
