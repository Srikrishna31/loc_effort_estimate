//! (column label, description) pairs describing every output column, split
//! into three sets matching the three tables every renderer produces (the
//! Delivered (Merged) Summary, the main Report, and the optional Module
//! Summary): each table gets its own legend, covering only the columns
//! that table actually shows, placed immediately after it (table footer,
//! Markdown/HTML `## .. Legend` sub-section, or XLSX legend block offset
//! below-and-right of that same sheet's table) rather than one combined
//! legend covering every column across every table.

/// (column label, description) pairs for the main Report table/sheet:
/// `Row types` plus every column in `main_table_headers`, plus `PR Link`
/// (CSV/JSON only, but explains the "Title / File" hyperlink convention
/// every other renderer uses instead). Shared by the table footer legend,
/// the Markdown/HTML "Report" section's own Legend sub-section, and the
/// XLSX "LOC Report" sheet's embedded legend.
pub(super) fn report_legend_columns() -> Vec<(&'static str, &'static str)> {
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
            "the merged-only subset of the headline PRs/Lines columns: code that actually shipped. Only populated on subtotal/total/grand_total rows. CSV/JSON/table only -- Markdown/HTML/XLSX break this out into its own Delivered (Merged) Summary table/sheet instead (see its own legend).",
        ),
        (
            "Closed PRs/Lines Added/Removed/Net/Total Change",
            "the closed-only subset of the headline PRs/Lines columns: PRs raised but declined. Only populated on subtotal/total/grand_total rows. CSV/JSON/table only -- Markdown/HTML/XLSX surface the closed PR count on the Delivered (Merged) Summary table/sheet instead (see its own legend). Delivered + Closed always sums back to the headline.",
        ),
        (
            "Repo",
            "the repository slug, or \"TOTAL\" on a user's across-repo row. Trails the main report table (CSV/JSON/table keep it right after User).",
        ),
        (
            "PR Link",
            "Bitbucket's web URL for the PR (PR rows only). CSV/JSON only, as its own field (pr_url); the plain table view prints it on its own line under the PR. Markdown/HTML/XLSX have no separate PR Link field/column — the \"Title / File\" cell/column is the hyperlink instead.",
        ),
    ]
}

/// (column label, description) pairs for the Delivered (Merged) Summary
/// table/sheet: one row per user's merged-only totals, so every entry here
/// describes a column of `delivered_summary_headers`/the XLSX "Delivered"
/// sheet, nothing from the Report or Module Summary tables.
pub(super) fn delivered_legend_columns() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "User",
            "the PR author this row's merged-only totals are for, or \"GRAND TOTAL\" on the final row summing every user.",
        ),
        (
            "Delivered PRs",
            "count of this user's merged pull requests (code that actually shipped) across every repo.",
        ),
        (
            "Production Lines Added / Test Lines Added",
            "the split of Delivered Lines Added between files matching a test-file pattern and everything else. Test + Production always sum back to Delivered Lines Added.",
        ),
        (
            "Delivered Lines Added / Delivered Lines Removed",
            "lines added/removed across this user's merged PRs only (declined/closed PRs are excluded).",
        ),
        (
            "Delivered Lines Net",
            "Delivered Lines Added minus Delivered Lines Removed.",
        ),
        (
            "Delivered Total Change",
            "Delivered Lines Added plus Delivered Lines Removed — merged-only diff volume regardless of direction.",
        ),
        (
            "Avg Delivered Lines/PR",
            "average Delivered Lines Added per PR, per user (Delivered Lines Added ÷ Delivered PRs) — flags reviewer workload, since the same total delivered LOC spread across fewer, larger PRs is harder to review.",
        ),
        (
            "Closed PRs",
            "count of this user's closed (declined) pull requests — raised but never merged.",
        ),
    ]
}

/// (column label, description) pairs for the optional Module Summary
/// table/sheet (only rendered when `modules:` is configured): every entry
/// here describes a column of `module_summary_headers`, plus the
/// pre-seeded "no activity" row convention (`Row::module_no_activity`).
pub(super) fn module_legend_columns() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "Module",
            "the configured module name (see `modules:` in config), the built-in \"(other)\" catch-all for files that matched no configured module (always last among real modules), or \"GRAND TOTAL\" on the final row summing every module with real activity.",
        ),
        (
            "Delivered PRs / Delivered Files",
            "the count of merged pull requests/changed files that touched this module (merged-only).",
        ),
        (
            "Delivered Lines Added / Delivered Lines Removed / Delivered Lines Net",
            "lines added/removed/net in this module across merged pull requests only.",
        ),
        (
            "Closed PRs",
            "count of closed (declined) pull requests that touched this module.",
        ),
        (
            "Closed Lines Added / Closed Lines Removed / Closed Lines Net",
            "lines added/removed/net in this module across closed pull requests only.",
        ),
        (
            "N/A row (no activity)",
            "a configured module that matched zero files is still listed (rather than silently dropped), with every numeric column shown as \"N/A\" and the row highlighted in red (\"[NO ACTIVITY]\" tag in the plain table) — distinct from a real module whose activity happens to be zero, since that case still shows actual 0 values.",
        ),
    ]
}

