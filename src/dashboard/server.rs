//! Phases 3 (`DASHBOARD_DESIGN.md` §10) through 7: an `axum` server over
//! the store phases 1/2 already populate. `GET /` is the open/WIP board,
//! `GET /history` is the merged/closed history (`?state=merged`/
//! `?state=closed`-filterable), `GET /trends` is monthly PR activity and
//! per-user LOC velocity, and `GET /report` is read-only analytics from the
//! last published scan. These routes share one Elm shell and fetch their
//! data after mounting. `GET /api/prs`
//! returns the same joined rows as JSON (any/all states, unlike the
//! Elm-rendered pages' own default filtering),
//! paginated (`?limit=&offset=`, via an `X-Total-Count` response header)
//! and optionally token-gated (`DASHBOARD_API_TOKEN`) now that it also
//! serves as Grafana's JSON API/Infinity datasource feed per §9. The
//! versioned `GET /api/report` snapshot uses the same optional token.
//! `GET /api/version` (phase 6) returns the running binary's own
//! `CARGO_PKG_VERSION` so the Elm dashboard can detect a server restart
//! onto a newer build and prompt a refresh; `PATCH
//! /api/prs/{workspace}/{repo}/{pr_id}` (§6/§7) edits one PR's
//! `status_text`/`status_color`/`remarks` override (from either editable
//! page), trusting an `X-Forwarded-User` header for `updated_by` when a
//! reverse proxy sets one (§8), falling back to `"unknown"` otherwise --
//! no app-side auth code. `POST /api/scan` (phase 5, §5/§6) re-runs the
//! existing blocking scan pipeline
//! (`dashboard::refresh::run_scan_with_client`) on a `spawn_blocking`
//! thread, guarded by `refresh::ScanHandle` so a second click mid-scan is
//! rejected instead of racing the DB with two concurrent writers; `GET
//! /api/scan/status` polls the same handle. `run_background_scan_loop`
//! drives the exact same guarded path (`try_trigger_scan`) on a timer
//! (`--scan-interval-mins`, default 60, `0` disables it) so the board
//! stays warm on its own between manual refreshes.
use anyhow::{Context, Result};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde::Deserialize;
use sqlx::sqlite::SqlitePool;
use std::collections::HashMap;
use std::sync::Arc;

use super::module_summary;
use super::raw_hunk_cache;
use super::refresh::{self, ScanHandle};
use super::rescan;
use super::store::{self, Bucket, OverridePatch};
use super::weights_patch;
use super::xlsx_export::write_loc_trends_xlsx;
use crate::bitbucket::BitbucketClient;
use crate::cli::DashboardReportOptions;
use crate::config::Config;
use crate::emit;
use crate::weighted_loc::EffortWeights;

/// `GET /api/prs`'s default page size and the hard cap on `?limit=`
/// (DASHBOARD_DESIGN.md §9) -- generous enough that a small/medium
/// workspace never needs to think about paging at all, but bounded so a
/// BI tool can't accidentally ask for the whole table in one request
/// against a large deployment.
const DEFAULT_PAGE_LIMIT: i64 = 200;
const MAX_PAGE_LIMIT: i64 = 1000;

/// The DB handle plus which workspace it's scoped to -- every `GET`/
/// `PATCH` route's only dependency.
#[derive(Clone)]
struct DbContext {
    pool: SqlitePool,
    workspace: String,
}

/// What `POST /api/scan` needs to re-run the scan pipeline and report
/// its outcome: the already-built `client` (see `serve`'s doc comment
/// for why it can't be built here), the `config` to scan with, and the
/// `ScanHandle` guarding against a second concurrent scan. `config_path`
/// (Phase 7 Tier 2) is the on-disk file `config` was loaded from --
/// `POST /api/weights/save`'s only use for it, to surgically patch that
/// same file's `effort_weights:` block (`weights_patch`) rather than
/// serializing `config` back out whole, which would clobber every
/// comment/section this app never parsed into `Config` in the first
/// place.
#[derive(Clone)]
struct ScanContext {
    config: Config,
    config_path: String,
    client: BitbucketClient,
    scan: ScanHandle,
    report_options: DashboardReportOptions,
    rescan_slots: Arc<tokio::sync::Semaphore>,
}

fn rescan_slots() -> Arc<tokio::sync::Semaphore> {
    // Each blocking rescore can fetch this many snapshots concurrently.
    Arc::new(tokio::sync::Semaphore::new(
        (crate::fetch::MAX_WORKERS / rescan::SNAPSHOT_FETCH_WORKERS).max(1),
    ))
}

/// Optional bearer token for the PR feed and report snapshot. Other
/// dashboard routes retain the trusted deployment model (§1/§8).
#[derive(Clone)]
struct SecurityConfig {
    api_token: Option<String>,
}

#[derive(Clone)]
struct AppState {
    db: DbContext,
    scan_ctx: ScanContext,
    security: SecurityConfig,
    report_diffs: Arc<super::report_diff::Cache>,
}

