//! Build a single `Row` for each of the three row shapes: one PR, one file
//! within a PR (--file-details), or a subtotal/total/grand_total summary.
use crate::bitbucket::DiffstatFile;
use crate::pr_state::PrState;
use crate::rows::{
    ArtifactBucketPoints, NoveltyBucketPoints, Row, RowType, WeightedLocBreakdown, WlbRollup,
};
use crate::stats::{PrDetail, Stats};
use crate::weighted_loc::{Bucket, CategoryTotals, WeightedLocSummary};
use std::collections::HashMap;

/// This bucket's points from `summary`'s category breakdown, or `0.0`
/// when the bucket had no matching content in this PR -- see
/// `WeightedLocBreakdown`'s "zero-filled, never missing" doc.
fn category_points(by_category: &HashMap<Bucket, CategoryTotals>, bucket: Bucket) -> f64 {
    by_category.get(&bucket).map_or(0.0, |c| c.points)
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
            new_points: category_points(&summary.result.by_category, Bucket::New),
        },
        artifact: ArtifactBucketPoints {
            production_points: summary.result.by_artifact.production,
            test_points: summary.result.by_artifact.test,
            comment_points: summary.result.by_artifact.comment,
            doc_points: summary.result.by_artifact.doc,
            traceability_points: summary.result.by_artifact.traceability,
        },
        moved_lines: summary.metadata.moved_lines,
        pr_touched_lines: summary.metadata.pr_touched_lines,
    }
}

pub(crate) fn pr_row(name: &str, repo: &str, pr: &PrDetail, weighted_loc_requested: bool) -> Row {
    let ls = pr.line_stats;
    let wl = pr.weighted_loc.as_ref();
    let weighted_loc_status = match (weighted_loc_requested, wl) {
        (false, _) => None,
        (true, None) => Some("unavailable".to_string()),
        (true, Some(s)) => Some(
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
            },
        ),
    };
    Row {
        row_type: RowType::Pr,
        user: name.to_string(),
        repo: repo.to_string(),
        pr_id: Some(pr.id),
        title: Some(pr.title.clone()),
        merged_on: Some(pr.merged_on.clone()),
        created_on: Some(pr.created_on.clone()),
        pr_state: Some(pr.state.as_str().to_string()),
        pr_url: Some(pr.url.clone()),
        file_path: None,
        file_status: None,
        prs: None,
        lines_added: pr.total.added,
        lines_removed: pr.total.removed,
        lines_net: pr.total.added - pr.total.removed,
        lines_total_change: pr.total.added + pr.total.removed,
        lines_added_new: Some(pr.new.added),
        lines_removed_new: Some(pr.new.removed),
        lines_added_modified: Some(pr.modified.added),
        lines_removed_modified: Some(pr.modified.removed),
        lines_added_test: Some(pr.test.added),
        lines_removed_test: Some(pr.test.removed),
        lines_added_production: Some(pr.production.added),
        lines_removed_production: Some(pr.production.removed),
        comment_lines_added: ls.map(|s| s.comment_added),
        comment_lines_removed: ls.map(|s| s.comment_removed),
        source_lines_added: ls.map(|s| s.source_added),
        source_lines_removed: ls.map(|s| s.source_removed),
        blank_lines_added: ls.map(|s| s.blank_added),
        blank_lines_removed: ls.map(|s| s.blank_removed),
        delivered_prs: None,
        delivered_lines_added: None,
        delivered_lines_removed: None,
        delivered_lines_net: None,
        delivered_lines_total_change: None,
        closed_prs: None,
        closed_lines_added: None,
        closed_lines_removed: None,
        closed_lines_net: None,
        closed_lines_total_change: None,
        module: None,
        module_prs: None,
        module_file_count: None,
        module_delivered_prs: None,
        module_delivered_file_count: None,
        module_delivered_lines_added: None,
        module_delivered_lines_removed: None,
        module_delivered_lines_net: None,
        module_delivered_lines_total_change: None,
        module_closed_prs: None,
        module_closed_file_count: None,
        module_closed_lines_added: None,
        module_closed_lines_removed: None,
        module_closed_lines_net: None,
        module_closed_lines_total_change: None,
        module_no_activity: false,
        month: None,
        monthly_opened_prs: None,
        monthly_merged_prs: None,
        bucket: None,
        bucket_lines_added: None,
        bucket_lines_removed: None,
        bucket_prs_opened: None,
        bucket_prs_merged: None,
        pre_pr_lines: None,
        churn_pct: None,
        weighted_points_added: wl.map(|s| s.result.added_points),
        weighted_points_removed: wl.map(|s| s.result.removed_points),
        weighted_loc_breakdown: wl.map(weighted_loc_breakdown),
        weighted_loc_status,
    }
}