/// A short explanation of every Report-table column, appended once after
/// the grand total in the plain-text table renderer. The headline figures
/// on every subtotal/total/grand_total row are merged+closed combined
/// ("effort"), which is easy to misread as "what shipped" — this spells
/// out the full column-by-column meaning so a reader doesn't have to
/// guess.
pub(super) fn report_legend() -> Vec<String> {
    legend_lines("Legend:", &report_legend_columns())
}

/// Same as `report_legend`, but for the merged-only delivered/closed
/// figures the plain-text table prints inline within each subtotal/total/
/// grand_total block (the plain table has no separate "Delivered Summary"
/// section to follow, unlike Markdown/HTML/XLSX, so this legend trails
/// directly after `report_legend`'s).
pub(super) fn delivered_legend() -> Vec<String> {
    legend_lines(
        "Legend (Delivered/Closed Summary):",
        &delivered_legend_columns(),
    )
}

/// Same as `report_legend`, but for the optional Module Summary section.
pub(super) fn module_legend() -> Vec<String> {
    legend_lines("Legend (Module Summary):", &module_legend_columns())
}

/// (column label, description) pairs for the separate "Open/WIP PRs"
/// table (on by default; `--no-open-prs` disables it entirely): the same
/// column layout as the main Report table (see `report_legend_columns`),
/// since an open PR gets the same full diffstat treatment, minus the
/// Report-only row-type/Delivered/Closed/PR-Link entries that don't apply
/// -- every row here is already "open", a single bucket, and open PRs
/// have no merged/closed split to break out.
pub(super) fn open_prs_legend_columns() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "Row types",
            "an OpenPr row is one still-open (not merged, not closed) pull request; an OpenFile row (only with --file-details) is one file changed within the PR above it; subtotal sums a user's open PRs within one repo (omitted when the user only has open-PR activity in a single repo, since it would then be identical to their TOTAL row); TOTAL sums a user's open PRs across all repos; GRAND TOTAL sums every user's open PRs.",
        ),
        (
            "S.No",
            "Markdown/HTML/XLSX only: a per-user serial number, restarting at 1 for each new user and incrementing on OpenPr rows only -- OpenFile/subtotal/total/grand_total rows leave this blank, since they aren't a PR entry in their own right.",
        ),
        (
            "User",
            "the PR/file author, or \"GRAND TOTAL\" on the final row.",
        ),
        (
            "Title / File",
            "the PR title (OpenPr rows) or the changed file's path (OpenFile rows). On OpenPr rows (Markdown/HTML/XLSX only), this cell is itself a hyperlink straight through to the PR on Bitbucket.",
        ),
        (
            "File Status",
            "how the file changed: added, modified, removed, etc. (OpenFile rows only). Markdown/HTML/XLSX omit this column entirely when the table has no OpenFile rows (--file-details wasn't used).",
        ),
        (
            "Merged On",
            "the PR's last-updated date, YYYY-MM-DD (OpenPr rows only) -- an open PR has no merge date yet, so this is the closest equivalent Bitbucket exposes.",
        ),
        ("PR State", "always \"open\" (OpenPr/OpenFile rows only)."),
        (
            "Lines Added / Lines Removed",
            "lines added/removed by this row (full diffstat, same as the Report table).",
        ),
        ("Lines Net", "Lines Added minus Lines Removed."),
        (
            "Total Change",
            "Lines Added plus Lines Removed — diff volume regardless of direction.",
        ),
        (
            "Added (New Files) / Removed (New Files)",
            "the subset of Lines Added/Removed that came from brand-new files.",
        ),
        (
            "Added (Modified Files) / Removed (Modified Files)",
            "the subset from edits to pre-existing files. New + Modified always sum back to Lines Added/Removed.",
        ),
        (
            "Added (Test) / Removed (Test)",
            "the subset of Lines Added/Removed in files matching a test-file pattern (test_file_patterns in config, or a built-in default).",
        ),
        (
            "Added (Production) / Removed (Production)",
            "the complement of Added/Removed (Test): everything not matching a test-file pattern. Test + Production always sum back to Lines Added/Removed.",
        ),
        (
            "Comment/Source/Blank Lines Added/Removed",
            "--line-stats line classification; blank unless --line-stats is used.",
        ),
        (
            "Repo",
            "the repository slug, or \"TOTAL\" on a user's across-repo row.",
        ),
        (
            "PR Link",
            "Bitbucket's web URL for the PR (OpenPr rows only). CSV/JSON only, as its own field (pr_url); the plain table view prints it on its own line under the PR. Markdown/HTML/XLSX have no separate PR Link field/column — the \"Title / File\" cell/column is the hyperlink instead.",
        ),
    ]
}