/// Opens `database_url` (must already exist/contain data -- `GET`/
/// `PATCH` routes never scan Bitbucket themselves, only `POST
/// /api/scan` does), runs migrations (a no-op if already current), and
/// serves it on `bind` until the process is killed (`Ctrl-C`/signal --
/// there is no graceful-shutdown API yet, matching every other one-shot
/// command this binary has had so far). `config`/`client` are only used
/// by `POST /api/scan` to re-run a scan; `config.scope.workspace` also scopes
/// every other route, exactly as before. `client` must be built by the
/// caller *before* entering the Tokio runtime -- `reqwest::blocking`
/// panics (debug builds) if constructed from a thread that already has
/// a runtime entered, so `serve` cannot build it itself. `api_token`
/// gates `/api/prs` and `/api/report`. Scheduled and manual scans share
/// the same guard; a zero interval disables the scheduler.
pub(crate) async fn serve(
    bind: &str,
    database_url: &str,
    config: Config,
    config_path: &str,
    client: BitbucketClient,
    api_token: Option<String>,
    report_options: DashboardReportOptions,
    scan_interval_mins: u32,
) -> Result<()> {
    let pool = store::connect(database_url).await?;
    store::migrate(&pool).await?;
    let workspace = config.scope.workspace.clone();

    let state = Arc::new(AppState {
        db: DbContext { pool, workspace },
        scan_ctx: ScanContext {
            config,
            config_path: config_path.to_string(),
            client,
            scan: ScanHandle::new(),
            report_options,
            rescan_slots: rescan_slots(),
        },
        security: SecurityConfig { api_token },
        report_diffs: Arc::default(),
    });

    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .with_context(|| format!("binding dashboard server to {bind}"))?;
    if scan_interval_mins > 0 {
        tokio::spawn(run_background_scan_loop(state.clone(), scan_interval_mins));
    }
    let app = build_router(state);
    crate::progress::status(&format!(
        "Dashboard serving on http://{bind}/ (Ctrl-C to stop)"
    ));
    axum::serve(listener, app)
        .await
        .context("running dashboard server")
}

fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(dashboard_html))
        .route("/history", get(history_html))
        .route("/report", get(report_html))
        .route("/report/download", get(download_report))
        .route("/api/version", get(get_version))
        .route("/api/weights", get(get_weights))
        .route("/api/prs", get(dashboard_json))
        .route("/api/report", get(report_json))
        .route("/api/report/file-review", get(report_file_review))
        .route("/api/prs/{workspace}/{repo}/{pr_id}", patch(patch_pr))
        .route("/api/scan", post(post_scan))
        .route("/api/scan/status", get(get_scan_status))
        .route("/api/rescan", post(post_rescan))
        .route("/api/weights/save", post(post_save_weights))
        .route("/trends", get(trends_html))
        .route("/api/trends/monthly", get(get_monthly_trends))
        .route("/api/trends/loc", get(get_loc_trends))
        .route("/api/trends/loc.xlsx", get(get_loc_trends_xlsx))
        .route("/api/trends/loc-velocity", get(get_loc_velocity))
        .route("/api/summary", get(get_summary))
        .route("/api/module-summary", get(get_module_summary))
        .with_state(state)
}

fn state_filter(params: &HashMap<String, String>) -> Option<&str> {
    params.get("state").map(String::as_str)
}

/// `?limit=&offset=` for `GET /api/prs` (§9): missing/unparsable falls
/// back to the default; `limit` is clamped into `1..=MAX_PAGE_LIMIT` and
/// `offset` into `0..` so a malformed value degrades to "something
/// reasonable" rather than a `400` -- this is a read-only BI feed, not
/// worth rejecting requests over.
fn parse_pagination(params: &HashMap<String, String>) -> (i64, i64) {
    let limit = params
        .get("limit")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(DEFAULT_PAGE_LIMIT)
        .clamp(1, MAX_PAGE_LIMIT);
    let offset = params
        .get("offset")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0)
        .max(0);
    (limit, offset)
}

/// §9 phase 6: `401` unless `state.security.api_token` is unset (no auth
/// configured -- the default) or the request's `Authorization: Bearer
/// <token>` header matches it exactly.
fn check_api_token(state: &AppState, headers: &HeaderMap) -> Option<Response> {
    let Some(expected) = &state.security.api_token else {
        return None;
    };
    let provided = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    if provided == Some(expected.as_str()) {
        None
    } else {
        Some((StatusCode::UNAUTHORIZED, "invalid or missing API token").into_response())
    }
}

/// `500` with a message -- every handler's fallback for a store error
/// that isn't a normal "not found"/"bad request" outcome (those get a
/// more specific status from the handler itself).
fn internal_error(context: &str, e: anyhow::Error) -> Response {
    eprintln!("{context}: {e:#}");
    (StatusCode::INTERNAL_SERVER_ERROR, format!("{context}: {e}")).into_response()
}

/// `GET /api/prs` (§9, phase 6): token-gated (see `check_api_token`),
/// paginated via `?limit=&offset=` (see `parse_pagination`) with the
/// unsliced total row count surfaced as an `X-Total-Count` response
/// header so a paging client doesn't need a second request to know when
/// it has reached the end.
async fn dashboard_json(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    if let Some(unauthorized) = check_api_token(&state, &headers) {
        return unauthorized;
    }
    let (limit, offset) = parse_pagination(&params);
    match store::list_prs_page(
        &state.db.pool,
        &state.db.workspace,
        state_filter(&params),
        limit,
        offset,
    )
    .await
    {
        Ok((rows, total)) => {
            let mut response = Json(rows).into_response();
            response.headers_mut().insert(
                HeaderName::from_static("x-total-count"),
                HeaderValue::from_str(&total.to_string())
                    .unwrap_or_else(|_| HeaderValue::from_static("0")),
            );
            response
        }
        Err(e) => internal_error("error listing PRs", e),
    }
}

