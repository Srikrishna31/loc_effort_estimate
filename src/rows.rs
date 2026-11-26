use crate::comments::LineCounts as LineStatsCounts;
use crate::stats::LineDelta;
use serde::Serialize;

// `elm_codegen` derives below (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 1
// task 4) are dev-only, gated on the `elm_codegen` Cargo feature -- never
// compiled for a normal scan/report/dashboard build. `Row`/`WeightedLocInfo`/
// `WeightedLocBreakdown` are deliberately excluded: their `#[serde(flatten)]`
// fields aren't supported by `elm_rs`, so `src/elm_codegen.rs` mirrors them by
// hand with a parallel, flatten-free struct instead (every other type here
// reuses the production struct directly).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "elm_codegen", derive(elm_rs::Elm, elm_rs::ElmDecode))]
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
    /// (`summary` stays `None`): every row here is already "open", a
    /// single bucket, so `counts.total`/`identity.prs` carry the only
    /// numbers that matter.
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
    /// see `Row::loc_velocity`.
    #[serde(rename = "loc_velocity")]
    LocVelocity,
    /// One ranked entry in the "High-Churn Files" section (see
    /// `churn_stats::build_churn_file_rows`): one file changed in one
    /// matched PR, with `churn_pct` = `(lines_added + lines_removed) /
    /// pre_pr_lines * 100` -- the fraction of the file's pre-PR size that
    /// was touched. Binary files and renames with no content change get
    /// `churn_pct = Some(0.0)` (never `None`/skipped), per explicit user
    /// instruction: there are no trackable changes, not a missing value.
    /// `counts.total`/`file`/`identity.pr_id`/`identity.pr_url` are reused
    /// exactly as `File` rows use them; only `churn` below is new.
    #[serde(rename = "churn_file")]
    ChurnFile,
}

/// A PR/user/repo row's naming and provenance -- the fields every row type
/// carries (though most are `None` outside `Pr`/`OpenPr` rows), split out
/// from the rest of `Row` since it never overlaps with `counts`/`summary`/
/// the per-row-type payload groups below.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "elm_codegen", derive(elm_rs::Elm, elm_rs::ElmDecode))]
pub struct PrIdentity {
    pub row_type: RowType,
    pub user: String,
    pub repo: String,
    pub pr_id: Option<u64>,
    pub title: Option<String>,
    /// The PR's true creation timestamp (`MatchedPr`/`PrDetail`'s
    /// `created_on`), set only on `Pr`/`OpenPr` rows -- `None` everywhere
    /// else, same pattern as `merged_on` below.
    pub created_on: Option<String>,
    pub merged_on: Option<String>,
    /// "merged" or "closed", set only on `Pr` rows (and their nested `File`
    /// rows carry it too, for filtering convenience) -- `None` on
    /// subtotal/total/grand_total rows, which span both.
    pub pr_state: Option<String>,
    /// Bitbucket Cloud's web (not API) URL for the PR, set only on `Pr`
    /// rows, so a reader can click straight through from the report.
    pub pr_url: Option<String>,
    /// `MatchedPr::dest_commit_hash`/`source_commit_hash` (via
    /// `PrDetail`), set only on `Pr`/`OpenPr` rows -- `None` everywhere
    /// else, same pattern as `pr_url` above. Threaded through to
    /// `dashboard::sync::rows_to_pr_records` so Phase 7 Tier 2's
    /// raw-hunk cache (`dashboard::raw_hunk_cache`) has a commit-hash
    /// pair to validate a cached entry against, without the dashboard
    /// server making its own Bitbucket call just to check.
    pub dest_commit_hash: Option<String>,
    pub source_commit_hash: Option<String>,
    pub prs: Option<u64>,
}

/// `added`/`removed` plus their two derived figures: `net` (`added -
/// removed`) and `total_change` (`added + removed`, a measure of total
/// diff volume regardless of direction) -- computed once via `new` rather
/// than at every call site.
#[derive(Debug, Clone, Copy, Default, Serialize)]
#[cfg_attr(feature = "elm_codegen", derive(elm_rs::Elm, elm_rs::ElmDecode))]
pub struct LineTotal {
    pub added: i64,
    pub removed: i64,
    pub net: i64,
    pub total_change: i64,
}

impl LineTotal {
    pub fn new(added: i64, removed: i64) -> Self {
        Self {
            added,
            removed,
            net: added - removed,
            total_change: added + removed,
        }
    }
}

