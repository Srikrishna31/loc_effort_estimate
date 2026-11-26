//! Build a single `Row` for each of the three row shapes: one PR, one file
//! within a PR (--file-details), or a subtotal/total/grand_total summary.
use crate::bitbucket::DiffstatFile;
use crate::comments::LineCounts;
use crate::pr_state::PrState;
use crate::rows::{
    ArtifactBucketPoints, BreakdownCounts, ChurnInfo, EffortTotals, FileInfo, LineTotal,
    LocVelocityInfo, ModuleEffortTotals, ModuleInfo, MonthlyTrendInfo, NeutralContentGrid,
    NoveltyBucketPoints, PerFileBreakdown, PrIdentity, RawScoringGrid, RawScoringGridByShape, Row,
    RowLineCounts, RowType, SummaryTotals, WeightedLocBreakdown, WeightedLocInfo, WlbRollup,
};
use crate::stats::{PrDetail, Stats};
use crate::weighted_loc::{
    Bucket, ByShapeRawSplit, CategoryTotals, FileScoringTotals, NeutralContentSplit,
    RawContentSplit, WeightedLocSummary,
};
use std::collections::HashMap;

/// This bucket's points from `summary`'s category breakdown, or `0.0`
/// when the bucket had no matching content in this PR -- see
/// `WeightedLocBreakdown`'s "zero-filled, never missing" doc.
fn category_points(by_category: &HashMap<Bucket, CategoryTotals>, bucket: Bucket) -> f64 {
    by_category.get(&bucket).map_or(0.0, |c| c.points)
}

/// This bucket's raw content-type split from `summary.result.raw_grid`,
/// or an all-zero `RawContentSplit` when the bucket had no scored raw
/// content this PR -- same "zero-filled, never missing" convention
/// `category_points` above already uses.
fn raw_split(raw_grid: &HashMap<Bucket, RawContentSplit>, bucket: Bucket) -> RawContentSplit {
    raw_grid.get(&bucket).copied().unwrap_or_default()
}

fn raw_scoring_grid(raw_grid: &HashMap<Bucket, RawContentSplit>) -> RawScoringGrid {
    let formatting = raw_split(raw_grid, Bucket::Formatting);
    let low = raw_split(raw_grid, Bucket::Low);
    let medium_low = raw_split(raw_grid, Bucket::MediumLow);
    let medium_high = raw_split(raw_grid, Bucket::MediumHigh);
    let high = raw_split(raw_grid, Bucket::High);
    let move_ = raw_split(raw_grid, Bucket::Move);
    let copy = raw_split(raw_grid, Bucket::Copy);
    let new = raw_split(raw_grid, Bucket::New);
    RawScoringGrid {
        formatting_production: formatting.production,
        formatting_test: formatting.test,
        formatting_comment: formatting.comment,
        formatting_doc: formatting.doc,
        low_production: low.production,
        low_test: low.test,
        low_comment: low.comment,
        low_doc: low.doc,
        medium_low_production: medium_low.production,
        medium_low_test: medium_low.test,
        medium_low_comment: medium_low.comment,
        medium_low_doc: medium_low.doc,
        medium_high_production: medium_high.production,
        medium_high_test: medium_high.test,
        medium_high_comment: medium_high.comment,
        medium_high_doc: medium_high.doc,
        high_production: high.production,
        high_test: high.test,
        high_comment: high.comment,
        high_doc: high.doc,
        move_production: move_.production,
        move_test: move_.test,
        move_comment: move_.comment,
        move_doc: move_.doc,
        copy_production: copy.production,
        copy_test: copy.test,
        copy_comment: copy.comment,
        copy_doc: copy.doc,
        new_production: new.production,
        new_test: new.test,
        new_comment: new.comment,
        new_doc: new.doc,
    }
}

/// This bucket's raw content-type split, further broken out by
/// `ComplexityShape`, from `summary.result.raw_grid_by_shape` -- an
/// all-zero `ByShapeRawSplit` when the bucket had no scored raw content
/// this PR, same "zero-filled, never missing" convention `raw_split`
/// above already uses.
fn raw_shape_split(
    raw_grid_by_shape: &HashMap<Bucket, ByShapeRawSplit>,
    bucket: Bucket,
) -> ByShapeRawSplit {
    raw_grid_by_shape.get(&bucket).copied().unwrap_or_default()
}