/// Same data boundary as the PR feed; don't expose the snapshot as a
/// second unauthenticated route when the dashboard token is configured.
async fn report_json(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Some(unauthorized) = check_api_token(&state, &headers) {
        return unauthorized;
    }

    match load_report(&state.db).await {
        Ok(snapshot) => (
            [(axum::http::header::CACHE_CONTROL, "no-store")],
            Json(snapshot),
        )
            .into_response(),
        Err(error) => internal_error("error reading report snapshot", error),
    }
}

async fn load_report(db: &DbContext) -> Result<Option<serde_json::Value>> {
    let Some(payload) = store::report_snapshot(&db.pool, &db.workspace).await? else {
        return Ok(None);
    };
    let mut snapshot: serde_json::Value = serde_json::from_str(&payload)?;
    anyhow::ensure!(
        snapshot.get("version").and_then(serde_json::Value::as_u64) == Some(1),
        "unsupported report snapshot version"
    );
    // The initial Overview/People snapshots lack glossary documentation.
    emit::add_report_documentation(&mut snapshot);
    Ok(Some(snapshot))
}

#[derive(Deserialize)]
struct FileReviewQuery {
    scan: String,
    repo: String,
    pr_id: i64,
}

async fn report_file_review(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<FileReviewQuery>,
) -> Response {
    if let Some(unauthorized) = check_api_token(&state, &headers) {
        return unauthorized;
    }

    let (scan, input) = match store::report_file_input(
        &state.db.pool,
        &state.db.workspace,
        &query.repo,
        query.pr_id,
    )
    .await
    {
        Ok(Some(found)) => found,
        Ok(None) => return StatusCode::NOT_FOUND.into_response(),
        Err(error) => return internal_error("error reading file review inputs", error),
    };
    if scan != query.scan {
        return StatusCode::CONFLICT.into_response();
    }
    let Some(input) = input else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let input = match serde_json::from_str(&input) {
        Ok(input) => input,
        Err(error) => return internal_error("invalid file review inputs", error.into()),
    };

    match state
        .report_diffs
        .files(&state.db.pool, &state.scan_ctx.client, &state.db.workspace, input)
        .await
    {
        Ok(Some(files)) => (
            [(axum::http::header::CACHE_CONTROL, "no-store")],
            Json(files),
        )
            .into_response(),
        Ok(None) => StatusCode::CONFLICT.into_response(),
        Err(error) => internal_error("error loading file review", error),
    }
}

async fn download_report(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    if let Some(unauthorized) = check_api_token(&state, &headers) {
        return unauthorized;
    }
    let snapshot = match load_report(&state.db).await {
        Ok(Some(snapshot)) => snapshot,
        Ok(None) => {
            return (StatusCode::NOT_FOUND, "Run a refresh to generate the report.").into_response();
        }
        Err(error) => return internal_error("error reading report snapshot", error),
    };
    if let Some(expected) = params.get("scan")
        && snapshot["scanned_at"].as_str() != Some(expected.as_str())
    {
        return (
            StatusCode::CONFLICT,
            "A new report has been published. Reload the Report page to download it.",
        )
            .into_response();
    }
    (
        [
            (axum::http::header::CACHE_CONTROL, "no-store"),
            (
                axum::http::header::CONTENT_DISPOSITION,
                "attachment; filename=\"loc-report.html\"",
            ),
        ],
        Html(emit::render_modern_payload(&snapshot)),
    )
        .into_response()
}

async fn report_html(State(state): State<Arc<AppState>>) -> Response {
    Html(render_dashboard_shell(
        &state.db.workspace,
        "report",
        None,
        None,
    ))
    .into_response()
}

/// `GET /` (the open/WIP board, §0's original ask): Phase 6 Slice 6a
/// (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`) moved this from server-rendered
/// HTML (`render_html`) to `DashboardMain.elm`'s own shell
/// (`render_dashboard_shell`) -- the board no longer needs a DB query at
/// all on this route, since `DashboardMain.elm` fetches its own rows from
/// `GET /api/prs?state=open` once mounted (its own module doc comment).
async fn dashboard_html(State(state): State<Arc<AppState>>) -> Response {
    Html(render_dashboard_shell(
        &state.db.workspace,
        "board",
        None,
        None,
    ))
    .into_response()
}

/// `GET /history` (§10 phase 7): merged + closed PRs, each still
/// editable via the same `PATCH` flow as the board. Phase 6 Slice 6b
/// moved this from server-rendered HTML (`render_history_html`) to the
/// same `render_dashboard_shell` as the board, passing the requested
/// `?state=` filter through as `data-state-filter` instead -- like the
/// board, this route no longer needs a DB query at all, since
/// `DashboardMain.elm` fetches its own rows. `?state=merged`/
/// `?state=closed` narrows to one state (`/api/prs`'s exact-match
/// `?state=` semantics, read straight off the request here, no local
/// fetch to apply it to); unfiltered (the default, `data-state-filter`
/// omitted) means "merged or closed", i.e. everything except `open` --
/// `DashboardMain.elm` applies that exclusion client-side after an
/// unfiltered `GET /api/prs` fetch, since there's no single `?state=`
/// value meaning "not open" for it to ask the API for instead.
async fn history_html(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    Html(render_dashboard_shell(
        &state.db.workspace,
        "history",
        state_filter(&params),
        None,
    ))
    .into_response()
}

