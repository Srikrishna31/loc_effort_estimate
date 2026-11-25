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
            "Weighted Change Score Added / Removed / Status",
            "optional (--weighted-loc): a heuristic, lexical weighting of this PR's added/removed lines -- see the dedicated \"Legend (Weighted Change Score)\" block below for the full caveat, unit, and provenance. Merged PR/subtotal/total/grand_total rows only; Markdown/HTML/XLSX/CSV omit these columns entirely when the report has no weighted-loc rows (--weighted-loc wasn't used), and the separate Open/WIP PRs table never scores weighted-loc at all.",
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

/// HTML-only combined legend covering both the Detailed LOC Report table
/// and the separate Open/WIP PRs table in one "Legend" sub-section,
/// instead of rendering `report_legend_columns`/`open_prs_legend_columns`
/// back to back as two near-identical tables -- the two tables share
/// almost every column (same `main_table_headers` shape, just a
/// merged/closed vs. open-only row set), so one legend describing both,
/// with the few genuinely different entries (Merged On, PR State) and
/// Report-only entries (Delivered/Closed summary columns, Weighted
/// Change Score) called out explicitly, is both shorter and less
/// repetitive than duplicating the shared entries verbatim. CSV/JSON/
/// Markdown/XLSX/plain-table still render the two separate legends via
/// `report_legend_columns`/`open_prs_legend_columns` directly -- this is
/// additive, not a replacement for those.
pub(super) fn report_and_open_prs_legend_columns() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "Row types",
            "a PR row (Detailed LOC Report table) is one matched pull request; an OpenPr row (separate Open/WIP PRs table) is one still-open pull request. A File/OpenFile row (only with --file-details) is one file changed within the PR above it; subtotal sums a user's rows within one repo (omitted when the user only has activity in a single repo, since it would then be identical to their TOTAL row); TOTAL sums a user across all repos; GRAND TOTAL sums every user.",
        ),
        (
            "S.No",
            "a per-user serial number, restarting at 1 for each new user and incrementing on PR/OpenPr rows only -- File/OpenFile/subtotal/total/grand_total rows leave this blank, since they aren't a PR entry in their own right.",
        ),
        (
            "User",
            "the PR/file author, or \"GRAND TOTAL\" on the final row.",
        ),
        (
            "Title / File",
            "the PR title (PR/OpenPr rows) or the changed file's path (File/OpenFile rows). On PR/OpenPr rows, this cell is itself a hyperlink straight through to the PR on Bitbucket -- there is no separate \"PR #\"/\"PR Link\" column.",
        ),
        (
            "File Status",
            "how the file changed: added, modified, removed, etc. (File/OpenFile rows only). Omitted entirely when a table has no File/OpenFile rows (--file-details wasn't used), rather than showing it blank on every row.",
        ),
        (
            "Merged On",
            "Detailed LOC Report table: the date the PR merged, YYYY-MM-DD (blank for closed PRs, which never merged). Open/WIP PRs table: the PR's last-updated date instead -- an open PR has no merge date yet, so this is the closest equivalent Bitbucket exposes.",
        ),
        (
            "PR State",
            "Detailed LOC Report table: \"merged\" or \"closed\" (declined). Open/WIP PRs table: always \"open\" (every row in that table already is).",
        ),
        (
            "Lines Added / Lines Removed",
            "lines added/removed by this row (full diffstat). On Detailed LOC Report summary rows, total effort (merged + closed) combined.",
        ),
        ("Lines Net", "Lines Added minus Lines Removed."),
        (
            "Total Change",
            "Lines Added plus Lines Removed — diff volume regardless of direction.",
        ),
        (
            "Added (New Files) / Removed (New Files)",
            "the subset of Lines Added/Removed that came from brand-new files. On the Detailed LOC Report table this is merged-only; blank unless computed.",
        ),
        (
            "Added (Modified Files) / Removed (Modified Files)",
            "the subset from edits to pre-existing files. New + Modified always sum back to Lines Added/Removed. On the Detailed LOC Report table this is merged-only; blank unless computed.",
        ),
        (
            "Added (Test) / Removed (Test)",
            "the subset of Lines Added/Removed in files matching a test-file pattern (test_file_patterns in config, or a built-in default covering common test-naming/test-directory conventions). Independent of the New/Modified split above. On the Detailed LOC Report table this is merged-only; blank unless computed.",
        ),
        (
            "Added (Production) / Removed (Production)",
            "the complement of Added/Removed (Test): everything not matching a test-file pattern. Test + Production always sum back to Lines Added/Removed. On the Detailed LOC Report table this is merged-only; blank unless computed.",
        ),
        (
            "Comment/Source/Blank Lines Added/Removed",
            "--line-stats line classification (independent counters, not nested under New/Modified); blank unless --line-stats is used. On the Detailed LOC Report table this is merged-only.",
        ),
        (
            "Delivered (Merged) PRs/Lines Added/Removed/Net/Total Change",
            "Detailed LOC Report table only, on subtotal/total/grand_total rows: the merged-only subset of the headline PRs/Lines columns -- code that actually shipped. Not applicable to the Open/WIP PRs table (nothing there has shipped yet).",
        ),
        (
            "Closed PRs/Lines Added/Removed/Net/Total Change",
            "Detailed LOC Report table only, on subtotal/total/grand_total rows: the closed-only subset of the headline PRs/Lines columns -- PRs raised but declined. Delivered + Closed always sums back to the headline. Not applicable to the Open/WIP PRs table.",
        ),
        (
            "Weighted Change Score Added / Removed / Status",
            "Detailed LOC Report table only, optional (--weighted-loc): a heuristic, lexical weighting of this PR's added/removed lines -- see the dedicated \"Legend (Weighted Change Score)\" block below for the full caveat, unit, and provenance. The Open/WIP PRs table never scores weighted-loc at all.",
        ),
        (
            "Repo",
            "the repository slug, or \"TOTAL\" on a user's across-repo row. Trails the table.",
        ),
    ]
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
    legend_lines(
        "Legend (LOC Velocity by User):",
        &loc_velocity_legend_columns(),
    )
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

