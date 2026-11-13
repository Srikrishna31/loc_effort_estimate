//! Per-user/repo running totals (`Stats`/`RepoStats`), one PR's aggregated
//! detail (`PrDetail`), and the fold-in helpers (`apply_diffstat`,
//! `apply_line_stats`, `accumulate`) that populate them while scanning.
use crate::bitbucket::DiffstatFile;
use crate::comments::LineStatsSummary;
use crate::pr_state::{MatchedPr, PrState, pr_url};
use crate::summarize::DiffstatSummary;
use crate::weighted_loc::WeightedLocSummary;
use std::collections::HashMap;

/// One PR's contribution, aggregated and ready to render.
pub(crate) struct PrDetail {
    pub(crate) id: u64,
    pub(crate) title: String,
    pub(crate) merged_on: String,
    /// See `MatchedPr::created_on` -- carried through unchanged.
    pub(crate) created_on: String,
    pub(crate) state: PrState,
    /// See `MatchedPr::dest_commit_hash` -- carried through unchanged;
    /// the pre-PR ref `churn_stats`/raw-content fetch resolves each
    /// changed file's "before" size against.
    pub(crate) dest_commit_hash: String,
    pub(crate) url: String,
    pub(crate) added: i64,
    pub(crate) removed: i64,
    pub(crate) added_new: i64,
    pub(crate) removed_new: i64,
    pub(crate) added_modified: i64,
    pub(crate) removed_modified: i64,
    pub(crate) added_test: i64,
    pub(crate) removed_test: i64,
    pub(crate) added_production: i64,
    pub(crate) removed_production: i64,
    pub(crate) files: Vec<DiffstatFile>,
    /// Filled in by `apply_line_stats` when --line-stats is set; stays
    /// `None` otherwise so output doesn't imply a real (possibly zero)
    /// count was computed.
    pub(crate) line_stats: Option<LineStatsSummary>,
    /// Filled in by `apply_weighted_loc` when --weighted-loc is set; stays
    /// `None` otherwise, same convention as `line_stats` above.
    pub(crate) weighted_loc: Option<WeightedLocSummary>,
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Stats {
    pub(crate) prs: u64,
    pub(crate) added: i64,
    pub(crate) removed: i64,
    pub(crate) added_new: i64,
    pub(crate) removed_new: i64,
    pub(crate) added_modified: i64,
    pub(crate) removed_modified: i64,
    pub(crate) added_test: i64,
    pub(crate) removed_test: i64,
    pub(crate) added_production: i64,
    pub(crate) removed_production: i64,
    pub(crate) comment_added: i64,
    pub(crate) comment_removed: i64,
    pub(crate) source_added: i64,
    pub(crate) source_removed: i64,
    pub(crate) blank_added: i64,
    pub(crate) blank_removed: i64,
    /// Rolled-up `WeightedLocSummary::added_points`/`removed_points`
    /// (--weighted-loc). Named "points", not "lines", so a reader never
    /// mistakes this for a line count -- see the "not calibrated
    /// effort-hours" caveat in `weighted_loc/mod.rs`'s module doc.
    pub(crate) weighted_points_added: f64,
    pub(crate) weighted_points_removed: f64,
}

impl Stats {
    pub(crate) fn total_change(&self) -> i64 {
        self.added + self.removed
    }
}

/// Merged-PR and closed-PR running totals for one user+repo, kept separate
/// so existing merged-only totals are undisturbed; combined "effort"
/// figures are derived by summing the two on demand. `open` is the same
/// shape, for the separate "Open/WIP PRs" table/scan pass
/// (`scan::scan_all_open_repos`/`open_rows::build_open_rows`) -- a report
/// run only ever populates `open` (via its own `results`/`pr_details` maps
/// scanned separately) or `merged`/`closed` (the main Report-table scan),
/// never both on the same `RepoStats` instance, since the two passes
/// fetch disjoint PR states into disjoint maps.
#[derive(Default, Clone, Copy)]
pub(crate) struct RepoStats {
    pub(crate) merged: Stats,
    pub(crate) closed: Stats,
    pub(crate) open: Stats,
}

/// Borrow the `Stats` bucket (merged, closed, or open) matching a PR's
/// state. Shared by both the main Report-table scan (merged/closed only)
/// and the separate Open/WIP PRs scan (open only, via its own
/// `results`/`pr_details` maps) -- `apply_diffstat`/`apply_line_stats`
/// don't care which pass is calling them.
fn stats_bucket_for(repo_stats: &mut RepoStats, state: PrState) -> &mut Stats {
    match state {
        PrState::Merged => &mut repo_stats.merged,
        PrState::Closed => &mut repo_stats.closed,
        PrState::Open => &mut repo_stats.open,
    }
}

pub(crate) fn apply_diffstat(
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    workspace: &str,
    repo: &str,
    mp: &MatchedPr,
    summary: DiffstatSummary,
) {
    let repo_stats = results
        .entry(mp.author_uuid.clone())
        .or_default()
        .entry(repo.to_string())
        .or_default();
    let stats = stats_bucket_for(repo_stats, mp.state);
    stats.prs += 1;
    stats.added += summary.added;
    stats.removed += summary.removed;
    stats.added_new += summary.added_new;
    stats.removed_new += summary.removed_new;
    stats.added_modified += summary.added_modified;
    stats.removed_modified += summary.removed_modified;
    stats.added_test += summary.added_test;
    stats.removed_test += summary.removed_test;
    stats.added_production += summary.added_production;
    stats.removed_production += summary.removed_production;

    pr_details
        .entry(mp.author_uuid.clone())
        .or_default()
        .entry(repo.to_string())
        .or_default()
        .push(PrDetail {
            id: mp.pr_id,
            title: mp.title.clone(),
            merged_on: mp.merged_on.clone(),
            created_on: mp.created_on.clone(),
            state: mp.state,
            dest_commit_hash: mp.dest_commit_hash.clone(),
            url: pr_url(workspace, repo, mp.pr_id),
            added: summary.added,
            removed: summary.removed,
            added_new: summary.added_new,
            removed_new: summary.removed_new,
            added_modified: summary.added_modified,
            removed_modified: summary.removed_modified,
            added_test: summary.added_test,
            removed_test: summary.removed_test,
            added_production: summary.added_production,
            removed_production: summary.removed_production,
            files: summary.files,
            line_stats: None,
            weighted_loc: None,
        });
}

/// Attach a PR's comment/source/blank line-stats summary to both the
/// running per-user/repo totals and the matching `PrDetail` entry (found
/// by linear scan — PR counts per user+repo are small enough that this is
/// simpler than threading an extra index through `scan_repo`).
pub(crate) fn apply_line_stats(
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    author_uuid: &str,
    repo: &str,
    pr_id: u64,
    state: PrState,
    summary: LineStatsSummary,
) {
    let repo_stats = results
        .entry(author_uuid.to_string())
        .or_default()
        .entry(repo.to_string())
        .or_default();
    let stats = stats_bucket_for(repo_stats, state);
    stats.comment_added += summary.comment_added;
    stats.comment_removed += summary.comment_removed;
    stats.source_added += summary.source_added;
    stats.source_removed += summary.source_removed;
    stats.blank_added += summary.blank_added;
    stats.blank_removed += summary.blank_removed;

    if let Some(pr) = pr_details
        .get_mut(author_uuid)
        .and_then(|m| m.get_mut(repo))
        .and_then(|v| v.iter_mut().find(|p| p.id == pr_id))
    {
        pr.line_stats = Some(summary);
    }
}

/// Attach a PR's `--weighted-loc` scoring summary to both the running
/// per-user/repo totals and the matching `PrDetail` entry, mirroring
/// `apply_line_stats` exactly (same linear-scan lookup rationale).
pub(crate) fn apply_weighted_loc(
    results: &mut HashMap<String, HashMap<String, RepoStats>>,
    pr_details: &mut HashMap<String, HashMap<String, Vec<PrDetail>>>,
    author_uuid: &str,
    repo: &str,
    pr_id: u64,
    state: PrState,
    summary: WeightedLocSummary,
) {
    let repo_stats = results
        .entry(author_uuid.to_string())
        .or_default()
        .entry(repo.to_string())
        .or_default();
    let stats = stats_bucket_for(repo_stats, state);
    stats.weighted_points_added += summary.result.added_points;
    stats.weighted_points_removed += summary.result.removed_points;

    if let Some(pr) = pr_details
        .get_mut(author_uuid)
        .and_then(|m| m.get_mut(repo))
        .and_then(|v| v.iter_mut().find(|p| p.id == pr_id))
    {
        pr.weighted_loc = Some(summary);
    }
}

/// Fold `stats` into a running accumulator, field by field.
pub(crate) fn accumulate(mut acc: Stats, stats: &Stats) -> Stats {
    acc.prs += stats.prs;
    acc.added += stats.added;
    acc.removed += stats.removed;
    acc.added_new += stats.added_new;
    acc.removed_new += stats.removed_new;
    acc.added_modified += stats.added_modified;
    acc.removed_modified += stats.removed_modified;
    acc.added_test += stats.added_test;
    acc.removed_test += stats.removed_test;
    acc.added_production += stats.added_production;
    acc.removed_production += stats.removed_production;
    acc.comment_added += stats.comment_added;
    acc.comment_removed += stats.comment_removed;
    acc.source_added += stats.source_added;
    acc.source_removed += stats.source_removed;
    acc.blank_added += stats.blank_added;
    acc.blank_removed += stats.blank_removed;
    acc.weighted_points_added += stats.weighted_points_added;
    acc.weighted_points_removed += stats.weighted_points_removed;
    acc
}
