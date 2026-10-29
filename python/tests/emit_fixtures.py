"""Shared sample row data for emit/ renderer tests, mirroring the Rust
`test_fixtures.rs` shape: two users, one PR with file-detail rows, a
subtotal, per-user totals with a delivered/closed split, and a grand
total.
"""


def base_row(row_type, user):
    """Public, reusable base row for individual tests that need to build a
    one-off row (e.g. a "module" row) on top of the common defaults, same
    shape as the Rust `test_fixtures::base_row`.
    """
    return {
        "row_type": row_type,
        "user": user,
        "repo": "eve",
        "pr_id": None,
        "title": None,
        "merged_on": None,
        "pr_state": None,
        "pr_url": None,
        "file_path": None,
        "file_status": None,
        "prs": None,
        "lines_added": 0,
        "lines_removed": 0,
        "lines_net": 0,
        "lines_total_change": 0,
        "lines_added_new": None,
        "lines_removed_new": None,
        "lines_added_modified": None,
        "lines_removed_modified": None,
        "lines_added_test": None,
        "lines_removed_test": None,
        "lines_added_production": None,
        "lines_removed_production": None,
        "comment_lines_added": None,
        "comment_lines_removed": None,
        "source_lines_added": None,
        "source_lines_removed": None,
        "blank_lines_added": None,
        "blank_lines_removed": None,
        "closed_prs": None,
        "closed_lines_added": None,
        "closed_lines_removed": None,
        "closed_lines_net": None,
        "closed_lines_total_change": None,
        "delivered_prs": None,
        "delivered_lines_added": None,
        "delivered_lines_removed": None,
        "delivered_lines_net": None,
        "delivered_lines_total_change": None,
        "module": None,
        "module_prs": None,
        "module_file_count": None,
        "module_delivered_prs": None,
        "module_delivered_file_count": None,
        "module_delivered_lines_added": None,
        "module_delivered_lines_removed": None,
        "module_delivered_lines_net": None,
        "module_delivered_lines_total_change": None,
        "module_closed_prs": None,
        "module_closed_file_count": None,
        "module_closed_lines_added": None,
        "module_closed_lines_removed": None,
        "module_closed_lines_net": None,
        "module_closed_lines_total_change": None,
        "module_no_activity": False,
    }


_base_row = base_row


def sample_rows():
    rows = []

    pr = _base_row("pr", "Krishna Addepalli")
    pr.update(
        pr_id=101,
        title="Fix sensor fusion race condition",
        merged_on="2026-09-10T12:00:00Z",
        pr_url="https://bitbucket.org/aevainc/eve/pull-requests/101",
        pr_state="merged",
        lines_added=60, lines_removed=4, lines_net=56, lines_total_change=64,
        lines_added_new=50, lines_removed_new=0,
        lines_added_modified=10, lines_removed_modified=4,
        lines_added_test=15, lines_removed_test=1,
        lines_added_production=45, lines_removed_production=3,
        comment_lines_added=8, comment_lines_removed=1,
        source_lines_added=45, source_lines_removed=3,
        blank_lines_added=7, blank_lines_removed=0,
    )
    rows.append(pr)

    file1 = _base_row("file", "Krishna Addepalli")
    file1.update(
        pr_id=101, file_path="src/new_file.py", file_status="added", pr_state="merged",
        lines_added=50, lines_removed=0, lines_net=50, lines_total_change=50,
    )
    rows.append(file1)

    file2 = _base_row("file", "Krishna Addepalli")
    file2.update(
        pr_id=101, file_path="src/existing.py", file_status="modified", pr_state="merged",
        lines_added=10, lines_removed=4, lines_net=6, lines_total_change=14,
    )
    rows.append(file2)

    subtotal = _base_row("subtotal", "Krishna Addepalli")
    subtotal.update(
        prs=3, lines_added=155, lines_removed=47, lines_net=108, lines_total_change=202,
        lines_added_new=50, lines_removed_new=0,
        lines_added_modified=100, lines_removed_modified=45,
        lines_added_test=30, lines_removed_test=3,
        lines_added_production=120, lines_removed_production=42,
        delivered_prs=2, delivered_lines_added=150, delivered_lines_removed=45,
        delivered_lines_net=105, delivered_lines_total_change=195,
        closed_prs=1, closed_lines_added=5, closed_lines_removed=2,
        closed_lines_net=3, closed_lines_total_change=7,
    )
    rows.append(subtotal)

    total_krishna = _base_row("total", "Krishna Addepalli")
    total_krishna.update(
        repo="TOTAL",
        prs=3, lines_added=155, lines_removed=47, lines_net=108, lines_total_change=202,
        lines_added_new=50, lines_removed_new=0,
        lines_added_modified=100, lines_removed_modified=45,
        lines_added_test=30, lines_removed_test=3,
        lines_added_production=120, lines_removed_production=42,
        delivered_prs=2, delivered_lines_added=150, delivered_lines_removed=45,
        delivered_lines_net=105, delivered_lines_total_change=195,
        closed_prs=1, closed_lines_added=5, closed_lines_removed=2,
        closed_lines_net=3, closed_lines_total_change=7,
    )
    rows.append(total_krishna)

    total_bhargav = _base_row("total", "Bhargav Nammi")
    total_bhargav.update(
        repo="TOTAL",
        prs=0,
        lines_added_new=0, lines_removed_new=0,
        lines_added_modified=0, lines_removed_modified=0,
        lines_added_test=0, lines_removed_test=0,
        lines_added_production=0, lines_removed_production=0,
        delivered_prs=0, delivered_lines_added=0, delivered_lines_removed=0,
        delivered_lines_net=0, delivered_lines_total_change=0,
        closed_prs=0, closed_lines_added=0, closed_lines_removed=0,
        closed_lines_net=0, closed_lines_total_change=0,
    )
    rows.append(total_bhargav)

    grand_total = _base_row("grand_total", "GRAND TOTAL")
    grand_total.update(
        repo="TOTAL",
        prs=3, lines_added=155, lines_removed=47, lines_net=108, lines_total_change=202,
        lines_added_new=50, lines_removed_new=0,
        lines_added_modified=100, lines_removed_modified=45,
        lines_added_test=30, lines_removed_test=3,
        lines_added_production=120, lines_removed_production=42,
        comment_lines_added=8, comment_lines_removed=1,
        source_lines_added=130, source_lines_removed=40,
        blank_lines_added=12, blank_lines_removed=4,
        delivered_prs=2, delivered_lines_added=150, delivered_lines_removed=45,
        delivered_lines_net=105, delivered_lines_total_change=195,
        closed_prs=1, closed_lines_added=5, closed_lines_removed=2,
        closed_lines_net=3, closed_lines_total_change=7,
    )
    rows.append(grand_total)

    return rows