/// Short plain-language orientation for a reader opening the "Weighted
/// Change Breakdown" section for the first time, placed before the tables
/// themselves (not after, like `weighted_loc_breakdown_legend_columns`/
/// `weighted_loc_coefficients_tables` below, which are reference material
/// for once the shape is understood). Answers "what do I look at first
/// and what are the two independent splits" without repeating the
/// column-by-column legend or the required assessment caveat
/// (`weighted_loc_legend`), which already covers those on the Report
/// table section this breakdown supplements.
pub(super) fn weighted_loc_breakdown_orientation() -> Vec<String> {
    vec![
        // XLSX (`write_xlsx_plain_lines`, no `<h4>` heading mechanism of its
        // own) dumps this vec verbatim as its first lines, so this label
        // stays the literal first entry for that renderer; HTML instead
        // supplies its own "How to read this table" `<h4>` and skips this
        // entry (see `render_weighted_loc_breakdown_html`), since baking the
        // label into the first bullet would duplicate the heading.
        "How to read this table:".to_string(),
        "Start with Added Points -- the headline effort-proxy figure; everything else in the row explains how it was built up, not a separate measurement.".to_string(),
        "Formatting/Low/Medium-Low/Medium-High/High/Move/Copy/New Pts describe WHAT KIND of change this was (novelty) and sum exactly to that row's Added Points.".to_string(),
        "Move Pts = content matched to another location in this same PR instead of being charged as both a deletion and a fresh addition -- a code block moved/renamed between files, or a whole file renamed with identical content (git mv, no diff hunk at all).".to_string(),
        "Moved Lines / % PR Moved sit next to Move Pts and show the same moves at RAW (unweighted) size -- use these, not Move Pts, to spot a high-move-volume migration PR whose final effort score is deliberately low.".to_string(),
        "Copy Pts = content matched to a file ELSEWHERE in the repo that nobody touched this run (the optional --copy-detect pass) instead of being charged as brand-new work -- e.g. a boilerplate block copy-pasted in from an untouched module.".to_string(),
        "Copied Lines sits next to Copy Pts and shows the same matches at RAW (unweighted) size, same relationship Moved Lines has to Move Pts.".to_string(),
        "Production/Test/Comment/Doc Pts are a split BY content type of this same row's Added Points. Comment/Doc Pts are always an exact carve-out of it; Production/Test Pts are too at the default factor_production/factor_test (1.0), the same guarantee the eight bucket columns above give -- but if your config tunes factor_production/factor_test away from 1.0, Production + Test + Comment + Doc no longer sums to Added Points exactly (see Coefficients below).".to_string(),
        "Traceability Pts is the one column on this table that stays independent: it counts only tag occurrences inside this PR's own edited diff, scored separately from (not added on top of) Added/Removed Points, and never double-charged against Comment/Doc Pts.".to_string(),
        "Formatting Pts and Traceability Pts read 0.00 on most reports -- expected by design (see Coefficients below), not a bug.".to_string(),
        "Full column definitions and this run's actual coefficients follow below the tables.".to_string(),
    ]
}