/// Same as `pr_row`, but for the separate "Open/WIP PRs" table (see
/// `open_rows::build_open_rows`) -- identical field values, just tagged
/// `RowType::OpenPr` instead of `RowType::Pr` so every renderer can place
/// it in that table instead of the main Report one. Open/WIP PRs never
/// score weighted-loc (mirrors `file_churn`'s scope rule), so this always
/// passes `false` regardless of whether `--weighted-loc` was requested.
pub(crate) fn open_pr_row(name: &str, repo: &str, pr: &PrDetail) -> Row {
    Row {
        row_type: RowType::OpenPr,
        ..pr_row(name, repo, pr, false)
    }
}

pub(crate) fn file_row(
    name: &str,
    repo: &str,
    pr_id: u64,
    pr_state: PrState,
    file: &DiffstatFile,
) -> Row {
    Row {
        row_type: RowType::File,
        user: name.to_string(),
        repo: repo.to_string(),
        pr_id: Some(pr_id),
        title: None,
        merged_on: None,
        created_on: None,
        pr_state: Some(pr_state.as_str().to_string()),
        pr_url: None,
        file_path: Some(file.path.clone()),
        file_status: Some(file.status.clone()),
        prs: None,
        lines_added: file.lines_added,
        lines_removed: file.lines_removed,
        lines_net: file.lines_added - file.lines_removed,
        lines_total_change: file.lines_added + file.lines_removed,
        lines_added_new: None,
        lines_removed_new: None,
        lines_added_modified: None,
        lines_removed_modified: None,
        lines_added_test: None,
        lines_removed_test: None,
        lines_added_production: None,
        lines_removed_production: None,
        comment_lines_added: None,
        comment_lines_removed: None,
        source_lines_added: None,
        source_lines_removed: None,
        blank_lines_added: None,
        blank_lines_removed: None,
        delivered_prs: None,
        delivered_lines_added: None,
        delivered_lines_removed: None,
        delivered_lines_net: None,
        delivered_lines_total_change: None,
        closed_prs: None,
        closed_lines_added: None,
        closed_lines_removed: None,
        closed_lines_net: None,
        closed_lines_total_change: None,
        module: None,
        module_prs: None,
        module_file_count: None,
        module_delivered_prs: None,
        module_delivered_file_count: None,
        module_delivered_lines_added: None,
        module_delivered_lines_removed: None,
        module_delivered_lines_net: None,
        module_delivered_lines_total_change: None,
        module_closed_prs: None,
        module_closed_file_count: None,
        module_closed_lines_added: None,
        module_closed_lines_removed: None,
        module_closed_lines_net: None,
        module_closed_lines_total_change: None,
        module_no_activity: false,
        month: None,
        monthly_opened_prs: None,
        monthly_merged_prs: None,
        bucket: None,
        bucket_lines_added: None,
        bucket_lines_removed: None,
        bucket_prs_opened: None,
        bucket_prs_merged: None,
        pre_pr_lines: None,
        churn_pct: None,
        weighted_points_added: None,
        weighted_points_removed: None,
        weighted_loc_breakdown: None,
        weighted_loc_status: None,
    }
}