/// `GET /api/version` (phase 6, `ELM_FRONTEND_IMPLEMENTATION_PLAN.md`
/// Phase 6 task 3): the running binary's own `CARGO_PKG_VERSION`,
/// baked in at compile time. Not token-gated -- same posture as every
/// route except `/api/prs` (see `AppState::api_token`'s doc comment).
/// The Elm dashboard polls this on an interval and compares it against
/// the value it loaded at page-load time; a mismatch (the server was
/// restarted with a new build since the page loaded) means the client's
/// own bundle may be stale, so it shows a "new version available --
/// refresh" banner rather than risk silently misbehaving against an API
/// shape it no longer matches.
async fn get_version() -> Response {
    Json(serde_json::json!({ "version": env!("CARGO_PKG_VERSION") })).into_response()
}

/// `GET /api/weights` (Phase 7 Tier 1, `ELM_FRONTEND_IMPLEMENTATION_PLAN.md`):
/// the exact `EffortWeights` `refresh::run_scan_with_client` just scored
/// (or will next score) this workspace's PRs with (`refresh::resolve_effort_weights`,
/// config-file override merged onto `EffortWeights::default()`) -- the
/// weights panel's report-default baseline for its sliders, the same
/// role `Main.elm`'s inlined `#page-data` flags play for the CLI report's
/// own `WeightsPanel`. Not token-gated -- same posture as every route
/// except `/api/prs` (see `AppState::api_token`'s doc comment); this is
/// read-only config, not PR data.
async fn get_weights(State(state): State<Arc<AppState>>) -> Response {
    Json(refresh::resolve_effort_weights(&state.scan_ctx.config)).into_response()
}

/// `PATCH /api/prs/{workspace}/{repo}/{pr_id}` body (§6): any subset of
/// fields may be sent, `null`/omitted leaves that field unchanged (true
/// partial update) -- deserializes straight into the same shape
/// `OverridePatch` expects for status_text/status_color/remarks.
#[derive(Debug, serde::Deserialize)]
struct PatchRequest {
    #[serde(default)]
    status_text: Option<String>,
    #[serde(default)]
    status_color: Option<String>,
    #[serde(default)]
    remarks: Option<String>,
}

async fn patch_pr(
    State(state): State<Arc<AppState>>,
    Path((workspace, repo, pr_id)): Path<(String, String, i64)>,
    headers: HeaderMap,
    Json(patch): Json<PatchRequest>,
) -> Response {
    if workspace != state.db.workspace {
        return (
            StatusCode::NOT_FOUND,
            format!("unknown workspace: {workspace}"),
        )
            .into_response();
    }

    match store::get_pr(&state.db.pool, &workspace, &repo, pr_id).await {
        Ok(Some(_)) => {}
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                format!("no such PR: {workspace}/{repo}/{pr_id} (has it been scanned yet?)"),
            )
                .into_response();
        }
        Err(e) => return internal_error("error looking up PR", e),
    }

    // §8: trust a reverse proxy's identity header when present, since
    // this app does no auth of its own; "unknown" otherwise.
    let updated_by = headers
        .get("x-forwarded-user")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
        .unwrap_or_else(|| "unknown".to_string());

    let override_patch = OverridePatch {
        status_text: patch.status_text,
        status_color: patch.status_color,
        remarks: patch.remarks,
        updated_by: Some(updated_by),
        updated_at: chrono::Utc::now().to_rfc3339(),
    };
    if let Err(e) =
        store::upsert_override(&state.db.pool, &workspace, &repo, pr_id, &override_patch).await
    {
        return internal_error("error saving override", e);
    }

    match store::get_pr(&state.db.pool, &workspace, &repo, pr_id).await {
        Ok(Some(row)) => Json(row).into_response(),
        Ok(None) => internal_error(
            "PR vanished immediately after its own update",
            anyhow::anyhow!("impossible: just upserted"),
        ),
        Err(e) => internal_error("error re-fetching PR after update", e),
    }
}