/// (column label, description) pairs for the optional "Weighted Change
/// Breakdown" section/sheet (`--weighted-loc`, rendered only in XLSX/HTML
/// -- see `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md`'s Phase 11 "corrected
/// scope": CSV/Markdown never get this section, only the Report table's
/// existing rollup columns + `weighted_loc_legend` disclaimer). One row
/// per PR whose `--weighted-loc` score succeeded or partially succeeded;
/// PRs scored `"unavailable"` are omitted here, same as they render
/// Added/Removed as "N/A" on the main Report table rather than a row of
/// zeros. The eight novelty-bucket columns sum back to that row's own
/// Added Points exactly (barring float rounding) -- a reader can
/// cross-check that breakdown against the headline figure. As of
/// `ALGORITHM_VERSION` 4, Production/Test/Comment/Doc Pts reconcile to
/// Added Points too (an earlier version of this comment claimed the
/// opposite, when these were still priced on a flat, independent
/// per-category weight): each block now routes its own share of its
/// already-computed bucket-weighted points -- the same points folded
/// into Added Points -- across these four categories. Comment/Doc Pts
/// always carve out an exact share of it. Production/Test Pts do too at
/// `factor_production`/`factor_test`'s `1.0` default (the same guarantee
/// the eight bucket columns already give); away from that default
/// (`ALGORITHM_VERSION` 9 onward, a live multiplier -- see `version.rs`'s
/// bump note) they no longer do, by design. Traceability Pts is the one
/// remaining genuinely independent column: a parallel add-on never
/// folded into Added/Removed. See `weighted_loc::summary`'s module doc
/// and `types.rs`'s `ArtifactTotals` doc for the exact routing.
pub(super) fn weighted_loc_breakdown_legend_columns() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "Title / User / Repo",
            "which PR this breakdown is for (the title cell is itself a hyperlink straight through to the PR on Bitbucket), who authored it, and which repo it's in -- or \"GRAND TOTAL\" (User and Repo blank) on the final row summing every PR shown in this table. This table's own heading (\"Merged PRs\"/\"Closed PRs\") already tells you every row's state, so there is no separate PR State column here.",
        ),
        (
            "Production / Test Pts",
            "which part of the codebase the change touched, by content type -- each change unit's share of its own Added Points (the same bucket/complexity-weighted figure, routed here instead of a separate flat weight), split by whether its file matched a test-path pattern, then scaled by factor_production/factor_test (1.0 by default -- see Coefficients below). A moved file's Production/Test Pts are discounted the same way its Added Points are (bucket_move), rather than being priced at full weight. Zero, never blank, when a category had no matching content. At a non-default factor_production/factor_test this column no longer sums to Added Points alongside Comment/Doc Pts -- that is the deliberate effect of tuning it, not a reconciliation bug.",
        ),
        (
            "Formatting / Low / Medium-Low / Medium-High / High / Move / Copy / New Pts",
            "points by novelty bucket (whitespace-only reflow through brand-new code; \"Move\" = content the model matched to another location in this same PR rather than charging as both a deletion and a fresh addition -- either a block of code moved/lightly adapted between files (an adapted move's edited remainder is priced separately, under its own edit-fraction bucket, not under Move) or a whole file renamed with byte-identical content (\"git mv\", no diff hunk at all, scored from the pre-PR snapshot); \"Copy\" = content the optional `--copy-detect` pass matched against a file ELSEWHERE in the repo that nobody touched this run, priced like Move rather than New -- see coefficients below for each bucket's weight). These eight columns sum back to this row's own Added Points exactly. Zero, never blank, when a bucket had no matching content.",
        ),
        (
            "Moved Lines / % PR Moved",
            "the RAW (unweighted) magnitude behind this row's Move Pts -- deliberately not run through bucket_move/complexity, so a high-move-volume PR with a low final Move Pts score (because its content barely changed) still shows up here at full size. \"Moved Lines\" is the raw line count matched/renamed; \"% PR Moved\" is that figure as a share of this PR's total raw touched lines (Moved Lines / total touched lines x 100), so a whole-repo `git mv` migration PR reads as ~100% here even though its Move Pts may be small. 0% (never blank) for a PR with no raw touched lines at all.",
        ),
        (
            "Cross-PR Moved Lines",
            "the subset of this row's own Moved Lines that the optional global cross-PR pass (`--cross-pr-move-detect`) matched against a DIFFERENT PR -- same-repo or cross-repo -- rather than another location within this same PR's own diff; `Moved Lines` minus this column is the in-PR-only (git mv/rename-style) volume. Always 0 when `--cross-pr-move-detect` was not passed for this run. This heuristic match is inherently WEAKER confidence than an in-PR move: it is only a content/token similarity match across two otherwise-unrelated PRs (within a configurable day window), with no guarantee the two edits were actually the same piece of work -- treat a large value here as a signal worth a human second look, not a settled fact, same spirit as this report's other \"not calibrated effort-hours\" caveats.",
        ),
        (
            "Copied Lines",
            "the RAW (unweighted) magnitude behind this row's Copy Pts -- same relationship Moved Lines has to Move Pts, deliberately not run through bucket_copy/complexity. Always 0 when `--copy-detect` was not passed for this run. Like Cross-PR Moved Lines, this is a heuristic near-duplicate content match (shingled/MinHash-matched against the repo's own tree at scan time) rather than a provenance guarantee -- treat a large value here the same way, as a signal worth a human second look.",
        ),
        (
            "Comment / Doc / Traceability Pts",
            "Comment/Doc Pts are carved out of the same change unit's Added Points as Production/Test Pts above, using `factor_comment`/`factor_doc` as a relative split-weight (not a flat per-line score) over the unit's raw content mix -- see coefficients below. Traceability Pts is the one genuinely independent column here: it counts only tag occurrences found in this PR's own edited diff (added/removed/updated tags, scored at `traceability_weight`; a relocated tag scores at the Move bucket weight instead) -- never the rest of the file, and never summed into Added/Removed Points. A line carrying a counted tag is excluded from that same pass's Comment/Doc Pts, so it is never charged twice. Traceability Pts is 0 unless your config sets `effort_weights.traceability.traceability_tag_patterns` -- empty by default, which disables traceability scoring entirely (not \"no matches found\").",
        ),
        (
            "Added Points",
            "this row's Weighted Change Score Added -- same figure as the Report table, repeated here so this sheet/section is self-contained.",
        ),
        (
            "Removed Points",
            "this row's Weighted Change Score Removed -- prices only content deleted with nothing reused/moved elsewhere (an edit's replaced text is priced once, under Added Points, not charged again here). One flat coefficient, never split by bucket or content-type -- see coefficients below.",
        ),
    ]
}