/// Same as `file_row`, but for a file changed within an `OpenPr` row (see
/// `open_pr_row`), tagged `RowType::OpenFile` instead of `RowType::File`.
pub(crate) fn open_file_row(name: &str, repo: &str, pr_id: u64, file: &DiffstatFile) -> Row {
    Row {
        row_type: RowType::OpenFile,
        ..file_row(name, repo, pr_id, PrState::Open, file)
    }
}

/// One ranked entry in the "High-Churn Files" section (see
/// `RowType::ChurnFile`/`churn_stats::build_churn_file_rows`). Reuses
/// every `File`-row field via `file_row` (`lines_added`/`lines_removed`/
/// `lines_net`/`lines_total_change`/`file_path`/`file_status`/
/// `pr_state`), but unlike `file_row` also sets `pr_url` to `Some` --
/// a ranked, cross-PR file list benefits from a direct link back to the
/// PR that touched it, more than a nested per-PR file row does.
/// `pre_pr_lines`/`churn_pct` are the caller's already-computed values
/// (`None`/`None` on a failed fetch; `Some(0)`/`Some(0.0)` for a
/// binary/untrackable-rename file -- see `RowType::ChurnFile`).
pub(crate) fn churn_file_row(
    name: &str,
    repo: &str,
    pr_id: u64,
    pr_state: PrState,
    pr_url: &str,
    file: &DiffstatFile,
    pre_pr_lines: Option<i64>,
    churn_pct: Option<f64>,
) -> Row {
    Row {
        row_type: RowType::ChurnFile,
        pr_url: Some(pr_url.to_string()),
        pre_pr_lines,
        churn_pct,
        ..file_row(name, repo, pr_id, pr_state, file)
    }
}

/// Build an open-PR subtotal/total/grand_total row (see
/// `RowType::OpenSubtotal`/`OpenTotal`/`OpenGrandTotal`). Unlike
/// `summary_row`, there's no merged/closed split to report here: every
/// open PR is already one single bucket, so `stats` (the user/repo's
/// `RepoStats::open`, or an accumulated sum of several) maps straight onto
/// the headline `prs`/`lines_*` fields and `delivered_*`/`closed_*` stay
/// `None` throughout.
pub(crate) fn open_summary_row(row_type: RowType, name: &str, repo: &str, stats: &Stats) -> Row {
    Row {
        row_type,
        user: name.to_string(),
        repo: repo.to_string(),
        pr_id: None,
        title: None,
        merged_on: None,
        created_on: None,
        pr_state: None,
        pr_url: None,
        file_path: None,
        file_status: None,
        prs: Some(stats.prs),
        lines_added: stats.total.added,
        lines_removed: stats.total.removed,
        lines_net: stats.total.added - stats.total.removed,
        lines_total_change: stats.total.added + stats.total.removed,
        lines_added_new: Some(stats.new.added),
        lines_removed_new: Some(stats.new.removed),
        lines_added_modified: Some(stats.modified.added),
        lines_removed_modified: Some(stats.modified.removed),
        lines_added_test: Some(stats.test.added),
        lines_removed_test: Some(stats.test.removed),
        lines_added_production: Some(stats.production.added),
        lines_removed_production: Some(stats.production.removed),
        comment_lines_added: None,
        comment_lines_removed: None,
        source_lines_added: None,
        source_lines_removed: None,
        blank_lines_added: None,
        blank_lines_removed: None,
        delivered_prs: None,
        delivered_lines_added: None,
        delivered_lines_removed: None,
        delivered_lines_net: None,
        delivered_lines_total_change: None,
        closed_prs: None,
        closed_lines_added: None,
        closed_lines_removed: None,
        closed_lines_net: None,
        closed_lines_total_change: None,
        module: None,
        module_prs: None,
        module_file_count: None,
        module_delivered_prs: None,
        module_delivered_file_count: None,
        module_delivered_lines_added: None,
        module_delivered_lines_removed: None,
        module_delivered_lines_net: None,
        module_delivered_lines_total_change: None,
        module_closed_prs: None,
        module_closed_file_count: None,
        module_closed_lines_added: None,
        module_closed_lines_removed: None,
        module_closed_lines_net: None,
        module_closed_lines_total_change: None,
        module_no_activity: false,
        month: None,
        monthly_opened_prs: None,
        monthly_merged_prs: None,
        bucket: None,
        bucket_lines_added: None,
        bucket_lines_removed: None,
        bucket_prs_opened: None,
        bucket_prs_merged: None,
        pre_pr_lines: None,
        churn_pct: None,
        weighted_points_added: None,
        weighted_points_removed: None,
        weighted_loc_breakdown: None,
        weighted_loc_status: None,
    }
}

