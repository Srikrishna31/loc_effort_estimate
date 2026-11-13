use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RowType {
    Pr,
    File,
    Subtotal,
    Total,
    #[serde(rename = "grand_total")]
    GrandTotal,
    /// One row of the optional per-module LOC summary (see
    /// `config::Config::modules`/`module_stats::build_module_rows`): a
    /// flat total across every user/repo's merged PRs, grouped by which
    /// configured module a changed file's path matched. Only present at
    /// all when `modules` is configured; emitted after every other row
    /// type (built once, from already-computed `PrDetail`s, not folded
    /// into the main per-user/repo scan).
    Module,
    /// One still-open (not merged, not closed) pull request, for the
    /// separate "Open/WIP PRs" table (see `open_rows::build_open_rows`).
    /// Present unless `--no-open-prs` is set. A distinct variant (rather
    /// than reusing `Pr`) so every renderer can tell the Open/WIP PRs
    /// table's rows apart from the main Report table's, even though both
    /// are built the same way (`row_builders::pr_row`-style) and every
    /// field means exactly what it means on a `Pr` row.
    #[serde(rename = "open_pr")]
    OpenPr,
    /// One changed file within an `OpenPr` row's PR (only with
    /// `--file-details`), mirroring `File`.
    #[serde(rename = "open_file")]
    OpenFile,
    /// A per-repo subtotal of a user's open PRs, mirroring `Subtotal` --
    /// only emitted when the user has open PRs in more than one repo.
    /// Unlike `Subtotal`, there's no merged/closed split to report
    /// (`delivered_*`/`closed_*` stay `None`): every row here is already
    /// "open", a single bucket, so the headline `prs`/`lines_*` fields
    /// carry the only numbers that matter.
    #[serde(rename = "open_subtotal")]
    OpenSubtotal,
    /// A user's open-PR total across every repo, mirroring `Total`.
    #[serde(rename = "open_total")]
    OpenTotal,
    /// The open-PR total across every user, mirroring `GrandTotal`.
    #[serde(rename = "open_grand_total")]
    OpenGrandTotal,
    /// One calendar month's opened/merged PR counts, for the "Monthly
    /// Trends" section/sheet (see `monthly_stats::build_monthly_trend_rows`).
    /// Carries no user/repo (like `Module`): built once, after every other
    /// row type, from the already-computed merged+closed `PrDetail`s.
    #[serde(rename = "monthly_trend")]
    MonthlyTrend,
    /// One (bucket, user) cell of the "LOC Velocity by User" pivot (see
    /// `loc_velocity_stats::build_loc_velocity_rows`): CLI `--bucket`
    /// parity with the dashboard's §1.2 `store::loc_trends`/
    /// `render_loc_trends_section`. Unlike `Module`/`MonthlyTrend`, this
    /// carries a real `user` (the pivot is per-user); rows are built
    /// bucket-major then user-major, zero-filled so every tracked user
    /// appears in every bucket even with zero merged LOC that period --
    /// see `Row::bucket`.
    #[serde(rename = "loc_velocity")]
    LocVelocity,
    /// One ranked entry in the "High-Churn Files" section (see
    /// `churn_stats::build_churn_file_rows`): one file changed in one
    /// matched PR, with `churn_pct` = `(lines_added + lines_removed) /
    /// pre_pr_lines * 100` -- the fraction of the file's pre-PR size that
    /// was touched. Binary files and renames with no content change get
    /// `churn_pct = Some(0.0)` (never `None`/skipped), per explicit user
    /// instruction: there are no trackable changes, not a missing value.
    /// `lines_added`/`lines_removed`/`lines_total_change`/`file_path`/
    /// `file_status`/`pr_id`/`pr_url` are reused exactly as `File` rows
    /// use them; only `pre_pr_lines`/`churn_pct` below are new.
    #[serde(rename = "churn_file")]
    ChurnFile,
}

