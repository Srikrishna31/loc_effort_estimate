"""Row-formatting helpers and constants shared across every renderer
(table/CSV/Markdown/HTML/XLSX): the main report table's header/cell
layout, the row-type -> CSS/fill-color mapping, and the Delivered (Merged)
Summary table rows.
"""


def has_file_rows(rows):
    """True if `rows` contains at least one File row (i.e. --file-details
    was used). The main report table's "File Status" column is only ever
    populated on File rows, so when this is False every row would show an
    empty cell for it -- noise with no meaning. Renderers use this to
    decide whether to include the column at all.
    """
    return any(r["row_type"] == "file" for r in rows)


def has_open_file_rows(rows):
    """Same as has_file_rows, but for the separate Open/WIP PRs table's
    "open_file" rows (its own, independent --file-details presence check,
    since the Report and Open/WIP PRs tables are rendered from the same
    `rows` list but are otherwise unrelated sections).
    """
    return any(r["row_type"] == "open_file" for r in rows)


def compute_serial_numbers(rows):
    """Per-user serial number for each PR row, aligned index-for-index with
    `rows`: restarts at 1 for every new user (by `user` field) and
    increments only on "pr" rows. `None` for every other row type (File/
    subtotal/total/grand_total), which get a blank "S.No" cell -- they
    aren't a PR entry in their own right. Shared by write_xlsx,
    render_markdown, and render_html so the numbering stays in sync.
    """
    serials = []
    current_user = None
    counter = 0
    for r in rows:
        if r["user"] != current_user:
            current_user = r["user"]
            counter = 0
        if r["row_type"] in ("pr", "open_pr"):
            counter += 1
            serials.append(counter)
        else:
            serials.append(None)
    return serials


def main_table_headers(include_file_status=True):
    """The columns of the main report table (25 with "File Status", 24
    without), in the same order as the XLSX "LOC Report" sheet (no
    Delivered (Merged)/Closed columns -- those live in the separate
    Delivered summary, mirroring the XLSX design; "PRs" likewise lives
    only in the Delivered summary now, since every row here already is
    one PR/file/summary entry). No standalone "PR #"/"PR Link" columns:
    the PR id is implicit in the PR's Bitbucket URL, which is instead
    attached directly to "Title / File" as a hyperlink (see
    main_row_values), so a reader can click straight through to the PR
    without a separate column eating width. "S.No" leads the table (see
    compute_serial_numbers) and "Repo" trails it, after the user asked
    for repo to move to the end. `include_file_status` should be
    `has_file_rows(rows)` -- callers drop the column entirely when the
    report has no file rows (--file-details wasn't used), since it would
    otherwise be blank on every row. Shared by write_xlsx,
    render_markdown, and render_html so the three stay in sync.
    """
    headers = ["S.No", "User", "Title / File"]
    if include_file_status:
        headers.append("File Status")
    headers += [
        "Merged On", "PR State",
        "Lines Added", "Lines Removed", "Lines Net", "Total Change",
        "Added (New Files)", "Removed (New Files)",
        "Added (Modified Files)", "Removed (Modified Files)",
        "Added (Test)", "Removed (Test)",
        "Added (Production)", "Removed (Production)",
        "Comment Lines Added", "Comment Lines Removed",
        "Source Lines Added", "Source Lines Removed",
        "Blank Lines Added", "Blank Lines Removed",
        "Repo",
    ]
    return headers


def main_row_values(r, include_file_status=True, serial=None):
    """The cell values for one row of the main report table (as display
    strings, matching the table/CSV conventions), plus the raw PR URL (if
    any) so each renderer can turn the "Title / File" cell itself (index
    2) into a hyperlink in its own link syntax, instead of a separate
    trailing link column. `include_file_status` must match whatever was
    passed to main_table_headers so cells line up with headers. `serial`
    should be the matching entry from compute_serial_numbers(rows) (None
    renders as a blank "S.No" cell, for non-PR rows).
    """
    merged = (r["merged_on"] or "")[:10] if r["row_type"] in ("pr", "open_pr") else ""
    title_or_file = r["file_path"] if r["row_type"] in ("file", "open_file") else r["title"]

    def s(v):
        return "" if v is None else str(v)

    cells = [
        s(serial),
        r["user"],
        s(title_or_file),
    ]
    if include_file_status:
        cells.append(s(r["file_status"]))
    cells += [
        merged,
        s(r.get("pr_state")),
        s(r["lines_added"]),
        s(r["lines_removed"]),
        s(r["lines_net"]),
        s(r["lines_total_change"]),
        s(r.get("lines_added_new")),
        s(r.get("lines_removed_new")),
        s(r.get("lines_added_modified")),
        s(r.get("lines_removed_modified")),
        s(r.get("lines_added_test")),
        s(r.get("lines_removed_test")),
        s(r.get("lines_added_production")),
        s(r.get("lines_removed_production")),
        s(r.get("comment_lines_added")),
        s(r.get("comment_lines_removed")),
        s(r.get("source_lines_added")),
        s(r.get("source_lines_removed")),
        s(r.get("blank_lines_added")),
        s(r.get("blank_lines_removed")),
        r["repo"],
    ]
    return cells, r.get("pr_url")