/// New-vs-modified-files and test-vs-production breakdowns of a `Pr`/
/// subtotal/total/grand_total row's `counts.total` above -- independent
/// splits of the same underlying diffstat file list (see
/// `filters::DEFAULT_TEST_FILE_PATTERNS`/`test_file_patterns` config for
/// the test/production classification). `None` on `File`/`Module`/
/// `MonthlyTrend`/`LocVelocity`/`ChurnFile` rows, where it's never
/// computed.
#[derive(Debug, Clone, Copy, Default, Serialize)]
#[cfg_attr(feature = "elm_codegen", derive(elm_rs::Elm, elm_rs::ElmDecode))]
pub struct BreakdownCounts {
    pub new: LineDelta,
    pub modified: LineDelta,
    pub test: LineDelta,
    pub production: LineDelta,
}

/// A row's line-count figures: `total` is always present (zero-filled on
/// row types it doesn't apply to, matching the pre-split behavior),
/// `breakdown` and `line_stats` are `None` wherever they're not computed
/// (see each field's own doc above/in `comments::LineCounts`).
#[derive(Debug, Clone, Default, Serialize)]
#[cfg_attr(feature = "elm_codegen", derive(elm_rs::Elm, elm_rs::ElmDecode))]
pub struct RowLineCounts {
    pub total: LineTotal,
    pub breakdown: Option<BreakdownCounts>,
    /// Comment/source/blank added/removed counts (--line-stats); `None`
    /// when --line-stats wasn't requested, or on row types it's never
    /// computed for (only `Pr`/subtotal/total/grand_total rows set this).
    pub line_stats: Option<LineStatsCounts>,
}

/// One effort bucket's PR count plus its line totals -- `SummaryTotals`'s
/// `delivered`/`closed` are both this shape.
#[derive(Debug, Clone, Copy, Default, Serialize)]
#[cfg_attr(feature = "elm_codegen", derive(elm_rs::Elm, elm_rs::ElmDecode))]
pub struct EffortTotals {
    pub prs: u64,
    pub lines: LineTotal,
}

/// On subtotal/total/grand_total rows, `counts.total`/`identity.prs` are
/// **total effort**: merged + closed combined, so declined work is
/// counted too. `delivered` breaks out the merged-only subset (code that
/// actually shipped) and `closed` the closed-only subset; the two always
/// sum to `counts.total`/`identity.prs`. `None` on every other row type
/// (see `PrIdentity::pr_state` there instead).
#[derive(Debug, Clone, Copy, Default, Serialize)]
#[cfg_attr(feature = "elm_codegen", derive(elm_rs::Elm, elm_rs::ElmDecode))]
pub struct SummaryTotals {
    pub delivered: EffortTotals,
    pub closed: EffortTotals,
}

/// A changed file's path/status -- set on `File`/`OpenFile`/`ChurnFile`
/// rows (see `RowType`), `None` on every other row type.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "elm_codegen", derive(elm_rs::Elm, elm_rs::ElmDecode))]
pub struct FileInfo {
    pub path: String,
    pub status: String,
}

/// One effort bucket's PR count, file count, and line totals -- a
/// `ModuleInfo`'s `delivered`/`closed` are both this shape, mirroring
/// `EffortTotals` plus the per-module file count.
#[derive(Debug, Clone, Copy, Default, Serialize)]
#[cfg_attr(feature = "elm_codegen", derive(elm_rs::Elm, elm_rs::ElmDecode))]
pub struct ModuleEffortTotals {
    pub prs: u64,
    pub file_count: u64,
    pub lines: LineTotal,
}

/// Set only on `Module` rows (see `RowType::Module`). `prs`/`file_count`
/// are this module's combined (delivered + closed) PR/file counts;
/// `delivered`/`closed` break those out into the merged-only and
/// closed-only subsets, mirroring how `SummaryTotals` breaks out the
/// subtotal/total/grand_total headline. `no_activity` is `true` only on a
/// row pre-seeded for a configured `modules:` rule that matched zero
/// files (see `module_stats::build_module_rows`/
/// `row_builders::module_row_no_activity`) -- every other `Module` row
/// leaves it `false`. The Module Summary renderers use this to show "N/A"
/// instead of 0 across every numeric column and highlight the row in red,
/// so a configured module with no matching PRs still shows up (rather
/// than silently vanishing) without reading as "0 activity" the same way
/// a real but genuinely-idle module would.
/// `module` collides with Elm's reserved word, so this type is mirrored
/// (not reused directly) for `elm_codegen` -- see `elm_codegen.rs`'s
/// `ModuleInfo` mirror -- hence no `elm_rs` derive here, unlike its
/// siblings in this file.
#[derive(Debug, Clone, Serialize)]
pub struct ModuleInfo {
    pub module: String,
    pub prs: u64,
    pub file_count: u64,
    pub delivered: ModuleEffortTotals,
    pub closed: ModuleEffortTotals,
    pub no_activity: bool,
}