/// A single output row: one matched PR, optionally one changed file within
/// that PR (only emitted with `--file-details`), a per-repo subtotal, or a
/// per-user grand total, mirroring the Python script's flat `rows` list
/// with a `row_type` discriminant.
#[derive(Debug, Clone, Serialize)]
pub struct Row {
    pub row_type: RowType,
    pub user: String,
    pub repo: String,
    pub pr_id: Option<u64>,
    pub title: Option<String>,
    pub merged_on: Option<String>,
    /// The PR's true creation timestamp (`MatchedPr`/`PrDetail`'s
    /// `created_on`), set only on `Pr`/`OpenPr` rows -- `None` everywhere
    /// else, same pattern as `merged_on` above. Added for monthly
    /// opened/merged trend reporting (see `DASHBOARD_DESIGN.md` §10
    /// phase 9); not shown in the existing human-facing renderers.
    pub created_on: Option<String>,
    /// "merged" or "closed", set only on `Pr` rows (and their nested `File`
    /// rows carry it too, for filtering convenience) — `None` on
    /// subtotal/total/grand_total rows, which span both.
    pub pr_state: Option<String>,
    /// Bitbucket Cloud's web (not API) URL for the PR, set only on `Pr`
    /// rows, so a reader can click straight through from the report.
    pub pr_url: Option<String>,
    pub file_path: Option<String>,
    pub file_status: Option<String>,
    pub prs: Option<u64>,
    pub lines_added: i64,
    pub lines_removed: i64,
    pub lines_net: i64,
    /// Lines added plus lines removed (not net) — a measure of total diff
    /// volume regardless of direction.
    pub lines_total_change: i64,
    pub lines_added_new: Option<i64>,
    pub lines_removed_new: Option<i64>,
    pub lines_added_modified: Option<i64>,
    pub lines_removed_modified: Option<i64>,
    /// Lines added/removed in files matching a test-file pattern (see
    /// `filters::DEFAULT_TEST_FILE_PATTERNS`/`test_file_patterns` config),
    /// vs. everything else ("production"). Independent of, and not nested
    /// under, the New/Modified split above — both are computed from the
    /// same diffstat file list. Set on `Pr` rows and, merged-only, on
    /// subtotal/total/grand_total rows; `None` on `File` rows, matching
    /// the New/Modified split above.
    pub lines_added_test: Option<i64>,
    pub lines_removed_test: Option<i64>,
    pub lines_added_production: Option<i64>,
    pub lines_removed_production: Option<i64>,
    /// Comment/source/blank added/removed counts (--line-stats); `None`
    /// when --line-stats wasn't requested, or on `File` rows (never
    /// computed per-file, only per-PR/subtotal/total). On subtotal/total/
    /// grand_total rows these are total-effort (merged + closed) figures,
    /// matching the headline fields above.
    pub comment_lines_added: Option<i64>,
    pub comment_lines_removed: Option<i64>,
    pub source_lines_added: Option<i64>,
    pub source_lines_removed: Option<i64>,
    pub blank_lines_added: Option<i64>,
    pub blank_lines_removed: Option<i64>,
    /// On subtotal/total/grand_total rows, `prs`/`lines_added`/
    /// `lines_removed`/`lines_net`/`lines_total_change` above are total
    /// effort: merged + closed combined, so declined work is counted too.
    /// `delivered_*` breaks out the merged-only subset (code that actually
    /// shipped) and `closed_*` the closed-only subset; the two always sum
    /// to the headline. Both are `None` on `Pr`/`File` rows (see `pr_state`
    /// there instead).
    pub delivered_prs: Option<u64>,
    pub delivered_lines_added: Option<i64>,
    pub delivered_lines_removed: Option<i64>,
    pub delivered_lines_net: Option<i64>,
    pub delivered_lines_total_change: Option<i64>,
    pub closed_prs: Option<u64>,
    pub closed_lines_added: Option<i64>,
    pub closed_lines_removed: Option<i64>,
    pub closed_lines_net: Option<i64>,
    pub closed_lines_total_change: Option<i64>,
    /// Set only on `Module` rows (see `RowType::Module`): the configured
    /// module name a changed file's path matched (or the built-in
    /// `filters::OTHER_MODULE` catch-all, always sorted last), or `None`
    /// on every other row type. `lines_added`/`lines_removed`/
    /// `lines_net`/`lines_total_change` above are this module's combined
    /// (delivered + closed) LOC totals (reusing the same fields every
    /// other row type uses for its headline figures, rather than adding a
    /// parallel set) -- carried internally and in CSV/JSON's flat column
    /// dump, but intentionally never shown in the human-facing Module
    /// Summary renderers, since it's always exactly
    /// `module_delivered_*` + `module_closed_*` below. `module_prs`/
    /// `module_file_count` below are the matching combined PR/file counts
    /// and have no equivalent on other row types. `module_delivered_*`/
    /// `module_closed_*` break those totals out into the merged-only and
    /// closed-only subsets, mirroring how `delivered_*`/`closed_*` above
    /// break out the subtotal/total/grand_total headline.
    pub module: Option<String>,
    /// Count of distinct PRs (merged + closed) with at least one file
    /// classified into this module. Set only on `Module` rows.
    pub module_prs: Option<u64>,
    /// Count of changed-file diffstat entries (across every matched PR,
    /// merged + closed) classified into this module -- note a single file
    /// path touched by two different PRs counts twice, matching how
    /// `lines_added` above already sums across multiple PRs rather than
    /// de-duplicating by path. Set only on `Module` rows.
    pub module_file_count: Option<u64>,
    /// Count of distinct **merged** PRs with at least one file classified
    /// into this module; the merged-only subset of `module_prs`. Set only
    /// on `Module` rows.
    pub module_delivered_prs: Option<u64>,
    /// The merged-only subset of `module_file_count`. Set only on
    /// `Module` rows.
    pub module_delivered_file_count: Option<u64>,
    pub module_delivered_lines_added: Option<i64>,
    pub module_delivered_lines_removed: Option<i64>,
    pub module_delivered_lines_net: Option<i64>,
    pub module_delivered_lines_total_change: Option<i64>,
    /// Count of distinct **closed** (declined) PRs with at least one file
    /// classified into this module; the closed-only subset of
    /// `module_prs`. Set only on `Module` rows.
    pub module_closed_prs: Option<u64>,
    /// The closed-only subset of `module_file_count`. Set only on
    /// `Module` rows.
    pub module_closed_file_count: Option<u64>,
    pub module_closed_lines_added: Option<i64>,
    pub module_closed_lines_removed: Option<i64>,
    pub module_closed_lines_net: Option<i64>,
    pub module_closed_lines_total_change: Option<i64>,
    /// `true` only on a `Module` row that was pre-seeded for a configured
    /// `modules:` rule that matched zero files (see
    /// `module_stats::build_module_rows`/`row_builders::module_row_no_activity`)
    /// -- every other row type, and every `Module` row with real activity,
    /// leaves this `false`. The Module Summary renderers use this to show
    /// "N/A" instead of 0 across every numeric column and highlight the
    /// row in red, so a configured module with no matching PRs still shows
    /// up (rather than silently vanishing) without reading as "0 activity"
    /// the same way a real but genuinely-idle module would.
    pub module_no_activity: bool,
    /// Set only on `MonthlyTrend` rows (see `RowType::MonthlyTrend`/
    /// `monthly_stats::build_monthly_trend_rows`): the calendar month,
    /// "YYYY-MM" (UTC), this row summarizes -- one row per month in the
    /// `--since`/`--until` window, including months with zero PRs either
    /// way (zero-filled, so a chart's X-axis never has a gap). `None` on
    /// every other row type.
    pub month: Option<String>,
    /// Count of PRs created in this month (`created_on`), across every
    /// tracked user/repo, from the merged+closed scan pass only -- a
    /// still-open PR's creation month isn't reflected until it merges or
    /// closes (see `monthly_stats` module docs). Set only on
    /// `MonthlyTrend` rows.
    pub monthly_opened_prs: Option<u64>,
    /// Count of PRs merged in this month (`merged_on`, state == merged),
    /// across every tracked user/repo. Set only on `MonthlyTrend` rows.
    pub monthly_merged_prs: Option<u64>,
    /// Set only on `LocVelocity` rows: the time-bucket key this row
    /// summarizes -- "YYYY-MM" (month granularity) or ISO 8601 "YYYY-Www"
    /// (week granularity), matching `dashboard::store::Bucket`'s string
    /// shape exactly (`--bucket` CLI parity with the dashboard). `None`
    /// on every other row type.
    pub bucket: Option<String>,
    /// This (bucket, user) pair's merged-only lines added/removed --
    /// `loc_velocity_stats` only counts merged PRs (declined work never
    /// shipped), same "only merged PRs count" rule
    /// `dashboard::store::loc_trends` already documents. Set only on
    /// `LocVelocity` rows.
    pub bucket_lines_added: Option<i64>,
    pub bucket_lines_removed: Option<i64>,
    /// This (bucket, user) pair's PR counts: `bucket_prs_opened` counts
    /// every PR this user raised in this bucket (by `created_on`,
    /// including PRs still open today -- same "opened" rule
    /// `monthly_stats` uses), `bucket_prs_merged` counts only the ones
    /// this user got merged in this bucket (by `merged_on`). Set only on
    /// `LocVelocity` rows.
    pub bucket_prs_opened: Option<i64>,
    pub bucket_prs_merged: Option<i64>,
    /// Set only on `ChurnFile` rows: the file's total line count just
    /// before this PR (fetched from `GET /repositories/{ws}/{repo}/src/
    /// {dest_commit_hash}/{path}`, the PR's pre-merge destination commit).
    /// `None` when the pre-PR fetch itself failed/was skipped (e.g. the
    /// raw-content request errored for a reason other than 404); a
    /// deliberately untrackable file (binary, or a pure rename with no
    /// content change) still gets `Some(0)` here paired with
    /// `churn_pct = Some(0.0)`, not `None` -- see `RowType::ChurnFile`.
    pub pre_pr_lines: Option<i64>,
    /// Set only on `ChurnFile` rows: `(lines_added + lines_removed) /
    /// pre_pr_lines * 100`, or `Some(0.0)` for binary/untrackable-rename
    /// files (never `None`/skipped there -- explicit user instruction).
    /// `None` only when `pre_pr_lines` itself is `None` (fetch failure).
    pub churn_pct: Option<f64>,
    /// Set only when `--weighted-loc` was requested for this run; the
    /// compatibility rollup of `WeightedLocSummary::added_points` (a `Pr`
    /// row) or the merged-only aggregate from `Stats::weighted_points_added`
    /// (subtotal/total/grand_total rows) -- unit is points, not physical
    /// lines, see `weighted_loc/mod.rs`'s module doc. `None` when
    /// `--weighted-loc` wasn't requested, or (on a `Pr` row) when this PR's
    /// score failed (see `weighted_loc_status` below).
    pub weighted_points_added: Option<f64>,
    pub weighted_points_removed: Option<f64>,
    /// Set alongside `weighted_points_added`/`weighted_points_removed`:
    /// `"ok"` (scored cleanly), `"partial"` (scored, but
    /// `WeightedLocSummary::completeness` flagged a truncated/failed fetch
    /// or a snapshot lookup failure for at least one file), or
    /// `"unavailable"` (`--weighted-loc` was requested but this PR's score
    /// could not be computed at all -- e.g. the diff fetch itself failed).
    /// `None` when `--weighted-loc` wasn't requested for this run at all.
    pub weighted_loc_status: Option<String>,
    /// Set only on a `Pr` row when `--weighted-loc` was requested and this
    /// PR's score succeeded or partially succeeded (`weighted_loc_status`
    /// is `"ok"`/`"partial"`; `None` when `weighted_loc_status` is
    /// `"unavailable"` or `None`) -- the category/artifact breakdown
    /// behind `weighted_points_added`/`weighted_points_removed`'s rollup
    /// figures. Unlike every other field on `Row`, this is consumed by
    /// only two renderers: the XLSX "Weighted Change Breakdown" sheet and
    /// the HTML collapsible breakdown section (see
    /// `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 11's "corrected
    /// scope" note) -- table/CSV/Markdown never read it, since each of
    /// those builds its own fixed cell list rather than dumping every
    /// `Row` field. `None` on every other row type, and on `Pr` rows when
    /// `--weighted-loc` wasn't requested.
    pub weighted_loc_breakdown: Option<WeightedLocBreakdown>,
}