def row_style_class(row_type):
    """CSS class for a row's styling, matching the XLSX fill colors
    (subtotal/total/grand_total shaded blue, file rows shaded grey). None
    for a plain "pr" row.
    """
    return {
        "subtotal": "subtotal",
        "total": "total",
        "grand_total": "grand-total",
        "file": "file-row",
        "open_subtotal": "subtotal",
        "open_total": "total",
        "open_grand_total": "grand-total",
        "open_file": "file-row",
    }.get(row_type)


def module_row_style_class(entry):
    """CSS class for one module_summary_rows entry in the Module Summary
    table: red highlighting for a pre-seeded no-activity module (see
    row_builders.module_row_no_activity), "grand-total" shading for the
    trailing sum row (matching the main table's grand-total styling), or
    None for a plain module row with real activity.
    """
    if entry["no_activity"]:
        return "module-no-activity"
    if entry["module"] == "GRAND TOTAL":
        return "grand-total"
    return None


def module_summary_headers():
    """The columns of the optional per-module LOC summary (only rendered
    when at least one "module" row is present, i.e. `modules:` was
    configured -- see config.load_config). Mirrors the delivered/closed
    split the per-user Delivered (Merged) Summary already applies:
    "Delivered *" is the merged-only subset (what actually shipped for
    this module) and "Closed *" is the closed-only subset. Deliberately
    has no "Worked On" column group: it's always exactly Delivered +
    Closed, so showing it would just restate the other two groups' sum.
    """
    return [
        "Module", "Delivered PRs", "Delivered Files",
        "Delivered Lines Added", "Delivered Lines Removed", "Delivered Lines Net",
        "Closed PRs", "Closed Lines Added", "Closed Lines Removed", "Closed Lines Net",
    ]


def module_summary_rows(rows):
    """"module" rows in the order they appear in `rows` (already
    deterministic from module_stats.build_module_rows: real modules in
    config/first-seen order, "(other)" always last among real rows, then
    any configured module that matched zero files as a trailing
    `no_activity: True` entry), projected onto module_summary_headers'
    column order, followed by a final "GRAND TOTAL" entry summing every
    *real* module (no-activity rows contribute nothing, since their
    fields are None, not 0) -- same pattern as delivered_summary_rows'
    trailing grand total. Shared by render_markdown, render_html, and the
    XLSX "Module Summary" sheet. Returns an empty list (no grand total
    appended either) when there are no "module" rows at all, so callers'
    existing emptiness checks still work unchanged.
    """
    result = [
        {
            "module": r["module"] or "",
            "no_activity": r["module_no_activity"],
            "delivered_prs": r["module_delivered_prs"],
            "delivered_files": r["module_delivered_file_count"],
            "delivered_added": r["module_delivered_lines_added"],
            "delivered_removed": r["module_delivered_lines_removed"],
            "delivered_net": r["module_delivered_lines_net"],
            "closed_prs": r["module_closed_prs"],
            "closed_added": r["module_closed_lines_added"],
            "closed_removed": r["module_closed_lines_removed"],
            "closed_net": r["module_closed_lines_net"],
        }
        for r in rows
        if r["row_type"] == "module"
    ]
    if result:
        fields = [
            "delivered_prs", "delivered_files", "delivered_added", "delivered_removed",
            "delivered_net", "closed_prs", "closed_added", "closed_removed", "closed_net",
        ]
        grand = dict.fromkeys(fields, 0)
        for entry in result:
            if entry["no_activity"]:
                continue
            for f in fields:
                grand[f] += entry[f] or 0
        result.append({"module": "GRAND TOTAL", "no_activity": False, **grand})
    return result