/// Set only on `MonthlyTrend` rows (see `RowType::MonthlyTrend`/
/// `monthly_stats::build_monthly_trend_rows`): one calendar month in the
/// `--since`/`--until` window, including months with zero PRs either way
/// (zero-filled, so a chart's X-axis never has a gap). `opened_prs`
/// counts PRs created this month (`created_on`), across every tracked
/// user/repo, from the merged+closed scan pass only -- a still-open PR's
/// creation month isn't reflected until it merges or closes (see
/// `monthly_stats` module docs). `merged_prs` counts PRs merged this
/// month (`merged_on`, state == merged).
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "elm_codegen", derive(elm_rs::Elm, elm_rs::ElmDecode))]
pub struct MonthlyTrendInfo {
    pub month: String,
    pub opened_prs: u64,
    pub merged_prs: u64,
}

/// Set only on `LocVelocity` rows: the time-bucket key this row
/// summarizes -- "YYYY-MM" (month granularity) or ISO 8601 "YYYY-Www"
/// (week granularity), matching `dashboard::store::Bucket`'s string shape
/// exactly (`--bucket` CLI parity with the dashboard). `lines_added`/
/// `lines_removed` are this (bucket, user) pair's merged-only figures --
/// `loc_velocity_stats` only counts merged PRs (declined work never
/// shipped), same "only merged PRs count" rule `dashboard::store::
/// loc_trends` already documents. `prs_opened` counts every PR this user
/// raised in this bucket (by `created_on`, including PRs still open today
/// -- same "opened" rule `monthly_stats` uses), `prs_merged` counts only
/// the ones this user got merged in this bucket (by `merged_on`).
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "elm_codegen", derive(elm_rs::Elm, elm_rs::ElmDecode))]
pub struct LocVelocityInfo {
    pub bucket: String,
    pub lines_added: i64,
    pub lines_removed: i64,
    pub prs_opened: i64,
    pub prs_merged: i64,
}

/// Set only on `ChurnFile` rows: `pre_pr_lines` is the file's total line
/// count just before this PR (fetched from `GET /repositories/{ws}/
/// {repo}/src/{dest_commit_hash}/{path}`, the PR's pre-merge destination
/// commit); `None` when the pre-PR fetch itself failed/was skipped (e.g.
/// the raw-content request errored for a reason other than 404) -- a
/// deliberately untrackable file (binary, or a pure rename with no
/// content change) still gets `Some(0)` here paired with `churn_pct =
/// Some(0.0)`, not `None`. `churn_pct` is `(lines_added + lines_removed) /
/// pre_pr_lines * 100`, or `Some(0.0)` for binary/untrackable-rename files
/// (never `None`/skipped there -- explicit user instruction); `None` only
/// when `pre_pr_lines` itself is `None` (fetch failure).
#[derive(Debug, Clone, Copy, Default, Serialize)]
#[cfg_attr(feature = "elm_codegen", derive(elm_rs::Elm, elm_rs::ElmDecode))]
pub struct ChurnInfo {
    pub pre_pr_lines: Option<i64>,
    pub churn_pct: Option<f64>,
}