/// Same as `report_legend`, but for the optional Open/WIP PRs section.
pub(super) fn open_prs_legend() -> Vec<String> {
    legend_lines("Legend (Open/WIP PRs):", &open_prs_legend_columns())
}

/// (column label, description) pairs for the optional "LOC Velocity"
/// pivot sheet/section (see `loc_velocity_stats::build_loc_velocity_rows`,
/// CLI `--bucket` feature): one row per user, four columns (PRs Opened /
/// PRs Merged / Added / Removed) per time bucket. Rendered in both the
/// XLSX renderer (see `emit::xlsx::mod`'s "LOC Velocity" sheet) and the
/// plain-table renderer's own "LOC Velocity by User" section --
/// Markdown/HTML still have no section of their own for it, mirroring
/// the "Monthly Trends has no table" rule there.
pub(super) fn loc_velocity_legend() -> Vec<String> {
    legend_lines("Legend (LOC Velocity by User):", &loc_velocity_legend_columns())
}

pub(super) fn loc_velocity_legend_columns() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "User",
            "every tracked user appears once per bucket (zero-filled), same as the dashboard's own pivot.",
        ),
        (
            "<bucket> PRs Opened",
            "how many PRs this user raised in that bucket, by created_on -- includes PRs still open today, same \"opened\" rule as Monthly Trends.",
        ),
        (
            "<bucket> PRs Merged",
            "how many of this user's PRs were merged in that bucket, by merged_on. Declined (closed) PRs never count here.",
        ),
        (
            "<bucket> Added / <bucket> Removed",
            "one pair of columns per time bucket (\"YYYY-MM\" for --bucket month, ISO 8601 \"YYYY-Www\" for --bucket week): this user's merged-only lines added/removed in that bucket. Declined (closed) PRs never count -- only code that actually shipped.",
        ),
    ]
}

/// Same as `report_legend`, but for the optional "High-Churn Files"
/// section (`--file-churn`, see `churn_stats::build_churn_file_rows`).
pub(super) fn churn_legend() -> Vec<String> {
    legend_lines("Legend (High-Churn Files):", &churn_legend_columns())
}

/// (column label, description) pairs for the optional "High-Churn Files"
/// section/sheet (only rendered when `--file-churn` was passed): one
/// ranked row per changed file across every matched merged+closed PR,
/// sorted descending by churn percentage, with no threshold/top-N cap --
/// every changed file is included; renderers wrap this in a collapsed-by-
/// default control (HTML `<details>`, Markdown's GFM `<details>`
/// passthrough) so it doesn't overwhelm the rest of the report.
pub(super) fn churn_legend_columns() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "File",
            "the changed file's path. Markdown/HTML/XLSX make this cell itself a hyperlink straight through to the PR that touched it (same \"cell is the PR link\" convention as the Report table's \"Title / File\" column).",
        ),
        (
            "Churn %",
            "(Lines Added + Lines Removed) / Pre-PR Lines x 100 -- the share of the file's pre-PR size touched by this PR. A binary file or a rename with no content change always shows 0%, never blank/N/A, since there's no trackable change to measure. A brand-new file (no pre-PR version) shows 100% rather than a divide-by-zero.",
        ),
        (
            "Pre-PR Lines",
            "the file's line count immediately before this PR (fetched from the PR's destination/base commit) -- 0 for a brand-new file or an untrackable/binary file.",
        ),
        (
            "Lines Added / Lines Removed / Total Change",
            "this PR's diffstat for this file -- same figures as the Report table's File rows.",
        ),
        (
            "PR # / PR State / User / Repo",
            "which PR touched this file, its state (\"merged\" or \"closed\"), who authored it, and which repo it's in -- the same file can appear more than once if more than one PR touched it.",
        ),
    ]
}

fn legend_lines(header: &str, columns: &[(&'static str, &'static str)]) -> Vec<String> {
    let mut lines = vec![header.to_string()];
    for (label, desc) in columns {
        lines.push(format!("  {label}: {desc}"));
    }
    lines
}