/// Build a subtotal/total/grand_total row. The headline `prs`/`lines_added`/
/// `lines_removed`/`lines_net`/`lines_total_change` are **total effort**:
/// merged + closed combined, so declined work is counted in the sum a reader
/// sees first. `delivered_*` breaks out the merged-only subset (what
/// actually shipped, i.e. "Delivered (Merged)") and `closed_*` the
/// closed-only subset; `delivered_*` + `closed_*` always equals the
/// headline. The new-files/modified-files breakdown and --line-stats detail
/// stay merged-only (they describe delivered code, not declined attempts).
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
        row_type,
        user: name.to_string(),
        repo: repo.to_string(),
        pr_id: None,
        title: None,
        merged_on: None,
        created_on: None,
        pr_state: None,
        pr_url: None,
        file_path: None,
        file_status: None,
        prs: Some(effort_prs),
        lines_added: effort_added,
        lines_removed: effort_removed,
        lines_net: effort_added - effort_removed,
        lines_total_change: effort_added + effort_removed,
        lines_added_new: Some(merged.new.added),
        lines_removed_new: Some(merged.new.removed),
        lines_added_modified: Some(merged.modified.added),
        lines_removed_modified: Some(merged.modified.removed),
        lines_added_test: Some(merged.test.added),
        lines_removed_test: Some(merged.test.removed),
        lines_added_production: Some(merged.production.added),
        lines_removed_production: Some(merged.production.removed),
        comment_lines_added: line_stats.then_some(merged.comment.added),
        comment_lines_removed: line_stats.then_some(merged.comment.removed),
        source_lines_added: line_stats.then_some(merged.source.added),
        source_lines_removed: line_stats.then_some(merged.source.removed),
        blank_lines_added: line_stats.then_some(merged.blank.added),
        blank_lines_removed: line_stats.then_some(merged.blank.removed),
        delivered_prs: Some(merged.prs),
        delivered_lines_added: Some(merged.total.added),
        delivered_lines_removed: Some(merged.total.removed),
        delivered_lines_net: Some(merged.total.added - merged.total.removed),
        delivered_lines_total_change: Some(merged.total_change()),
        closed_prs: Some(closed.prs),
        closed_lines_added: Some(closed.total.added),
        closed_lines_removed: Some(closed.total.removed),
        closed_lines_net: Some(closed.total.added - closed.total.removed),
        closed_lines_total_change: Some(closed.total_change()),
        module: None,
        module_prs: None,
        module_file_count: None,
        module_delivered_prs: None,
        module_delivered_file_count: None,
        module_delivered_lines_added: None,
        module_delivered_lines_removed: None,
        module_delivered_lines_net: None,
        module_delivered_lines_total_change: None,
        module_closed_prs: None,
        module_closed_file_count: None,
        module_closed_lines_added: None,
        module_closed_lines_removed: None,
        module_closed_lines_net: None,
        module_closed_lines_total_change: None,
        module_no_activity: false,
        month: None,
        monthly_opened_prs: None,
        monthly_merged_prs: None,
        bucket: None,
        bucket_lines_added: None,
        bucket_lines_removed: None,
        bucket_prs_opened: None,
        bucket_prs_merged: None,
        pre_pr_lines: None,
        churn_pct: None,
        weighted_points_added: weighted_loc.then_some(merged.weighted_points.added),
        weighted_points_removed: weighted_loc.then_some(merged.weighted_points.removed),
        weighted_loc_breakdown: None,
        weighted_loc_status: weighted_loc.then_some("ok".to_string()),
    }
}