fn raw_scoring_grid_by_shape(
    raw_grid_by_shape: &HashMap<Bucket, ByShapeRawSplit>,
) -> RawScoringGridByShape {
    let formatting = raw_shape_split(raw_grid_by_shape, Bucket::Formatting);
    let low = raw_shape_split(raw_grid_by_shape, Bucket::Low);
    let medium_low = raw_shape_split(raw_grid_by_shape, Bucket::MediumLow);
    let medium_high = raw_shape_split(raw_grid_by_shape, Bucket::MediumHigh);
    let high = raw_shape_split(raw_grid_by_shape, Bucket::High);
    let move_ = raw_shape_split(raw_grid_by_shape, Bucket::Move);
    let copy = raw_shape_split(raw_grid_by_shape, Bucket::Copy);
    let new = raw_shape_split(raw_grid_by_shape, Bucket::New);
    RawScoringGridByShape {
        formatting_plain_production: formatting.plain.production,
        formatting_plain_test: formatting.plain.test,
        formatting_plain_comment: formatting.plain.comment,
        formatting_plain_doc: formatting.plain.doc,
        formatting_branch_production: formatting.branch.production,
        formatting_branch_test: formatting.branch.test,
        formatting_branch_comment: formatting.branch.comment,
        formatting_branch_doc: formatting.branch.doc,
        formatting_nested_production: formatting.nested.production,
        formatting_nested_test: formatting.nested.test,
        formatting_nested_comment: formatting.nested.comment,
        formatting_nested_doc: formatting.nested.doc,
        low_plain_production: low.plain.production,
        low_plain_test: low.plain.test,
        low_plain_comment: low.plain.comment,
        low_plain_doc: low.plain.doc,
        low_branch_production: low.branch.production,
        low_branch_test: low.branch.test,
        low_branch_comment: low.branch.comment,
        low_branch_doc: low.branch.doc,
        low_nested_production: low.nested.production,
        low_nested_test: low.nested.test,
        low_nested_comment: low.nested.comment,
        low_nested_doc: low.nested.doc,
        medium_low_plain_production: medium_low.plain.production,
        medium_low_plain_test: medium_low.plain.test,
        medium_low_plain_comment: medium_low.plain.comment,
        medium_low_plain_doc: medium_low.plain.doc,
        medium_low_branch_production: medium_low.branch.production,
        medium_low_branch_test: medium_low.branch.test,
        medium_low_branch_comment: medium_low.branch.comment,
        medium_low_branch_doc: medium_low.branch.doc,
        medium_low_nested_production: medium_low.nested.production,
        medium_low_nested_test: medium_low.nested.test,
        medium_low_nested_comment: medium_low.nested.comment,
        medium_low_nested_doc: medium_low.nested.doc,
        medium_high_plain_production: medium_high.plain.production,
        medium_high_plain_test: medium_high.plain.test,
        medium_high_plain_comment: medium_high.plain.comment,
        medium_high_plain_doc: medium_high.plain.doc,
        medium_high_branch_production: medium_high.branch.production,
        medium_high_branch_test: medium_high.branch.test,
        medium_high_branch_comment: medium_high.branch.comment,
        medium_high_branch_doc: medium_high.branch.doc,
        medium_high_nested_production: medium_high.nested.production,
        medium_high_nested_test: medium_high.nested.test,
        medium_high_nested_comment: medium_high.nested.comment,
        medium_high_nested_doc: medium_high.nested.doc,
        high_plain_production: high.plain.production,
        high_plain_test: high.plain.test,
        high_plain_comment: high.plain.comment,
        high_plain_doc: high.plain.doc,
        high_branch_production: high.branch.production,
        high_branch_test: high.branch.test,
        high_branch_comment: high.branch.comment,
        high_branch_doc: high.branch.doc,
        high_nested_production: high.nested.production,
        high_nested_test: high.nested.test,
        high_nested_comment: high.nested.comment,
        high_nested_doc: high.nested.doc,
        move_plain_production: move_.plain.production,
        move_plain_test: move_.plain.test,
        move_plain_comment: move_.plain.comment,
        move_plain_doc: move_.plain.doc,
        move_branch_production: move_.branch.production,
        move_branch_test: move_.branch.test,
        move_branch_comment: move_.branch.comment,
        move_branch_doc: move_.branch.doc,
        move_nested_production: move_.nested.production,
        move_nested_test: move_.nested.test,
        move_nested_comment: move_.nested.comment,
        move_nested_doc: move_.nested.doc,
        copy_plain_production: copy.plain.production,
        copy_plain_test: copy.plain.test,
        copy_plain_comment: copy.plain.comment,
        copy_plain_doc: copy.plain.doc,
        copy_branch_production: copy.branch.production,
        copy_branch_test: copy.branch.test,
        copy_branch_comment: copy.branch.comment,
        copy_branch_doc: copy.branch.doc,
        copy_nested_production: copy.nested.production,
        copy_nested_test: copy.nested.test,
        copy_nested_comment: copy.nested.comment,
        copy_nested_doc: copy.nested.doc,
        new_plain_production: new.plain.production,
        new_plain_test: new.plain.test,
        new_plain_comment: new.plain.comment,
        new_plain_doc: new.plain.doc,
        new_branch_production: new.branch.production,
        new_branch_test: new.branch.test,
        new_branch_comment: new.branch.comment,
        new_branch_doc: new.branch.doc,
        new_nested_production: new.nested.production,
        new_nested_test: new.nested.test,
        new_nested_comment: new.nested.comment,
        new_nested_doc: new.nested.doc,
    }
}

/// This bucket's pre-`factor_comment`/`factor_doc` content-type split
/// from `summary.result.neutral_content_grid` -- an all-zero
/// `NeutralContentSplit` when the bucket had no scored raw content this
/// PR, same "zero-filled, never missing" convention `raw_split` above
/// already uses.
fn neutral_split(
    neutral_content_grid: &HashMap<Bucket, NeutralContentSplit>,
    bucket: Bucket,
) -> NeutralContentSplit {
    neutral_content_grid.get(&bucket).copied().unwrap_or_default()
}

fn neutral_content_grid(
    neutral_content_grid: &HashMap<Bucket, NeutralContentSplit>,
) -> NeutralContentGrid {
    let formatting = neutral_split(neutral_content_grid, Bucket::Formatting);
    let low = neutral_split(neutral_content_grid, Bucket::Low);
    let medium_low = neutral_split(neutral_content_grid, Bucket::MediumLow);
    let medium_high = neutral_split(neutral_content_grid, Bucket::MediumHigh);
    let high = neutral_split(neutral_content_grid, Bucket::High);
    let move_ = neutral_split(neutral_content_grid, Bucket::Move);
    let copy = neutral_split(neutral_content_grid, Bucket::Copy);
    let new = neutral_split(neutral_content_grid, Bucket::New);
    NeutralContentGrid {
        formatting_neutral_comment: formatting.comment,
        formatting_neutral_doc: formatting.doc,
        formatting_neutral_code: formatting.code,
        low_neutral_comment: low.comment,
        low_neutral_doc: low.doc,
        low_neutral_code: low.code,
        medium_low_neutral_comment: medium_low.comment,
        medium_low_neutral_doc: medium_low.doc,
        medium_low_neutral_code: medium_low.code,
        medium_high_neutral_comment: medium_high.comment,
        medium_high_neutral_doc: medium_high.doc,
        medium_high_neutral_code: medium_high.code,
        high_neutral_comment: high.comment,
        high_neutral_doc: high.doc,
        high_neutral_code: high.code,
        move_neutral_comment: move_.comment,
        move_neutral_doc: move_.doc,
        move_neutral_code: move_.code,
        copy_neutral_comment: copy.comment,
        copy_neutral_doc: copy.doc,
        copy_neutral_code: copy.code,
        new_neutral_comment: new.comment,
        new_neutral_doc: new.doc,
        new_neutral_code: new.code,
    }
}

