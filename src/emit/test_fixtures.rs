//! Shared sample `Row` data for every renderer's unit tests, so the same
//! realistic fixture (two users, one PR with file-detail rows, a subtotal,
//! per-user totals with a delivered/closed split, and a grand total) is
//! exercised consistently across table/csv/markdown/html/xlsx tests.
#![cfg(test)]

use crate::comments::LineCounts;
use crate::rows::{
    ArtifactBucketPoints, BreakdownCounts, ChurnInfo, EffortTotals, FileInfo, LineTotal,
    LocVelocityInfo, MonthlyTrendInfo, NeutralContentGrid, NoveltyBucketPoints, PrIdentity,
    RawScoringGrid, RawScoringGridByShape, Row, RowLineCounts, RowType, SummaryTotals,
    WeightedLocBreakdown, WeightedLocInfo, WlbRollup,
};
use crate::stats::LineDelta;

pub(super) fn base_row(row_type: RowType, user: &str) -> Row {
    Row {
        identity: PrIdentity {
            row_type,
            user: user.to_string(),
            repo: "eve".to_string(),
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
        loc_velocity: None,
        churn: None,
        weighted_loc: None,
    }
}

pub(super) fn sample_rows() -> Vec<Row> {
    vec![
        Row {
            identity: PrIdentity {
                pr_id: Some(101),
                title: Some("Fix sensor fusion race condition".to_string()),
                merged_on: Some("2026-09-10T12:00:00Z".to_string()),
                created_on: Some("2026-09-01T08:30:00Z".to_string()),
                pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/101".to_string()),
                pr_state: Some("merged".to_string()),
                ..base_row(RowType::Pr, "Krishna Addepalli").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(60, 4),
                breakdown: Some(BreakdownCounts {
                    new: LineDelta {
                        added: 50,
                        removed: 0,
                    },
                    modified: LineDelta {
                        added: 10,
                        removed: 4,
                    },
                    test: LineDelta {
                        added: 15,
                        removed: 1,
                    },
                    production: LineDelta {
                        added: 45,
                        removed: 3,
                    },
                }),
                line_stats: Some(LineCounts {
                    comment_added: 8,
                    comment_removed: 1,
                    source_added: 45,
                    source_removed: 3,
                    blank_added: 7,
                    blank_removed: 0,
                }),
            },
            ..base_row(RowType::Pr, "Krishna Addepalli")
        },
        Row {
            identity: PrIdentity {
                pr_id: Some(101),
                pr_state: Some("merged".to_string()),
                ..base_row(RowType::File, "Krishna Addepalli").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(50, 0),
                ..RowLineCounts::default()
            },
            file: Some(FileInfo {
                path: "src/new_file.py".to_string(),
                status: "added".to_string(),
            }),
            ..base_row(RowType::File, "Krishna Addepalli")
        },
        Row {
            identity: PrIdentity {
                pr_id: Some(101),
                pr_state: Some("merged".to_string()),
                ..base_row(RowType::File, "Krishna Addepalli").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(10, 4),
                ..RowLineCounts::default()
            },
            file: Some(FileInfo {
                path: "src/existing.py".to_string(),
                status: "modified".to_string(),
            }),
            ..base_row(RowType::File, "Krishna Addepalli")
        },
        Row {
            // Headline is total effort (merged + closed): 2 merged + 1
            // closed = 3 PRs, 150+5=155 added, 45+2=47 removed.
            identity: PrIdentity {
                prs: Some(3),
                ..base_row(RowType::Subtotal, "Krishna Addepalli").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(155, 47),
                breakdown: Some(BreakdownCounts {
                    new: LineDelta {
                        added: 50,
                        removed: 0,
                    },
                    modified: LineDelta {
                        added: 100,
                        removed: 45,
                    },
                    test: LineDelta {
                        added: 30,
                        removed: 3,
                    },
                    production: LineDelta {
                        added: 120,
                        removed: 42,
                    },
                }),
                line_stats: None,
            },
            summary: Some(SummaryTotals {
                delivered: EffortTotals {
                    prs: 2,
                    lines: LineTotal::new(150, 45),
                },
                closed: EffortTotals {
                    prs: 1,
                    lines: LineTotal::new(5, 2),
                },
            }),
            ..base_row(RowType::Subtotal, "Krishna Addepalli")
        },
        Row {
            identity: PrIdentity {
                repo: "TOTAL".to_string(),
                prs: Some(3),
                ..base_row(RowType::Total, "Krishna Addepalli").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(155, 47),
                breakdown: Some(BreakdownCounts {
                    new: LineDelta {
                        added: 50,
                        removed: 0,
                    },
                    modified: LineDelta {
                        added: 100,
                        removed: 45,
                    },
                    test: LineDelta {
                        added: 30,
                        removed: 3,
                    },
                    production: LineDelta {
                        added: 120,
                        removed: 42,
                    },
                }),
                line_stats: None,
            },
            summary: Some(SummaryTotals {
                delivered: EffortTotals {
                    prs: 2,
                    lines: LineTotal::new(150, 45),
                },
                closed: EffortTotals {
                    prs: 1,
                    lines: LineTotal::new(5, 2),
                },
            }),
            ..base_row(RowType::Total, "Krishna Addepalli")
        },
        Row {
            identity: PrIdentity {
                repo: "TOTAL".to_string(),
                prs: Some(0),
                ..base_row(RowType::Total, "Bhargav Nammi").identity
            },
            counts: RowLineCounts {
                total: LineTotal::default(),
                breakdown: Some(BreakdownCounts::default()),
                line_stats: None,
            },
            summary: Some(SummaryTotals {
                delivered: EffortTotals::default(),
                closed: EffortTotals::default(),
            }),
            ..base_row(RowType::Total, "Bhargav Nammi")
        },
        Row {
            identity: PrIdentity {
                repo: "TOTAL".to_string(),
                prs: Some(3),
                ..base_row(RowType::GrandTotal, "GRAND TOTAL").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(155, 47),
                breakdown: Some(BreakdownCounts {
                    new: LineDelta {
                        added: 50,
                        removed: 0,
                    },
                    modified: LineDelta {
                        added: 100,
                        removed: 45,
                    },
                    test: LineDelta {
                        added: 30,
                        removed: 3,
                    },
                    production: LineDelta {
                        added: 120,
                        removed: 42,
                    },
                }),
                line_stats: Some(LineCounts {
                    comment_added: 8,
                    comment_removed: 1,
                    source_added: 130,
                    source_removed: 40,
                    blank_added: 12,
                    blank_removed: 4,
                }),
            },
            summary: Some(SummaryTotals {
                delivered: EffortTotals {
                    prs: 2,
                    lines: LineTotal::new(150, 45),
                },
                closed: EffortTotals {
                    prs: 1,
                    lines: LineTotal::new(5, 2),
                },
            }),
            ..base_row(RowType::GrandTotal, "GRAND TOTAL")
        },
    ]
}

/// A small set of Open/WIP PRs rows (one `OpenPr`, one `OpenFile` beneath
/// it, a `OpenTotal`, and a `OpenGrandTotal`), appended to a base `rows`
/// vec by callers that want to exercise the separate "Open/WIP PRs"
/// section without otherwise altering `sample_rows()`.
pub(super) fn sample_open_rows() -> Vec<Row> {
    vec![
        Row {
            identity: PrIdentity {
                pr_id: Some(202),
                title: Some("WIP: refactor telemetry pipeline".to_string()),
                merged_on: Some("2026-10-01T09:00:00Z".to_string()),
                created_on: Some("2026-09-28T14:00:00Z".to_string()),
                pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/202".to_string()),
                pr_state: Some("open".to_string()),
                ..base_row(RowType::OpenPr, "Krishna Addepalli").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(30, 2),
                breakdown: Some(BreakdownCounts {
                    new: LineDelta {
                        added: 25,
                        removed: 0,
                    },
                    modified: LineDelta {
                        added: 5,
                        removed: 2,
                    },
                    test: LineDelta {
                        added: 5,
                        removed: 0,
                    },
                    production: LineDelta {
                        added: 25,
                        removed: 2,
                    },
                }),
                line_stats: None,
            },
            ..base_row(RowType::OpenPr, "Krishna Addepalli")
        },
        Row {
            identity: PrIdentity {
                pr_id: Some(202),
                pr_state: Some("open".to_string()),
                ..base_row(RowType::OpenFile, "Krishna Addepalli").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(30, 2),
                ..RowLineCounts::default()
            },
            file: Some(FileInfo {
                path: "src/telemetry.py".to_string(),
                status: "modified".to_string(),
            }),
            ..base_row(RowType::OpenFile, "Krishna Addepalli")
        },
        Row {
            identity: PrIdentity {
                repo: "TOTAL".to_string(),
                prs: Some(1),
                ..base_row(RowType::OpenTotal, "Krishna Addepalli").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(30, 2),
                breakdown: Some(BreakdownCounts {
                    new: LineDelta {
                        added: 25,
                        removed: 0,
                    },
                    modified: LineDelta {
                        added: 5,
                        removed: 2,
                    },
                    test: LineDelta {
                        added: 5,
                        removed: 0,
                    },
                    production: LineDelta {
                        added: 25,
                        removed: 2,
                    },
                }),
                line_stats: None,
            },
            ..base_row(RowType::OpenTotal, "Krishna Addepalli")
        },
        Row {
            identity: PrIdentity {
                repo: "TOTAL".to_string(),
                prs: Some(1),
                ..base_row(RowType::OpenGrandTotal, "GRAND TOTAL").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(30, 2),
                breakdown: Some(BreakdownCounts {
                    new: LineDelta {
                        added: 25,
                        removed: 0,
                    },
                    modified: LineDelta {
                        added: 5,
                        removed: 2,
                    },
                    test: LineDelta {
                        added: 5,
                        removed: 0,
                    },
                    production: LineDelta {
                        added: 25,
                        removed: 2,
                    },
                }),
                line_stats: None,
            },
            ..base_row(RowType::OpenGrandTotal, "GRAND TOTAL")
        },
    ]
}

/// A small set of "Monthly Trends" rows (two months, the second with zero
/// opened PRs to exercise zero-fill), appended to a base `rows` vec by
/// callers that want to exercise the separate "Monthly Trends" section
/// without otherwise altering `sample_rows()`.
pub(super) fn sample_monthly_trend_rows() -> Vec<Row> {
    vec![
        Row {
            monthly_trend: Some(MonthlyTrendInfo {
                month: "2026-08".to_string(),
                opened_prs: 3,
                merged_prs: 2,
            }),
            ..base_row(RowType::MonthlyTrend, "")
        },
        Row {
            monthly_trend: Some(MonthlyTrendInfo {
                month: "2026-09".to_string(),
                opened_prs: 0,
                merged_prs: 1,
            }),
            ..base_row(RowType::MonthlyTrend, "")
        },
    ]
}

/// A small set of "LOC Velocity by User" rows (two buckets, two users,
/// bucket-major then user-major, zero-filled -- one user has zero PR/LOC
/// activity in the second bucket to exercise zero-fill), appended to a
/// base `rows` vec by callers that want to exercise the separate "LOC
/// Velocity by User" section without otherwise altering `sample_rows()`.
pub(super) fn sample_loc_velocity_rows() -> Vec<Row> {
    vec![
        Row {
            loc_velocity: Some(LocVelocityInfo {
                bucket: "2026-08".to_string(),
                lines_added: 120,
                lines_removed: 10,
                prs_opened: 3,
                prs_merged: 2,
            }),
            ..base_row(RowType::LocVelocity, "Krishna Addepalli")
        },
        Row {
            loc_velocity: Some(LocVelocityInfo {
                bucket: "2026-08".to_string(),
                lines_added: 40,
                lines_removed: 5,
                prs_opened: 1,
                prs_merged: 1,
            }),
            ..base_row(RowType::LocVelocity, "Bhargav Nammi")
        },
        Row {
            loc_velocity: Some(LocVelocityInfo {
                bucket: "2026-09".to_string(),
                lines_added: 0,
                lines_removed: 0,
                prs_opened: 0,
                prs_merged: 0,
            }),
            ..base_row(RowType::LocVelocity, "Krishna Addepalli")
        },
        Row {
            loc_velocity: Some(LocVelocityInfo {
                bucket: "2026-09".to_string(),
                lines_added: 75,
                lines_removed: 8,
                prs_opened: 2,
                prs_merged: 2,
            }),
            ..base_row(RowType::LocVelocity, "Bhargav Nammi")
        },
    ]
}

/// A small set of "High-Churn Files" rows (one high-churn file, one
/// low-churn file, and one binary/untrackable file with `churn_pct =
/// Some(0.0)`), appended to a base `rows` vec by callers that want to
/// exercise the separate "High-Churn Files" section without otherwise
/// altering `sample_rows()`.
pub(super) fn sample_churn_file_rows() -> Vec<Row> {
    vec![
        Row {
            identity: PrIdentity {
                pr_id: Some(101),
                pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/101".to_string()),
                ..base_row(RowType::ChurnFile, "Krishna Addepalli").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(80, 20),
                ..RowLineCounts::default()
            },
            file: Some(FileInfo {
                path: "src/hotspot.py".to_string(),
                status: "modified".to_string(),
            }),
            churn: Some(ChurnInfo {
                pre_pr_lines: Some(100),
                churn_pct: Some(100.0),
            }),
            ..base_row(RowType::ChurnFile, "Krishna Addepalli")
        },
        Row {
            identity: PrIdentity {
                pr_id: Some(101),
                pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/101".to_string()),
                ..base_row(RowType::ChurnFile, "Krishna Addepalli").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(10, 4),
                ..RowLineCounts::default()
            },
            file: Some(FileInfo {
                path: "src/existing.py".to_string(),
                status: "modified".to_string(),
            }),
            churn: Some(ChurnInfo {
                pre_pr_lines: Some(700),
                churn_pct: Some(2.0),
            }),
            ..base_row(RowType::ChurnFile, "Krishna Addepalli")
        },
        Row {
            identity: PrIdentity {
                pr_id: Some(102),
                pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/102".to_string()),
                ..base_row(RowType::ChurnFile, "Bhargav Nammi").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(0, 0),
                ..RowLineCounts::default()
            },
            file: Some(FileInfo {
                path: "assets/logo.png".to_string(),
                status: "modified".to_string(),
            }),
            churn: Some(ChurnInfo {
                pre_pr_lines: Some(0),
                churn_pct: Some(0.0),
            }),
            ..base_row(RowType::ChurnFile, "Bhargav Nammi")
        },
    ]
}

/// A small set of `Pr` rows exercising `--weighted-loc`'s "Weighted
/// Change Breakdown" sheet/section: one PR that scored "ok" (full
/// breakdown present), and one that scored "unavailable" (breakdown
/// `None`, same as any other `Pr` row when `--weighted-loc` wasn't
/// requested or this particular PR's score failed) -- the "unavailable"
/// row must never appear in the breakdown sheet/section, only in the
/// main Report table with "N/A" cells. PR 203 is a **closed** (declined)
/// PR with a scored breakdown, so callers exercising the "Weighted Change
/// Breakdown" section/sheet's merged/closed split have one entry in each
/// table. Appended to a base `rows` vec by callers that want to exercise
/// this section without otherwise altering `sample_rows()`.
pub(super) fn sample_weighted_loc_breakdown_rows() -> Vec<Row> {
    vec![
        Row {
            identity: PrIdentity {
                pr_id: Some(201),
                title: Some("Refactor move-detection scoring".to_string()),
                pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/201".to_string()),
                pr_state: Some("merged".to_string()),
                ..base_row(RowType::Pr, "Krishna Addepalli").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(40, 10),
                ..RowLineCounts::default()
            },
            weighted_loc: Some(WeightedLocInfo {
                status: "ok".to_string(),
                points_added: Some(12.5),
                points_removed: Some(2.5),
                breakdown: Some(WeightedLocBreakdown {
                    rollup: WlbRollup {
                        added_points: 12.5,
                        removed_points: 2.5,
                    },
                    novelty: NoveltyBucketPoints {
                        formatting_points: 0.5,
                        low_points: 1.0,
                        medium_low_points: 2.0,
                        medium_high_points: 3.0,
                        high_points: 4.0,
                        move_points: 1.5,
                        copy_points: 0.0,
                        new_points: 0.5,
                    },
                    artifact: ArtifactBucketPoints {
                        production_points: 10.0,
                        test_points: 2.0,
                        comment_points: 0.3,
                        doc_points: 0.1,
                        traceability_points: 0.1,
                        traceability_added_removed_count: 1.0,
                        traceability_relocated_count: 0.0,
                    },
                    raw_grid: RawScoringGrid::default(),
                    raw_grid_by_shape: RawScoringGridByShape::default(),
                    neutral_content_grid: NeutralContentGrid::default(),
                    moved_lines: 8,
                    moved_lines_cross_pr: 0,
                    copied_lines: 0,
                    pr_touched_lines: 40,
                }),
                per_file: Vec::new(),
            }),
            ..base_row(RowType::Pr, "Krishna Addepalli")
        },
        Row {
            identity: PrIdentity {
                pr_id: Some(202),
                title: Some("Bump dependency pin".to_string()),
                pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/202".to_string()),
                pr_state: Some("merged".to_string()),
                ..base_row(RowType::Pr, "Bhargav Nammi").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(1, 1),
                ..RowLineCounts::default()
            },
            weighted_loc: Some(WeightedLocInfo {
                status: "unavailable".to_string(),
                points_added: None,
                points_removed: None,
                breakdown: None,
                per_file: Vec::new(),
            }),
            ..base_row(RowType::Pr, "Bhargav Nammi")
        },
        Row {
            identity: PrIdentity {
                pr_id: Some(203),
                title: Some("Attempt async retry rework (declined)".to_string()),
                pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/203".to_string()),
                pr_state: Some("closed".to_string()),
                ..base_row(RowType::Pr, "Krishna Addepalli").identity
            },
            counts: RowLineCounts {
                total: LineTotal::new(20, 5),
                ..RowLineCounts::default()
            },
            weighted_loc: Some(WeightedLocInfo {
                status: "ok".to_string(),
                points_added: Some(6.0),
                points_removed: Some(1.0),
                breakdown: Some(WeightedLocBreakdown {
                    rollup: WlbRollup {
                        added_points: 6.0,
                        removed_points: 1.0,
                    },
                    novelty: NoveltyBucketPoints {
                        formatting_points: 0.2,
                        low_points: 0.5,
                        medium_low_points: 1.0,
                        medium_high_points: 1.5,
                        high_points: 2.0,
                        move_points: 0.5,
                        copy_points: 0.0,
                        new_points: 0.3,
                    },
                    artifact: ArtifactBucketPoints {
                        production_points: 5.0,
                        test_points: 1.0,
                        comment_points: 0.1,
                        doc_points: 0.05,
                        traceability_points: 0.05,
                        traceability_added_removed_count: 0.0,
                        traceability_relocated_count: 1.0,
                    },
                    raw_grid: RawScoringGrid::default(),
                    raw_grid_by_shape: RawScoringGridByShape::default(),
                    neutral_content_grid: NeutralContentGrid::default(),
                    moved_lines: 2,
                    moved_lines_cross_pr: 0,
                    copied_lines: 0,
                    pr_touched_lines: 20,
                }),
                per_file: Vec::new(),
            }),
            ..base_row(RowType::Pr, "Krishna Addepalli")
        },
    ]
}