/// The shared "start one scan+sync pass" body behind both `POST
/// /api/scan` and `run_background_scan_loop`: guarded by
/// `ScanHandle::try_start`, so a manual click and a scheduled tick can
/// never run concurrently against each other (or against themselves) --
/// whichever gets here first wins the lock, flips `running` to `true`,
/// and spawns the actual scan+sync as a detached task; the other caller
/// just gets `false` back and does nothing, same as a second manual
/// click mid-scan does today. Returns `true` iff this call is the one
/// that started a scan.
fn try_trigger_scan(state: &Arc<AppState>) -> bool {
    if !state.scan_ctx.scan.try_start(state.scan_ctx.config.scope.repos.len()) {
        return false;
    }

    let client = state.scan_ctx.client.clone();
    let config = state.scan_ctx.config.clone();
    let report_options = state.scan_ctx.report_options;
    let repos = config.scope.repos.clone();
    let pool = state.db.pool.clone();
    let workspace = state.db.workspace.clone();
    let scan = state.scan_ctx.scan.clone();

    tokio::spawn(async move {
        let cache_pool = pool.clone();
        let cache_workspace = workspace.clone();
        let progress = scan.clone();
        let scan_result = tokio::task::spawn_blocking(move || {
            let runtime = tokio::runtime::Handle::current();
            let (mut checkpoint, mut cache) =
                runtime.block_on(crate::cache::ScanCheckpoint::load(cache_pool, &cache_workspace))?;
            refresh::run_scan_with_client(
                &client,
                &config,
                &mut cache,
                |cache| runtime.block_on(checkpoint.save(cache)),
                &progress,
                report_options,
            )
        })
        .await;
        let completed = match scan_result {
            Ok(Ok(completed)) => completed,
            Ok(Err(e)) => {
                scan.finish_err(&e);
                return;
            }
            Err(join_err) => {
                scan.finish_err(&anyhow::anyhow!("scan task panicked: {join_err}"));
                return;
            }
        };

        match super::sync::publish_scan(
            &pool,
            &workspace,
            &completed.rows,
            &completed.weights,
            super::sync::ReportScope {
                repos: &repos,
                since: completed.since,
                until: completed.until,
                includes_open: true,
            },
            super::sync::ReportEvidence {
                files: Some(completed.evidence),
                review_inputs: completed.review_inputs,
            },
        )
        .await
        {
            Ok(count) => scan.finish_ok(count),
            Err(e) => scan.finish_err(&e),
        }
    });

    true
}

/// Try immediately, then wait one interval between attempts. Skip a tick
/// if a scan is already running. A manual scan does not change the schedule.
async fn run_background_scan_loop(state: Arc<AppState>, interval_mins: u32) {
    let interval = std::time::Duration::from_secs(u64::from(interval_mins) * 60);
    loop {
        let deadline = tokio::time::Instant::now() + interval;
        state.scan_ctx.scan.set_next_scan(
            (chrono::Utc::now() + chrono::Duration::minutes(i64::from(interval_mins))).timestamp(),
        );
        if !try_trigger_scan(&state) {
            crate::progress::status("background scan: skipped (a previous scan is still running)");
        }
        tokio::time::sleep_until(deadline).await;
    }
}

/// `POST /api/scan` (§5/§6): rejects with `409 Conflict` if a scan is
/// already running (the in-progress guard), otherwise returns `202
/// Accepted` immediately and runs the scan in the background -- the
/// response doesn't wait for the scan to finish; poll `GET
/// /api/scan/status` for that. The blocking scan pipeline itself runs on
/// `spawn_blocking` (§5) so it never ties up an async worker thread;
/// success or failure is written back into `state.scan_ctx.scan` and, on success,
/// into the store via `sync::publish_scan`. Shares its actual scan
/// body with the background scheduler via `try_trigger_scan` -- see that
/// function's doc comment.
async fn post_scan(State(state): State<Arc<AppState>>) -> Response {
    if !try_trigger_scan(&state) {
        return (
            StatusCode::CONFLICT,
            Json(serde_json::json!({"error": "a scan is already in progress"})),
        )
            .into_response();
    }

    (
        StatusCode::ACCEPTED,
        Json(serde_json::json!({"status": "started"})),
    )
        .into_response()
}

/// `GET /api/scan/status` (§6): a point-in-time snapshot of the same
/// `refresh::ScanHandle` state `POST /api/scan` guards/updates.
async fn get_scan_status(State(state): State<Arc<AppState>>) -> Response {
    (
        [(axum::http::header::CACHE_CONTROL, "no-store")],
        Json(state.scan_ctx.scan.snapshot()),
    )
        .into_response()
}

/// `POST /api/rescan` body (Phase 7 Tier 2): identifies the PR to
/// re-score, carrying the reviewer's full, live-edited `EffortWeights`
/// (not a diff against the report default -- `dashboard::rescan` scores
/// from scratch every time, there's nothing to merge).
#[derive(Debug, serde::Deserialize)]
struct RescanRequest {
    repo: String,
    pr_id: i64,
    weights: EffortWeights,
}