fn weighted_loc_breakdown(summary: &WeightedLocSummary) -> WeightedLocBreakdown {
    WeightedLocBreakdown {
        rollup: WlbRollup {
            added_points: summary.result.added_points,
            removed_points: summary.result.removed_points,
        },
        novelty: NoveltyBucketPoints {
            formatting_points: category_points(&summary.result.by_category, Bucket::Formatting),
            low_points: category_points(&summary.result.by_category, Bucket::Low),
            medium_low_points: category_points(&summary.result.by_category, Bucket::MediumLow),
            medium_high_points: category_points(&summary.result.by_category, Bucket::MediumHigh),
            high_points: category_points(&summary.result.by_category, Bucket::High),
            move_points: category_points(&summary.result.by_category, Bucket::Move),
            copy_points: category_points(&summary.result.by_category, Bucket::Copy),
            new_points: category_points(&summary.result.by_category, Bucket::New),
        },
        artifact: ArtifactBucketPoints {
            production_points: summary.result.by_artifact.production,
            test_points: summary.result.by_artifact.test,
            comment_points: summary.result.by_artifact.comment,
            doc_points: summary.result.by_artifact.doc,
            traceability_points: summary.result.by_artifact.traceability,
            traceability_added_removed_count: summary
                .result
                .by_artifact
                .traceability_added_removed_count,
            traceability_relocated_count: summary.result.by_artifact.traceability_relocated_count,
        },
        raw_grid: raw_scoring_grid(&summary.result.raw_grid),
        raw_grid_by_shape: raw_scoring_grid_by_shape(&summary.result.raw_grid_by_shape),
        neutral_content_grid: neutral_content_grid(&summary.result.neutral_content_grid),
        moved_lines: summary.metadata.moved_lines,
        moved_lines_cross_pr: summary.metadata.moved_lines_cross_pr,
        copied_lines: summary.metadata.copied_lines,
        pr_touched_lines: summary.metadata.pr_touched_lines,
    }
}

/// Same shape as `weighted_loc_breakdown` above, fed by one file's
/// `FileScoringTotals` instead of a whole PR's `WeightedLocSummary` --
/// `FileScoringTotals` carries exactly the fields `WeightedLocBreakdown`
/// mirrors (see `PerFileBreakdown`'s own doc), so this is a direct
/// field-for-field translation, not a lossy approximation.
fn weighted_loc_breakdown_for_file(totals: &FileScoringTotals) -> WeightedLocBreakdown {
    WeightedLocBreakdown {
        rollup: WlbRollup {
            added_points: totals.added_points,
            removed_points: totals.removed_points,
        },
        novelty: NoveltyBucketPoints {
            formatting_points: category_points(&totals.by_category, Bucket::Formatting),
            low_points: category_points(&totals.by_category, Bucket::Low),
            medium_low_points: category_points(&totals.by_category, Bucket::MediumLow),
            medium_high_points: category_points(&totals.by_category, Bucket::MediumHigh),
            high_points: category_points(&totals.by_category, Bucket::High),
            move_points: category_points(&totals.by_category, Bucket::Move),
            copy_points: category_points(&totals.by_category, Bucket::Copy),
            new_points: category_points(&totals.by_category, Bucket::New),
        },
        artifact: ArtifactBucketPoints {
            production_points: totals.by_artifact.production,
            test_points: totals.by_artifact.test,
            comment_points: totals.by_artifact.comment,
            doc_points: totals.by_artifact.doc,
            traceability_points: totals.by_artifact.traceability,
            traceability_added_removed_count: totals.by_artifact.traceability_added_removed_count,
            traceability_relocated_count: totals.by_artifact.traceability_relocated_count,
        },
        raw_grid: raw_scoring_grid(&totals.raw_grid),
        raw_grid_by_shape: raw_scoring_grid_by_shape(&totals.raw_grid_by_shape),
        neutral_content_grid: neutral_content_grid(&totals.neutral_content_grid),
        moved_lines: totals.moved_lines,
        moved_lines_cross_pr: totals.moved_lines_cross_pr,
        copied_lines: totals.copied_lines,
        pr_touched_lines: totals.pr_touched_lines,
    }
}

/// `WeightedLocInfo::per_file` for a scored summary -- every entry of
/// `summary.result.per_file`, converted and sorted by path for
/// deterministic JSON output (`HashMap` iteration order is otherwise
/// unspecified). Empty for `None`/an unscored summary, same "empty means
/// nothing to show" convention `PerFileBreakdown`'s own doc describes.
fn per_file_breakdowns(wl: Option<&WeightedLocSummary>) -> Vec<PerFileBreakdown> {
    let Some(summary) = wl else {
        return Vec::new();
    };
    let mut entries: Vec<PerFileBreakdown> = summary
        .result
        .per_file
        .iter()
        .map(|(path, totals)| PerFileBreakdown {
            path: path.clone(),
            breakdown: weighted_loc_breakdown_for_file(totals),
        })
        .collect();
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    entries
}