/// One data row's cell values in a `CoefficientsTable`. A thin
/// `Vec<String>` newtype rather than a bare `Vec<String>` so
/// `CoefficientsTable::new` can enforce column-count safety once, at
/// construction, instead of trusting every literal `vec![...]` below
/// (and the XLSX writer that walks cells by column index) to agree with
/// `headers.len()` by eye.
pub(super) struct CoefficientRow(Vec<String>);

impl CoefficientRow {
    pub(super) fn cells(&self) -> &[String] {
        &self.0
    }
}

/// One coefficients sub-table: a title, an optional lead-in sentence,
/// a header row, and one data row per table entry -- the structured
/// counterpart of a single `subTable` call in `Coefficients.elm` (the
/// client-side port of this crate's now-removed `html_coefficients_table`).
pub(super) struct CoefficientsTable {
    pub(super) title: &'static str,
    pub(super) lead_in: Option<String>,
    pub(super) headers: &'static [&'static str],
    pub(super) rows: Vec<CoefficientRow>,
}

impl CoefficientsTable {
    /// Builds a table, asserting every row has exactly as many cells as
    /// `headers` -- a mismatch here is a bug in this file, not reachable
    /// from any external input, so a debug-only assertion (rather than a
    /// `Result`) is enough to catch it long before it reaches a reader.
    fn new(
        title: &'static str,
        lead_in: Option<String>,
        headers: &'static [&'static str],
        rows: Vec<Vec<String>>,
    ) -> Self {
        for row in &rows {
            debug_assert_eq!(
                row.len(),
                headers.len(),
                "CoefficientsTable {title:?}: row has {} cells, headers has {}",
                row.len(),
                headers.len(),
            );
        }
        Self {
            title,
            lead_in,
            headers,
            rows: rows.into_iter().map(CoefficientRow).collect(),
        }
    }
}