/// `POST /api/rescan` (Phase 7 Tier 2, `ELM_FRONTEND_IMPLEMENTATION_PLAN.md`
/// Phase 7 task 3): re-scores one PR under the reviewer's adjusted
/// weights -- reusing `raw_hunk_cache` when this PR's commit hashes
/// haven't moved since the last rescan/scan, else fetching fresh from
/// Bitbucket and populating it (`rescan::rescan_blocking`'s doc comment).
/// On success, persists the new score into `prs.weighted_loc_json`
/// (`store::update_weighted_loc_json`) -- this is a live re-score of the
/// stored row, not a client-side-only preview -- and returns the updated
/// `DashboardPrRow` so the caller can re-render from one response
/// without a second fetch. Not token-gated, same posture as every route
/// except `/api/prs`.
async fn post_rescan(
    State(state): State<Arc<AppState>>,
    Json(body): Json<RescanRequest>,
) -> Response {
    if let Err(e) = body.weights.validate() {
        return (StatusCode::BAD_REQUEST, format!("invalid weights: {e}")).into_response();
    }

    let workspace = state.db.workspace.clone();
    let (identity, pr_state) =
        match store::get_pr(&state.db.pool, &workspace, &body.repo, body.pr_id).await {
            Ok(Some(row)) => (row.identity, row.lifecycle.pr_state),
            Ok(None) => {
                return (
                    StatusCode::NOT_FOUND,
                    format!(
                        "no such PR: {workspace}/{}/{} (has it been scanned yet?)",
                        body.repo, body.pr_id
                    ),
                )
                    .into_response();
            }
            Err(e) => return internal_error("error looking up PR", e),
        };

    let cached = match raw_hunk_cache::get_cached(
        &state.db.pool,
        &workspace,
        &body.repo,
        body.pr_id,
        &identity.source_commit_hash,
        &identity.dest_commit_hash,
    )
    .await
    {
        Ok(cached) => cached,
        Err(e) => return internal_error("error reading raw hunk cache", e),
    };

    let permit = match state.scan_ctx.rescan_slots.clone().acquire_owned().await {
        Ok(permit) => permit,
        Err(e) => return internal_error("error acquiring rescore slot", e.into()),
    };
    let client = state.scan_ctx.client.clone();
    let config = state.scan_ctx.config.clone();
    let repo = body.repo.clone();
    let pr_id = body.pr_id;
    let source_commit_hash = identity.source_commit_hash.clone();
    let dest_commit_hash = identity.dest_commit_hash.clone();
    let weights = body.weights.clone();
    let workspace_for_blocking = workspace.clone();
    let rescan_result = tokio::task::spawn_blocking(move || {
        // The limit still applies if the HTTP caller disconnects.
        let _permit = permit;
        rescan::rescan_blocking(
            &client,
            &config,
            &workspace_for_blocking,
            &repo,
            pr_id as u64,
            &pr_state,
            &source_commit_hash,
            &dest_commit_hash,
            cached,
            weights,
        )
    })
    .await;

    let (summary, fresh_hunk) = match rescan_result {
        Ok(Ok(pair)) => pair,
        Ok(Err(e)) => return internal_error("error rescanning PR", e),
        Err(join_err) => {
            return internal_error("rescan task panicked", anyhow::anyhow!("{join_err}"));
        }
    };

    if let Some(hunk) = &fresh_hunk {
        if let Err(e) = raw_hunk_cache::store(
            &state.db.pool,
            &workspace,
            &body.repo,
            body.pr_id,
            &identity.source_commit_hash,
            &identity.dest_commit_hash,
            hunk,
        )
        .await
        {
            return internal_error("error writing raw hunk cache", e);
        }
    }

    let weighted_loc_info = crate::row_builders::weighted_loc_info_from_summary(summary.as_ref());
    let weighted_loc_json = match serde_json::to_string(&weighted_loc_info) {
        Ok(json) => json,
        Err(e) => return internal_error("error serializing rescan result", anyhow::Error::from(e)),
    };
    if let Err(e) = store::update_weighted_loc_json(
        &state.db.pool,
        &workspace,
        &body.repo,
        body.pr_id,
        Some(&weighted_loc_json),
    )
    .await
    {
        return internal_error("error saving rescan result", e);
    }

    match store::get_pr(&state.db.pool, &workspace, &body.repo, body.pr_id).await {
        Ok(Some(row)) => Json(row).into_response(),
        Ok(None) => internal_error(
            "PR vanished immediately after its own rescan",
            anyhow::anyhow!("impossible: just updated"),
        ),
        Err(e) => internal_error("error re-fetching PR after rescan", e),
    }
}

/// `POST /api/weights/save` body (Phase 7 Tier 2, "save as defaults"):
/// the reviewer's full, adjusted `EffortWeights` to write back into the
/// server's own config file (`ScanContext::config_path`), becoming the
/// report default for every PR scanned/rescanned from now on.
#[derive(Debug, serde::Deserialize)]
struct SaveWeightsRequest {
    weights: EffortWeights,
}

/// `POST /api/weights/save` (Phase 7 Tier 2): surgically patches
/// `ScanContext::config_path`'s `effort_weights:` block
/// (`weights_patch::patch_effort_weights_block`) to the reviewer's
/// submitted weights, then records an audit-trail row
/// (`store::insert_weights_audit`) -- append-only, never updated/deleted,
/// so "who changed the defaults, and when, and to what" is always
/// reconstructable even though the config file itself only ever holds
/// the current value. Trusts `X-Forwarded-User` for `updated_by`, same
/// as `patch_pr`; "unknown" otherwise. Does not touch any already-scanned
/// PR's `weighted_loc_json` -- that only happens via `POST /api/rescan`,
/// deliberately a separate action from "save as defaults".
async fn post_save_weights(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<SaveWeightsRequest>,
) -> Response {
    if let Err(e) = body.weights.validate() {
        return (StatusCode::BAD_REQUEST, format!("invalid weights: {e}")).into_response();
    }

    let config_path = state.scan_ctx.config_path.clone();
    let weights = body.weights.clone();
    let patch_result = tokio::task::spawn_blocking(move || -> Result<()> {
        let existing = std::fs::read_to_string(&config_path)
            .with_context(|| format!("reading config file {config_path}"))?;
        let patched = weights_patch::patch_effort_weights_block(&existing, &weights)?;
        std::fs::write(&config_path, patched)
            .with_context(|| format!("writing config file {config_path}"))?;
        Ok(())
    })
    .await;

    match patch_result {
        Ok(Ok(())) => {}
        Ok(Err(e)) => return internal_error("error saving weights to config file", e),
        Err(join_err) => {
            return internal_error("save-weights task panicked", anyhow::anyhow!("{join_err}"));
        }
    }

    let updated_by = headers
        .get("x-forwarded-user")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
        .unwrap_or_else(|| "unknown".to_string());
    let updated_at = chrono::Utc::now().to_rfc3339();
    let weights_json = match serde_json::to_string(&body.weights) {
        Ok(json) => json,
        Err(e) => {
            return internal_error(
                "error serializing weights for audit trail",
                anyhow::Error::from(e),
            );
        }
    };
    if let Err(e) = store::insert_weights_audit(
        &state.db.pool,
        &state.db.workspace,
        &updated_by,
        &updated_at,
        &weights_json,
    )
    .await
    {
        return internal_error("error recording weights audit entry", e);
    }

    Json(serde_json::json!({
        "status": "saved",
        "updated_by": updated_by,
        "updated_at": updated_at,
    }))
    .into_response()
}