/// Builds the `WeightedLocInfo` wire/row shape from an already-scored
/// `WeightedLocSummary` -- `None` means "unavailable" (never scored, or
/// scoring failed and was dropped, see `fetch_weighted_loc`'s doc
/// comment). Factored out of `pr_row` so `dashboard::rescan`'s `POST
/// /api/rescan` (Phase 7 Tier 2) can build the exact same response shape
/// for a freshly-recomputed summary without duplicating the `"ok"`/
/// `"partial"`/`"unavailable"` status classification.
pub(crate) fn weighted_loc_info_from_summary(wl: Option<&WeightedLocSummary>) -> WeightedLocInfo {
    let status = match wl {
        None => "unavailable".to_string(),
        Some(s) => {
            if s.metadata.completeness.fetch_failed
                || s.metadata.completeness.diff_truncated
                || !s
                    .metadata
                    .completeness
                    .snapshot_fetch_failed_paths
                    .is_empty()
            {
                "partial".to_string()
            } else {
                "ok".to_string()
            }
        }
    };
    WeightedLocInfo {
        status,
        points_added: wl.map(|s| s.result.added_points),
        points_removed: wl.map(|s| s.result.removed_points),
        breakdown: wl.map(weighted_loc_breakdown),
        per_file: per_file_breakdowns(wl),
    }
}

/// `WeightedLocInfo` with every figure absent -- the shared "nothing to
/// show" value both a never-scored PR (`wl: None`) and a scored PR whose
/// `per_file` has no entry for this exact path (e.g. a pure binary diff,
/// or a rename with no content change -- see `credit_file_added_points`'s
/// "only touched when there's something to credit" convention) fall back
/// to.
fn unavailable_weighted_loc_info() -> WeightedLocInfo {
    WeightedLocInfo {
        status: "unavailable".to_string(),
        points_added: None,
        points_removed: None,
        breakdown: None,
        per_file: Vec::new(),
    }
}

/// This path's status within `summary`, same "ok"/"partial" classification
/// `weighted_loc_info_from_summary` uses for a whole PR, but path-aware for
/// `snapshot_fetch_failed_paths`: a file whose own content fetch failed
/// still surfaces as `"partial"` even when every *other* file in the PR
/// fetched fine, rather than inheriting a blanket PR-wide verdict.
fn weighted_loc_status_for_file(summary: &WeightedLocSummary, path: &str) -> String {
    let c = &summary.metadata.completeness;
    if c.fetch_failed
        || c.diff_truncated
        || c.snapshot_fetch_failed_paths.iter().any(|p| p == path)
    {
        "partial".to_string()
    } else {
        "ok".to_string()
    }
}

/// `WeightedLocInfo` for a single file within a PR (see `RowType::File`/
/// `OpenFile`/`ChurnFile`), looked up from the PR's already-scored
/// `WeightedLocSummary` by path. `per_file` is always empty here -- unlike
/// a PR row's `WeightedLocInfo`, a file row's breakdown is already the
/// most granular level there is, so there's no further nesting.
fn weighted_loc_info_for_file(wl: Option<&WeightedLocSummary>, path: &str) -> WeightedLocInfo {
    let Some(summary) = wl else {
        return unavailable_weighted_loc_info();
    };
    let Some(totals) = summary.result.per_file.get(path) else {
        return unavailable_weighted_loc_info();
    };
    WeightedLocInfo {
        status: weighted_loc_status_for_file(summary, path),
        points_added: Some(totals.added_points),
        points_removed: Some(totals.removed_points),
        breakdown: Some(weighted_loc_breakdown_for_file(totals)),
        per_file: Vec::new(),
    }
}

pub(crate) fn pr_row(name: &str, repo: &str, pr: &PrDetail, weighted_loc_requested: bool) -> Row {
    let ls = pr.line_stats;
    let wl = pr.weighted_loc.as_ref();
    let weighted_loc = weighted_loc_requested.then(|| weighted_loc_info_from_summary(wl));
    Row {
        identity: PrIdentity {
            row_type: RowType::Pr,
            user: name.to_string(),
            repo: repo.to_string(),
            pr_id: Some(pr.id),
            title: Some(pr.title.clone()),
            created_on: Some(pr.created_on.clone()),
            merged_on: Some(pr.merged_on.clone()),
            pr_state: Some(pr.state.as_str().to_string()),
            pr_url: Some(pr.url.clone()),
            dest_commit_hash: Some(pr.dest_commit_hash.clone()),
            source_commit_hash: Some(pr.source_commit_hash.clone()),
            prs: None,
        },
        counts: RowLineCounts {
            total: LineTotal::new(pr.total.added, pr.total.removed),
            breakdown: Some(BreakdownCounts {
                new: pr.new,
                modified: pr.modified,
                test: pr.test,
                production: pr.production,
            }),
            line_stats: ls,
        },
        summary: None,
        file: None,
        module: None,
        monthly_trend: None,
        loc_velocity: None,
        churn: None,
        weighted_loc,
    }
}

/// Same as `pr_row`, but for the separate "Open/WIP PRs" table (see
/// `open_rows::build_open_rows`) -- identical field values, just tagged
/// `RowType::OpenPr` instead of `RowType::Pr` so every renderer can place
/// it in that table instead of the main Report one. Open/WIP PRs never
/// score weighted-loc (mirrors `file_churn`'s scope rule), so this always
/// passes `false` regardless of whether `--weighted-loc` was requested.
pub(crate) fn open_pr_row(name: &str, repo: &str, pr: &PrDetail) -> Row {
    let mut row = pr_row(name, repo, pr, false);
    row.identity.row_type = RowType::OpenPr;
    row
}