def sample_open_rows():
    """A small set of Open/WIP PRs rows (one "open_pr", one "open_file"
    beneath it, an "open_total", and an "open_grand_total"), appended to a
    base sample_rows() list by tests that want to exercise the separate
    "Open/WIP PRs" section without otherwise altering sample_rows().
    Mirrors the Rust `test_fixtures::sample_open_rows`.
    """
    rows = []

    open_pr = _base_row("open_pr", "Krishna Addepalli")
    open_pr.update(
        pr_id=202,
        title="WIP: refactor telemetry pipeline",
        merged_on="2026-10-01T09:00:00Z",
        pr_url="https://bitbucket.org/aevainc/eve/pull-requests/202",
        pr_state="open",
        lines_added=30, lines_removed=2, lines_net=28, lines_total_change=32,
        lines_added_new=25, lines_removed_new=0,
        lines_added_modified=5, lines_removed_modified=2,
        lines_added_test=5, lines_removed_test=0,
        lines_added_production=25, lines_removed_production=2,
    )
    rows.append(open_pr)

    open_file = _base_row("open_file", "Krishna Addepalli")
    open_file.update(
        pr_id=202, file_path="src/telemetry.py", file_status="modified", pr_state="open",
        lines_added=30, lines_removed=2, lines_net=28, lines_total_change=32,
    )
    rows.append(open_file)

    open_total = _base_row("open_total", "Krishna Addepalli")
    open_total.update(
        repo="TOTAL",
        prs=1, lines_added=30, lines_removed=2, lines_net=28, lines_total_change=32,
        lines_added_new=25, lines_removed_new=0,
        lines_added_modified=5, lines_removed_modified=2,
        lines_added_test=5, lines_removed_test=0,
        lines_added_production=25, lines_removed_production=2,
    )
    rows.append(open_total)

    open_grand_total = _base_row("open_grand_total", "GRAND TOTAL")
    open_grand_total.update(
        repo="TOTAL",
        prs=1, lines_added=30, lines_removed=2, lines_net=28, lines_total_change=32,
        lines_added_new=25, lines_removed_new=0,
        lines_added_modified=5, lines_removed_modified=2,
        lines_added_test=5, lines_removed_test=0,
        lines_added_production=25, lines_removed_production=2,
    )
    rows.append(open_grand_total)

    return rows