/// Set only when `--weighted-loc` was requested for this run -- `None`
/// otherwise, regardless of row type. `status` is `"ok"` (scored
/// cleanly), `"partial"` (scored, but `WeightedLocSummary::completeness`
/// flagged a truncated/failed fetch or a snapshot lookup failure for at
/// least one file), or `"unavailable"` (this PR's score could not be
/// computed at all -- e.g. the diff fetch itself failed); always `"ok"`
/// on subtotal/total/grand_total rows, which only ever roll up already-
/// scored PRs. `points_added`/`points_removed` are the compatibility
/// rollup of `WeightedLocSummary::added_points`/`removed_points` (a `Pr`
/// row) or the merged-only aggregate from `Stats::weighted_points` --
/// unit is points, not physical lines, see `weighted_loc/mod.rs`'s module
/// doc; `None` when `status == "unavailable"`. `breakdown` is the
/// category/artifact breakdown behind that rollup, set only on a `Pr` row
/// when `status` is `"ok"`/`"partial"` -- `None` on subtotal/total/
/// grand_total rows (never computed, only the points rollup is) and when
/// `status == "unavailable"`. Unlike every other field on `Row`, this is
/// consumed by only two renderers: the XLSX "Weighted Change Breakdown"
/// sheet and the HTML collapsible breakdown section (see
/// `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 11's "corrected scope"
/// note) -- table/CSV/Markdown never read it, since each of those builds
/// its own fixed cell list rather than dumping every `Row` field.
#[derive(Debug, Clone, Serialize)]
pub struct WeightedLocInfo {
    pub status: String,
    pub points_added: Option<f64>,
    pub points_removed: Option<f64>,
    pub breakdown: Option<WeightedLocBreakdown>,
    /// Every scored file's own breakdown within this PR, sorted by path
    /// for deterministic output -- see `weighted_loc::FileScoringTotals`'s
    /// own doc for why each entry sums back to `breakdown` above, bit-for-
    /// bit, field for field. Always empty (never `None`) on a row whose
    /// `breakdown` is itself `None` (`status == "unavailable"`), same
    /// "empty means nothing to show, not an error" convention the rest of
    /// this struct's `Option`s use for absence instead. Set only on a
    /// `Pr`/`OpenPr` row (`PR_FILE_LEVEL_CHARTS_PLAN.md` Phase B scope);
    /// `RowType::File`'s own `weighted_loc` stays `None` until Phase C
    /// wires it to the matching entry here.
    pub per_file: Vec<PerFileBreakdown>,
}

/// One file's weighted breakdown within a PR's `WeightedLocInfo::per_file`
/// list -- `path` plus every field `WeightedLocBreakdown` already carries,
/// flattened the same way `WeightedLocBreakdown` itself flattens its own
/// sub-structs (see that struct's own doc). Reuses `WeightedLocBreakdown`
/// verbatim rather than a parallel per-file struct: `weighted_loc::
/// FileScoringTotals` carries exactly the fields `WeightedLocBreakdown`
/// mirrors (bucket/artifact/raw-grid axes, move/copy/touched-line
/// counters), so there's no shape difference between a PR's own breakdown
/// and one of its files' breakdowns, only which totals fed it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct PerFileBreakdown {
    pub path: String,
    #[serde(flatten)]
    pub breakdown: WeightedLocBreakdown,
}

/// A single output row: one matched PR, optionally one changed file within
/// that PR (only emitted with `--file-details`), a per-repo subtotal, or a
/// per-user grand total, mirroring the Python script's flat `rows` list
/// with a `row_type` discriminant (see `PrIdentity::row_type`).
///
/// Grouped into `identity` (naming/provenance, every row type), `counts`
/// (line figures, every row type -- `total` zero-filled where it doesn't
/// apply), and one `Option` per row-type-specific payload below --
/// `summary`/`file`/`module`/`monthly_trend`/`loc_velocity`/`churn`/
/// `weighted_loc` are mutually exclusive *except* `file` and `churn`,
/// which are both set together on a `ChurnFile` row (it's a `File`-shaped
/// row with churn figures added), and `weighted_loc`, which can be set
/// alongside `summary` on subtotal/total/grand_total rows (an aggregate
/// still carries a points rollup when `--weighted-loc` was requested).
#[derive(Debug, Clone, Serialize)]
pub struct Row {
    pub identity: PrIdentity,
    pub counts: RowLineCounts,
    pub summary: Option<SummaryTotals>,
    pub file: Option<FileInfo>,
    pub module: Option<ModuleInfo>,
    pub monthly_trend: Option<MonthlyTrendInfo>,
    pub loc_velocity: Option<LocVelocityInfo>,
    pub churn: Option<ChurnInfo>,
    pub weighted_loc: Option<WeightedLocInfo>,
}

