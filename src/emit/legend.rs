//! (column label, description) pairs describing every output column, used
//! by the table footer, the Markdown/HTML Legend section, and the XLSX
//! Legend sheet so all four stay in sync.

/// (column label, description) pairs covering every column in the report,
/// in the same order they appear in the table/CSV/XLSX output. Shared by
/// the table legend (joined into "Label: description" lines) and the XLSX
/// Legend sheet (laid out as a two-column table), so the two stay in sync.
pub(super) fn legend_columns() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "Row types",
            "a PR row is one matched pull request; a File row (only with --file-details) is one file changed within the PR above it; subtotal sums a user's PRs within one repo (omitted when the user only has activity in a single repo, since it would then be identical to their TOTAL row); TOTAL sums a user across all repos; GRAND TOTAL sums every user.",
        ),
        (
            "S.No",
            "Markdown/HTML/XLSX only: a per-user serial number, restarting at 1 for each new user and incrementing on PR rows only -- File/subtotal/total/grand_total rows leave this blank, since they aren't a PR entry in their own right.",
        ),
        (
            "User",
            "the PR/file author, or \"GRAND TOTAL\" on the final row.",
        ),
        (
            "Title / File",
            "the PR title (PR rows) or the changed file's path (File rows). On PR rows (Markdown/HTML/XLSX only), this cell is itself a hyperlink straight through to the PR on Bitbucket -- there is no separate \"PR #\"/\"PR Link\" column.",
        ),
        (
            "File Status",
            "how the file changed: added, modified, removed, etc. (File rows only). Markdown/HTML/XLSX omit this column entirely when the report has no File rows (--file-details wasn't used), rather than showing it blank on every row.",
        ),
        (
            "Merged On",
            "the date the PR merged, YYYY-MM-DD (PR rows only; blank for closed PRs, which never merged).",
        ),
        (
            "PR State",
            "\"merged\" or \"closed\" (declined) (PR/File rows only).",
        ),
        (
            "PRs",
            "pull request count. On the Delivered (Merged) Summary table/sheet only -- the main report table dropped this column since every row there is already one PR/file/summary entry; Repo there instead doubles as a row-type cue (\"TOTAL\" on across-repo rows).",
        ),
        (
            "Repo",
            "the repository slug, or \"TOTAL\" on a user's across-repo row. Trails the main report table (CSV/JSON/table keep it right after User).",
        ),
        (
            "Lines Added / Lines Removed",
            "lines added/removed by this row. On summary rows, total effort (merged + closed) combined.",
        ),
        ("Lines Net", "Lines Added minus Lines Removed."),
        (
            "Total Change",
            "Lines Added plus Lines Removed — diff volume regardless of direction.",
        ),
        (
            "Added (New Files) / Removed (New Files)",
            "the subset of Lines Added/Removed that came from brand-new files. Merged-only; blank unless computed.",
        ),
        (
            "Added (Modified Files) / Removed (Modified Files)",
            "the subset from edits to pre-existing files. New + Modified always sum back to Lines Added/Removed. Merged-only; blank unless computed.",
        ),
        (
            "Added (Test) / Removed (Test)",
            "the subset of Lines Added/Removed in files matching a test-file pattern (test_file_patterns in config, or a built-in default covering common test-naming/test-directory conventions). Independent of the New/Modified split above (both are computed from the same file list, not nested). Merged-only; blank unless computed.",
        ),
        (
            "Added (Production) / Removed (Production)",
            "the complement of Added/Removed (Test): everything not matching a test-file pattern. Test + Production always sum back to Lines Added/Removed. Merged-only; blank unless computed.",
        ),
        (
            "Comment/Source/Blank Lines Added/Removed",
            "--line-stats line classification (independent counters, not nested under New/Modified). Merged-only; blank unless --line-stats is used.",
        ),
        (
            "Delivered (Merged) PRs/Lines Added/Removed/Net/Total Change",
            "the merged-only subset of the headline PRs/Lines columns: code that actually shipped. Only populated on subtotal/total/grand_total rows (CSV/JSON/table only — the XLSX LOC Report sheet omits these columns in favor of the separate Delivered sheet, one row per user).",
        ),
        (
            "Avg Delivered Lines/PR",
            "average Delivered Lines Added per PR, per user (Delivered Lines Added ÷ Delivered PRs) — flags reviewer workload, since the same total delivered LOC spread across fewer, larger PRs is harder to review. On the Delivered (Merged) Summary table/sheet only.",
        ),
        (
            "Closed PRs/Lines Added/Removed/Net/Total Change",
            "the closed-only subset of the headline PRs/Lines columns: PRs raised but declined. Only populated on subtotal/total/grand_total rows (CSV/JSON/table only — omitted from the XLSX LOC Report sheet). Delivered + Closed always sums back to the headline.",
        ),
        (
            "PR Link",
            "Bitbucket's web URL for the PR (PR rows only). CSV/JSON only, as its own field (pr_url); the plain table view prints it on its own line under the PR. Markdown/HTML/XLSX have no separate PR Link field/column — the \"Title / File\" cell/column is the hyperlink instead.",
        ),
    ]
}

/// A short explanation of every column, appended once after the grand
/// total. The headline figures on every subtotal/total/grand_total row are
/// merged+closed combined ("effort"), which is easy to misread as "what
/// shipped" — this spells out the full column-by-column meaning so a
/// reader doesn't have to guess.
pub(super) fn legend() -> Vec<String> {
    let mut lines = vec!["Legend:".to_string()];
    for (label, desc) in legend_columns() {
        lines.push(format!("  {label}: {desc}"));
    }
    lines
}
