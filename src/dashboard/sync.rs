//! Feeds already-scanned `Row`s (the exact same data every other
//! `emit::*` renderer consumes) into `store::replace_prs`, behind a plain
//! CLI flag (`--dashboard-db`, see `cli.rs`) rather than any HTTP
//! surface -- this is phase 2 of `DASHBOARD_DESIGN.md` §10: "confirms the
//! join/merge-on-read logic against real scan data before any web code
//! exists." `main.rs`'s scan pipeline stays synchronous/blocking
//! throughout; `sync_rows_blocking` is the one place a small Tokio
//! runtime gets spun up to drive the otherwise-async `store` functions,
//! matching the `spawn_blocking`-from-async shape planned for the real
//! server in reverse (here it's "block on async" instead of "spawn
//! blocking from async", since the caller is the sync CLI binary, not an
//! async HTTP handler).
use crate::rows::{Row, RowType};
use anyhow::{Context, Result};
use chrono::Utc;

use super::store::{self, PrIdentity, PrLifecycle, PrRecord, PrScanStats};

/// Only `Pr`/`OpenPr` rows represent one real pull request (`File`/
/// `Subtotal`/`Total`/`GrandTotal`/`Module`/open-table summary rows don't,
/// and are silently skipped here) -- same discriminant every renderer
/// already uses to tell row kinds apart. `pr.row_type` doubles as
/// `PrRecord.lifecycle.pr_state`'s source: a `Pr` row's `pr_state` is
/// "merged" or "closed" (`PrState::as_str()`); an `OpenPr` row's is
/// always "open".
fn rows_to_pr_records(rows: &[Row], scanned_at: &str) -> Vec<PrRecord> {
    rows.iter()
        .filter(|r| matches!(r.identity.row_type, RowType::Pr | RowType::OpenPr))
        .filter_map(|r| {
            let pr_id = r.identity.pr_id?;
            Some(PrRecord {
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
        })
        .collect()
}

/// Accepts either a full sqlx connection URL (anything already containing
/// `://`, left untouched) or a plain filesystem path (e.g.
/// `"dashboard.sqlite"`), which is turned into a `sqlite://` URL with
/// `mode=rwc` so the file is created on first run -- matching the
/// `--dashboard-db` flag's documented "plain path or full URL" contract.
pub(crate) fn normalize_database_url(input: &str) -> String {
    if input.contains("://") {
        input.to_string()
    } else {
        format!("sqlite://{input}?mode=rwc")
    }
}

/// Replaces every `prs` row for `workspace` on an already-open `pool`
/// with the `Pr`/`OpenPr` rows found in `rows` -- `pr_overrides` is never
/// touched (see `store::replace_prs`). Returns the number of PR records
/// written. Used directly (no extra runtime hop) by the async dashboard
/// server's `POST /api/scan` handler (phase 5, `refresh.rs`), which is
/// already on a Tokio task; `sync_rows`/`sync_rows_blocking` below stay
/// around for the sync `main.rs` CLI path, which has no pool of its own
/// to reuse.
pub(crate) async fn sync_rows_on_pool(
    pool: &sqlx::sqlite::SqlitePool,
    workspace: &str,
    rows: &[Row],
) -> Result<usize> {
    let scanned_at = Utc::now().to_rfc3339();
    let records = rows_to_pr_records(rows, &scanned_at);
    let count = records.len();
    store::replace_prs(pool, workspace, &records).await?;
    Ok(count)
}

/// Connects to (creating if absent) `database_url`, runs migrations, and
/// replaces every `prs` row for `workspace` with the `Pr`/`OpenPr` rows
/// found in `rows` -- `pr_overrides` is never touched (see
/// `store::replace_prs`). Returns the number of PR records written.
async fn sync_rows(database_url: &str, workspace: &str, rows: &[Row]) -> Result<usize> {
    let pool = store::connect(database_url).await?;
    store::migrate(&pool).await?;
    sync_rows_on_pool(&pool, workspace, rows).await
}

/// Synchronous entry point for `main.rs` (which has no async runtime of
/// its own): spins up a minimal current-thread Tokio runtime just long
/// enough to drive `sync_rows`, then tears it down. Returns the number of
/// PR records written.
pub(crate) fn sync_rows_blocking(
    database_url: &str,
    workspace: &str,
    rows: &[Row],
) -> Result<usize> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("starting Tokio runtime for dashboard sync")?;
    runtime.block_on(sync_rows(database_url, workspace, rows))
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

        let count = sync_rows(&url, "aevainc", &rows).await.unwrap();
        assert_eq!(count, 1);

        let pool = store::connect(&url).await.unwrap();
        let written = store::list_prs(&pool, "aevainc", None).await.unwrap();
        assert_eq!(written.len(), 1);
        assert_eq!(written[0].identity.pr_id, 1);
        assert_eq!(written[0].scan.lines_added, 20);

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn sync_rows_blocking_round_trips() {
        let (path, url) = temp_db_url("bb_loc_report_test_sync_rows_blocking.sqlite");
        let rows = vec![pr_row(
            "Bob",
            "eve",
            &pr_detail(7, PrState::Closed, 3, 1),
            false,
        )];

        let count = sync_rows_blocking(&url, "aevainc", &rows).unwrap();
        assert_eq!(count, 1);

        let _ = std::fs::remove_file(&path);
    }
}