/// `GET /api/trends/monthly` (phase 9, `DASHBOARD_DESIGN.md` §10): plain
/// JSON, not token-gated -- same posture as every route except `/api/prs`
/// (see `AppState::api_token`'s doc comment; this is a BI-feed concern
/// specific to that one route, not a general policy).
async fn get_monthly_trends(State(state): State<Arc<AppState>>) -> Response {
    match store::monthly_trends(&state.db.pool, &state.db.workspace).await {
        Ok(rows) => Json(rows).into_response(),
        Err(e) => internal_error("error computing monthly trends", e),
    }
}

/// `?bucket=week`/`?bucket=month` (§1.2): absent or unrecognized falls
/// back to `Month`, the same "degrade to something reasonable rather
/// than 400" posture as `parse_pagination`.
fn parse_bucket(params: &HashMap<String, String>) -> Bucket {
    params
        .get("bucket")
        .and_then(|s| Bucket::parse(s))
        .unwrap_or(Bucket::Month)
}

/// `GET /api/trends/loc?bucket=week|month` (§1.2 -- per-user LOC
/// velocity, the matrix generalization of §1.2.1's global PR-count
/// trend): plain JSON, not token-gated, same posture as
/// `get_monthly_trends`.
async fn get_loc_trends(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let bucket = parse_bucket(&params);
    match store::loc_trends(&state.db.pool, &state.db.workspace, bucket).await {
        Ok(rows) => Json(rows).into_response(),
        Err(e) => internal_error("error computing loc trends", e),
    }
}

/// `GET /api/trends/loc.xlsx?bucket=week|month` (§1.2's XLSX pivot
/// export, per the user's "Pivot (buckets as columns)" answer -- see
/// `xlsx_export::write_loc_trends_xlsx`): the same `loc_trends` data
/// `get_loc_trends` serves as JSON, shaped into a downloadable workbook
/// instead. Not token-gated, same posture as every other `/api/trends/*`
/// route.
async fn get_loc_trends_xlsx(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let bucket = parse_bucket(&params);
    let rows = match store::loc_trends(&state.db.pool, &state.db.workspace, bucket).await {
        Ok(rows) => rows,
        Err(e) => return internal_error("error computing loc trends", e),
    };
    let bytes = match write_loc_trends_xlsx(&rows) {
        Ok(bytes) => bytes,
        Err(e) => return internal_error("error building loc trends xlsx", e),
    };

    let mut headers = HeaderMap::new();
    headers.insert(
        axum::http::header::CONTENT_TYPE,
        HeaderValue::from_static(
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
    );
    let filename = format!("loc-trends-{}.xlsx", bucket.as_str());
    headers.insert(
        axum::http::header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!("attachment; filename=\"{filename}\""))
            .unwrap_or_else(|_| HeaderValue::from_static("attachment")),
    );
    (headers, bytes).into_response()
}

/// `GET /api/summary` (`DASHBOARD_PARITY_PLAN.md`'s "KPI Strip"/
/// "Delivered (Merged) Summary" gap): plain JSON, not token-gated, same
/// posture as `get_monthly_trends`/`get_loc_trends` -- computed fresh on
/// every request (see `store::delivered_summary_rows`'s own doc
/// comment). Shaped as `RowType::Total` `Row`s so the shared
/// `KpiStrip.elm`/`DeliveredSummaryTable.elm` views -- not a
/// dashboard-only widget -- can mount it directly.
async fn get_summary(State(state): State<Arc<AppState>>) -> Response {
    match store::delivered_summary_rows(&state.db.pool, &state.db.workspace).await {
        Ok(rows) => Json(rows).into_response(),
        Err(e) => internal_error("error computing delivered summary", e),
    }
}

