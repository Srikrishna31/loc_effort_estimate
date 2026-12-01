//! Publishes the PR projection and matching report snapshot from the same
//! scan, without touching user overrides. Both a dashboard refresh and
//! the CLI's `--dashboard-db` use this path.
use crate::emit;
use crate::rows::{Row, RowType};
use crate::weighted_loc::EffortWeights;
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::Serialize;

use super::store::{self, PrIdentity, PrLifecycle, PrRecord, PrScanStats};

#[derive(Serialize)]
pub(crate) struct ReportScope<'a> {
    pub(crate) repos: &'a [String],
    pub(crate) since: Option<DateTime<Utc>>,
    pub(crate) until: Option<DateTime<Utc>>,
    pub(crate) includes_open: bool,
}

#[derive(Default)]
pub(crate) struct ReportEvidence {
    pub(crate) files: Option<serde_json::Value>,
    pub(crate) review_inputs: Vec<emit::evidence::ReviewInput>,
}

fn pr_rows(rows: &[Row]) -> impl Iterator<Item = (u64, &Row)> {
    rows.iter()
        .filter(|row| matches!(row.identity.row_type, RowType::Pr | RowType::OpenPr))
        .filter_map(|row| Some((row.identity.pr_id?, row)))
}

/// Only `Pr`/`OpenPr` rows represent one real pull request (`File`/
/// `Subtotal`/`Total`/`GrandTotal`/`Module`/open-table summary rows don't,
/// and are silently skipped here) -- same discriminant every renderer
/// already uses to tell row kinds apart. `pr.row_type` doubles as
/// `PrRecord.lifecycle.pr_state`'s source: a `Pr` row's `pr_state` is
/// "merged" or "closed" (`PrState::as_str()`); an `OpenPr` row's is
/// always "open".
fn rows_to_pr_records(rows: &[Row], scanned_at: &str) -> Vec<PrRecord> {
    pr_rows(rows)
        .map(|(pr_id, r)| PrRecord {
            identity: PrIdentity {
                repo: r.identity.repo.clone(),
                pr_id: pr_id as i64,
                user_name: r.identity.user.clone(),
                title: r.identity.title.clone().unwrap_or_default(),
                pr_url: r.identity.pr_url.clone().unwrap_or_default(),
                source_commit_hash: r.identity.source_commit_hash.clone().unwrap_or_default(),
                dest_commit_hash: r.identity.dest_commit_hash.clone().unwrap_or_default(),
            },
            lifecycle: PrLifecycle {
                created_on: r.identity.created_on.clone().unwrap_or_default(),
                pr_state: r.identity.pr_state.clone().unwrap_or_default(),
                updated_on: r.identity.merged_on.clone().unwrap_or_default(),
            },
            scan: PrScanStats {
                lines_added: r.counts.total.added,
                lines_removed: r.counts.total.removed,
                scanned_at: scanned_at.to_string(),
                weighted_loc_json: r
                    .weighted_loc
                    .as_ref()
                    .and_then(|w| serde_json::to_string(w).ok()),
            },
        })
        .collect()
}