pub(crate) fn file_row(
    name: &str,
    repo: &str,
    pr_id: u64,
    pr_state: PrState,
    file: &DiffstatFile,
    wl: Option<&WeightedLocSummary>,
    weighted_loc_requested: bool,
) -> Row {
    Row {
        identity: PrIdentity {
            row_type: RowType::File,
            user: name.to_string(),
            repo: repo.to_string(),
            pr_id: Some(pr_id),
            title: None,
            created_on: None,
            merged_on: None,
            pr_state: Some(pr_state.as_str().to_string()),
            pr_url: None,
            dest_commit_hash: None,
            source_commit_hash: None,
            prs: None,
        },
        counts: RowLineCounts {
            total: LineTotal::new(file.lines_added, file.lines_removed),
            breakdown: None,
            line_stats: None,
        },
        summary: None,
        file: Some(FileInfo {
            path: file.path.clone(),
            status: file.status.clone(),
        }),
        module: None,
        monthly_trend: None,
        loc_velocity: None,
        churn: None,
        weighted_loc: weighted_loc_requested.then(|| weighted_loc_info_for_file(wl, &file.path)),
    }
}

/// Same as `file_row`, but for a file changed within an `OpenPr` row (see
/// `open_pr_row`), tagged `RowType::OpenFile` instead of `RowType::File`.
/// Open/WIP PRs never score weighted-loc (mirrors `open_pr_row`'s scope
/// rule), so this always passes `None`/`false` through to `file_row`
/// regardless of whether `--weighted-loc` was requested.
pub(crate) fn open_file_row(name: &str, repo: &str, pr_id: u64, file: &DiffstatFile) -> Row {
    let mut row = file_row(name, repo, pr_id, PrState::Open, file, None, false);
    row.identity.row_type = RowType::OpenFile;
    row
}

/// One ranked entry in the "High-Churn Files" section (see
/// `RowType::ChurnFile`/`churn_stats::build_churn_file_rows`). Reuses
/// every `File`-row field via `file_row` (`counts.total`/`file`/
/// `identity.pr_state`), but unlike `file_row` also sets `identity.pr_url`
/// to `Some` -- a ranked, cross-PR file list benefits from a direct link
/// back to the PR that touched it, more than a nested per-PR file row
/// does. `pre_pr_lines`/`churn_pct` are the caller's already-computed
/// values (`None`/`None` on a failed fetch; `Some(0)`/`Some(0.0)` for a
/// binary/untrackable-rename file -- see `RowType::ChurnFile`). Unlike
/// `open_file_row`, a churn file's parent PR can genuinely have scored
/// weighted-loc (the merged+closed PRs `build_churn_file_rows` draws from
/// are the same ones `pr_row` scores), so `wl`/`weighted_loc_requested`
/// are threaded through to `file_row` exactly as `build_rows.rs` does for
/// plain `File` rows.
#[allow(clippy::too_many_arguments)]
pub(crate) fn churn_file_row(
    name: &str,
    repo: &str,
    pr_id: u64,
    pr_state: PrState,
    pr_url: &str,
    file: &DiffstatFile,
    pre_pr_lines: Option<i64>,
    churn_pct: Option<f64>,
    wl: Option<&WeightedLocSummary>,
    weighted_loc_requested: bool,
) -> Row {
    let mut row = file_row(
        name,
        repo,
        pr_id,
        pr_state,
        file,
        wl,
        weighted_loc_requested,
    );
    row.identity.row_type = RowType::ChurnFile;
    row.identity.pr_url = Some(pr_url.to_string());
    row.churn = Some(ChurnInfo {
        pre_pr_lines,
        churn_pct,
    });
    row
}

/// Build an open-PR subtotal/total/grand_total row (see
/// `RowType::OpenSubtotal`/`OpenTotal`/`OpenGrandTotal`). Unlike
/// `summary_row`, there's no merged/closed split to report here: every
/// open PR is already one single bucket, so `stats` (the user/repo's
/// `RepoStats::open`, or an accumulated sum of several) maps straight onto
/// `counts`/`identity.prs` and `summary` stays `None` throughout.
pub(crate) fn open_summary_row(row_type: RowType, name: &str, repo: &str, stats: &Stats) -> Row {
    Row {
        identity: PrIdentity {
            row_type,
            user: name.to_string(),
            repo: repo.to_string(),
            pr_id: None,
            title: None,
            created_on: None,
            merged_on: None,
            pr_state: None,
            pr_url: None,
            dest_commit_hash: None,
            source_commit_hash: None,
            prs: Some(stats.prs),
        },
        counts: RowLineCounts {
            total: LineTotal::new(stats.total.added, stats.total.removed),
            breakdown: Some(BreakdownCounts {
                new: stats.new,
                modified: stats.modified,
                test: stats.test,
                production: stats.production,
            }),
            line_stats: None,
        },
        summary: None,
        file: None,
        module: None,
        monthly_trend: None,
        loc_velocity: None,
        churn: None,
        weighted_loc: None,
    }
}