/// Build one `RowType::Module` row for the optional per-module LOC summary
/// (see `module_stats::build_module_rows`). `lines_added`/`lines_removed`/
/// `lines_net`/`lines_total_change`/`module_prs`/`module_file_count` are
/// this module's combined (delivered + closed) figures across every
/// matched PR, reusing the same fields every other row type uses for its
/// headline figures (rather than adding a parallel set just for this row
/// type) -- carried internally and in CSV/JSON's flat column dump, but
/// intentionally never shown in the human-facing Module Summary renderers
/// (table/Markdown/HTML/XLSX), since it's always exactly
/// `module_delivered_*` + `module_closed_*`, same arithmetic pattern as
/// `summary_row`'s `effort_*`/`delivered_*`/`closed_*`.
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
        row_type: RowType::Module,
        user: String::new(),
        repo: String::new(),
        pr_id: None,
        title: None,
        merged_on: None,
        created_on: None,
        pr_state: None,
        pr_url: None,
        file_path: None,
        file_status: None,
        prs: None,
        lines_added: total_added,
        lines_removed: total_removed,
        lines_net: total_added - total_removed,
        lines_total_change: total_added + total_removed,
        lines_added_new: None,
        lines_removed_new: None,
        lines_added_modified: None,
        lines_removed_modified: None,
        lines_added_test: None,
        lines_removed_test: None,
        lines_added_production: None,
        lines_removed_production: None,
        comment_lines_added: None,
        comment_lines_removed: None,
        source_lines_added: None,
        source_lines_removed: None,
        blank_lines_added: None,
        blank_lines_removed: None,
        delivered_prs: None,
        delivered_lines_added: None,
        delivered_lines_removed: None,
        delivered_lines_net: None,
        delivered_lines_total_change: None,
        closed_prs: None,
        closed_lines_added: None,
        closed_lines_removed: None,
        closed_lines_net: None,
        closed_lines_total_change: None,
        module: Some(module.to_string()),
        module_prs: Some(total_prs),
        module_file_count: Some(total_file_count),
        module_delivered_prs: Some(delivered_prs),
        module_delivered_file_count: Some(delivered_file_count),
        module_delivered_lines_added: Some(delivered_added),
        module_delivered_lines_removed: Some(delivered_removed),
        module_delivered_lines_net: Some(delivered_added - delivered_removed),
        module_delivered_lines_total_change: Some(delivered_added + delivered_removed),
        module_closed_prs: Some(closed_prs),
        module_closed_file_count: Some(closed_file_count),
        module_closed_lines_added: Some(closed_added),
        module_closed_lines_removed: Some(closed_removed),
        module_closed_lines_net: Some(closed_added - closed_removed),
        module_closed_lines_total_change: Some(closed_added + closed_removed),
        module_no_activity: false,
        month: None,
        monthly_opened_prs: None,
        monthly_merged_prs: None,
        bucket: None,
        bucket_lines_added: None,
        bucket_lines_removed: None,
        bucket_prs_opened: None,
        bucket_prs_merged: None,
        pre_pr_lines: None,
        churn_pct: None,
        weighted_points_added: None,
        weighted_points_removed: None,
        weighted_loc_breakdown: None,
        weighted_loc_status: None,
    }
}