/// Structured, tabular counterpart of `weighted_loc_coefficients_legend`
/// above: the actual resolved `EffortWeights` this run used (built-in
/// `Default` merged with any `effort_weights:` config override), laid out
/// as the same six sub-tables `Coefficients.elm`'s client-side view builds
/// (Novelty Bucket Weights, Complexity Multiplier, Content-Type Factors,
/// Removed Points, Traceability Pts, Size Unit) instead of one dense
/// pipe-separated paragraph per category. Used by the XLSX "Weighted
/// Change Breakdown" sheet so its coefficients reference reads as an
/// actual table (Excel autofit/column-width friendly) rather than plain
/// text; CSV/Markdown keep using the paragraph form above since neither
/// has a native table widget worth the extra structure.
pub(super) fn weighted_loc_coefficients_tables(
    w: &crate::weighted_loc::EffortWeights,
) -> Vec<CoefficientsTable> {
    vec![
        CoefficientsTable::new(
            "Novelty Bucket Weights (Added Points)",
            Some("Keyed by edit_fraction, the share of a change unit's tokens that changed.".to_string()),
            &["Bucket", "Weight", "Applies When"],
            vec![
                vec![
                    "Formatting".to_string(),
                    format!("{:.2}", w.buckets.bucket_formatting),
                    "Whitespace/reflow only".to_string(),
                ],
                vec![
                    "Low".to_string(),
                    format!("{:.2}", w.buckets.bucket_low),
                    format!("edit_fraction < {:.0}%", w.buckets.threshold_low * 100.0),
                ],
                vec![
                    "Medium-Low".to_string(),
                    format!("{:.2}", w.buckets.bucket_medium_low),
                    format!("edit_fraction < {:.0}%", w.buckets.threshold_medium_low * 100.0),
                ],
                vec![
                    "Medium-High".to_string(),
                    format!("{:.2}", w.buckets.bucket_medium_high),
                    format!("edit_fraction < {:.0}%", w.buckets.threshold_medium_high * 100.0),
                ],
                vec![
                    "High".to_string(),
                    format!("{:.2}", w.buckets.bucket_high),
                    format!("edit_fraction >= {:.0}%", w.buckets.threshold_medium_high * 100.0),
                ],
                vec![
                    "Move".to_string(),
                    format!("{:.2}", w.buckets.bucket_move),
                    "Whole-file move/rename, reused content".to_string(),
                ],
                vec![
                    "Copy".to_string(),
                    format!("{:.2}", w.buckets.bucket_copy),
                    "Matched verbatim against untouched repo tree (--copy-detect)".to_string(),
                ],
                vec![
                    "New".to_string(),
                    format!("{:.2}", w.buckets.bucket_new),
                    "No match anywhere".to_string(),
                ],
            ],
        ),
        CoefficientsTable::new(
            "Complexity Multiplier",
            Some(format!(
                "Stacks on the bucket weight above; result capped at {:.2}.",
                w.complexity.complexity_cap
            )),
            &["Complexity", "Multiplier"],
            vec![
                vec!["Plain".to_string(), format!("{:.2}", w.complexity.complexity_plain)],
                vec![
                    "Branching".to_string(),
                    format!("{:.2}", w.complexity.complexity_branch),
                ],
                vec!["Nested".to_string(), format!("{:.2}", w.complexity.complexity_nested)],
            ],
        ),
        CoefficientsTable::new(
            "Content-Type Factors",
            Some(
                "Stacks alongside the bucket weight and complexity multiplier (Production/Test/\
                 Comment/Doc/Traceability Pts). Production/Test away from 1.0 breaks the usual \
                 guarantee that Production + Test + Comment + Doc Pts sum to Added Points \
                 exactly -- a deliberate tradeoff, not a bug."
                    .to_string(),
            ),
            &["Factor", "Weight"],
            vec![
                vec![
                    "Production".to_string(),
                    format!("{:.2}", w.content.factor_production),
                ],
                vec!["Test".to_string(), format!("{:.2}", w.content.factor_test)],
                vec!["Comment".to_string(), format!("{:.2}", w.content.factor_comment)],
                vec!["Doc".to_string(), format!("{:.2}", w.content.factor_doc)],
                vec!["Blank".to_string(), format!("{:.2}", w.content.factor_blank)],
            ],
        ),
        CoefficientsTable::new(
            "Removed Points",
            None,
            &["Coefficient", "Weight", "Applies To"],
            vec![vec![
                "removed_content_weight (flat)".to_string(),
                format!("{:.2}", w.content.removed_content_weight),
                "Content deleted with nothing reused/moved elsewhere -- never split by bucket \
                 or content-type."
                    .to_string(),
            ]],
        ),
        CoefficientsTable::new(
            "Traceability Pts",
            None,
            &["Coefficient", "Weight", "Applies To"],
            vec![vec![
                "traceability_weight (per tagged occurrence)".to_string(),
                format!("{:.2}", w.traceability.traceability_weight),
                "Off by default -- empty effort_weights.traceability.traceability_tag_patterns unless your \
                 config sets it."
                    .to_string(),
            ]],
        ),
        CoefficientsTable::new(
            "Size Unit",
            None,
            &["Coefficient", "Value", "Meaning"],
            vec![vec![
                "tokens_per_unit".to_string(),
                format!("{:.2}", w.complexity.tokens_per_unit),
                "Substantive tokens (code with whitespace/most punctuation stripped) = 1.00 \
                 size unit, the quantity every weight/factor above multiplies."
                    .to_string(),
            ]],
        ),
    ]
}