/// The board gets only real PR rows; the report also keeps the file,
/// module and churn rows used by the modern viewer.
pub(crate) async fn publish_scan(
    pool: &sqlx::sqlite::SqlitePool,
    workspace: &str,
    rows: &[Row],
    weights: &EffortWeights,
    scope: ReportScope<'_>,
    evidence: ReportEvidence,
) -> Result<usize> {
    let scanned_at = Utc::now().to_rfc3339();
    let records = rows_to_pr_records(rows, &scanned_at);
    let count = records.len();
    let report_rows: Vec<_> = rows
        .iter()
        .filter(|row| match row.identity.row_type {
            RowType::Pr | RowType::OpenPr | RowType::File | RowType::OpenFile => {
                row.identity.pr_id.is_some()
            }
            RowType::Module | RowType::ChurnFile => true,
            _ => false,
        })
        .collect();
    let mut payload = emit::page_data_payload(report_rows, weights, true);
    payload["version"] = 1.into();
    payload["scanned_at"] = scanned_at.into();
    payload["file_details"] = true.into();
    payload["scope"] = serde_json::to_value(scope).context("serializing report scope")?;
    if let Some(evidence) = evidence.files {
        payload["file_evidence"] = evidence;
    }
    if !evidence.review_inputs.is_empty() {
        payload["file_review"] = serde_json::to_value(evidence.review_inputs)
            .context("serializing hosted file review inputs")?;
    }
    let payload = serde_json::to_string(&payload).context("serializing the report snapshot")?;
    store::replace_scan(pool, workspace, &records, Some(&payload)).await?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::pr_state::PrState;
    use crate::row_builders::{open_pr_row, pr_row, summary_row};
    use crate::stats::{LineDelta, PrDetail, Stats};

    fn pr_detail(id: u64, state: PrState, added: i64, removed: i64) -> PrDetail {
        PrDetail {
            id,
            title: format!("PR {id}"),
            merged_on: "2026-01-01T00:00:00Z".to_string(),
            created_on: "2026-01-01T00:00:00Z".to_string(),
            state,
            dest_commit_hash: String::new(),
            source_commit_hash: String::new(),
            url: format!("https://bitbucket.org/ws/eve/pull-requests/{id}"),
            total: LineDelta { added, removed },
            new: LineDelta { added, removed: 0 },
            modified: LineDelta { added: 0, removed },
            test: LineDelta {
                added: 0,
                removed: 0,
            },
            production: LineDelta { added, removed },
            files: vec![],
            line_stats: None,
            weighted_loc: None,
        }
    }

    #[test]
    fn rows_to_pr_records_keeps_only_pr_and_open_pr_rows() {
        let merged = pr_detail(1, PrState::Merged, 20, 5);
        let open = pr_detail(2, PrState::Open, 10, 0);
        let rows = vec![
            pr_row("Alice", "eve", &merged, false),
            open_pr_row("Alice", "eve", &open),
            summary_row(
                RowType::Total,
                "Alice",
                "TOTAL",
                &Stats::default(),
                &Stats::default(),
                false,
                false,
            ),
        ];

        let records = rows_to_pr_records(&rows, "2026-01-02T00:00:00Z");
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].identity.pr_id, 1);
        assert_eq!(records[0].lifecycle.pr_state, "merged");
        assert_eq!(records[0].scan.lines_added, 20);
        assert_eq!(records[1].identity.pr_id, 2);
        assert_eq!(records[1].lifecycle.pr_state, "open");
        assert_eq!(records[1].scan.scanned_at, "2026-01-02T00:00:00Z");
    }

    #[test]
    fn rows_to_pr_records_skips_rows_without_a_pr_id() {
        // A Pr-typed row should always carry a pr_id in practice, but this
        // guards the filter_map's None-skip path explicitly rather than
        // relying on that invariant holding forever.
        let mut row = pr_row("Alice", "eve", &pr_detail(1, PrState::Merged, 1, 0), false);
        row.identity.pr_id = None;
        let records = rows_to_pr_records(&[row], "2026-01-02T00:00:00Z");
        assert!(records.is_empty());
    }

    fn temp_db_url(name: &str) -> (std::path::PathBuf, String) {
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_file(&path);
        let url = format!("sqlite://{}?mode=rwc", path.display());
        (path, url)
    }

    #[tokio::test]
    async fn sync_rows_writes_pr_rows_and_skips_summary_rows() {
        let (path, url) = temp_db_url("bb_loc_report_test_sync_rows.sqlite");

        let merged = pr_detail(1, PrState::Merged, 20, 5);
        let rows = vec![
            pr_row("Alice", "eve", &merged, false),
            summary_row(
                RowType::Total,
                "Alice",
                "TOTAL",
                &Stats::default(),
                &Stats::default(),
                false,
                false,
            ),
        ];

        let pool = store::connect(&url).await.unwrap();
        store::migrate(&pool).await.unwrap();
        let count = publish_scan(
            &pool,
            "aevainc",
            &rows,
            &EffortWeights::default(),
            ReportScope {
                repos: &["eve".to_string()],
                since: None,
                until: None,
                includes_open: true,
            },
            ReportEvidence::default(),
        )
        .await
        .unwrap();
        assert_eq!(count, 1);

        let written = store::list_prs(&pool, "aevainc", None).await.unwrap();
        assert_eq!(written.len(), 1);
        assert_eq!(written[0].identity.pr_id, 1);
        assert_eq!(written[0].scan.lines_added, 20);
        let payload = store::report_snapshot(&pool, "aevainc")
            .await
            .unwrap()
            .unwrap();
        let snapshot: serde_json::Value = serde_json::from_str(&payload).unwrap();
        assert_eq!(snapshot["version"], 1);
        assert_eq!(snapshot["scanned_at"], written[0].scan.scanned_at);
        assert_eq!(snapshot["scope"]["repos"][0], "eve");
        assert_eq!(snapshot["rows"], serde_json::json!([rows[0]]));

        pool.close().await;
        let _ = std::fs::remove_file(&path);
    }

    #[tokio::test]
    async fn publish_is_atomic_and_keeps_overrides_when_a_pr_merges() {
        let pool = store::connect("sqlite::memory:").await.unwrap();
        store::migrate(&pool).await.unwrap();
        let repos = vec!["eve".to_string()];
        let scope = || ReportScope {
            repos: &repos,
            since: None,
            until: None,
            includes_open: true,
        };
        let open = open_pr_row("Alice", "eve", &pr_detail(1, PrState::Open, 10, 0));
        let merged = pr_row("Alice", "eve", &pr_detail(1, PrState::Merged, 20, 1), false);
        let weights = EffortWeights::default();
        publish_scan(&pool, "ws", &[open], &weights, scope(), ReportEvidence::default())
            .await
            .unwrap();
        let previous = store::report_snapshot(&pool, "ws").await.unwrap().unwrap();
        store::upsert_override(
            &pool,
            "ws",
            "eve",
            1,
            &store::OverridePatch {
                status_text: Some("Ready".to_string()),
                remarks: Some("Review complete".to_string()),
                ..Default::default()
            },
        )
        .await
        .unwrap();

        sqlx::query(
            "CREATE TRIGGER reject_snapshot BEFORE INSERT ON report_snapshots \
             BEGIN SELECT RAISE(ABORT, 'snapshot write failed'); END",
        )
        .execute(&pool)
        .await
        .unwrap();
        assert!(
            publish_scan(&pool, "ws", std::slice::from_ref(&merged), &weights, scope(), ReportEvidence::default())
                .await
                .is_err()
        );
        assert_eq!(
            store::report_snapshot(&pool, "ws").await.unwrap(),
            Some(previous.clone())
        );
        assert_eq!(
            store::get_pr(&pool, "ws", "eve", 1)
                .await
                .unwrap()
                .unwrap()
                .lifecycle
                .pr_state,
            "open"
        );

        sqlx::query("DROP TRIGGER reject_snapshot")
            .execute(&pool)
            .await
            .unwrap();
        publish_scan(&pool, "ws", &[merged], &weights, scope(), ReportEvidence::default())
            .await
            .unwrap();
        let current = store::report_snapshot(&pool, "ws").await.unwrap().unwrap();
        assert_ne!(current, previous);
        assert!(!current.contains("Review complete"));
        let row = store::get_pr(&pool, "ws", "eve", 1).await.unwrap().unwrap();
        assert_eq!(row.lifecycle.pr_state, "merged");
        assert_eq!(row.overlay.status_text.as_deref(), Some("Ready"));
        assert_eq!(row.overlay.remarks.as_deref(), Some("Review complete"));
    }

    #[tokio::test]
    async fn report_snapshot_contains_prs_beyond_the_first_board_page() {
        let pool = store::connect("sqlite::memory:").await.unwrap();
        store::migrate(&pool).await.unwrap();
        let rows: Vec<_> = (1..=240)
            .map(|id| pr_row("Alice", "eve", &pr_detail(id, PrState::Merged, 3, 0), false))
            .collect();
        publish_scan(
            &pool,
            "ws",
            &rows,
            &EffortWeights::default(),
            ReportScope {
                repos: &["eve".to_string()],
                since: None,
                until: None,
                includes_open: true,
            },
            ReportEvidence::default(),
        )
        .await
        .unwrap();
        let (page, total) = store::list_prs_page(&pool, "ws", None, 200, 0)
            .await
            .unwrap();
        assert_eq!((page.len(), total), (200, 240));
        let snapshot: serde_json::Value =
            serde_json::from_str(&store::report_snapshot(&pool, "ws").await.unwrap().unwrap())
                .unwrap();
        assert_eq!(snapshot["rows"], serde_json::json!(rows));
        assert!(
            store::report_snapshot(&pool, "other")
                .await
                .unwrap()
                .is_none()
        );
    }
}