/// `WeightedLocBreakdown`'s added/removed rollup -- duplicates the same
/// two figures already on `Row::weighted_loc` (see `WeightedLocInfo`'s own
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
    /// Points attributed to `weighted_loc::Bucket::Copy`
    /// (`COPY_FROM_UNTOUCHED_CODE_DETECTION_PLAN.md` Step 6) -- `New`
    /// content `apply_copy_detect_corrections` reclassified after
    /// matching it against untouched repo-tree content. Always `0` when
    /// `--copy-detect` was not passed for this run, same
    /// zero-default-behavior-change convention as `move_points`'s own
    /// `--cross-pr-move-detect` gate.
    pub copy_points: f64,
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
    /// Raw (pre-`traceability_weight`) occurrence counts behind
    /// `traceability_points` -- see `weighted_loc::ArtifactTotals`'s own
    /// doc for the Added/Updated/Removed-vs-Relocated split and why each
    /// needs its own count for a client-side dynamic-weights recompute
    /// (`Score.elm`).
    pub traceability_added_removed_count: f64,
    pub traceability_relocated_count: f64,
}

/// Per-PR category/artifact breakdown behind a `Pr` row's
/// `WeightedLocInfo::points_added`/`points_removed` rollup (see
/// `Row::weighted_loc`) -- a flattened, publicly-serializable mirror of
/// `weighted_loc::WeightedLocSummary`'s `by_category`/`by_artifact` maps
/// (those types are crate-private; this one isn't, since `Row` itself is
/// serialized straight to JSON). `rollup`'s `added_points`/
/// `removed_points` duplicate the same two rollup figures already on
/// `WeightedLocInfo`, so this sheet/section is self-contained without
/// having to cross-reference the main Report table -- useful for the
/// Phase 13 calibration pilot's manual-inspection workflow. Split into
/// `WlbRollup`/`NoveltyBucketPoints`/`ArtifactBucketPoints`, all
/// `#[serde(flatten)]`'d so the JSON/CSV/XLSX column shape stays
/// unchanged from before this struct was split.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct WeightedLocBreakdown {
    #[serde(flatten)]
    pub rollup: WlbRollup,
    #[serde(flatten)]
    pub novelty: NoveltyBucketPoints,
    #[serde(flatten)]
    pub artifact: ArtifactBucketPoints,
    #[serde(flatten)]
    pub raw_grid: RawScoringGrid,
    #[serde(flatten)]
    pub raw_grid_by_shape: RawScoringGridByShape,
    #[serde(flatten)]
    pub neutral_content_grid: NeutralContentGrid,
    /// Raw (unweighted) move-magnitude figures, independent of
    /// `move_points`'s `bucket_move`/complexity weighting -- see
    /// `weighted_loc::types::WeightedLocSummary`'s `moved_lines`/
    /// `pr_touched_lines` doc for exactly what each counts.
    /// `moved_lines` / `pr_touched_lines` is this row's raw "% of PR is
    /// Move" figure; renderers must treat `pr_touched_lines == 0` (a
    /// genuinely empty diff) as 0%, never divide by it.
    pub moved_lines: u64,
    /// The subset of `moved_lines` the global cross-PR pass found
    /// (same-repo or cross-repo), mirroring
    /// `weighted_loc::types::ScoringMetadata::moved_lines_cross_pr` --
    /// `moved_lines - moved_lines_cross_pr` is this row's in-PR-only
    /// moved volume (not stored separately). Always `0` when
    /// `--cross-pr-move-detect` was not passed for this run.
    pub moved_lines_cross_pr: u64,
    /// Raw (unweighted) line count behind `copy_points`, independent of
    /// `bucket_copy`/complexity weighting -- mirrors `moved_lines_cross_pr`'s
    /// own pattern, see
    /// `weighted_loc::types::ScoringMetadata::copied_lines` for exactly
    /// what it counts. Always `0` when `--copy-detect` was not passed for
    /// this run.
    pub copied_lines: u64,
    pub pr_touched_lines: u64,
}

