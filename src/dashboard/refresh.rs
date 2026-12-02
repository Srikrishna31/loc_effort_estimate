//! Phase 5 of `DASHBOARD_DESIGN.md` §10/§5: `POST /api/scan` re-runs the
//! existing blocking scan pipeline (the same `scan.rs`/`build_rows.rs`/
//! `open_rows.rs` a plain CLI run uses, see `main.rs::run`) on a
//! `spawn_blocking` thread and writes the resulting rows into the
//! dashboard store via `sync::sync_rows` -- "scan/cache/fetch code reused
//! byte-for-byte, only the thing that *calls* it changes" (§5).
//!
//! `ScanHandle` is the in-process "scan in progress" flag §5 calls for:
//! `try_start` atomically flips idle -> running (or refuses, if a scan is
//! already running), so `POST /api/scan`'s concurrency guard has no
//! check-then-act race with itself, and `GET /api/scan/status` reads the
//! same shared state the guard just updated.
use crate::bitbucket::BitbucketClient;
use crate::build_rows::build_rows;
use crate::cache::Cache;
use crate::churn_stats::build_churn_file_rows;
use crate::cli::DashboardReportOptions;
use crate::comments::CommentStyleTable;
use crate::config::Config;
use crate::dateutil::to_utc_dt;
use crate::emit::evidence;
use crate::filters::{
    ExcludeMatcher, build_module_matchers, resolve_dest_branch_patterns, resolve_exclude_patterns,
    resolve_test_file_patterns,
};
use crate::module_stats::build_module_rows;
use crate::open_rows::build_open_rows;
use crate::resolve_users::resolve_users;
use crate::rows::Row;
use crate::scan::{scan_all_open_repos, scan_all_repos};
use crate::stats::{PrDetail, RepoStats};
use crate::weighted_loc::{EffortWeights, WeightedLocConfig, run_copy_detect};
use anyhow::{Result, bail};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use threadpool::ThreadPool;

/// `config.output.effort_weights` (the same config-file override
/// `main.rs` applies for a CLI run) merged onto `EffortWeights::default()`
/// -- the one weight-resolution step both a dashboard refresh
/// (`run_scan_with_client`, below) and `GET /api/weights`
/// (`server::get_weights`, Phase 7 Tier 1) need, factored out so the
/// weights panel's own sliders start from the exact same baseline a
/// refresh actually scored this workspace's PRs with.
pub(crate) fn resolve_effort_weights(config: &Config) -> EffortWeights {
    match config.output.effort_weights.clone() {
        Some(over) => over.apply_to(EffortWeights::default()),
        None => EffortWeights::default(),
    }
}

pub(super) struct CompletedScan {
    pub(super) rows: Vec<Row>,
    pub(super) weights: EffortWeights,
    pub(super) since: Option<DateTime<Utc>>,
    pub(super) until: Option<DateTime<Utc>>,
    pub(super) evidence: serde_json::Value,
    pub(super) review_inputs: Vec<evidence::ReviewInput>,
}