/// Build a subtotal/total/grand_total row. `counts.total`/`identity.prs`
/// are **total effort**: merged + closed combined, so declined work is
/// counted in the sum a reader sees first. `summary.delivered` breaks out
/// the merged-only subset (what actually shipped, i.e. "Delivered
/// (Merged)") and `summary.closed` the closed-only subset; the two always
/// sum to `counts.total`/`identity.prs`. The new-files/modified-files
/// breakdown and --line-stats detail stay merged-only (they describe
/// delivered code, not declined attempts).
pub(crate) fn summary_row(
    row_type: RowType,
    name: &str,
    repo: &str,
    merged: &Stats,
    closed: &Stats,
    line_stats: bool,
    weighted_loc: bool,
) -> Row {
    let effort_prs = merged.prs + closed.prs;
    let effort_added = merged.total.added + closed.total.added;
    let effort_removed = merged.total.removed + closed.total.removed;
    Row {
        identity: PrIdentity {
            row_type,
            user: name.to_string(),
            repo: repo.to_string(),
            pr_id: None,
            title: None,
            created_on: None,
            merged_on: None,
            pr_state: None,
            pr_url: None,
            dest_commit_hash: None,
            source_commit_hash: None,
            prs: Some(effort_prs),
        },
        counts: RowLineCounts {
            total: LineTotal::new(effort_added, effort_removed),
            breakdown: Some(BreakdownCounts {
                new: merged.new,
                modified: merged.modified,
                test: merged.test,
                production: merged.production,
            }),
            line_stats: line_stats.then(|| LineCounts {
                comment_added: merged.comment.added,
                comment_removed: merged.comment.removed,
                source_added: merged.source.added,
                source_removed: merged.source.removed,
                blank_added: merged.blank.added,
                blank_removed: merged.blank.removed,
            }),
        },
        summary: Some(SummaryTotals {
            delivered: EffortTotals {
                prs: merged.prs,
                lines: LineTotal::new(merged.total.added, merged.total.removed),
            },
            closed: EffortTotals {
                prs: closed.prs,
                lines: LineTotal::new(closed.total.added, closed.total.removed),
            },
        }),
        file: None,
        module: None,
        monthly_trend: None,
        loc_velocity: None,
        churn: None,
        weighted_loc: weighted_loc.then(|| WeightedLocInfo {
            status: "ok".to_string(),
            points_added: Some(merged.weighted_points.added),
            points_removed: Some(merged.weighted_points.removed),
            breakdown: None,
            per_file: Vec::new(),
        }),
    }
}

/// Build one `RowType::Module` row for the optional per-module LOC summary
/// (see `module_stats::build_module_rows`). `module.prs`/`module.
/// file_count` are this module's combined (delivered + closed) figures
/// across every matched PR; `module.delivered`/`module.closed` break those
/// out, same arithmetic pattern as `summary_row`'s `effort_*`/
/// `delivered`/`closed`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn module_row(
    module: &str,
    delivered_prs: u64,
    delivered_file_count: u64,
    delivered_added: i64,
    delivered_removed: i64,
    closed_prs: u64,
    closed_file_count: u64,
    closed_added: i64,
    closed_removed: i64,
) -> Row {
    let total_prs = delivered_prs + closed_prs;
    let total_file_count = delivered_file_count + closed_file_count;
    let total_added = delivered_added + closed_added;
    let total_removed = delivered_removed + closed_removed;
    Row {
        identity: PrIdentity {
            row_type: RowType::Module,
            user: String::new(),
            repo: String::new(),
            pr_id: None,
            title: None,
            created_on: None,
            merged_on: None,
            pr_state: None,
            pr_url: None,
            dest_commit_hash: None,
            source_commit_hash: None,
            prs: None,
        },
        counts: RowLineCounts {
            total: LineTotal::new(total_added, total_removed),
            breakdown: None,
            line_stats: None,
        },
        summary: None,
        file: None,
        module: Some(ModuleInfo {
            module: module.to_string(),
            prs: total_prs,
            file_count: total_file_count,
            delivered: ModuleEffortTotals {
                prs: delivered_prs,
                file_count: delivered_file_count,
                lines: LineTotal::new(delivered_added, delivered_removed),
            },
            closed: ModuleEffortTotals {
                prs: closed_prs,
                file_count: closed_file_count,
                lines: LineTotal::new(closed_added, closed_removed),
            },
            no_activity: false,
        }),
        monthly_trend: None,
        loc_velocity: None,
        churn: None,
        weighted_loc: None,
    }
}

/// Build one `RowType::Module` row for a configured module (see
/// `config::Config::modules`) that matched zero files anywhere in the
/// scanned data -- pre-seeded by `module_stats::build_module_rows` so
/// every configured module always appears in the Module Summary output,
/// rather than silently vanishing when no tracked user happened to touch
/// it. `module.no_activity` is `true`, which renderers use to show "N/A"
/// instead of 0 across every numeric column and highlight the row in red
/// (see `ModuleInfo`'s own doc) -- `module.prs`/`file_count`/`delivered`/
/// `closed` are left at their zero defaults, distinguished from a
/// genuinely-idle real module solely by this flag, never by field
/// nullness.
pub(crate) fn module_row_no_activity(module: &str) -> Row {
    Row {
        identity: PrIdentity {
            row_type: RowType::Module,
            user: String::new(),
            repo: String::new(),
            pr_id: None,
            title: None,
            created_on: None,
            merged_on: None,
            pr_state: None,
            pr_url: None,
            dest_commit_hash: None,
            source_commit_hash: None,
            prs: None,
        },
        counts: RowLineCounts::default(),
        summary: None,
        file: None,
        module: Some(ModuleInfo {
            module: module.to_string(),
            prs: 0,
            file_count: 0,
            delivered: ModuleEffortTotals::default(),
            closed: ModuleEffortTotals::default(),
            no_activity: true,
        }),
        monthly_trend: None,
        loc_velocity: None,
        churn: None,
        weighted_loc: None,
    }
}

/// Build one `RowType::MonthlyTrend` row for the "Monthly Trends"
/// section/sheet (see `monthly_stats::build_monthly_trend_rows`): one
/// calendar month's opened/merged PR counts, across every tracked
/// user/repo. Carries no user/repo (like `module_row`); every group other
/// than `monthly_trend` stays `None`/default, since none of them apply to
/// this row type.
pub(crate) fn monthly_trend_row(month: &str, opened_prs: u64, merged_prs: u64) -> Row {
    Row {
        identity: PrIdentity {
            row_type: RowType::MonthlyTrend,
            user: String::new(),
            repo: String::new(),
            pr_id: None,
            title: None,
            created_on: None,
            merged_on: None,
            pr_state: None,
            pr_url: None,
            dest_commit_hash: None,
            source_commit_hash: None,
            prs: None,
        },
        counts: RowLineCounts::default(),
        summary: None,
        file: None,
        module: None,
        monthly_trend: Some(MonthlyTrendInfo {
            month: month.to_string(),
            opened_prs,
            merged_prs,
        }),
        loc_velocity: None,
        churn: None,
        weighted_loc: None,
    }
}