/// Build one `RowType::Module` row for a configured module (see
/// `config::Config::modules`) that matched zero files anywhere in the
/// scanned data -- pre-seeded by `module_stats::build_module_rows` so
/// every configured module always appears in the Module Summary output,
/// rather than silently vanishing when no tracked user happened to touch
/// it. Every numeric field is `None` (rendered as "N/A", not 0, by every
/// renderer) and `module_no_activity` is `true`, which renderers also use
/// to highlight the row in red.
pub(crate) fn module_row_no_activity(module: &str) -> Row {
    Row {
        row_type: RowType::Module,
        user: String::new(),
        repo: String::new(),
        pr_id: None,
        title: None,
        merged_on: None,
        created_on: None,
        pr_state: None,
        pr_url: None,
        file_path: None,
        file_status: None,
        prs: None,
        lines_added: 0,
        lines_removed: 0,
        lines_net: 0,
        lines_total_change: 0,
        lines_added_new: None,
        lines_removed_new: None,
        lines_added_modified: None,
        lines_removed_modified: None,
        lines_added_test: None,
        lines_removed_test: None,
        lines_added_production: None,
        lines_removed_production: None,
        comment_lines_added: None,
        comment_lines_removed: None,
        source_lines_added: None,
        source_lines_removed: None,
        blank_lines_added: None,
        blank_lines_removed: None,
        delivered_prs: None,
        delivered_lines_added: None,
        delivered_lines_removed: None,
        delivered_lines_net: None,
        delivered_lines_total_change: None,
        closed_prs: None,
        closed_lines_added: None,
        closed_lines_removed: None,
        closed_lines_net: None,
        closed_lines_total_change: None,
        module: Some(module.to_string()),
        module_prs: None,
        module_file_count: None,
        module_delivered_prs: None,
        module_delivered_file_count: None,
        module_delivered_lines_added: None,
        module_delivered_lines_removed: None,
        module_delivered_lines_net: None,
        module_delivered_lines_total_change: None,
        module_closed_prs: None,
        module_closed_file_count: None,
        module_closed_lines_added: None,
        module_closed_lines_removed: None,
        module_closed_lines_net: None,
        module_closed_lines_total_change: None,
        module_no_activity: true,
        month: None,
        monthly_opened_prs: None,
        monthly_merged_prs: None,
        bucket: None,
        bucket_lines_added: None,
        bucket_lines_removed: None,
        bucket_prs_opened: None,
        bucket_prs_merged: None,
        pre_pr_lines: None,
        churn_pct: None,
        weighted_points_added: None,
        weighted_points_removed: None,
        weighted_loc_breakdown: None,
        weighted_loc_status: None,
    }
}

/// Build one `RowType::MonthlyTrend` row for the "Monthly Trends"
/// section/sheet (see `monthly_stats::build_monthly_trend_rows`): one
/// calendar month's opened/merged PR counts, across every tracked
/// user/repo. Carries no user/repo (like `module_row`); every field other
/// than `month`/`monthly_opened_prs`/`monthly_merged_prs` is `None`/empty/
/// zero, since none of them apply to this row type.
pub(crate) fn monthly_trend_row(month: &str, opened_prs: u64, merged_prs: u64) -> Row {
    Row {
        row_type: RowType::MonthlyTrend,
        user: String::new(),
        repo: String::new(),
        pr_id: None,
        title: None,
        merged_on: None,
        created_on: None,
        pr_state: None,
        pr_url: None,
        file_path: None,
        file_status: None,
        prs: None,
        lines_added: 0,
        lines_removed: 0,
        lines_net: 0,
        lines_total_change: 0,
        lines_added_new: None,
        lines_removed_new: None,
        lines_added_modified: None,
        lines_removed_modified: None,
        lines_added_test: None,
        lines_removed_test: None,
        lines_added_production: None,
        lines_removed_production: None,
        comment_lines_added: None,
        comment_lines_removed: None,
        source_lines_added: None,
        source_lines_removed: None,
        blank_lines_added: None,
        blank_lines_removed: None,
        delivered_prs: None,
        delivered_lines_added: None,
        delivered_lines_removed: None,
        delivered_lines_net: None,
        delivered_lines_total_change: None,
        closed_prs: None,
        closed_lines_added: None,
        closed_lines_removed: None,
        closed_lines_net: None,
        closed_lines_total_change: None,
        module: None,
        module_prs: None,
        module_file_count: None,
        module_delivered_prs: None,
        module_delivered_file_count: None,
        module_delivered_lines_added: None,
        module_delivered_lines_removed: None,
        module_delivered_lines_net: None,
        module_delivered_lines_total_change: None,
        module_closed_prs: None,
        module_closed_file_count: None,
        module_closed_lines_added: None,
        module_closed_lines_removed: None,
        module_closed_lines_net: None,
        module_closed_lines_total_change: None,
        module_no_activity: false,
        month: Some(month.to_string()),
        monthly_opened_prs: Some(opened_prs),
        monthly_merged_prs: Some(merged_prs),
        bucket: None,
        bucket_lines_added: None,
        bucket_lines_removed: None,
        bucket_prs_opened: None,
        bucket_prs_merged: None,
        pre_pr_lines: None,
        churn_pct: None,
        weighted_points_added: None,
        weighted_points_removed: None,
        weighted_loc_breakdown: None,
        weighted_loc_status: None,
    }
}