/// Run the merged/closed and open PR passes for this workspace. The
/// dashboard publishes report rows, scoring evidence, and the scan's
/// effective date bounds and weights. Optional source is attached only
/// when explicitly enabled for the dashboard.
///
/// Split out from `run_scan_blocking` so tests can pass a
/// `BitbucketClient::for_tests` pointed at a local mock server instead of
/// a real token/Bitbucket.
pub(super) fn run_scan_with_client(
    client: &BitbucketClient,
    config: &Config,
    cache: &mut Cache,
    mut checkpoint: impl FnMut(&Cache) -> Result<()>,
    scan: &ScanHandle,
    options: DashboardReportOptions,
) -> Result<CompletedScan> {
    let since = to_utc_dt(config.scope.since.as_deref())?;
    let until = to_utc_dt(config.scope.until.as_deref())?;

    let exclude_patterns =
        resolve_exclude_patterns(config.filters.exclude_patterns.as_deref(), &[]);
    let matcher = ExcludeMatcher::new(&exclude_patterns)?;
    let test_file_patterns =
        resolve_test_file_patterns(config.filters.test_file_patterns.as_deref(), &[]);
    let test_matcher = ExcludeMatcher::new(&test_file_patterns)?;
    let dest_branch_patterns =
        resolve_dest_branch_patterns(config.filters.dest_branch_patterns.as_deref(), &[]);
    let dest_branch_matcher = if dest_branch_patterns.is_empty() {
        None
    } else {
        Some(ExcludeMatcher::new(&dest_branch_patterns)?)
    };
    let comment_styles = CommentStyleTable::with_overrides(&config.output.comment_styles);

    let (mut uuid_to_name, mut raw_uuid_idents) = resolve_users(client, config)?;
    if uuid_to_name.is_empty() {
        bail!("no users could be resolved, aborting scan");
    }

    let mut results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
    let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
    let tracked_uuids: Vec<String> = uuid_to_name.keys().cloned().collect();

    // Dashboard refreshes stay sequential for now (repo_concurrency = 1);
    // see `scan::scan_all_repos` for the shared-pool/`--repo-concurrency`
    // design this pool size matches.
    let pool = ThreadPool::new(crate::fetch::MAX_WORKERS);

    // Both dashboard scoring and the read-only report use the scan defaults.
    // The open/WIP pass still does not score open PRs.
    let mut weighted_loc = WeightedLocConfig::new(true, resolve_effort_weights(config))
        .map_err(|e| anyhow::anyhow!("config `effort_weights`: {e}"))?;
    weighted_loc.require_diff_fingerprint = true;
    let module_matchers = build_module_matchers(config.output.modules.as_deref())?;

    scan.set_phase(ScanPhase::MergedClosed);
    scan_all_repos(
        client,
        &config.scope.workspace,
        &config.scope.repos,
        &tracked_uuids,
        &mut uuid_to_name,
        &mut raw_uuid_idents,
        since,
        until,
        &matcher,
        &test_matcher,
        dest_branch_matcher.as_ref(),
        &comment_styles,
        cache,
        &mut results,
        &mut pr_details,
        options.line_stats,
        options.file_churn,
        &weighted_loc,
        &pool,
        1,
        &mut checkpoint,
        || scan.repository_completed(),
    )?;

    if !options.no_copy_detect {
        scan.set_phase(ScanPhase::CopyDetection);
        run_copy_detect(
            client,
            &config.scope.workspace,
            &mut pr_details,
            &matcher,
            &weighted_loc.weights,
            &pool,
            cache,
            &HashSet::new(),
        );
        checkpoint(cache)?;
    }

    scan.set_phase(ScanPhase::BuildingHistory);
    // Best-effort display-name lookup for any UUID with zero matching
    // merged PRs (so it never got a display_name off an author object) --
    // same fallback `main.rs::run` applies.
    for uuid in raw_uuid_idents.iter().cloned().collect::<Vec<_>>() {
        if let Ok(acct) = client.resolve_user(&uuid) {
            let name = acct
                .get("display_name")
                .and_then(|v| v.as_str())
                .unwrap_or(&uuid)
                .to_string();
            uuid_to_name.insert(uuid, name);
        }
    }

    let mut rows = build_rows(
        &uuid_to_name,
        &results,
        &mut pr_details,
        true,
        options.line_stats,
        weighted_loc.enabled,
    );
    rows.extend(build_module_rows(&pr_details, &module_matchers));
    if options.file_churn {
        rows.extend(build_churn_file_rows(&pr_details, &uuid_to_name, true));
    }

    let mut ranges = evidence::collect(
        &pr_details,
        &weighted_loc.weights,
        options.embed_source,
        &config.scope.workspace,
    );
    if options.embed_source {
        evidence::attach_source(
            &mut ranges,
            client,
            &config.scope.workspace,
            &test_matcher,
            &pool,
        );
    }
    let evidence = serde_json::to_value(ranges)?;
    let review_inputs = evidence::review_inputs(&pr_details, &test_matcher);

    let mut open_results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
    let mut open_pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();

    scan.set_phase(ScanPhase::Open);
    scan_all_open_repos(
        client,
        &config.scope.workspace,
        &config.scope.repos,
        &tracked_uuids,
        &mut uuid_to_name,
        &mut raw_uuid_idents,
        since,
        until,
        &matcher,
        &test_matcher,
        dest_branch_matcher.as_ref(),
        &comment_styles,
        &mut Cache::new(),
        &mut open_results,
        &mut open_pr_details,
        options.line_stats,
        &pool,
        1,
        |_cache| Ok(()),
        || scan.repository_completed(),
    )?;

    scan.set_phase(ScanPhase::Saving);
    rows.extend(build_open_rows(
        &uuid_to_name,
        &open_results,
        &mut open_pr_details,
        true,
    ));

    Ok(CompletedScan {
        rows,
        weights: weighted_loc.weights,
        since,
        until,
        evidence,
        review_inputs,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ScanPhase {
    Preparing,
    MergedClosed,
    CopyDetection,
    BuildingHistory,
    Open,
    Saving,
}

/// Count real work, not elapsed time: each repository has a merged/closed
/// pass and an open pass. Setup, row assembly, and saving have no known total.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ScanProgress {
    pub(crate) phase: ScanPhase,
    pub(crate) completed_repository_passes: usize,
    pub(crate) total_repository_passes: usize,
}

/// Whether a scan is running right now, and when the current (or most
/// recent) one started.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct ScanRunState {
    pub(crate) running: bool,
    pub(crate) started_at: Option<String>,
    pub(crate) progress: Option<ScanProgress>,
}

/// The outcome of the last scan to finish, if any.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct ScanLastResult {
    pub(crate) finished_at: Option<String>,
    pub(crate) finished_at_unix: Option<i64>,
    /// `"ok"` or `"error"` once a scan has completed at least once;
    /// `None` until then.
    pub(crate) last_result: Option<String>,
    pub(crate) last_pr_count: Option<usize>,
    pub(crate) last_error: Option<String>,
}