/// Explains the optional "Weighted Change Score" columns (`--weighted-loc`,
/// see `weighted_loc::summary::score_pr`). Gated on `has_weighted_loc_rows`
/// (at least one row carries a computed score) -- unlike the other legend
/// sections above, these columns live on the existing Report table rather
/// than a section of their own, so renderers append this immediately
/// after `report_legend`/`report_legend_columns`'s own legend, not in
/// place of it. Carries the required caveat verbatim from
/// `WEIGHTED_LOC_PLAN_UPDATED.md` (the "Agreed V1 exclusion:
/// understanding/design" assessment caveat) plus the unit, lexical/
/// heuristic, and experimental-coefficients disclaimers, and the model/
/// algorithm-version provenance so a reader can tell which scoring run
/// produced a given number.
pub(super) fn weighted_loc_legend() -> Vec<String> {
    vec![
        "Legend (Weighted Change Score):".to_string(),
        "  Weighted Change Score Added / Removed: a heuristic, lexical (not semantic) weighting of the PR's added/removed lines by file type, change shape, and other surface signals visible in the diff -- a relative effort PROXY, not a measurement of actual effort. The unit is points, not person-hours/days/story points; there is no supported conversion from points to hours/days.".to_string(),
        "  Weighted Change Score Status: \"ok\" (scored normally), \"partial\" (the diff was truncated, a fetch degraded, or a snapshot file failed to fetch -- the score likely understates the change), or \"unavailable\" (no usable diff/summary was found for this PR; Added/Removed render as \"N/A\", never 0, since 0 would misreport \"no effort\" as a fact rather than \"not measured\").".to_string(),
        "  Required assessment caveat: This assessment excludes effort spent understanding existing behavior, investigating problems, analyzing impact, and designing the solution. Weighted change points are not recorded effort. Changes requiring substantial investigation or design may be significantly underestimated by a later conversion of these points to hours.".to_string(),
        "  Other activities, such as verification execution, review, and external integration, are unknown unless supported by separate evidence or supplied effort. Their absence from a diff must never be interpreted as zero effort.".to_string(),
        format!(
            "  Model/version: coefficients are experimental and may change release to release; computed by model \"{}\", algorithm version {} (see weighted_loc::version) -- do not compare scores across releases with different values here.",
            crate::weighted_loc::MODEL_ID,
            crate::weighted_loc::ALGORITHM_VERSION,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weighted_loc_legend_carries_the_required_assessment_caveat_verbatim() {
        let text = weighted_loc_legend().join("\n");
        assert!(text.contains(
            "Weighted change points are not recorded effort. Changes requiring substantial \
             investigation or design may be significantly underestimated by a later conversion \
             of these points to hours."
        ));
        assert!(
            text.contains("Their absence from a diff must never be interpreted as zero effort.")
        );
    }

    #[test]
    fn weighted_loc_legend_states_units_and_heuristic_disclaimers() {
        let text = weighted_loc_legend().join("\n");
        assert!(text.contains("points, not person-hours/days"));
        assert!(text.contains("heuristic, lexical"));
        assert!(text.contains("experimental"));
    }

    #[test]
    fn weighted_loc_legend_reports_model_and_algorithm_version_provenance() {
        let text = weighted_loc_legend().join("\n");
        assert!(text.contains(crate::weighted_loc::MODEL_ID));
        assert!(text.contains(&crate::weighted_loc::ALGORITHM_VERSION.to_string()));
    }

    #[test]
    fn report_legend_columns_documents_weighted_change_score() {
        assert!(
            report_legend_columns()
                .iter()
                .any(|(label, _)| *label == "Weighted Change Score Added / Removed / Status")
        );
    }
}