/// Build one `RowType::LocVelocity` row for the "LOC Velocity by User"
/// pivot (see `loc_velocity_stats::build_loc_velocity_rows`): one
/// (bucket, user) cell's PR counts (opened by `created_on`, merged by
/// `merged_on`) and merged-only lines added/removed. Unlike
/// `monthly_trend_row`, `user` is a real author name here (the pivot is
/// per-user, not a flat total); every other field is `None`/empty/zero,
/// mirroring `monthly_trend_row`'s "carries nothing else" shape.
pub(crate) fn loc_velocity_row(
    bucket: &str,
    user: &str,
    prs_opened: i64,
    prs_merged: i64,
    lines_added: i64,
    lines_removed: i64,
) -> Row {
    Row {
        row_type: RowType::LocVelocity,
        user: user.to_string(),
        repo: String::new(),
        pr_id: None,
        title: None,
        merged_on: None,
        created_on: None,
        pr_state: None,
        pr_url: None,
        file_path: None,
        file_status: None,
        prs: None,
        lines_added: 0,
        lines_removed: 0,
        lines_net: 0,
        lines_total_change: 0,
        lines_added_new: None,
        lines_removed_new: None,
        lines_added_modified: None,
        lines_removed_modified: None,
        lines_added_test: None,
        lines_removed_test: None,
        lines_added_production: None,
        lines_removed_production: None,
        comment_lines_added: None,
        comment_lines_removed: None,
        source_lines_added: None,
        source_lines_removed: None,
        blank_lines_added: None,
        blank_lines_removed: None,
        delivered_prs: None,
        delivered_lines_added: None,
        delivered_lines_removed: None,
        delivered_lines_net: None,
        delivered_lines_total_change: None,
        closed_prs: None,
        closed_lines_added: None,
        closed_lines_removed: None,
        closed_lines_net: None,
        closed_lines_total_change: None,
        module: None,
        module_prs: None,
        module_file_count: None,
        module_delivered_prs: None,
        module_delivered_file_count: None,
        module_delivered_lines_added: None,
        module_delivered_lines_removed: None,
        module_delivered_lines_net: None,
        module_delivered_lines_total_change: None,
        module_closed_prs: None,
        module_closed_file_count: None,
        module_closed_lines_added: None,
        module_closed_lines_removed: None,
        module_closed_lines_net: None,
        module_closed_lines_total_change: None,
        module_no_activity: false,
        month: None,
        monthly_opened_prs: None,
        monthly_merged_prs: None,
        bucket: Some(bucket.to_string()),
        bucket_lines_added: Some(lines_added),
        bucket_lines_removed: Some(lines_removed),
        bucket_prs_opened: Some(prs_opened),
        bucket_prs_merged: Some(prs_merged),
        pre_pr_lines: None,
        churn_pct: None,
        weighted_points_added: None,
        weighted_points_removed: None,
        weighted_loc_breakdown: None,
        weighted_loc_status: None,
    }
}