/// A snapshot of the in-process refresh state, as served by
/// `GET /api/scan/status` (§6). Preserve the original flat status fields.
/// `progress` is populated
/// only while the current scan is running.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct ScanStatus {
    #[serde(flatten)]
    pub(crate) run: ScanRunState,
    #[serde(flatten)]
    pub(crate) last: ScanLastResult,
    pub(crate) next_scan_at_unix: Option<i64>,
}

/// Shared handle around one `Mutex<ScanStatus>` -- cheap to `Clone` (an
/// `Arc` underneath) so both the `POST /api/scan` and
/// `GET /api/scan/status` handlers can hold their own copy pointing at
/// the same state.
#[derive(Clone)]
pub(crate) struct ScanHandle(Arc<Mutex<ScanStatus>>);

impl ScanHandle {
    pub(crate) fn new() -> Self {
        Self(Arc::new(Mutex::new(ScanStatus::default())))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, ScanStatus> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(crate) fn snapshot(&self) -> ScanStatus {
        self.lock().clone()
    }

    pub(crate) fn set_next_scan(&self, next_scan_at_unix: i64) {
        self.lock().next_scan_at_unix = Some(next_scan_at_unix);
    }

    /// The §5 in-progress guard: atomically flips `running` from `false`
    /// to `true` and returns `true` (the caller may proceed), or leaves
    /// it untouched and returns `false` if a scan is already running (the
    /// caller must reject the request instead of starting a second
    /// concurrent scan).
    pub(crate) fn try_start(&self, repository_count: usize) -> bool {
        let mut status = self.lock();
        if status.run.running {
            return false;
        }
        status.run.running = true;
        status.run.started_at = Some(chrono::Utc::now().to_rfc3339());
        status.run.progress = Some(ScanProgress {
            phase: ScanPhase::Preparing,
            completed_repository_passes: 0,
            total_repository_passes: 2 * repository_count,
        });
        status.last.last_error = None;
        true
    }

    fn set_phase(&self, phase: ScanPhase) {
        if let Some(progress) = &mut self.lock().run.progress {
            progress.phase = phase;
        }
    }

    fn repository_completed(&self) {
        if let Some(progress) = &mut self.lock().run.progress {
            progress.completed_repository_passes += 1;
        }
    }

    pub(crate) fn finish_ok(&self, pr_count: usize) {
        let mut status = self.lock();
        status.run.running = false;
        status.run.progress = None;
        let now = chrono::Utc::now();
        status.last.finished_at = Some(now.to_rfc3339());
        status.last.finished_at_unix = Some(now.timestamp());
        status.last.last_result = Some("ok".to_string());
        status.last.last_pr_count = Some(pr_count);
        status.last.last_error = None;
    }

    pub(crate) fn finish_err(&self, error: &anyhow::Error) {
        let mut status = self.lock();
        status.run.running = false;
        status.run.progress = None;
        let now = chrono::Utc::now();
        status.last.finished_at = Some(now.to_rfc3339());
        status.last.finished_at_unix = Some(now.timestamp());
        status.last.last_result = Some("error".to_string());
        status.last.last_pr_count = None;
        status.last.last_error = Some(error.to_string());
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::config::Config;
    use mockito::Server;
    use std::collections::HashMap as StdHashMap;

    fn test_config(workspace: &str, repos: &[&str]) -> Config {
        Config {
            scope: crate::config::ScopeConfig {
                workspace: workspace.to_string(),
                repos: repos.iter().map(|r| r.to_string()).collect(),
                users: vec!["{alice}".to_string()],
                since: None,
                until: None,
            },
            filters: crate::config::FilterConfig {
                exclude_patterns: None,
                test_file_patterns: None,
                dest_branch_patterns: None,
            },
            output: crate::config::OutputConfig {
                comment_styles: StdHashMap::new(),
                modules: None,
                effort_weights: None,
            },
        }
    }

    #[test]
    fn run_scan_with_client_combines_merged_and_open_rows() {
        let mut server = Server::new();
        // Both scan passes probe `supports_author_query` first with an
        // identical-shaped request (state=MERGED, pagelen=1, q=...,
        // regardless of which pass is about to run); answering it once
        // with a 4xx covers both passes' probes, falling back to
        // unfiltered listing for each.
        let _probe = server
            .mock("GET", "/repositories/ws/eve/pullrequests")
            .match_query(mockito::Matcher::UrlEncoded(
                "q".into(),
                "author.uuid=\"{alice}\"".into(),
            ))
            .with_status(400)
            .with_body("BBQL not supported")
            .create();
        let _merged_list = server
            .mock("GET", "/repositories/ws/eve/pullrequests")
            // `state` is sent twice (`MERGED` + `DECLINED`, see scan.rs's
            // `match_prs_in_repo`); mockito's `UrlEncoded` matcher parses
            // the query into a `HashMap`, so a duplicate key collapses to
            // its *last* occurrence -- matching on `DECLINED` (not
            // `MERGED`) is what actually survives that collapse.
            .match_query(mockito::Matcher::AllOf(vec![
                mockito::Matcher::UrlEncoded("sort".into(), "-updated_on".into()),
                mockito::Matcher::UrlEncoded("state".into(), "DECLINED".into()),
            ]))
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"id": 1, "state": "MERGED", "title": "Add widget",
                     "updated_on": "2026-01-01T00:00:00Z",
                     "author": {"uuid": "{alice}", "display_name": "Alice"},
                     "source": {"commit": {"hash": "src"}},
                     "destination": {"branch": {"name": "main"}, "commit": {"hash": "dst"}}}
                ]}"#,
            )
            .create();
        let _merged_diffstat = server
            .mock("GET", "/repositories/ws/eve/pullrequests/1/diffstat")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"status": "added", "lines_added": 20, "lines_removed": 0, "new": {"path": "a.py"}}
                ]}"#,
            )
            .create();
        // The added file needs no pre-PR snapshot. Its scored diff also
        // gives the explicit source option matching input to attach.
        let content = "answer = compute_value(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21)\n";
        let _merged_diff = server
            .mock("GET", "/repositories/ws/eve/pullrequests/1/diff")
            .with_status(200)
            .with_body(format!(
                "diff --git a/a.py b/a.py\nnew file mode 100644\n--- /dev/null\n+++ b/a.py\n@@ -0,0 +1 @@\n+{content}"
            ))
            .create();
        let historical = server
            .mock("GET", "/repositories/ws/eve/src/base/helper.py")
            .with_body(content)
            .expect(2)
            .create();
        let _base = server
            .mock("GET", "/repositories/ws/eve/merge-base/src..dst")
            .with_body(r#"{"hash":"base"}"#)
            .create();
        let _tree = server
            .mock("GET", "/repositories/ws/eve/src/dst/")
            .match_query(mockito::Matcher::Any)
            .with_body(r#"{"values":[{"type":"commit_file","path":"helper.py"}]}"#)
            .create();
        let _hint = server
            .mock("GET", "/repositories/ws/eve/src/dst/helper.py")
            .with_body(content)
            .create();
        let _pre_pr_churn = server
            .mock("GET", "/repositories/ws/eve/src/dst/a.py")
            .with_status(404)
            .create();
        let _open_list = server
            .mock("GET", "/repositories/ws/eve/pullrequests")
            .match_query(mockito::Matcher::AllOf(vec![
                mockito::Matcher::UrlEncoded("sort".into(), "-updated_on".into()),
                mockito::Matcher::UrlEncoded("state".into(), "OPEN".into()),
            ]))
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"id": 2, "state": "OPEN", "title": "WIP feature",
                     "updated_on": "2026-01-02T00:00:00Z",
                     "author": {"uuid": "{alice}", "display_name": "Alice"},
                     "destination": {"branch": {"name": "main"}}}
                ]}"#,
            )
            .create();
        let _open_diffstat = server
            .mock("GET", "/repositories/ws/eve/pullrequests/2/diffstat")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"status": "added", "lines_added": 5, "lines_removed": 1, "new": {"path": "b.py"}}
                ]}"#,
            )
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let mut config = test_config("ws", &["eve"]);
        config.output.modules = Some(vec![crate::config::ModuleRule {
            name: "Python".to_string(),
            patterns: vec!["*.py".to_string()],
        }]);

        let scan = ScanHandle::new();
        assert!(scan.try_start(1));
        let mut cache = Cache::new();
        let completed = run_scan_with_client(
            &client,
            &config,
            &mut cache,
            |_| {
                assert!(matches!(
                    scan.snapshot().run.progress.unwrap().phase,
                    ScanPhase::MergedClosed | ScanPhase::CopyDetection
                ));
                Ok(())
            },
            &scan,
            DashboardReportOptions::default(),
        )
        .unwrap();
        let rows = completed.rows;
        assert!(completed.evidence[0]["files"]["a.py"].is_array());
        assert!(completed.evidence[0].get("source").is_none());
        assert_eq!(
            completed.evidence[0]["files"]["a.py"][0]["copy_sources"][0]["path"],
            "helper.py"
        );
        assert_eq!(
            scan.snapshot().run.progress,
            Some(ScanProgress {
                phase: ScanPhase::Saving,
                completed_repository_passes: 2,
                total_repository_passes: 2,
            })
        );

        let pr_rows: Vec<&Row> = rows
            .iter()
            .filter(|r| {
                matches!(
                    r.identity.row_type,
                    crate::rows::RowType::Pr | crate::rows::RowType::OpenPr
                )
            })
            .collect();
        assert_eq!(pr_rows.len(), 2, "expected one merged row + one open row");
        assert!(
            rows.iter()
                .any(|r| matches!(r.identity.row_type, crate::rows::RowType::Module))
        );
        assert!(
            rows.iter()
                .any(|r| matches!(r.identity.row_type, crate::rows::RowType::File))
        );
        assert!(
            rows.iter()
                .any(|r| matches!(r.identity.row_type, crate::rows::RowType::OpenFile))
        );
        assert!(
            pr_rows
                .iter()
                .any(|r| r.identity.pr_id == Some(1) && r.counts.total.added == 20)
        );
        assert!(
            pr_rows
                .iter()
                .any(|r| r.identity.pr_id == Some(2) && r.counts.total.added == 5)
        );

        scan.finish_ok(pr_rows.len());
        assert!(scan.try_start(1));
        let with_source = run_scan_with_client(
            &client,
            &config,
            &mut cache,
            |_| Ok(()),
            &scan,
            DashboardReportOptions {
                embed_source: true,
                file_churn: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(with_source.evidence[0]["source"].get("a.py").is_some());
        assert!(with_source.evidence.to_string().contains("compute_value(0"));
        assert!(with_source.rows.iter().any(|r| r.churn.is_some()));

        scan.finish_ok(pr_rows.len());
        assert!(scan.try_start(1));
        let without_copies = run_scan_with_client(
            &client,
            &config,
            &mut cache,
            |_| Ok(()),
            &scan,
            DashboardReportOptions {
                no_copy_detect: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(
            without_copies.evidence[0]["files"]["a.py"][0]
                .get("copy_sources")
                .is_none()
        );
        historical.assert();
    }

    #[test]
    fn run_scan_with_client_fails_fast_when_no_users_resolve() {
        let base = test_config("ws", &["eve"]);
        let config = Config {
            scope: crate::config::ScopeConfig {
                users: vec![],
                ..base.scope
            },
            ..base
        };
        let client = BitbucketClient::for_tests("tok", "http://127.0.0.1:1").unwrap();
        let scan = ScanHandle::new();
        assert!(scan.try_start(1));
        let Err(err) = run_scan_with_client(
            &client,
            &config,
            &mut Cache::new(),
            |_| Ok(()),
            &scan,
            DashboardReportOptions::default(),
        ) else {
            panic!("scan without tracked users unexpectedly succeeded");
        };
        assert!(err.to_string().contains("no users could be resolved"));
        assert_eq!(
            scan.snapshot().run.progress.unwrap().phase,
            ScanPhase::Preparing
        );
    }

    #[test]
    fn scan_handle_rejects_a_second_start_while_running() {
        let handle = ScanHandle::new();
        assert!(handle.try_start(3));
        handle.set_phase(ScanPhase::MergedClosed);
        handle.repository_completed();
        assert!(
            !handle.try_start(1),
            "a second concurrent start must be rejected"
        );

        let snapshot = handle.snapshot();
        assert!(snapshot.run.running);
        assert!(snapshot.run.started_at.is_some());
        assert_eq!(
            snapshot.run.progress,
            Some(ScanProgress {
                phase: ScanPhase::MergedClosed,
                completed_repository_passes: 1,
                total_repository_passes: 6,
            })
        );
    }

    #[test]
    fn scan_handle_finish_ok_records_result_and_frees_the_guard() {
        let handle = ScanHandle::new();
        assert!(handle.try_start(2));
        handle.repository_completed();
        handle.finish_ok(3);

        let snapshot = handle.snapshot();
        assert!(!snapshot.run.running);
        assert!(snapshot.run.progress.is_none());
        assert_eq!(snapshot.last.last_result.as_deref(), Some("ok"));
        assert_eq!(snapshot.last.last_pr_count, Some(3));
        assert!(snapshot.last.last_error.is_none());
        assert!(snapshot.last.finished_at.is_some());

        // The guard is free again -- a subsequent scan may start.
        assert!(handle.try_start(0));
        assert_eq!(
            handle.snapshot().run.progress,
            Some(ScanProgress {
                phase: ScanPhase::Preparing,
                completed_repository_passes: 0,
                total_repository_passes: 0,
            })
        );
    }

    #[test]
    fn scan_handle_finish_err_records_the_error_and_frees_the_guard() {
        let handle = ScanHandle::new();
        assert!(handle.try_start(1));
        handle.finish_err(&anyhow::anyhow!("boom"));

        let snapshot = handle.snapshot();
        assert!(!snapshot.run.running);
        assert!(snapshot.run.progress.is_none());
        assert_eq!(snapshot.last.last_result.as_deref(), Some("error"));
        assert_eq!(snapshot.last.last_error.as_deref(), Some("boom"));
        assert!(snapshot.last.last_pr_count.is_none());
        assert!(handle.try_start(1));
    }
}