/// Build one `RowType::LocVelocity` row for the "LOC Velocity by User"
/// pivot (see `loc_velocity_stats::build_loc_velocity_rows`): one
/// (bucket, user) cell's PR counts (opened by `created_on`, merged by
/// `merged_on`) and merged-only lines added/removed. Unlike
/// `monthly_trend_row`, `identity.user` is a real author name here (the
/// pivot is per-user, not a flat total); every other group stays
/// `None`/default, mirroring `monthly_trend_row`'s "carries nothing else"
/// shape.
pub(crate) fn loc_velocity_row(
    bucket: &str,
    user: &str,
    prs_opened: i64,
    prs_merged: i64,
    lines_added: i64,
    lines_removed: i64,
) -> Row {
    Row {
        identity: PrIdentity {
            row_type: RowType::LocVelocity,
            user: user.to_string(),
            repo: String::new(),
            pr_id: None,
            title: None,
            created_on: None,
            merged_on: None,
            pr_state: None,
            pr_url: None,
            dest_commit_hash: None,
            source_commit_hash: None,
            prs: None,
        },
        counts: RowLineCounts::default(),
        summary: None,
        file: None,
        module: None,
        monthly_trend: None,
        loc_velocity: Some(LocVelocityInfo {
            bucket: bucket.to_string(),
            lines_added,
            lines_removed,
            prs_opened,
            prs_merged,
        }),
        churn: None,
        weighted_loc: None,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::comments::CommentStyleTable;
    use crate::filters::ExcludeMatcher;
    use crate::pr_state::PrState;
    use crate::weighted_loc::{
        CompiledTagPatterns, ComplexityStyleTable, DiffAnalysisInput, EffortWeights,
        InputCompleteness, score_pr_diff,
    };

    // Same synthetic diff as
    // `weighted_loc::summary::tests::raw_grid_weighted_by_bucket_reproduces_added_points`,
    // scored through the real pipeline -- this exercises the full
    // `score_pr_diff` -> `PrDetail` -> `pr_row` path end-to-end (not a
    // hand-crafted `WeightedLocBreakdown`), the same path a real report
    // generation run takes. Regression guard for a bug where only
    // hand-built fixtures (used by earlier ad-hoc visual verification)
    // had non-zero `raw_grid`, masking that a real-diff-scored PR row's
    // JSON-embedded breakdown could come back all-zero.
    #[test]
    fn pr_row_from_real_scored_diff_has_non_zero_raw_grid_and_novelty_points() {
        let diff_text = [
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,2 +1,2 @@",
            "-int a = 1;",
            "+int a = 222222222;",
            " int b;",
            "@@ -10,0 +11,3 @@",
            "+int newvar = 5;",
            "+// a new helper comment",
            "+int othervar = 6;",
            "",
        ]
        .join("\n");

        let input = DiffAnalysisInput {
            diff_text,
            source_commit_hash: "abc123".to_string(),
            dest_commit_hash: "def456".to_string(),
            comparison_mode: crate::weighted_loc::ComparisonMode::DirectDiff,
            original_snapshots: HashMap::new(),
            completeness: InputCompleteness::default(),
        };
        let weights = EffortWeights::default();
        let summary = score_pr_diff(
            &input,
            &CommentStyleTable::built_in(),
            &ComplexityStyleTable::built_in(),
            &CompiledTagPatterns::new(&[]).unwrap(),
            &ExcludeMatcher::new(&[]).unwrap(),
            &ExcludeMatcher::new(&[]).unwrap(),
            &weights,
        )
        .unwrap();
        assert!(
            summary.result.added_points > 0.0,
            "fixture must actually score something"
        );

        let pr = PrDetail {
            id: 1,
            title: "Test PR".to_string(),
            merged_on: "2024-01-01".to_string(),
            created_on: "2024-01-01".to_string(),
            state: PrState::Merged,
            dest_commit_hash: "def456".to_string(),
            source_commit_hash: "abc123".to_string(),
            url: "https://example.test/pr/1".to_string(),
            total: crate::stats::LineDelta::default(),
            new: crate::stats::LineDelta::default(),
            modified: crate::stats::LineDelta::default(),
            test: crate::stats::LineDelta::default(),
            production: crate::stats::LineDelta::default(),
            files: Vec::new(),
            line_stats: None,
            weighted_loc: Some(summary.clone()),
        };
        let row = pr_row("Jane", "repo-a", &pr, true);
        let breakdown = row
            .weighted_loc
            .expect("weighted_loc requested")
            .breakdown
            .expect("breakdown present for a scored PR");

        // The row's flattened `raw_grid` must reproduce the same
        // non-empty, non-zero picture `summary.result.raw_grid` has --
        // this is the exact conversion `weighted_loc_breakdown`/
        // `raw_scoring_grid` perform, asserted end-to-end rather than
        // just unit-tested on a hand-built `HashMap`.
        let grid_sum = breakdown.raw_grid.low_production
            + breakdown.raw_grid.low_test
            + breakdown.raw_grid.low_comment
            + breakdown.raw_grid.low_doc
            + breakdown.raw_grid.medium_low_production
            + breakdown.raw_grid.medium_low_test
            + breakdown.raw_grid.medium_low_comment
            + breakdown.raw_grid.medium_low_doc
            + breakdown.raw_grid.new_production
            + breakdown.raw_grid.new_test
            + breakdown.raw_grid.new_comment
            + breakdown.raw_grid.new_doc;
        assert!(
            grid_sum > 0.0,
            "pr_row's embedded raw_grid must not be all-zero for a real scored diff: {:?}",
            breakdown.raw_grid
        );

        // And the baked novelty bucket points (the server-computed
        // figures the Elm table falls back on before Tier-1's
        // `applyLiveWeights` runs) must likewise be non-zero.
        assert!(
            breakdown.novelty.low_points + breakdown.novelty.medium_low_points > 0.0,
            "pr_row's novelty bucket points must not be all-zero for a real scored diff: {:?}",
            breakdown.novelty
        );
    }

    fn scored_single_file_summary() -> WeightedLocSummary {
        let diff_text = [
            "diff --git a/f.c b/f.c",
            "--- a/f.c",
            "+++ b/f.c",
            "@@ -1,2 +1,2 @@",
            "-int a = 1;",
            "+int a = 222222222;",
            " int b;",
            "@@ -10,0 +11,3 @@",
            "+int newvar = 5;",
            "+// a new helper comment",
            "+int othervar = 6;",
            "",
        ]
        .join("\n");
        let input = DiffAnalysisInput {
            diff_text,
            source_commit_hash: "abc123".to_string(),
            dest_commit_hash: "def456".to_string(),
            comparison_mode: crate::weighted_loc::ComparisonMode::DirectDiff,
            original_snapshots: HashMap::new(),
            completeness: InputCompleteness::default(),
        };
        score_pr_diff(
            &input,
            &CommentStyleTable::built_in(),
            &ComplexityStyleTable::built_in(),
            &CompiledTagPatterns::new(&[]).unwrap(),
            &ExcludeMatcher::new(&[]).unwrap(),
            &ExcludeMatcher::new(&[]).unwrap(),
            &EffortWeights::default(),
        )
        .unwrap()
    }

    fn diffstat_file(path: &str) -> DiffstatFile {
        DiffstatFile {
            path: path.to_string(),
            status: "modified".to_string(),
            lines_added: 4,
            lines_removed: 1,
            old_path: None,
            pre_pr_lines: Some(10),
        }
    }

    // Regression test for Phase C: a `File`/`ChurnFile` row's `weighted_loc`
    // must come from its own file's `per_file` entry, not the PR-level
    // rollup -- asserted against `summary.result.per_file.get("f.c")`
    // directly, not just "is non-zero", so a bug that accidentally wired
    // the PR-level totals in instead (same non-zero shape, wrong numbers)
    // would still be caught.
    #[test]
    fn file_row_weighted_loc_matches_its_own_per_file_entry() {
        let summary = scored_single_file_summary();
        let file_totals = summary
            .result
            .per_file
            .get("f.c")
            .expect("f.c must have scored content")
            .clone();

        let row = file_row(
            "Jane",
            "repo-a",
            1,
            PrState::Merged,
            &diffstat_file("f.c"),
            Some(&summary),
            true,
        );
        let wl = row.weighted_loc.expect("weighted_loc requested");
        assert_eq!(wl.status, "ok");
        assert_eq!(wl.points_added, Some(file_totals.added_points));
        assert_eq!(wl.points_removed, Some(file_totals.removed_points));
        assert!(wl.breakdown.is_some());
        assert!(
            wl.per_file.is_empty(),
            "a file row's own weighted_loc never nests a further per_file list"
        );
    }

    // A path with no scored content (never touched by `credit_file_*`,
    // e.g. a pure binary diff or a no-op rename) falls back to
    // "unavailable", not a panic/zeroed-out breakdown.
    #[test]
    fn file_row_weighted_loc_is_unavailable_for_an_unscored_path() {
        let summary = scored_single_file_summary();
        let row = file_row(
            "Jane",
            "repo-a",
            1,
            PrState::Merged,
            &diffstat_file("other.c"),
            Some(&summary),
            true,
        );
        let wl = row.weighted_loc.expect("weighted_loc requested");
        assert_eq!(wl.status, "unavailable");
        assert_eq!(wl.points_added, None);
        assert_eq!(wl.points_removed, None);
        assert!(wl.breakdown.is_none());
    }

    // When `--weighted-loc` wasn't requested at all, a file row carries no
    // `weighted_loc` whatsoever (not even an "unavailable" placeholder),
    // matching `pr_row`'s own `weighted_loc_requested.then(...)` convention.
    #[test]
    fn file_row_weighted_loc_is_none_when_not_requested() {
        let summary = scored_single_file_summary();
        let row = file_row(
            "Jane",
            "repo-a",
            1,
            PrState::Merged,
            &diffstat_file("f.c"),
            Some(&summary),
            false,
        );
        assert!(row.weighted_loc.is_none());
    }

    // `churn_file_row` wraps `file_row`, so it must thread the same
    // per-file lookup through -- a ranked "High-Churn Files" entry should
    // show the same weighted change score a nested `File` row for the
    // same PR/path would.
    #[test]
    fn churn_file_row_weighted_loc_matches_its_own_per_file_entry() {
        let summary = scored_single_file_summary();
        let file_totals = summary
            .result
            .per_file
            .get("f.c")
            .expect("f.c must have scored content")
            .clone();

        let row = churn_file_row(
            "Jane",
            "repo-a",
            1,
            PrState::Merged,
            "https://example.test/pr/1",
            &diffstat_file("f.c"),
            Some(10),
            Some(50.0),
            Some(&summary),
            true,
        );
        let wl = row.weighted_loc.expect("weighted_loc requested");
        assert_eq!(wl.points_added, Some(file_totals.added_points));
        assert_eq!(wl.points_removed, Some(file_totals.removed_points));
    }

    // `open_file_row` always passes `None`/`false` through regardless of
    // the caller's own `--weighted-loc` setting, since Open/WIP PRs never
    // score weighted-loc (see `open_pr_row`'s doc).
    #[test]
    fn open_file_row_never_carries_weighted_loc() {
        let row = open_file_row("Jane", "repo-a", 1, &diffstat_file("f.c"));
        assert!(row.weighted_loc.is_none());
    }
}
