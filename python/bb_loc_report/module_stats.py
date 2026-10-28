"""Build the optional per-module LOC summary ("module" row-type rows): a
flat total, across every tracked user/repo's PRs, of lines added/removed
grouped by which configured module (see
filters.build_module_matchers/classify_module) a changed file's path
matched. Tracks merged (delivered) and closed PRs in separate running
totals, mirroring the delivered/closed split row_builders.summary_row
already applies to subtotal/total/grand_total rows, so each module row
carries a delivered/closed/total breakdown rather than merged-only
totals. Pure post-processing over the already-scanned pr_rows -- no new
API calls, no scan.py changes. Returns an empty list (no module section at
all) when `matchers` is empty, i.e. `modules:` wasn't configured, keeping
the feature fully opt-in/backward compatible. Mirrors the Rust
`module_stats.rs`.
"""
from .filters import OTHER_MODULE, classify_module
from .row_builders import module_row, module_row_no_activity


def _new_entry() -> dict:
    return {
        "delivered": {"prs": set(), "file_count": 0, "added": 0, "removed": 0},
        "closed": {"prs": set(), "file_count": 0, "added": 0, "removed": 0},
    }


def build_module_rows(pr_rows: dict, matchers: list[tuple[str, list[str]]]) -> list[dict]:
    """Walk every user/repo's merged and closed PRs and fold each changed
    file into its classified module's running totals, keeping separate
    delivered (merged) and closed buckets per module. Module rows are
    emitted in the order modules were first encountered while walking the
    data (stable and deterministic given `pr_rows`' iteration order),
    except OTHER_MODULE (the catch-all bucket for files matching no
    configured rule), which is always moved to the end regardless of when
    it was first seen -- it's a leftover bucket, not a configured module,
    so it reads better trailing the real ones. An empty `matchers` list
    makes this a no-op, returning [].

    After every module with real activity is emitted, any configured
    module (`matchers`, in config order) that matched zero files anywhere
    in the data is appended as a trailing "no activity" row (see
    row_builders.module_row_no_activity), so a configured module always
    shows up in the Module Summary rather than silently vanishing just
    because no tracked user happened to touch it. These trailing rows sit
    after every real module row (OTHER_MODULE included, since it's never
    one of these synthetic rows) and the caller
    (emit.shared.module_summary_rows) appends the GRAND TOTAL after all
    of this, computed from the real rows only.
    """
    if not matchers:
        return []

    order = []
    accum = {}  # module -> {"delivered": {...}, "closed": {...}}

    for per_repo in pr_rows.values():
        for repo, prs in per_repo.items():
            for pr in prs:
                if pr["state"] == "merged":
                    bucket_key = "delivered"
                elif pr["state"] == "closed":
                    bucket_key = "closed"
                else:
                    continue
                for f in pr["files"]:
                    module = classify_module(f["path"], matchers)
                    if module not in accum:
                        order.append(module)
                        accum[module] = _new_entry()
                    entry = accum[module][bucket_key]
                    entry["prs"].add((repo, pr["id"]))
                    entry["file_count"] += 1
                    entry["added"] += f["lines_added"]
                    entry["removed"] += f["lines_removed"]

    if OTHER_MODULE in order:
        order.remove(OTHER_MODULE)
        order.append(OTHER_MODULE)

    rows = []
    for module in order:
        d = accum[module]["delivered"]
        c = accum[module]["closed"]
        rows.append(
            module_row(
                module,
                len(d["prs"]), d["file_count"], d["added"], d["removed"],
                len(c["prs"]), c["file_count"], c["added"], c["removed"],
            )
        )

    # Any configured module that never matched a single file isn't in
    # `rows` at all yet (it was never inserted into `order`, since that
    # only grows as files are classified) -- pre-seed it as a trailing
    # "no activity" row, in config order, after every real row.
    seen = {r["module"] for r in rows}
    for name, _patterns in matchers:
        if name not in seen:
            rows.append(module_row_no_activity(name))
    return rows