/// `GET /api/trends/loc-velocity?bucket=week|month` (`DASHBOARD_PARITY_PLAN.md`'s
/// "LOC Velocity by User" gap): the same per-`(bucket, user)` pivot as
/// `get_loc_trends`, but shaped as `RowType::LocVelocity` `Row`s (with
/// opened/merged PR counts alongside merged-only lines) so the shared
/// `LocVelocityTable.elm` view can mount it directly -- a separate route
/// from `/api/trends/loc` rather than changing that one's own wire shape
/// (see `store::loc_velocity_rows`'s own doc comment).
async fn get_loc_velocity(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let bucket = parse_bucket(&params);
    match store::loc_velocity_rows(&state.db.pool, &state.db.workspace, bucket).await {
        Ok(rows) => Json(rows).into_response(),
        Err(e) => internal_error("error computing loc velocity", e),
    }
}

/// Use the report snapshot's module rows, so opening History does not
/// re-fetch Bitbucket data. Fall back to live diffstats only for a legacy
/// dashboard database without a published snapshot.
async fn get_module_summary(State(state): State<Arc<AppState>>) -> Response {
    let workspace = state.db.workspace.clone();
    match store::report_modules(&state.db.pool, &workspace).await {
        Ok(Some(json)) => {
            return ([(axum::http::header::CONTENT_TYPE, "application/json")], json)
                .into_response();
        }
        Ok(None) => {}
        Err(e) => return internal_error("error reading saved module summary", e),
    }

    let modules = state.scan_ctx.config.output.modules.clone();
    if modules.as_ref().is_none_or(Vec::is_empty) {
        return Json(Vec::<crate::rows::Row>::new()).into_response();
    }
    let pr_rows = match store::list_prs(&state.db.pool, &workspace, None).await {
        Ok(rows) => rows,
        Err(e) => return internal_error("error listing PRs for module summary", e),
    };

    let prs: Vec<module_summary::PrRef> = pr_rows
        .into_iter()
        .filter_map(|r| {
            let pr_state = match r.lifecycle.pr_state.as_str() {
                "merged" => crate::pr_state::PrState::Merged,
                "closed" => crate::pr_state::PrState::Closed,
                _ => return None,
            };
            Some(module_summary::PrRef {
                repo: r.identity.repo,
                pr_id: r.identity.pr_id as u64,
                state: pr_state,
            })
        })
        .collect();

    let client = state.scan_ctx.client.clone();
    let workspace_for_blocking = workspace.clone();
    let result = tokio::task::spawn_blocking(move || {
        module_summary::fetch_module_summary_rows_blocking(
            &client,
            &workspace_for_blocking,
            modules.as_deref(),
            &prs,
        )
    })
    .await;

    match result {
        Ok(Ok(rows)) => Json(rows).into_response(),
        Ok(Err(e)) => internal_error("error computing module summary", e),
        Err(join_err) => internal_error(
            "module summary task panicked",
            anyhow::anyhow!("{join_err}"),
        ),
    }
}

/// `GET /trends?bucket=week|month` (phase 9 + §1.2, Phase 6 Slice 6c): the
/// same empty `render_dashboard_shell` mount as the board/history pages,
/// carrying the requested bucket through as `data-bucket` -- the monthly
/// opened/merged chart and the LOC-velocity pivot are both now
/// client-rendered by `DashboardMain.elm`, fetched straight from the
/// already-existing `GET /api/trends/monthly`/`GET /api/trends/loc` JSON
/// routes, so (like `dashboard_html`/`history_html`) this route no longer
/// needs a DB query of its own. The monthly chart is always monthly
/// (§1.2.1 is deliberately month-only, see `monthly_trends`'s doc
/// comment); `?bucket=` only affects the LOC velocity pivot.
async fn trends_html(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let bucket = parse_bucket(&params);
    Html(render_dashboard_shell(
        &state.db.workspace,
        "trends",
        None,
        Some(bucket.as_str()),
    ))
    .into_response()
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// All HTML routes render the same Elm mount and differ only in which
/// page/filter/bucket flags the app reads. Report data is not embedded.
/// `env!("CARGO_PKG_VERSION")` is the same value `GET /api/version`
/// serves -- `DashboardMain.elm` compares its own periodic poll of that
/// route against this page-load-time baseline to detect a server restart
/// onto a newer build (see `DashboardMain.elm`'s module doc comment).
fn render_dashboard_shell(
    workspace: &str,
    page: &str,
    state_filter: Option<&str>,
    bucket: Option<&str>,
) -> String {
    let title = match page {
        "history" => "PR History",
        "trends" => "Monthly Trends",
        "report" => "LOC Report",
        _ => "Dashboard",
    };
    let mut out = crate::webtemplates::ModernHeadTemplate::render_static(title);
    out.push_str("<body>\n");
    out.push_str(&format!(
        "<div id=\"dashboard-app-root\" data-workspace=\"{}\" data-version=\"{}\" data-page=\"{}\"",
        html_escape(workspace),
        html_escape(env!("CARGO_PKG_VERSION")),
        html_escape(page),
    ));
    if let Some(filter) = state_filter {
        out.push_str(&format!(" data-state-filter=\"{}\"", html_escape(filter)));
    }
    if let Some(bucket) = bucket {
        out.push_str(&format!(" data-bucket=\"{}\"", html_escape(bucket)));
    }
    out.push_str("></div>\n");
    crate::webtemplates::append_elm_bundle(&mut out, crate::webtemplates::DASHBOARD_APP_JS);
    out.push_str(&crate::webtemplates::DashboardMountScript::render_static());
    out.push_str("</body>\n</html>\n");
    out
}

#[cfg(test)]
mod tests;