/// `WeightedLocBreakdown`'s added/removed rollup -- duplicates the same
/// two figures already on `Row` itself (see `WeightedLocBreakdown`'s own
/// doc), split out so it composes like every other sub-struct here.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct WlbRollup {
    pub added_points: f64,
    pub removed_points: f64,
}

/// Points attributed to each Stage 1 novelty bucket (see
/// `weighted_loc::Bucket`); zero when that bucket had no matching
/// content in this PR, never missing/`None` -- the bucket set is fixed,
/// not data-dependent.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct NoveltyBucketPoints {
    pub formatting_points: f64,
    pub low_points: f64,
    pub medium_low_points: f64,
    pub medium_high_points: f64,
    pub high_points: f64,
    pub move_points: f64,
    pub new_points: f64,
}

/// Points attributed to each content-factor artifact category (see
/// `weighted_loc::ArtifactCategory`/`ArtifactTotals`); likewise
/// zero-filled, never missing.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct ArtifactBucketPoints {
    pub production_points: f64,
    pub test_points: f64,
    pub comment_points: f64,
    pub doc_points: f64,
    pub traceability_points: f64,
}

/// Per-PR category/artifact breakdown behind a `Pr` row's
/// `weighted_points_added`/`weighted_points_removed` rollup (see
/// `Row::weighted_loc_breakdown`) -- a flattened, publicly-serializable
/// mirror of `weighted_loc::WeightedLocSummary`'s `by_category`/
/// `by_artifact` maps (those types are crate-private; this one isn't,
/// since `Row` itself is serialized straight to JSON). `added_points`/
/// `removed_points` duplicate the same two rollup figures already on
/// `Row` itself, so this sheet/section is self-contained without having
/// to cross-reference the main Report table -- useful for the Phase 13
/// calibration pilot's manual-inspection workflow. Split into
/// `WlbRollup`/`NoveltyBucketPoints`/`ArtifactBucketPoints`, all
/// `#[serde(flatten)]`'d so the JSON/CSV/XLSX column shape stays
/// unchanged.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct WeightedLocBreakdown {
    #[serde(flatten)]
    pub rollup: WlbRollup,
    #[serde(flatten)]
    pub novelty: NoveltyBucketPoints,
    #[serde(flatten)]
    pub artifact: ArtifactBucketPoints,
    /// Raw (unweighted) move-magnitude figures, independent of
    /// `move_points`'s `bucket_move`/complexity weighting -- see
    /// `weighted_loc::types::WeightedLocSummary`'s `moved_lines`/
    /// `pr_touched_lines` doc for exactly what each counts.
    /// `moved_lines` / `pr_touched_lines` is this row's raw "% of PR is
    /// Move" figure; renderers must treat `pr_touched_lines == 0` (a
    /// genuinely empty diff) as 0%, never divide by it.
    pub moved_lines: u64,
    pub pr_touched_lines: u64,
}

impl WeightedLocBreakdown {
    /// `moved_lines / pr_touched_lines * 100` -- this row's raw "% of PR
    /// is Move" figure, renderers' derived companion to the raw
    /// `moved_lines` count. `0.0` (not NaN/division-by-zero) for a
    /// genuinely empty diff (`pr_touched_lines == 0`), same "zero is
    /// zero, never blank" convention as the rest of this struct.
    pub fn move_pct(&self) -> f64 {
        if self.pr_touched_lines == 0 {
            0.0
        } else {
            self.moved_lines as f64 / self.pr_touched_lines as f64 * 100.0
        }
    }
}
