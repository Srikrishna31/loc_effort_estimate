//! Shared sample `Row` data for every renderer's unit tests, so the same
//! realistic fixture (two users, one PR with file-detail rows, a subtotal,
//! per-user totals with a delivered/closed split, and a grand total) is
//! exercised consistently across table/csv/markdown/html/xlsx tests.
#![cfg(test)]

use crate::rows::{
    ArtifactBucketPoints, NoveltyBucketPoints, Row, RowType, WeightedLocBreakdown, WlbRollup,
};

pub(super) fn base_row(row_type: RowType, user: &str) -> Row {
    Row {
        row_type,
        user: user.to_string(),
        repo: "eve".to_string(),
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
        closed_prs: None,
        closed_lines_added: None,
        closed_lines_removed: None,
        closed_lines_net: None,
        closed_lines_total_change: None,
        delivered_prs: None,
        delivered_lines_added: None,
        delivered_lines_removed: None,
        delivered_lines_net: None,
        delivered_lines_total_change: None,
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

pub(super) fn sample_rows() -> Vec<Row> {
    vec![
        Row {
            pr_id: Some(101),
            title: Some("Fix sensor fusion race condition".to_string()),
            merged_on: Some("2026-09-10T12:00:00Z".to_string()),
            created_on: Some("2026-09-01T08:30:00Z".to_string()),
            pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/101".to_string()),
            pr_state: Some("merged".to_string()),
            lines_added: 60,
            lines_removed: 4,
            lines_net: 56,
            lines_total_change: 64,
            lines_added_new: Some(50),
            lines_removed_new: Some(0),
            lines_added_modified: Some(10),
            lines_removed_modified: Some(4),
            lines_added_test: Some(15),
            lines_removed_test: Some(1),
            lines_added_production: Some(45),
            lines_removed_production: Some(3),
            comment_lines_added: Some(8),
            comment_lines_removed: Some(1),
            source_lines_added: Some(45),
            source_lines_removed: Some(3),
            blank_lines_added: Some(7),
            blank_lines_removed: Some(0),
            ..base_row(RowType::Pr, "Krishna Addepalli")
        },
        Row {
            pr_id: Some(101),
            file_path: Some("src/new_file.py".to_string()),
            file_status: Some("added".to_string()),
            pr_state: Some("merged".to_string()),
            lines_added: 50,
            lines_removed: 0,
            lines_net: 50,
            lines_total_change: 50,
            ..base_row(RowType::File, "Krishna Addepalli")
        },
        Row {
            pr_id: Some(101),
            file_path: Some("src/existing.py".to_string()),
            file_status: Some("modified".to_string()),
            pr_state: Some("merged".to_string()),
            lines_added: 10,
            lines_removed: 4,
            lines_net: 6,
            lines_total_change: 14,
            ..base_row(RowType::File, "Krishna Addepalli")
        },
        Row {
            // Headline is total effort (merged + closed): 2 merged + 1
            // closed = 3 PRs, 150+5=155 added, 45+2=47 removed.
            prs: Some(3),
            lines_added: 155,
            lines_removed: 47,
            lines_net: 108,
            lines_total_change: 202,
            lines_added_new: Some(50),
            lines_removed_new: Some(0),
            lines_added_modified: Some(100),
            lines_removed_modified: Some(45),
            lines_added_test: Some(30),
            lines_removed_test: Some(3),
            lines_added_production: Some(120),
            lines_removed_production: Some(42),
            delivered_prs: Some(2),
            delivered_lines_added: Some(150),
            delivered_lines_removed: Some(45),
            delivered_lines_net: Some(105),
            delivered_lines_total_change: Some(195),
            closed_prs: Some(1),
            closed_lines_added: Some(5),
            closed_lines_removed: Some(2),
            closed_lines_net: Some(3),
            closed_lines_total_change: Some(7),
            ..base_row(RowType::Subtotal, "Krishna Addepalli")
        },
        Row {
            repo: "TOTAL".to_string(),
            prs: Some(3),
            lines_added: 155,
            lines_removed: 47,
            lines_net: 108,
            lines_total_change: 202,
            lines_added_new: Some(50),
            lines_removed_new: Some(0),
            lines_added_modified: Some(100),
            lines_removed_modified: Some(45),
            lines_added_test: Some(30),
            lines_removed_test: Some(3),
            lines_added_production: Some(120),
            lines_removed_production: Some(42),
            delivered_prs: Some(2),
            delivered_lines_added: Some(150),
            delivered_lines_removed: Some(45),
            delivered_lines_net: Some(105),
            delivered_lines_total_change: Some(195),
            closed_prs: Some(1),
            closed_lines_added: Some(5),
            closed_lines_removed: Some(2),
            closed_lines_net: Some(3),
            closed_lines_total_change: Some(7),
            ..base_row(RowType::Total, "Krishna Addepalli")
        },
        Row {
            repo: "TOTAL".to_string(),
            prs: Some(0),
            lines_added_new: Some(0),
            lines_removed_new: Some(0),
            lines_added_modified: Some(0),
            lines_removed_modified: Some(0),
            lines_added_test: Some(0),
            lines_removed_test: Some(0),
            lines_added_production: Some(0),
            lines_removed_production: Some(0),
            delivered_prs: Some(0),
            delivered_lines_added: Some(0),
            delivered_lines_removed: Some(0),
            delivered_lines_net: Some(0),
            delivered_lines_total_change: Some(0),
            closed_prs: Some(0),
            closed_lines_added: Some(0),
            closed_lines_removed: Some(0),
            closed_lines_net: Some(0),
            closed_lines_total_change: Some(0),
            ..base_row(RowType::Total, "Bhargav Nammi")
        },
        Row {
            repo: "TOTAL".to_string(),
            prs: Some(3),
            lines_added: 155,
            lines_removed: 47,
            lines_net: 108,
            lines_total_change: 202,
            lines_added_new: Some(50),
            lines_removed_new: Some(0),
            lines_added_modified: Some(100),
            lines_removed_modified: Some(45),
            lines_added_test: Some(30),
            lines_removed_test: Some(3),
            lines_added_production: Some(120),
            lines_removed_production: Some(42),
            comment_lines_added: Some(8),
            comment_lines_removed: Some(1),
            source_lines_added: Some(130),
            source_lines_removed: Some(40),
            blank_lines_added: Some(12),
            blank_lines_removed: Some(4),
            delivered_prs: Some(2),
            delivered_lines_added: Some(150),
            delivered_lines_removed: Some(45),
            delivered_lines_net: Some(105),
            delivered_lines_total_change: Some(195),
            closed_prs: Some(1),
            closed_lines_added: Some(5),
            closed_lines_removed: Some(2),
            closed_lines_net: Some(3),
            closed_lines_total_change: Some(7),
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
            pr_id: Some(202),
            title: Some("WIP: refactor telemetry pipeline".to_string()),
            merged_on: Some("2026-10-01T09:00:00Z".to_string()),
            created_on: Some("2026-09-28T14:00:00Z".to_string()),
            pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/202".to_string()),
            pr_state: Some("open".to_string()),
            lines_added: 30,
            lines_removed: 2,
            lines_net: 28,
            lines_total_change: 32,
            lines_added_new: Some(25),
            lines_removed_new: Some(0),
            lines_added_modified: Some(5),
            lines_removed_modified: Some(2),
            lines_added_test: Some(5),
            lines_removed_test: Some(0),
            lines_added_production: Some(25),
            lines_removed_production: Some(2),
            ..base_row(RowType::OpenPr, "Krishna Addepalli")
        },
        Row {
            pr_id: Some(202),
            file_path: Some("src/telemetry.py".to_string()),
            file_status: Some("modified".to_string()),
            pr_state: Some("open".to_string()),
            lines_added: 30,
            lines_removed: 2,
            lines_net: 28,
            lines_total_change: 32,
            ..base_row(RowType::OpenFile, "Krishna Addepalli")
        },
        Row {
            repo: "TOTAL".to_string(),
            prs: Some(1),
            lines_added: 30,
            lines_removed: 2,
            lines_net: 28,
            lines_total_change: 32,
            lines_added_new: Some(25),
            lines_removed_new: Some(0),
            lines_added_modified: Some(5),
            lines_removed_modified: Some(2),
            lines_added_test: Some(5),
            lines_removed_test: Some(0),
            lines_added_production: Some(25),
            lines_removed_production: Some(2),
            ..base_row(RowType::OpenTotal, "Krishna Addepalli")
        },
        Row {
            repo: "TOTAL".to_string(),
            prs: Some(1),
            lines_added: 30,
            lines_removed: 2,
            lines_net: 28,
            lines_total_change: 32,
            lines_added_new: Some(25),
            lines_removed_new: Some(0),
            lines_added_modified: Some(5),
            lines_removed_modified: Some(2),
            lines_added_test: Some(5),
            lines_removed_test: Some(0),
            lines_added_production: Some(25),
            lines_removed_production: Some(2),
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
            month: Some("2026-08".to_string()),
            monthly_opened_prs: Some(3),
            monthly_merged_prs: Some(2),
            ..base_row(RowType::MonthlyTrend, "")
        },
        Row {
            month: Some("2026-09".to_string()),
            monthly_opened_prs: Some(0),
            monthly_merged_prs: Some(1),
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
            bucket: Some("2026-08".to_string()),
            bucket_prs_opened: Some(3),
            bucket_prs_merged: Some(2),
            bucket_lines_added: Some(120),
            bucket_lines_removed: Some(10),
            ..base_row(RowType::LocVelocity, "Krishna Addepalli")
        },
        Row {
            bucket: Some("2026-08".to_string()),
            bucket_prs_opened: Some(1),
            bucket_prs_merged: Some(1),
            bucket_lines_added: Some(40),
            bucket_lines_removed: Some(5),
            ..base_row(RowType::LocVelocity, "Bhargav Nammi")
        },
        Row {
            bucket: Some("2026-09".to_string()),
            bucket_prs_opened: Some(0),
            bucket_prs_merged: Some(0),
            bucket_lines_added: Some(0),
            bucket_lines_removed: Some(0),
            ..base_row(RowType::LocVelocity, "Krishna Addepalli")
        },
        Row {
            bucket: Some("2026-09".to_string()),
            bucket_prs_opened: Some(2),
            bucket_prs_merged: Some(2),
            bucket_lines_added: Some(75),
            bucket_lines_removed: Some(8),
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
            pr_id: Some(101),
            pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/101".to_string()),
            file_path: Some("src/hotspot.py".to_string()),
            file_status: Some("modified".to_string()),
            lines_added: 80,
            lines_removed: 20,
            lines_net: 60,
            lines_total_change: 100,
            pre_pr_lines: Some(100),
            churn_pct: Some(100.0),
            ..base_row(RowType::ChurnFile, "Krishna Addepalli")
        },
        Row {
            pr_id: Some(101),
            pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/101".to_string()),
            file_path: Some("src/existing.py".to_string()),
            file_status: Some("modified".to_string()),
            lines_added: 10,
            lines_removed: 4,
            lines_net: 6,
            lines_total_change: 14,
            pre_pr_lines: Some(700),
            churn_pct: Some(2.0),
            ..base_row(RowType::ChurnFile, "Krishna Addepalli")
        },
        Row {
            pr_id: Some(102),
            pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/102".to_string()),
            file_path: Some("assets/logo.png".to_string()),
            file_status: Some("modified".to_string()),
            lines_added: 0,
            lines_removed: 0,
            lines_net: 0,
            lines_total_change: 0,
            pre_pr_lines: Some(0),
            churn_pct: Some(0.0),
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
            pr_id: Some(201),
            title: Some("Refactor move-detection scoring".to_string()),
            pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/201".to_string()),
            pr_state: Some("merged".to_string()),
            lines_added: 40,
            lines_removed: 10,
            lines_net: 30,
            lines_total_change: 50,
            weighted_points_added: Some(12.5),
            weighted_points_removed: Some(2.5),
            weighted_loc_breakdown: Some(WeightedLocBreakdown {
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
                    new_points: 0.5,
                },
                artifact: ArtifactBucketPoints {
                    production_points: 10.0,
                    test_points: 2.0,
                    comment_points: 0.3,
                    doc_points: 0.1,
                    traceability_points: 0.1,
                },
                moved_lines: 8,
                pr_touched_lines: 40,
            }),
            weighted_loc_status: Some("ok".to_string()),
            ..base_row(RowType::Pr, "Krishna Addepalli")
        },
        Row {
            pr_id: Some(202),
            title: Some("Bump dependency pin".to_string()),
            pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/202".to_string()),
            pr_state: Some("merged".to_string()),
            lines_added: 1,
            lines_removed: 1,
            lines_net: 0,
            lines_total_change: 2,
            weighted_points_added: None,
            weighted_points_removed: None,
            weighted_loc_breakdown: None,
            weighted_loc_status: Some("unavailable".to_string()),
            ..base_row(RowType::Pr, "Bhargav Nammi")
        },
        Row {
            pr_id: Some(203),
            title: Some("Attempt async retry rework (declined)".to_string()),
            pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/203".to_string()),
            pr_state: Some("closed".to_string()),
            lines_added: 20,
            lines_removed: 5,
            lines_net: 15,
            lines_total_change: 25,
            weighted_points_added: Some(6.0),
            weighted_points_removed: Some(1.0),
            weighted_loc_breakdown: Some(WeightedLocBreakdown {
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
                    new_points: 0.3,
                },
                artifact: ArtifactBucketPoints {
                    production_points: 5.0,
                    test_points: 1.0,
                    comment_points: 0.1,
                    doc_points: 0.05,
                    traceability_points: 0.05,
                },
                moved_lines: 2,
                pr_touched_lines: 20,
            }),
            weighted_loc_status: Some("ok".to_string()),
            ..base_row(RowType::Pr, "Krishna Addepalli")
        },
    ]
}