/// The raw (unweighted) bucket x content-type joint breakdown behind
/// `novelty`/`artifact` above -- a flattened, publicly-serializable
/// mirror of `weighted_loc::ScoringResult::raw_grid`'s `HashMap<Bucket,
/// RawContentSplit>` (that map is crate-private; `Row` itself is
/// serialized straight to JSON/CSV/XLSX). One field per (bucket,
/// content-type) cell, in size-units (not points): a bucket with no
/// scored content of that type this PR is `0.0`, never missing -- same
/// "zero-filled, never missing" convention `NoveltyBucketPoints`/
/// `ArtifactBucketPoints` already use, and for the same reason (a fixed
/// column set every row shares, required for CSV/XLSX). Field names
/// mirror `NoveltyBucketPoints`'s own bucket-name prefixes
/// (`formatting_`/`low_`/`medium_low_`/`medium_high_`/`high_`/`move_`/
/// `copy_`/`new_`) so the two breakdowns read as companions.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct RawScoringGrid {
    pub formatting_production: f64,
    pub formatting_test: f64,
    pub formatting_comment: f64,
    pub formatting_doc: f64,
    pub low_production: f64,
    pub low_test: f64,
    pub low_comment: f64,
    pub low_doc: f64,
    pub medium_low_production: f64,
    pub medium_low_test: f64,
    pub medium_low_comment: f64,
    pub medium_low_doc: f64,
    pub medium_high_production: f64,
    pub medium_high_test: f64,
    pub medium_high_comment: f64,
    pub medium_high_doc: f64,
    pub high_production: f64,
    pub high_test: f64,
    pub high_comment: f64,
    pub high_doc: f64,
    pub move_production: f64,
    pub move_test: f64,
    pub move_comment: f64,
    pub move_doc: f64,
    /// Always `0.0` when `--copy-detect` was not passed for this run,
    /// same zero-default-behavior-change convention as
    /// `NoveltyBucketPoints::copy_points`.
    pub copy_production: f64,
    pub copy_test: f64,
    pub copy_comment: f64,
    pub copy_doc: f64,
    pub new_production: f64,
    pub new_test: f64,
    pub new_comment: f64,
    pub new_doc: f64,
}

/// `raw_grid`'s own cells, further split by Stage 3's
/// `weighted_loc::ComplexityShape` -- a flattened, publicly-serializable
/// mirror of `weighted_loc::ScoringResult::raw_grid_by_shape`'s
/// `HashMap<Bucket, ByShapeRawSplit>` (crate-private; `Row` itself is
/// serialized straight to JSON/CSV/XLSX). One field per (bucket,
/// complexity-shape, content-type) cell, in size-units (not points),
/// same "zero-filled, never missing" convention `RawScoringGrid` already
/// uses. Field names extend `RawScoringGrid`'s own `{bucket}_{content}`
/// names with a `{shape}` segment in between (`plain`/`branch`/`nested`
/// mirroring `weighted_loc::ComplexityShape`'s own variants); summing a
/// given bucket's three shapes back together for one content-type
/// reproduces `RawScoringGrid`'s matching field exactly (see
/// `ByShapeRawSplit`'s own doc).
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct RawScoringGridByShape {
    pub formatting_plain_production: f64,
    pub formatting_plain_test: f64,
    pub formatting_plain_comment: f64,
    pub formatting_plain_doc: f64,
    pub formatting_branch_production: f64,
    pub formatting_branch_test: f64,
    pub formatting_branch_comment: f64,
    pub formatting_branch_doc: f64,
    pub formatting_nested_production: f64,
    pub formatting_nested_test: f64,
    pub formatting_nested_comment: f64,
    pub formatting_nested_doc: f64,
    pub low_plain_production: f64,
    pub low_plain_test: f64,
    pub low_plain_comment: f64,
    pub low_plain_doc: f64,
    pub low_branch_production: f64,
    pub low_branch_test: f64,
    pub low_branch_comment: f64,
    pub low_branch_doc: f64,
    pub low_nested_production: f64,
    pub low_nested_test: f64,
    pub low_nested_comment: f64,
    pub low_nested_doc: f64,
    pub medium_low_plain_production: f64,
    pub medium_low_plain_test: f64,
    pub medium_low_plain_comment: f64,
    pub medium_low_plain_doc: f64,
    pub medium_low_branch_production: f64,
    pub medium_low_branch_test: f64,
    pub medium_low_branch_comment: f64,
    pub medium_low_branch_doc: f64,
    pub medium_low_nested_production: f64,
    pub medium_low_nested_test: f64,
    pub medium_low_nested_comment: f64,
    pub medium_low_nested_doc: f64,
    pub medium_high_plain_production: f64,
    pub medium_high_plain_test: f64,
    pub medium_high_plain_comment: f64,
    pub medium_high_plain_doc: f64,
    pub medium_high_branch_production: f64,
    pub medium_high_branch_test: f64,
    pub medium_high_branch_comment: f64,
    pub medium_high_branch_doc: f64,
    pub medium_high_nested_production: f64,
    pub medium_high_nested_test: f64,
    pub medium_high_nested_comment: f64,
    pub medium_high_nested_doc: f64,
    pub high_plain_production: f64,
    pub high_plain_test: f64,
    pub high_plain_comment: f64,
    pub high_plain_doc: f64,
    pub high_branch_production: f64,
    pub high_branch_test: f64,
    pub high_branch_comment: f64,
    pub high_branch_doc: f64,
    pub high_nested_production: f64,
    pub high_nested_test: f64,
    pub high_nested_comment: f64,
    pub high_nested_doc: f64,
    pub move_plain_production: f64,
    pub move_plain_test: f64,
    pub move_plain_comment: f64,
    pub move_plain_doc: f64,
    pub move_branch_production: f64,
    pub move_branch_test: f64,
    pub move_branch_comment: f64,
    pub move_branch_doc: f64,
    pub move_nested_production: f64,
    pub move_nested_test: f64,
    pub move_nested_comment: f64,
    pub move_nested_doc: f64,
    pub copy_plain_production: f64,
    pub copy_plain_test: f64,
    pub copy_plain_comment: f64,
    pub copy_plain_doc: f64,
    pub copy_branch_production: f64,
    pub copy_branch_test: f64,
    pub copy_branch_comment: f64,
    pub copy_branch_doc: f64,
    pub copy_nested_production: f64,
    pub copy_nested_test: f64,
    pub copy_nested_comment: f64,
    pub copy_nested_doc: f64,
    pub new_plain_production: f64,
    pub new_plain_test: f64,
    pub new_plain_comment: f64,
    pub new_plain_doc: f64,
    pub new_branch_production: f64,
    pub new_branch_test: f64,
    pub new_branch_comment: f64,
    pub new_branch_doc: f64,
    pub new_nested_production: f64,
    pub new_nested_test: f64,
    pub new_nested_comment: f64,
    pub new_nested_doc: f64,
}