def module_cell(v):
    """Renders a Module Summary numeric cell: the value if present, or the
    literal text "N/A" for a pre-seeded no-activity module row (see
    row_builders.module_row_no_activity) -- distinct from main_row_values'
    `s()` helper's blank-for-None, which is used elsewhere (e.g. the main
    table's merged-only columns on File/PR rows) and must not change,
    since blank there just means "not computed for this row type", not
    "this module has zero recorded activity". Mirrors Rust's
    module_cell_i64/module_cell_u64 (one helper suffices here since Python
    doesn't distinguish signed/unsigned).
    """
    return "N/A" if v is None else str(v)


def delivered_summary_headers():
    """The 10 visible columns of the Delivered (Merged) Summary table (used
    by Markdown/HTML; the XLSX Delivered sheet keeps its own header list
    since it additionally carries "New Lines Added"/"Modified Lines Added"
    as hidden chart-source columns, see xlsx.py). "Production Lines Added"
    and "Test Lines Added" (Production first) sit right after "Delivered
    PRs" per the user's requested order; "New Lines Added"/"Modified Lines
    Added" are dropped from display entirely (still computed in
    delivered_summary_rows for the XLSX/HTML "New vs Modified Lines Added
    by User" chart, via delivered_summary_display_values below).
    """
    return [
        "User", "Delivered PRs", "Production Lines Added", "Test Lines Added",
        "Delivered Lines Added", "Delivered Lines Removed",
        "Delivered Lines Net", "Delivered Total Change",
        "Avg Delivered Lines/PR", "Closed PRs",
    ]


def delivered_summary_display_values(entry):
    """Projects one full delivered_summary_rows() entry (13 fields, including
    the New/Modified Lines Added pair kept only for the New-vs-Modified
    chart and the trailing total-effort figure kept only for the "Share of
    Total Effort (Merged + Closed) by User" chart) onto the 10 visible
    columns/order from delivered_summary_headers: User, Delivered PRs,
    Production Lines Added, Test Lines Added, then the Delivered Lines
    figures, Avg Delivered Lines/PR, Closed PRs.
    """
    (
        user, prs, added, removed, net, total_change, avg_per_pr, closed,
        _new_added, _mod_added, test_added, production_added,
        _total_effort_change,
    ) = entry
    return (user, prs, production_added, test_added, added, removed, net, total_change, avg_per_pr, closed)


def delivered_summary_rows(rows):
    """One row per user's merged-only totals (pulled from each "total" row,
    same source data as the XLSX Delivered sheet), followed by a final
    "GRAND TOTAL" row summing every user. "Avg Delivered Lines/PR" is
    derived here (not stored on the row dict) as delivered_lines_added /
    delivered_prs, guarding divide-by-zero -- a reviewer-workload signal,
    since the same total delivered LOC spread across fewer, larger PRs is
    harder to review than many small ones. The trailing field is each
    user's **total effort** `lines_total_change` (merged + closed combined,
    the same "total" row's headline figure, not the `delivered_*`
    merged-only subset) -- kept only to feed the "Share of Total Effort
    (Merged + Closed) by User" chart, same pattern as the New/Modified
    Lines Added pair above it. Shared by render_markdown and render_html.
    """
    result = []
    # [prs, added, removed, net, total_change, closed, new_added, mod_added,
    # test_added, production_added, total_effort_change];
    # avg_delivered_lines_per_pr is derived from grand[0]/grand[1]
    # afterwards, not accumulated directly (summing per-user averages
    # would be wrong).
    grand = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    for r in rows:
        if r["row_type"] != "total":
            continue
        delivered_prs = r["delivered_prs"] or 0
        delivered_lines_added = r["delivered_lines_added"] or 0
        avg_delivered_lines_per_pr = (
            delivered_lines_added / delivered_prs if delivered_prs > 0 else 0.0
        )
        summable = [
            delivered_prs,
            delivered_lines_added,
            r["delivered_lines_removed"] or 0,
            r["delivered_lines_net"] or 0,
            r["delivered_lines_total_change"] or 0,
            r["closed_prs"] or 0,
            r["lines_added_new"] or 0,
            r["lines_added_modified"] or 0,
            r.get("lines_added_test") or 0,
            r.get("lines_added_production") or 0,
            r["lines_total_change"] or 0,
        ]
        for i, v in enumerate(summable):
            grand[i] += v
        result.append((
            r["user"], *summable[:5], avg_delivered_lines_per_pr, *summable[5:],
        ))
    grand_avg = grand[1] / grand[0] if grand[0] > 0 else 0.0
    result.append(("GRAND TOTAL", *grand[:5], grand_avg, *grand[5:]))
    return result