/// Pre-`factor_comment`/`factor_doc` content-type split, pooled per
/// bucket -- a flattened, publicly-serializable mirror of
/// `weighted_loc::ScoringResult::neutral_content_grid`'s
/// `HashMap<Bucket, NeutralContentSplit>` (crate-private; `Row` itself is
/// serialized straight to JSON/CSV/XLSX). One field per (bucket,
/// content-type) cell, in size-units (not points), same "zero-filled,
/// never missing" convention `RawScoringGrid` already uses. Unlike
/// `RawScoringGrid`, there is no `production`/`test` split here -- see
/// `NeutralContentSplit`'s own doc for why. Field names carry an extra
/// `_neutral_` segment (`{bucket}_neutral_comment/doc/code`, not
/// `{bucket}_comment/doc`) solely to avoid colliding, once flattened
/// into the same `WeightedLocBreakdown`, with `RawScoringGrid`'s own
/// identically-named `{bucket}_comment`/`{bucket}_doc` fields -- two
/// `#[serde(flatten)]` fields emitting the same JSON key would silently
/// duplicate it (caught at Elm-codegen time, not by `cargo check`, since
/// plain Rust field names on two separate structs don't collide).
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct NeutralContentGrid {
    pub formatting_neutral_comment: f64,
    pub formatting_neutral_doc: f64,
    pub formatting_neutral_code: f64,
    pub low_neutral_comment: f64,
    pub low_neutral_doc: f64,
    pub low_neutral_code: f64,
    pub medium_low_neutral_comment: f64,
    pub medium_low_neutral_doc: f64,
    pub medium_low_neutral_code: f64,
    pub medium_high_neutral_comment: f64,
    pub medium_high_neutral_doc: f64,
    pub medium_high_neutral_code: f64,
    pub high_neutral_comment: f64,
    pub high_neutral_doc: f64,
    pub high_neutral_code: f64,
    pub move_neutral_comment: f64,
    pub move_neutral_doc: f64,
    pub move_neutral_code: f64,
    pub copy_neutral_comment: f64,
    pub copy_neutral_doc: f64,
    pub copy_neutral_code: f64,
    pub new_neutral_comment: f64,
    pub new_neutral_doc: f64,
    pub new_neutral_code: f64,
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
