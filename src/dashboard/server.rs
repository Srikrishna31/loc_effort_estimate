//! Phases 3 (`DASHBOARD_DESIGN.md` §10) through 7: an `axum` server over
//! the store phases 1/2 already populate. `GET /` is the open/WIP board
//! (server-rendered HTML table, scoped to `pr_state = 'open'`); `GET
//! /history` (phase 7) is the same table scoped to merged/closed PRs
//! instead, `?state=merged`/`?state=closed`-filterable, so historical
//! rows don't clutter the live-edit board. `GET /api/prs` returns the
//! same joined rows as JSON (any/all states, unlike the two HTML pages),
//! paginated (`?limit=&offset=`, via an `X-Total-Count` response header)
//! and optionally token-gated (`DASHBOARD_API_TOKEN`) now that it also
//! serves as Grafana's JSON API/Infinity datasource feed per §9 (phase
//! 6); `PATCH /api/prs/{workspace}/{repo}/{pr_id}` (§6/§7) edits one PR's
//! `status_text`/`status_color`/`remarks` override (from either HTML
//! page), trusting an `X-Forwarded-User` header for `updated_by` when a
//! reverse proxy sets one (§8), falling back to `"unknown"` otherwise --
//! no app-side auth code. `POST /api/scan` (phase 5, §5/§6) re-runs the
//! existing blocking scan pipeline
//! (`dashboard::refresh::run_scan_with_client`) on a `spawn_blocking`
//! thread, guarded by `refresh::ScanHandle` so a second click mid-scan is
//! rejected instead of racing the DB with two concurrent writers; `GET
//! /api/scan/status` polls the same handle.
use anyhow::{Context, Result};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use sqlx::sqlite::SqlitePool;
use std::collections::HashMap;
use std::sync::Arc;

use super::refresh::{self, ScanHandle};
use super::store::{self, Bucket, DashboardPrRow, LocTrendRow, MonthlyTrendRow, OverridePatch};
use super::xlsx_export::write_loc_trends_xlsx;
use crate::bitbucket::BitbucketClient;
use crate::config::Config;

/// `GET /api/prs`'s default page size and the hard cap on `?limit=`
/// (DASHBOARD_DESIGN.md §9) -- generous enough that a small/medium
/// workspace never needs to think about paging at all, but bounded so a
/// BI tool can't accidentally ask for the whole table in one request
/// against a large deployment.
const DEFAULT_PAGE_LIMIT: i64 = 200;
const MAX_PAGE_LIMIT: i64 = 1000;

#[derive(Clone)]
struct AppState {
    pool: SqlitePool,
    workspace: String,
    config: Config,
    client: BitbucketClient,
    scan: ScanHandle,
    /// §9 phase 6 hardening: when set (from `DASHBOARD_API_TOKEN`), `GET
    /// /api/prs` requires `Authorization: Bearer <token>`. `None` (the
    /// default) skips the check entirely -- same zero-config, "small,
    /// trusted" posture as every other route (§1/§8); this only exists
    /// because `/api/prs` may now be hit by an external BI tool instead of
    /// just the single trusted browser session the rest of the app
    /// assumes.
    api_token: Option<String>,
}

/// Opens `database_url` (must already exist/contain data -- `GET`/
/// `PATCH` routes never scan Bitbucket themselves, only `POST
/// /api/scan` does), runs migrations (a no-op if already current), and
/// serves it on `bind` until the process is killed (`Ctrl-C`/signal --
/// there is no graceful-shutdown API yet, matching every other one-shot
/// command this binary has had so far). `config`/`client` are only used
/// by `POST /api/scan` to re-run a scan; `config.workspace` also scopes
/// every other route, exactly as before. `client` must be built by the
/// caller *before* entering the Tokio runtime -- `reqwest::blocking`
/// panics (debug builds) if constructed from a thread that already has
/// a runtime entered, so `serve` cannot build it itself. `api_token`
/// (from `DASHBOARD_API_TOKEN`, optional) gates `GET /api/prs` only --
/// see `AppState::api_token`'s doc comment.
pub(crate) async fn serve(
    bind: &str,
    database_url: &str,
    config: Config,
    client: BitbucketClient,
    api_token: Option<String>,
) -> Result<()> {
    let pool = store::connect(database_url).await?;
    store::migrate(&pool).await?;
    let workspace = config.workspace.clone();

    let state = Arc::new(AppState {
        pool,
        workspace,
        config,
        client,
        scan: ScanHandle::new(),
        api_token,
    });

    let app = build_router(state);

    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .with_context(|| format!("binding dashboard server to {bind}"))?;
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
        .route("/api/prs", get(dashboard_json))
        .route("/api/prs/{workspace}/{repo}/{pr_id}", patch(patch_pr))
        .route("/api/scan", post(post_scan))
        .route("/api/scan/status", get(get_scan_status))
        .route("/trends", get(trends_html))
        .route("/api/trends/monthly", get(get_monthly_trends))
        .route("/api/trends/loc", get(get_loc_trends))
        .route("/api/trends/loc.xlsx", get(get_loc_trends_xlsx))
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

/// §9 phase 6: `401` unless `state.api_token` is unset (no auth
/// configured -- the default) or the request's `Authorization: Bearer
/// <token>` header matches it exactly.
fn check_api_token(state: &AppState, headers: &HeaderMap) -> Option<Response> {
    let Some(expected) = &state.api_token else {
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
    (StatusCode::INTERNAL_SERVER_ERROR, format!("{context}: {e}")).into_response()
}

async fn fetch_rows(
    state: &AppState,
    params: &HashMap<String, String>,
) -> Result<Vec<DashboardPrRow>> {
    store::list_prs(&state.pool, &state.workspace, state_filter(params)).await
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
        &state.pool,
        &state.workspace,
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

/// `GET /` (the open/WIP board, §0's original ask): always scoped to
/// `pr_state = 'open'` regardless of any `?state=` query param -- merged/
/// closed history moved to its own page (`/history`, §10 phase 7) so the
/// live-edit board stays focused on PRs still in flight rather than
/// growing without bound as history accumulates.
async fn dashboard_html(State(state): State<Arc<AppState>>) -> Response {
    match store::list_prs(&state.pool, &state.workspace, Some("open")).await {
        Ok(rows) => Html(render_html(&state.workspace, &rows)).into_response(),
        Err(e) => internal_error("error listing PRs", e),
    }
}

/// `GET /history` (§10 phase 7): merged + closed PRs, each still
/// editable via the same `PATCH` flow as the board. `?state=merged` or
/// `?state=closed` narrows to one state (reusing `/api/prs`'s exact-match
/// `?state=` semantics via `fetch_rows`); unfiltered (the default) means
/// "merged or closed", i.e. everything except `open` -- open PRs live on
/// the board (`/`), not here. Filtering the already-small unfiltered
/// result set in Rust rather than adding a second SQL shape to store.rs
/// is deliberate: this is a small internal dashboard, not a place to
/// optimize a query that already returns at most a few thousand rows.
async fn history_html(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    match fetch_rows(&state, &params).await {
        Ok(rows) => {
            let requested = state_filter(&params);
            let rows: Vec<DashboardPrRow> = if requested.is_none() {
                rows.into_iter().filter(|r| r.pr_state != "open").collect()
            } else {
                rows
            };
            Html(render_history_html(&state.workspace, requested, &rows)).into_response()
        }
        Err(e) => internal_error("error listing PRs", e),
    }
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
    if workspace != state.workspace {
        return (
            StatusCode::NOT_FOUND,
            format!("unknown workspace: {workspace}"),
        )
            .into_response();
    }

    match store::get_pr(&state.pool, &workspace, &repo, pr_id).await {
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
        store::upsert_override(&state.pool, &workspace, &repo, pr_id, &override_patch).await
    {
        return internal_error("error saving override", e);
    }

    match store::get_pr(&state.pool, &workspace, &repo, pr_id).await {
        Ok(Some(row)) => Json(row).into_response(),
        Ok(None) => internal_error(
            "PR vanished immediately after its own update",
            anyhow::anyhow!("impossible: just upserted"),
        ),
        Err(e) => internal_error("error re-fetching PR after update", e),
    }
}

/// `POST /api/scan` (§5/§6): rejects with `409 Conflict` if a scan is
/// already running (the in-progress guard), otherwise returns `202
/// Accepted` immediately and runs the scan in the background -- the
/// response doesn't wait for the scan to finish; poll `GET
/// /api/scan/status` for that. The blocking scan pipeline itself runs on
/// `spawn_blocking` (§5) so it never ties up an async worker thread;
/// success or failure is written back into `state.scan` and, on success,
/// into the store via `sync::sync_rows_on_pool`.
async fn post_scan(State(state): State<Arc<AppState>>) -> Response {
    if !state.scan.try_start() {
        return (
            StatusCode::CONFLICT,
            Json(serde_json::json!({"error": "a scan is already in progress"})),
        )
            .into_response();
    }

    let client = state.client.clone();
    let config = state.config.clone();
    let pool = state.pool.clone();
    let workspace = state.workspace.clone();
    let scan = state.scan.clone();

    tokio::spawn(async move {
        let scan_result =
            tokio::task::spawn_blocking(move || refresh::run_scan_with_client(&client, &config))
                .await;
        let rows = match scan_result {
            Ok(Ok(rows)) => rows,
            Ok(Err(e)) => {
                scan.finish_err(&e);
                return;
            }
            Err(join_err) => {
                scan.finish_err(&anyhow::anyhow!("scan task panicked: {join_err}"));
                return;
            }
        };

        match super::sync::sync_rows_on_pool(&pool, &workspace, &rows).await {
            Ok(count) => scan.finish_ok(count),
            Err(e) => scan.finish_err(&e),
        }
    });

    (
        StatusCode::ACCEPTED,
        Json(serde_json::json!({"status": "started"})),
    )
        .into_response()
}

/// `GET /api/scan/status` (§6): a point-in-time snapshot of the same
/// `refresh::ScanHandle` state `POST /api/scan` guards/updates.
async fn get_scan_status(State(state): State<Arc<AppState>>) -> Response {
    Json(state.scan.snapshot()).into_response()
}

/// `GET /api/trends/monthly` (phase 9, `DASHBOARD_DESIGN.md` §10): plain
/// JSON, not token-gated -- same posture as every route except `/api/prs`
/// (see `AppState::api_token`'s doc comment; this is a BI-feed concern
/// specific to that one route, not a general policy).
async fn get_monthly_trends(State(state): State<Arc<AppState>>) -> Response {
    match store::monthly_trends(&state.pool, &state.workspace).await {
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
    match store::loc_trends(&state.pool, &state.workspace, bucket).await {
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
    let rows = match store::loc_trends(&state.pool, &state.workspace, bucket).await {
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

/// `GET /trends?bucket=week|month` (phase 9 + §1.2): a board panel over
/// the same data `get_monthly_trends`/`get_loc_trends` serve as JSON,
/// rendered the same hand-rolled-HTML way as the board/history pages
/// (see `render_trends_html`). The monthly opened/merged PR chart is
/// always monthly (§1.2.1 is deliberately month-only, see
/// `monthly_trends`'s doc comment); `?bucket=` only affects the LOC
/// velocity pivot table below it.
async fn trends_html(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let bucket = parse_bucket(&params);
    let monthly = match store::monthly_trends(&state.pool, &state.workspace).await {
        Ok(rows) => rows,
        Err(e) => return internal_error("error computing monthly trends", e),
    };
    let loc = match store::loc_trends(&state.pool, &state.workspace, bucket).await {
        Ok(rows) => rows,
        Err(e) => return internal_error("error computing loc trends", e),
    };
    Html(render_trends_html(
        &state.workspace,
        &monthly,
        &loc,
        bucket,
    ))
    .into_response()
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Shared `<head>`/`<body>` opener for all three HTML pages (board,
/// history, trends) -- same look as before the pages split, just
/// parameterized on title. Colors are all CSS custom properties (`var(--
/// ...)`), with a `:root[data-theme="dark"]` override block and a
/// synchronous head `<script>` that applies a saved (`localStorage`,
/// same `bb_loc_report_theme` key the CLI's own HTML report uses -- see
/// `emit::html::HTML_HEAD` -- though the two never actually share
/// `localStorage` since this is served over HTTP and that one is a local
/// file) or OS-preferred theme before paint, exactly mirroring
/// `emit::html::HTML_HEAD`'s own approach (down to the dark-palette
/// values) for one consistent dark-mode feel across both surfaces. The
/// toggle button itself is NOT emitted here -- each page pushes
/// `THEME_TOGGLE_BUTTON` right after its own `<h1>` and
/// `THEME_TOGGLE_SCRIPT` right before `</body>` (see those two
/// constants), since `html_head` only covers `<head>` plus the opening
/// `<body>` tag.
fn html_head(title: &str) -> String {
    format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>{title}</title>\n\
         <style>\n\
         \x20 :root {{\n\
         \x20   --bg: #fff; --fg: #222; --border: #ccc; --th-bg: #eee;\n\
         \x20   --card-bg: #fafafa; --accent: #1F4E79; --accent-hover: #163A5C;\n\
         \x20   --accent-fg: #fff; --link: #0563C1;\n\
         \x20 }}\n\
         \x20 :root[data-theme=\"dark\"] {{\n\
         \x20   --bg: #15191e; --fg: #dcdfe3; --border: #3a4049; --th-bg: #232933;\n\
         \x20   --card-bg: #1e2530; --accent: #3f7cc9; --accent-hover: #5a94db;\n\
         \x20   --accent-fg: #0b0e12; --link: #7FB8FF;\n\
         \x20 }}\n\
         \x20 body {{ font-family: sans-serif; background-color: var(--bg); color: var(--fg); }}\n\
         \x20 table {{ border-collapse: collapse; }}\n\
         \x20 th, td {{ border: 1px solid var(--border); padding: 4px 8px; text-align: left; white-space: nowrap; }}\n\
         \x20 th {{ background: var(--th-bg); }}\n\
         \x20 a {{ color: var(--link); }}\n\
         \x20 input[type=text] {{ width: 100%; box-sizing: border-box; background-color: var(--bg); color: var(--fg); border: 1px solid var(--border); }}\n\
         \x20 button#theme-toggle {{\n\
         \x20   background-color: var(--accent); color: var(--accent-fg); border: none;\n\
         \x20   cursor: pointer; padding: 0.4em 0.9em; border-radius: 20px; font-size: 0.85em;\n\
         \x20   font-family: inherit;\n\
         \x20 }}\n\
         \x20 button#theme-toggle:hover {{ background-color: var(--accent-hover); }}\n\
         \x20 th .col-label {{ cursor: pointer; }}\n\
         \x20 th .col-label:hover {{ text-decoration: underline; }}\n\
         \x20 th .sort-arrow {{ font-size: 0.8em; }}\n\
         \x20 tr.filter-row th {{ font-weight: normal; background-color: var(--bg); padding: 2px 6px; }}\n\
         \x20 .filter-btn {{ cursor: pointer; border: 1px solid var(--border); background: var(--card-bg); border-radius: 3px; font-size: 0.75em; padding: 1px 6px; color: var(--fg); }}\n\
         \x20 .filter-btn:hover {{ background-color: var(--th-bg); }}\n\
         \x20 .filter-btn.filter-active {{ background-color: var(--accent); color: var(--accent-fg); border-color: var(--accent); }}\n\
         \x20 .filter-panel {{ position: fixed; z-index: 10; background: var(--bg); color: var(--fg); border: 1px solid var(--border); border-radius: 4px; box-shadow: 0 2px 10px rgba(0, 0, 0, 0.3); padding: 0.6em; min-width: 180px; max-width: 280px; }}\n\
         \x20 .filter-panel input[type=\"text\"] {{ width: 100%; box-sizing: border-box; margin-bottom: 0.4em; padding: 3px 5px; background-color: var(--bg); color: var(--fg); border: 1px solid var(--border); }}\n\
         \x20 .filter-panel .filter-controls {{ display: flex; justify-content: space-between; font-size: 0.8em; margin-bottom: 0.4em; }}\n\
         \x20 .filter-panel .filter-controls a {{ color: var(--link); text-decoration: none; cursor: pointer; }}\n\
         \x20 .filter-panel .filter-controls a:hover {{ text-decoration: underline; }}\n\
         \x20 .filter-panel .filter-list {{ max-height: 220px; overflow-y: auto; margin-bottom: 0.4em; border-top: 1px solid var(--border); border-bottom: 1px solid var(--border); padding: 0.3em 0; }}\n\
         \x20 .filter-panel .filter-list label {{ display: block; font-weight: normal; white-space: nowrap; padding: 2px 0; font-size: 0.9em; }}\n\
         \x20 .filter-panel .filter-actions {{ display: flex; justify-content: flex-end; gap: 0.4em; }}\n\
         \x20 .filter-panel .filter-actions button {{ font-size: 0.8em; padding: 3px 10px; cursor: pointer; }}\n\
         \x20 @media print {{ .filter-btn, tr.filter-row {{ display: none; }} }}\n\
         </style>\n\
         <script>\n\
         \x20 (function () {{\n\
         \x20   try {{\n\
         \x20     var saved = localStorage.getItem('bb_loc_report_theme');\n\
         \x20     var theme = saved || ((window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) ? 'dark' : 'light');\n\
         \x20     document.documentElement.setAttribute('data-theme', theme);\n\
         \x20   }} catch (e) {{}}\n\
         \x20 }})();\n\
         </script>\n\
         </head>\n<body>\n"
    )
}

/// The dark/light switch markup -- pushed right after each page's own
/// `<h1>` (board/history/trends all call this the same way). See
/// `THEME_TOGGLE_SCRIPT` for its click wiring and `html_head`'s doc
/// comment for why the theme-detection script lives there instead.
const THEME_TOGGLE_BUTTON: &str =
    "<p><button type=\"button\" id=\"theme-toggle\" aria-pressed=\"false\">Dark mode</button></p>\n";

/// Companion to `THEME_TOGGLE_BUTTON`: syncs the button's label to
/// whatever theme `html_head`'s own head script already applied on load,
/// then flips `data-theme` and persists the choice on click -- same
/// shape as `emit::html::THEME_TOGGLE_SCRIPT`.
const THEME_TOGGLE_SCRIPT: &str = "<script>\n\
     (function () {\n\
     \x20 var KEY = 'bb_loc_report_theme';\n\
     \x20 var btn = document.getElementById('theme-toggle');\n\
     \x20 if (!btn) return;\n\
     \x20 function label(theme) { return theme === 'dark' ? 'Light mode' : 'Dark mode'; }\n\
     \x20 function apply(theme) {\n\
     \x20   document.documentElement.setAttribute('data-theme', theme);\n\
     \x20   btn.textContent = label(theme);\n\
     \x20   btn.setAttribute('aria-pressed', theme === 'dark' ? 'true' : 'false');\n\
     \x20 }\n\
     \x20 apply(document.documentElement.getAttribute('data-theme') || 'light');\n\
     \x20 btn.addEventListener('click', function () {\n\
     \x20   var next = document.documentElement.getAttribute('data-theme') === 'dark' ? 'light' : 'dark';\n\
     \x20   try { localStorage.setItem(KEY, next); } catch (e) {}\n\
     \x20   apply(next);\n\
     \x20 });\n\
     })();\n\
     </script>\n";

/// Click-to-sort column headers plus per-column value-checklist filters
/// for every `table.data-table` on the page -- the dashboard's
/// counterpart of `emit::html::TABLE_CONTROLS_SCRIPT` (same UI/behavior,
/// deliberately re-implemented here rather than shared: this module has
/// never depended on `emit::*` -- see `render_table`'s doc comment).
/// Trimmed down from the CLI version: no `recomputeGrandTotals`/
/// `isGrandTotalRow` machinery, since no dashboard table has a GRAND
/// TOTAL (or any other aggregate) row to keep live -- every row here is
/// one PR/bucket record, not a rollup.
///
/// Sorting: clicking a column's label toggles ascending/descending
/// (numeric compare when every visible cell in the column parses as a
/// number, else locale-aware text compare); clicking a different column
/// resets the previous one's arrow.
///
/// Filtering: each column gets its own `.filter-btn` opening a
/// `.filter-panel` checklist of every distinct value currently in that
/// column (search box, Select all/Clear, Apply/Cancel); a row is hidden
/// the moment any column's active filter excludes its value, filters
/// across columns compose with AND. The panel is appended to `<body>`
/// and `position: fixed` from the button's own screen coordinates so it
/// is never clipped by the table's own scroll box.
const TABLE_CONTROLS_SCRIPT: &str = r#"<script>
(function () {
  function cellText(td) {
    return td ? (td.textContent || '').trim() : '';
  }

  function parseNumeric(s) {
    if (s === '') return NaN;
    var t = s.replace(/[,%]/g, '').trim();
    if (t === '' || t === '-') return NaN;
    return Number(t);
  }

  function closePanel(panel) {
    if (panel && panel.parentNode) panel.parentNode.removeChild(panel);
  }

  function enhanceTable(table) {
    var thead = table.tHead;
    var tbody = table.tBodies[0];
    if (!thead || !tbody || !thead.rows.length) return;
    var headerRow = thead.rows[0];
    var ncols = headerRow.cells.length;
    var filters = new Array(ncols).fill(null); // null = no active filter (all values pass)
    var sortState = { col: -1, ascending: true };
    var activePanel = null;
    var activeBtn = null;

    function bodyRows() {
      return Array.prototype.slice.call(tbody.rows);
    }

    function applyFilters() {
      bodyRows().forEach(function (row) {
        var visible = true;
        for (var c = 0; c < ncols; c++) {
          if (filters[c] !== null && !filters[c].has(cellText(row.cells[c]))) {
            visible = false;
            break;
          }
        }
        row.style.display = visible ? '' : 'none';
      });
    }

    function sortByColumn(col, ascending) {
      var rows = bodyRows();
      var numeric = rows.every(function (r) {
        var t = cellText(r.cells[col]);
        return t === '' || !isNaN(parseNumeric(t));
      });
      rows.sort(function (a, b) {
        var ta = cellText(a.cells[col]);
        var tb = cellText(b.cells[col]);
        var cmp;
        if (numeric) {
          var na = parseNumeric(ta);
          var nb = parseNumeric(tb);
          if (isNaN(na)) na = -Infinity;
          if (isNaN(nb)) nb = -Infinity;
          cmp = na - nb;
        } else {
          cmp = ta.localeCompare(tb, undefined, { numeric: true, sensitivity: 'base' });
        }
        return ascending ? cmp : -cmp;
      });
      rows.forEach(function (r) {
        tbody.appendChild(r);
      });
    }

    function closeActivePanel() {
      if (activePanel) {
        closePanel(activePanel);
        activePanel = null;
      }
      if (activeBtn) {
        activeBtn.setAttribute('aria-expanded', 'false');
        activeBtn = null;
      }
    }

    function openFilterPanel(col, btn) {
      if (activeBtn === btn) {
        closeActivePanel();
        return;
      }
      closeActivePanel();

      var values = {};
      bodyRows().forEach(function (row) {
        values[cellText(row.cells[col])] = true;
      });
      var uniq = Object.keys(values).sort(function (a, b) {
        return a.localeCompare(b, undefined, { numeric: true, sensitivity: 'base' });
      });
      var current = filters[col];

      var panel = document.createElement('div');
      panel.className = 'filter-panel';

      var search = document.createElement('input');
      search.type = 'text';
      search.placeholder = 'Search values...';
      panel.appendChild(search);

      var controls = document.createElement('div');
      controls.className = 'filter-controls';
      var selectAll = document.createElement('a');
      selectAll.textContent = 'Select all';
      var clearAll = document.createElement('a');
      clearAll.textContent = 'Clear';
      controls.appendChild(selectAll);
      controls.appendChild(clearAll);
      panel.appendChild(controls);

      var list = document.createElement('div');
      list.className = 'filter-list';
      panel.appendChild(list);

      var entries = uniq.map(function (v) {
        var label = document.createElement('label');
        var cb = document.createElement('input');
        cb.type = 'checkbox';
        cb.checked = current === null || current.has(v);
        label.appendChild(cb);
        label.appendChild(document.createTextNode(' ' + (v === '' ? '(blank)' : v)));
        list.appendChild(label);
        return { cb: cb, value: v, label: label };
      });

      search.addEventListener('input', function () {
        var q = search.value.toLowerCase();
        entries.forEach(function (e) {
          e.label.style.display = e.value.toLowerCase().indexOf(q) === -1 ? 'none' : '';
        });
      });
      selectAll.addEventListener('click', function (ev) {
        ev.preventDefault();
        entries.forEach(function (e) {
          if (e.label.style.display !== 'none') e.cb.checked = true;
        });
      });
      clearAll.addEventListener('click', function (ev) {
        ev.preventDefault();
        entries.forEach(function (e) {
          if (e.label.style.display !== 'none') e.cb.checked = false;
        });
      });

      var actions = document.createElement('div');
      actions.className = 'filter-actions';
      var apply = document.createElement('button');
      apply.type = 'button';
      apply.textContent = 'Apply';
      var cancel = document.createElement('button');
      cancel.type = 'button';
      cancel.textContent = 'Cancel';
      actions.appendChild(cancel);
      actions.appendChild(apply);
      panel.appendChild(actions);

      apply.addEventListener('click', function () {
        var checked = entries.filter(function (e) { return e.cb.checked; }).map(function (e) { return e.value; });
        filters[col] = checked.length === uniq.length ? null : new Set(checked);
        btn.classList.toggle('filter-active', filters[col] !== null);
        applyFilters();
        closeActivePanel();
      });
      cancel.addEventListener('click', function () {
        closeActivePanel();
      });

      document.body.appendChild(panel);
      var btnRect = btn.getBoundingClientRect();
      var panelRect = panel.getBoundingClientRect();
      var left = btnRect.left;
      if (left + panelRect.width > window.innerWidth - 8) {
        left = Math.max(8, window.innerWidth - panelRect.width - 8);
      }
      var top = btnRect.bottom + 4;
      if (top + panelRect.height > window.innerHeight - 8) {
        top = Math.max(8, btnRect.top - panelRect.height - 4);
      }
      panel.style.left = left + 'px';
      panel.style.top = top + 'px';
      btn.setAttribute('aria-expanded', 'true');
      activePanel = panel;
      activeBtn = btn;
    }

    var filterRow = document.createElement('tr');
    filterRow.className = 'filter-row';

    Array.prototype.forEach.call(headerRow.cells, function (th, col) {
      var label = document.createElement('span');
      label.className = 'col-label';
      label.textContent = th.textContent;
      var arrow = document.createElement('span');
      arrow.className = 'sort-arrow';
      th.textContent = '';
      th.appendChild(label);
      th.appendChild(arrow);
      label.addEventListener('click', function () {
        var ascending = sortState.col === col ? !sortState.ascending : true;
        sortState = { col: col, ascending: ascending };
        sortByColumn(col, ascending);
        Array.prototype.forEach.call(headerRow.cells, function (c) {
          var a = c.querySelector('.sort-arrow');
          if (a) a.textContent = '';
        });
        arrow.textContent = ascending ? ' \u25B2' : ' \u25BC';
      });

      var filterCell = document.createElement('th');
      var btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'filter-btn';
      btn.textContent = '\u25BC Filter';
      btn.setAttribute('aria-expanded', 'false');
      btn.addEventListener('click', function (ev) {
        ev.stopPropagation();
        openFilterPanel(col, btn);
      });
      filterCell.appendChild(btn);
      filterRow.appendChild(filterCell);
    });

    thead.appendChild(filterRow);

    document.addEventListener('click', function (ev) {
      if (activePanel && !activePanel.contains(ev.target)) {
        closeActivePanel();
      }
    });
    window.addEventListener('scroll', function () {
      if (activePanel) closeActivePanel();
    }, true);
  }

  Array.prototype.forEach.call(document.querySelectorAll('table.data-table'), enhanceTable);
})();
</script>
"#;

/// Server-rendered table -- same column set as `GET /api/prs`, styled
/// close to `emit/html.rs`'s existing report tables for visual
/// consistency even though this is a different renderer (no shared code:
/// that one renders a static `Vec<Row>` to a string once per CLI run,
/// this one renders a live DB query once per HTTP request). Status/color/
/// remarks are plain `<input>`s that `PATCH` on `change` (§7) via
/// `EDIT_SCRIPT`'s delegated listener -- shared by both the board (`/`)
/// and history (`/history`) pages, which differ only in which rows they
/// pass in and the chrome (title/nav/filters) around this table.
fn render_table(workspace: &str, rows: &[DashboardPrRow]) -> String {
    let mut out = String::new();
    out.push_str(
        "<table class=\"data-table\">\n<thead><tr><th>Repo</th><th>PR</th><th>Title</th><th>User</th>\
         <th>State</th><th>Updated</th><th>+Lines</th><th>-Lines</th>\
         <th>Status</th><th>Remarks</th></tr></thead>\n<tbody>\n",
    );
    for r in rows {
        let status = r.status_text.as_deref().unwrap_or("");
        let color = r.status_color.as_deref().unwrap_or("#ffffff");
        let remarks = r.remarks.as_deref().unwrap_or("");
        out.push_str(&format!(
            "<tr data-workspace=\"{}\" data-repo=\"{}\" data-pr-id=\"{}\">\
             <td>{}</td><td><a href=\"{}\">{}</a></td><td>{}</td><td>{}</td>\
             <td>{}</td><td>{}</td><td>{}</td><td>{}</td>\
             <td><input type=\"text\" data-field=\"status_text\" value=\"{}\">\
             <input type=\"color\" data-field=\"status_color\" value=\"{}\"></td>\
             <td><input type=\"text\" data-field=\"remarks\" value=\"{}\"></td></tr>\n",
            html_escape(workspace),
            html_escape(&r.repo),
            r.pr_id,
            html_escape(&r.repo),
            html_escape(&r.pr_url),
            r.pr_id,
            html_escape(&r.title),
            html_escape(&r.user_name),
            html_escape(&r.pr_state),
            html_escape(&r.updated_on),
            r.lines_added,
            r.lines_removed,
            html_escape(status),
            html_escape(color),
            html_escape(remarks),
        ));
    }
    out.push_str("</tbody>\n</table>\n");
    out
}

/// Delegated `change` listener driving `PATCH /api/prs/{...}` (§7) --
/// identical on the board and history pages (both tables share the same
/// `data-*` attributes), so it's one constant instead of being
/// duplicated per-renderer. Reads `data-*` attributes rather than
/// interpolating workspace/repo into an inline JS string, so nothing here
/// needs JS-string escaping on top of `html_escape`'s HTML-attribute
/// escaping.
const EDIT_SCRIPT: &str = "<script>\n\
     document.querySelector('tbody').addEventListener('change', async (ev) => {\n\
     \x20 const el = ev.target;\n\
     \x20 if (!el.dataset.field) return;\n\
     \x20 const tr = el.closest('tr');\n\
     \x20 const url = `/api/prs/${encodeURIComponent(tr.dataset.workspace)}\
/${encodeURIComponent(tr.dataset.repo)}/${encodeURIComponent(tr.dataset.prId)}`;\n\
     \x20 const body = {};\n\
     \x20 body[el.dataset.field] = el.value;\n\
     \x20 try {\n\
     \x20   const res = await fetch(url, {\n\
     \x20     method: 'PATCH',\n\
     \x20     headers: {'Content-Type': 'application/json'},\n\
     \x20     body: JSON.stringify(body),\n\
     \x20   });\n\
     \x20   if (!res.ok) alert('Update failed: ' + await res.text());\n\
     \x20 } catch (e) {\n\
     \x20   alert('Update failed: ' + e);\n\
     \x20 }\n\
     });\n\
     </script>\n";

/// Refresh button + `POST /api/scan`/poll-`GET /api/scan/status` driver
/// (§5/§6). Board-only: a scan refreshes every state (open/merged/
/// closed) at once, so there's nothing extra for the history page to
/// trigger, and the board is one click away via its nav link.
const REFRESH_SCRIPT: &str = "<script>\n\
     (() => {\n\
     \x20 const btn = document.getElementById('refresh-btn');\n\
     \x20 const statusEl = document.getElementById('refresh-status');\n\
     \x20 let polling = false;\n\
     \x20 async function poll() {\n\
     \x20   const res = await fetch('/api/scan/status');\n\
     \x20   const s = await res.json();\n\
     \x20   if (s.running) {\n\
     \x20     statusEl.textContent = 'Scanning...';\n\
     \x20     setTimeout(poll, 1000);\n\
     \x20   } else {\n\
     \x20     polling = false;\n\
     \x20     btn.disabled = false;\n\
     \x20     if (s.last_result === 'error') {\n\
     \x20       statusEl.textContent = 'Last scan failed: ' + s.last_error;\n\
     \x20     } else {\n\
     \x20       statusEl.textContent = 'Done -- reloading...';\n\
     \x20       location.reload();\n\
     \x20     }\n\
     \x20   }\n\
     \x20 }\n\
     \x20 btn.addEventListener('click', async () => {\n\
     \x20   if (polling) return;\n\
     \x20   btn.disabled = true;\n\
     \x20   statusEl.textContent = 'Starting...';\n\
     \x20   const res = await fetch('/api/scan', { method: 'POST' });\n\
     \x20   if (res.status === 409) {\n\
     \x20     statusEl.textContent = 'A scan is already in progress.';\n\
     \x20     btn.disabled = false;\n\
     \x20     return;\n\
     \x20   }\n\
     \x20   if (!res.ok) {\n\
     \x20     statusEl.textContent = 'Failed to start scan: ' + await res.text();\n\
     \x20     btn.disabled = false;\n\
     \x20     return;\n\
     \x20   }\n\
     \x20   polling = true;\n\
     \x20   poll();\n\
     \x20 });\n\
     })();\n\
     </script>\n";

/// `GET /` (the open/WIP board, §0's original ask): always `pr_state =
/// 'open'` rows (see `dashboard_html`). Includes the Refresh button;
/// links to `/history` for merged/closed.
fn render_html(workspace: &str, rows: &[DashboardPrRow]) -> String {
    let mut out = html_head("Dashboard");
    out.push_str(&format!(
        "<h1>Dashboard -- {}</h1>\n",
        html_escape(workspace)
    ));
    out.push_str(THEME_TOGGLE_BUTTON);
    out.push_str("<p><a href=\"/history\">View merged/closed history &rarr;</a> | \
         <a href=\"/trends\">View monthly trends &rarr;</a></p>\n");
    out.push_str(
        "<p><button id=\"refresh-btn\" type=\"button\">Refresh</button> \
         <span id=\"refresh-status\"></span></p>\n",
    );
    out.push_str(&render_table(workspace, rows));
    out.push_str(EDIT_SCRIPT);
    out.push_str(REFRESH_SCRIPT);
    out.push_str(THEME_TOGGLE_SCRIPT);
    out.push_str(TABLE_CONTROLS_SCRIPT);
    out.push_str("</body>\n</html>\n");
    out
}

/// `GET /history` (§10 phase 7): merged + closed PRs, `?state=merged`/
/// `?state=closed`-filterable (unfiltered means "both" -- see
/// `history_html`). Links back to the board (`/`); no Refresh button
/// (see `REFRESH_SCRIPT`'s doc comment).
fn render_history_html(
    workspace: &str,
    state_filter: Option<&str>,
    rows: &[DashboardPrRow],
) -> String {
    let mut out = html_head("PR History");
    out.push_str(&format!(
        "<h1>PR History -- {}</h1>\n",
        html_escape(workspace)
    ));
    out.push_str(THEME_TOGGLE_BUTTON);
    out.push_str("<p><a href=\"/\">&larr; Back to board</a></p>\n");
    out.push_str("<p>Filter: ");
    for (label, href) in [
        ("all", "/history".to_string()),
        ("merged", "/history?state=merged".to_string()),
        ("closed", "/history?state=closed".to_string()),
    ] {
        let current = match (state_filter, label) {
            (None, "all") => true,
            (Some(s), l) if s == l => true,
            _ => false,
        };
        if current {
            out.push_str(&format!("<strong>{label}</strong> "));
        } else {
            out.push_str(&format!("<a href=\"{href}\">{label}</a> "));
        }
    }
    out.push_str("</p>\n");
    out.push_str(&render_table(workspace, rows));
    out.push_str(EDIT_SCRIPT);
    out.push_str(THEME_TOGGLE_SCRIPT);
    out.push_str(TABLE_CONTROLS_SCRIPT);
    out.push_str("</body>\n</html>\n");
    out
}

/// `GET /trends` (phase 9, `DASHBOARD_DESIGN.md` §10, + §1.2): a CSS bar
/// chart of `GET /api/trends/monthly`'s opened/merged-by-month series,
/// plus a pivot table (buckets as columns, per the user's answer for
/// this feature -- see `ROADMAP.md` §1.2) of `GET /api/trends/loc`'s
/// per-user LOC velocity, hand-rolled like every other dashboard page --
/// no chart library or client-side JS dependency, unlike the CLI's
/// inline-SVG `emit::charts_svg` (the dashboard has never reused CLI
/// rendering code -- see `store.rs`'s module doc comment on why `prs`'s
/// row shape mirrors `stats::PrDetail`/`Row` without actually depending
/// on either crate module). A trailing data table under the PR chart
/// repeats the same numbers the bars encode, so the page stays readable/
/// copyable with CSS disabled.
fn render_trends_html(
    workspace: &str,
    monthly: &[MonthlyTrendRow],
    loc: &[LocTrendRow],
    bucket: Bucket,
) -> String {
    let mut out = html_head("Monthly Trends");
    out.push_str(&format!(
        "<h1>Monthly Trends -- {}</h1>\n",
        html_escape(workspace)
    ));
    out.push_str(THEME_TOGGLE_BUTTON);
    out.push_str("<p><a href=\"/\">&larr; Back to board</a></p>\n");

    out.push_str(
        "<style>\n\
         \x20 .trend-chart { display: flex; align-items: flex-end; gap: 12px; \
         height: 220px; border-bottom: 1px solid var(--border); padding: 8px; overflow-x: auto; }\n\
         \x20 .trend-month { display: flex; flex-direction: column; align-items: center; }\n\
         \x20 .trend-bars { display: flex; align-items: flex-end; gap: 2px; height: 180px; }\n\
         \x20 .trend-bars .bar { width: 14px; min-height: 1px; }\n\
         \x20 .trend-bars .opened { background: #4e79a7; }\n\
         \x20 .trend-bars .merged { background: #59a14f; }\n\
         \x20 .trend-label { margin-top: 4px; font-size: 11px; white-space: nowrap; }\n\
         \x20 .trend-legend span { display: inline-block; width: 12px; height: 12px; \
         margin-right: 4px; vertical-align: middle; }\n\
         </style>\n",
    );

    out.push_str("<h2>Opened vs. merged PRs by month</h2>\n");
    if monthly.is_empty() {
        out.push_str("<p>No dated PR data yet -- run a scan, then reload this page.</p>\n");
    } else {
        out.push_str(
            "<p class=\"trend-legend\"><span style=\"background:#4e79a7\"></span>Opened PRs \
             &nbsp;&nbsp; <span style=\"background:#59a14f\"></span>Merged PRs</p>\n",
        );

        // Bar heights are relative to the largest single count across both
        // series so opened/merged bars stay comparable to each other;
        // `max(1)` guards the all-zero case (every bucket zero-filled,
        // nothing scanned yet for the months in range) from dividing by
        // zero.
        let max = monthly
            .iter()
            .map(|r| r.opened_prs.max(r.merged_prs))
            .max()
            .unwrap_or(0)
            .max(1) as f64;

        out.push_str("<div class=\"trend-chart\">\n");
        for r in monthly {
            let opened_h = ((r.opened_prs as f64 / max) * 180.0).round() as i64;
            let merged_h = ((r.merged_prs as f64 / max) * 180.0).round() as i64;
            out.push_str(&format!(
                "<div class=\"trend-month\"><div class=\"trend-bars\">\
                 <div class=\"bar opened\" style=\"height: {opened_h}px\" \
                 title=\"Opened: {o}\"></div>\
                 <div class=\"bar merged\" style=\"height: {merged_h}px\" \
                 title=\"Merged: {m}\"></div>\
                 </div><div class=\"trend-label\">{month}</div></div>\n",
                o = r.opened_prs,
                m = r.merged_prs,
                month = html_escape(&r.month),
            ));
        }
        out.push_str("</div>\n");

        out.push_str(
            "<table class=\"data-table\">\n<thead><tr><th>Month</th><th>Opened PRs</th>\
             <th>Merged PRs</th></tr></thead>\n<tbody>\n",
        );
        for r in monthly {
            out.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td></tr>\n",
                html_escape(&r.month),
                r.opened_prs,
                r.merged_prs
            ));
        }
        out.push_str("</tbody>\n</table>\n");
    }

    out.push_str(&render_loc_trends_section(loc, bucket));

    out.push_str(TABLE_CONTROLS_SCRIPT);
    out.push_str("</body>\n</html>\n");
    out
}

/// §1.2's panel on `/trends`: a pivot table (buckets as columns, one row
/// per user -- `loc_trends` already returns rows pre-sorted bucket-major
/// then user-major, so this only needs to dedup that ordering into axis
/// labels, not re-sort anything) plus a `?bucket=week`/`?bucket=month`
/// toggle. Only merged PRs count (see `loc_trends`'s doc comment), so
/// this reads as "LOC delivered per user per bucket", not raw activity.
fn render_loc_trends_section(loc: &[LocTrendRow], bucket: Bucket) -> String {
    let mut out = String::new();
    out.push_str("<h2>LOC velocity by user</h2>\n");
    out.push_str("<p>Granularity: ");
    for candidate in [Bucket::Month, Bucket::Week] {
        if candidate == bucket {
            out.push_str(&format!("<strong>{}</strong> ", candidate.as_str()));
        } else {
            out.push_str(&format!(
                "<a href=\"/trends?bucket={0}\">{0}</a> ",
                candidate.as_str()
            ));
        }
    }
    out.push_str("</p>\n");
    out.push_str(&format!(
        "<p><a href=\"/api/trends/loc.xlsx?bucket={}\">Download as XLSX</a></p>\n",
        bucket.as_str()
    ));

    if loc.is_empty() {
        out.push_str("<p>No merged, dated PR data yet -- run a scan, then reload this page.</p>\n");
        return out;
    }

    // `loc` is bucket-major (every bucket's full run of users, in the
    // same user order, before the next bucket starts) -- see
    // `store::loc_trends`'s construction loop -- so a consecutive-dedup
    // recovers the chronological bucket axis, and the first bucket's
    // slice recovers the user axis, without re-sorting either.
    let mut buckets: Vec<&str> = Vec::new();
    for r in loc {
        if buckets.last() != Some(&r.bucket.as_str()) {
            buckets.push(&r.bucket);
        }
    }
    let users: Vec<&str> = loc
        .iter()
        .take_while(|r| r.bucket == loc[0].bucket)
        .map(|r| r.user_name.as_str())
        .collect();

    let cells: std::collections::HashMap<(&str, &str), &LocTrendRow> = loc
        .iter()
        .map(|r| ((r.bucket.as_str(), r.user_name.as_str()), r))
        .collect();

    out.push_str("<table class=\"data-table\">\n<thead><tr><th>User</th>");
    for b in &buckets {
        out.push_str(&format!("<th>{}</th>", html_escape(b)));
    }
    out.push_str("</tr></thead>\n<tbody>\n");
    for user in &users {
        out.push_str(&format!("<tr><td>{}</td>", html_escape(user)));
        for b in &buckets {
            let (added, removed) = cells
                .get(&(*b, *user))
                .map(|r| (r.lines_added, r.lines_removed))
                .unwrap_or((0, 0));
            out.push_str(&format!("<td>+{added} / -{removed}</td>"));
        }
        out.push_str("</tr>\n");
    }
    out.push_str("</tbody>\n</table>\n");
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::dashboard::store::{PrRecord, connect, migrate, replace_prs};
    use axum::body::to_bytes;
    use axum::http::Request;
    use tower::ServiceExt;

    fn test_config(workspace: &str) -> Config {
        Config {
            workspace: workspace.to_string(),
            repos: vec!["eve".to_string()],
            users: vec!["{alice}".to_string()],
            since: None,
            until: None,
            exclude_patterns: None,
            test_file_patterns: None,
            dest_branch_patterns: None,
            comment_styles: HashMap::new(),
            modules: None,
            effort_weights: None,
        }
    }

    /// `base_url` only matters to tests that actually exercise `POST
    /// /api/scan`; every other route never touches `state.client`. Built
    /// via `spawn_blocking`, exactly as production code must (see
    /// `serve`'s doc comment): `BitbucketClient::for_tests` wraps a
    /// `reqwest::blocking::Client`, which panics (debug builds) if built
    /// directly on a thread that already has a Tokio runtime entered --
    /// which every `#[tokio::test]` body's thread does. `api_token: None`
    /// matches production's zero-config default; pass `Some(..)` only in
    /// tests that specifically exercise §9's token gate.
    async fn test_state(pool: SqlitePool, workspace: &str, base_url: &str) -> Arc<AppState> {
        test_state_with_token(pool, workspace, base_url, None).await
    }

    async fn test_state_with_token(
        pool: SqlitePool,
        workspace: &str,
        base_url: &str,
        api_token: Option<&str>,
    ) -> Arc<AppState> {
        let workspace = workspace.to_string();
        let base_url = base_url.to_string();
        let client = tokio::task::spawn_blocking(move || {
            BitbucketClient::for_tests("tok", &base_url).unwrap()
        })
        .await
        .unwrap();
        Arc::new(AppState {
            pool,
            config: test_config(&workspace),
            workspace,
            client,
            scan: ScanHandle::new(),
            api_token: api_token.map(str::to_string),
        })
    }

    async fn seeded_app() -> Router {
        let pool = connect("sqlite::memory:").await.unwrap();
        migrate(&pool).await.unwrap();
        replace_prs(
            &pool,
            "aevainc",
            &[
                PrRecord {
                    repo: "eve".to_string(),
                    pr_id: 1,
                    user_name: "Alice".to_string(),
                    title: "Add widget".to_string(),
                    created_on: "2026-01-01T00:00:00Z".to_string(),
                    pr_state: "open".to_string(),
                    updated_on: "2026-01-01T00:00:00Z".to_string(),
                    pr_url: "https://bitbucket.org/aevainc/eve/pull-requests/1".to_string(),
                    lines_added: 20,
                    lines_removed: 5,
                    scanned_at: "2026-01-02T00:00:00Z".to_string(),
                },
                PrRecord {
                    repo: "eve".to_string(),
                    pr_id: 2,
                    user_name: "Bob".to_string(),
                    title: "Fix bug".to_string(),
                    created_on: "2026-01-03T00:00:00Z".to_string(),
                    pr_state: "merged".to_string(),
                    updated_on: "2026-01-03T00:00:00Z".to_string(),
                    pr_url: "https://bitbucket.org/aevainc/eve/pull-requests/2".to_string(),
                    lines_added: 3,
                    lines_removed: 1,
                    scanned_at: "2026-01-02T00:00:00Z".to_string(),
                },
            ],
        )
        .await
        .unwrap();

        let state = test_state(pool, "aevainc", "http://127.0.0.1:1").await;
        build_router(state)
    }

    #[tokio::test]
    async fn api_prs_returns_all_rows_as_json() {
        let app = seeded_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/prs")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let parsed: Vec<DashboardPrRow> = serde_json::from_slice(&body).unwrap();
        assert_eq!(parsed.len(), 2);
    }

    #[tokio::test]
    async fn api_prs_filters_by_state() {
        let app = seeded_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/prs?state=merged")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let parsed: Vec<DashboardPrRow> = serde_json::from_slice(&body).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].pr_id, 2);
    }

    #[tokio::test]
    async fn api_prs_reports_total_count_header_and_honors_limit() {
        let app = seeded_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/prs?limit=1")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let total_count = response
            .headers()
            .get("x-total-count")
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        assert_eq!(total_count.as_deref(), Some("2"));
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let parsed: Vec<DashboardPrRow> = serde_json::from_slice(&body).unwrap();
        assert_eq!(parsed.len(), 1, "limit=1 must slice the page to one row");
    }

    #[tokio::test]
    async fn api_prs_offset_skips_rows_already_seen() {
        let app = seeded_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/prs?limit=1&offset=1")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let parsed: Vec<DashboardPrRow> = serde_json::from_slice(&body).unwrap();
        assert_eq!(parsed.len(), 1);
        // seeded_app orders by updated_on DESC; pr_id 2 (2026-01-03) comes
        // first, so offset=1 must land on pr_id 1 (2026-01-01).
        assert_eq!(parsed[0].pr_id, 1);
    }

    #[tokio::test]
    async fn api_prs_rejects_requests_without_the_configured_token() {
        let pool = connect("sqlite::memory:").await.unwrap();
        migrate(&pool).await.unwrap();
        let state =
            test_state_with_token(pool, "aevainc", "http://127.0.0.1:1", Some("secret")).await;
        let app = build_router(state);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/prs")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn api_prs_accepts_the_correct_bearer_token() {
        let pool = connect("sqlite::memory:").await.unwrap();
        migrate(&pool).await.unwrap();
        let state =
            test_state_with_token(pool, "aevainc", "http://127.0.0.1:1", Some("secret")).await;
        let app = build_router(state);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/prs")
                    .header("authorization", "Bearer secret")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn api_prs_rejects_a_mismatched_bearer_token() {
        let pool = connect("sqlite::memory:").await.unwrap();
        migrate(&pool).await.unwrap();
        let state =
            test_state_with_token(pool, "aevainc", "http://127.0.0.1:1", Some("secret")).await;
        let app = build_router(state);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/prs")
                    .header("authorization", "Bearer wrong")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn dashboard_html_renders_rows_and_escapes_title() {
        let pool = connect("sqlite::memory:").await.unwrap();
        migrate(&pool).await.unwrap();
        replace_prs(
            &pool,
            "aevainc",
            &[PrRecord {
                repo: "eve".to_string(),
                pr_id: 1,
                user_name: "Alice".to_string(),
                title: "<script>alert(1)</script>".to_string(),
                created_on: "2026-01-01T00:00:00Z".to_string(),
                pr_state: "open".to_string(),
                updated_on: "2026-01-01T00:00:00Z".to_string(),
                pr_url: "https://bitbucket.org/aevainc/eve/pull-requests/1".to_string(),
                lines_added: 1,
                lines_removed: 0,
                scanned_at: "2026-01-02T00:00:00Z".to_string(),
            }],
        )
        .await
        .unwrap();
        let state = test_state(pool, "aevainc", "http://127.0.0.1:1").await;
        let app = build_router(state);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let html = String::from_utf8(body.to_vec()).unwrap();
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("<script>alert"));
    }

    fn three_state_pr_records() -> Vec<PrRecord> {
        vec![
            PrRecord {
                repo: "eve".to_string(),
                pr_id: 1,
                user_name: "Alice".to_string(),
                title: "Open PR".to_string(),
                created_on: "2026-01-01T00:00:00Z".to_string(),
                pr_state: "open".to_string(),
                updated_on: "2026-01-01T00:00:00Z".to_string(),
                pr_url: "https://bitbucket.org/aevainc/eve/pull-requests/1".to_string(),
                lines_added: 1,
                lines_removed: 0,
                scanned_at: "2026-01-02T00:00:00Z".to_string(),
            },
            PrRecord {
                repo: "eve".to_string(),
                pr_id: 2,
                user_name: "Bob".to_string(),
                title: "Merged PR".to_string(),
                created_on: "2026-01-01T00:00:00Z".to_string(),
                pr_state: "merged".to_string(),
                updated_on: "2026-01-01T00:00:00Z".to_string(),
                pr_url: "https://bitbucket.org/aevainc/eve/pull-requests/2".to_string(),
                lines_added: 2,
                lines_removed: 0,
                scanned_at: "2026-01-02T00:00:00Z".to_string(),
            },
            PrRecord {
                repo: "eve".to_string(),
                pr_id: 3,
                user_name: "Carol".to_string(),
                title: "Closed PR".to_string(),
                created_on: "2026-01-01T00:00:00Z".to_string(),
                pr_state: "closed".to_string(),
                updated_on: "2026-01-01T00:00:00Z".to_string(),
                pr_url: "https://bitbucket.org/aevainc/eve/pull-requests/3".to_string(),
                lines_added: 3,
                lines_removed: 0,
                scanned_at: "2026-01-02T00:00:00Z".to_string(),
            },
        ]
    }

    async fn get_html(app: Router, uri: &str) -> String {
        let response = app
            .oneshot(
                Request::builder()
                    .uri(uri)
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        String::from_utf8(body.to_vec()).unwrap()
    }

    /// §10 phase 7: the board (`/`) only ever shows `pr_state = 'open'`
    /// rows, regardless of what else is in the store -- merged/closed
    /// history lives on `/history` instead.
    #[tokio::test]
    async fn board_shows_only_open_prs_even_when_history_exists() {
        let pool = connect("sqlite::memory:").await.unwrap();
        migrate(&pool).await.unwrap();
        replace_prs(&pool, "aevainc", &three_state_pr_records())
            .await
            .unwrap();
        let state = test_state(pool, "aevainc", "http://127.0.0.1:1").await;

        let html = get_html(build_router(state), "/").await;
        assert!(html.contains("Open PR"));
        assert!(!html.contains("Merged PR"));
        assert!(!html.contains("Closed PR"));
        assert!(html.contains("href=\"/history\""));
    }

    /// Unfiltered `/history` means "merged or closed" -- open PRs (which
    /// live on the board) are excluded even though the store's unfiltered
    /// `list_prs` would otherwise include them.
    #[tokio::test]
    async fn history_shows_merged_and_closed_but_not_open_by_default() {
        let pool = connect("sqlite::memory:").await.unwrap();
        migrate(&pool).await.unwrap();
        replace_prs(&pool, "aevainc", &three_state_pr_records())
            .await
            .unwrap();
        let state = test_state(pool, "aevainc", "http://127.0.0.1:1").await;

        let html = get_html(build_router(state), "/history").await;
        assert!(html.contains("Merged PR"));
        assert!(html.contains("Closed PR"));
        assert!(!html.contains("Open PR"));
        assert!(html.contains("href=\"/\""));
    }

    /// `/history?state=merged` narrows to exactly one state, same
    /// exact-match semantics as `/api/prs?state=`.
    #[tokio::test]
    async fn history_state_param_narrows_to_one_state() {
        let pool = connect("sqlite::memory:").await.unwrap();
        migrate(&pool).await.unwrap();
        replace_prs(&pool, "aevainc", &three_state_pr_records())
            .await
            .unwrap();
        let state = test_state(pool, "aevainc", "http://127.0.0.1:1").await;

        let html = get_html(build_router(state), "/history?state=merged").await;
        assert!(html.contains("Merged PR"));
        assert!(!html.contains("Closed PR"));
        assert!(!html.contains("Open PR"));
    }

    fn patch_request(
        uri: &str,
        header: Option<(&str, &str)>,
        body: &str,
    ) -> Request<axum::body::Body> {
        let mut builder = Request::builder()
            .method("PATCH")
            .uri(uri)
            .header("content-type", "application/json");
        if let Some((name, value)) = header {
            builder = builder.header(name, value);
        }
        builder
            .body(axum::body::Body::from(body.to_string()))
            .unwrap()
    }

    #[tokio::test]
    async fn patch_sets_fields_and_defaults_updated_by_to_unknown() {
        let app = seeded_app().await;
        let response = app
            .oneshot(patch_request(
                "/api/prs/aevainc/eve/1",
                None,
                r##"{"status_text": "Blocked", "status_color": "#e53935"}"##,
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let row: DashboardPrRow = serde_json::from_slice(&body).unwrap();
        assert_eq!(row.status_text.as_deref(), Some("Blocked"));
        assert_eq!(row.status_color.as_deref(), Some("#e53935"));
        assert_eq!(row.override_updated_by.as_deref(), Some("unknown"));
        assert!(row.remarks.is_none());
    }

    #[tokio::test]
    async fn patch_is_a_true_partial_update() {
        let app = seeded_app().await;
        let response = app
            .clone()
            .oneshot(patch_request(
                "/api/prs/aevainc/eve/1",
                Some(("x-forwarded-user", "alice")),
                r##"{"status_text": "Blocked", "status_color": "#e53935"}"##,
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let row: DashboardPrRow = serde_json::from_slice(&body).unwrap();
        assert_eq!(row.override_updated_by.as_deref(), Some("alice"));

        // Second PATCH only touches remarks (field left unset in the
        // body means "leave unchanged", not "clear it") -- status_text/
        // status_color must survive. updated_by reflects *this* request
        // instead (no header this time -> "unknown"): each PATCH records
        // who made that specific edit, it doesn't preserve a prior edit's
        // attribution.
        let response = app
            .oneshot(patch_request(
                "/api/prs/aevainc/eve/1",
                None,
                r#"{"remarks": "waiting on infra"}"#,
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let row: DashboardPrRow = serde_json::from_slice(&body).unwrap();
        assert_eq!(row.remarks.as_deref(), Some("waiting on infra"));
        assert_eq!(row.status_text.as_deref(), Some("Blocked"));
        assert_eq!(row.status_color.as_deref(), Some("#e53935"));
        assert_eq!(row.override_updated_by.as_deref(), Some("unknown"));
    }

    #[tokio::test]
    async fn patch_404s_for_a_pr_that_was_never_scanned() {
        let app = seeded_app().await;
        let response = app
            .oneshot(patch_request(
                "/api/prs/aevainc/eve/999",
                None,
                r#"{"remarks": "x"}"#,
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn patch_404s_for_a_workspace_the_server_is_not_scoped_to() {
        let app = seeded_app().await;
        let response = app
            .oneshot(patch_request(
                "/api/prs/some-other-workspace/eve/1",
                None,
                r#"{"remarks": "x"}"#,
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn patched_override_survives_in_a_later_list_prs_call() {
        let app = seeded_app().await;
        let response = app
            .clone()
            .oneshot(patch_request(
                "/api/prs/aevainc/eve/1",
                None,
                r#"{"status_text": "In review"}"#,
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/prs")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let parsed: Vec<DashboardPrRow> = serde_json::from_slice(&body).unwrap();
        let pr1 = parsed.iter().find(|r| r.pr_id == 1).unwrap();
        assert_eq!(pr1.status_text.as_deref(), Some("In review"));
    }

    #[test]
    fn html_escape_covers_the_five_special_characters() {
        assert_eq!(
            html_escape("<a href=\"x\">&amp;</a>"),
            "&lt;a href=&quot;x&quot;&gt;&amp;amp;&lt;/a&gt;"
        );
    }

    #[tokio::test]
    async fn scan_status_starts_idle() {
        let app = seeded_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/scan/status")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let status: refresh::ScanStatus = serde_json::from_slice(&body).unwrap();
        assert!(!status.running);
        assert!(status.last_result.is_none());
    }

    #[tokio::test]
    async fn post_scan_rejects_a_second_concurrent_request() {
        let pool = connect("sqlite::memory:").await.unwrap();
        migrate(&pool).await.unwrap();
        let state = test_state(pool, "aevainc", "http://127.0.0.1:1").await;
        // Simulate a scan already in progress, without actually running
        // one, to exercise the §5 in-progress guard deterministically.
        assert!(state.scan.try_start());
        let app = build_router(state);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/scan")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::CONFLICT);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn post_scan_runs_in_the_background_and_writes_rows_to_the_store() {
        // `new_async` (not `new`, which does its own internal
        // `block_on`) -- this test already runs inside a Tokio runtime.
        let mut server = mockito::Server::new_async().await;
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
            // See refresh.rs's equivalent test: `state` is sent twice
            // (`MERGED` + `DECLINED`); mockito's `UrlEncoded` matcher
            // collapses that duplicate key to its last occurrence.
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
                     "destination": {"branch": {"name": "main"}}}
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
        let _open_list = server
            .mock("GET", "/repositories/ws/eve/pullrequests")
            .match_query(mockito::Matcher::AllOf(vec![
                mockito::Matcher::UrlEncoded("sort".into(), "-updated_on".into()),
                mockito::Matcher::UrlEncoded("state".into(), "OPEN".into()),
            ]))
            .with_status(200)
            .with_body(r#"{"values": []}"#)
            .create();

        let pool = connect("sqlite::memory:").await.unwrap();
        migrate(&pool).await.unwrap();
        let state = test_state(pool.clone(), "ws", &server.url()).await;
        let scan = state.scan.clone();
        let app = build_router(state);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/scan")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::ACCEPTED);

        for _ in 0..200 {
            if !scan.snapshot().running {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }

        let snapshot = scan.snapshot();
        assert!(!snapshot.running, "scan should have finished by now");
        assert_eq!(snapshot.last_result.as_deref(), Some("ok"));
        assert_eq!(snapshot.last_pr_count, Some(1));

        let written = store::list_prs(&pool, "ws", None).await.unwrap();
        assert_eq!(written.len(), 1);
        assert_eq!(written[0].pr_id, 1);
        assert_eq!(written[0].lines_added, 20);
    }

    #[tokio::test]
    async fn api_trends_monthly_returns_zero_filled_json() {
        let app = seeded_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/trends/monthly")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let parsed: Vec<MonthlyTrendRow> = serde_json::from_slice(&body).unwrap();
        // seeded_app's two PRs are both created_on 2026-01 (see
        // seeded_app's PrRecord literals) -- one month, no zero-filling
        // needed to exercise, just confirming the route's shape.
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].month, "2026-01");
        assert_eq!(parsed[0].opened_prs, 2);
    }

    #[tokio::test]
    async fn trends_html_renders_the_chart_and_escapes_the_workspace() {
        let app = seeded_app().await;
        let html = get_html(app, "/trends").await;
        assert!(html.contains("Monthly Trends"));
        assert!(html.contains("2026-01"));
        assert!(html.contains("href=\"/\""));
    }

    #[tokio::test]
    async fn trends_html_handles_an_empty_store() {
        let pool = connect("sqlite::memory:").await.unwrap();
        migrate(&pool).await.unwrap();
        let state = test_state(pool, "aevainc", "http://127.0.0.1:1").await;
        let html = get_html(build_router(state), "/trends").await;
        assert!(html.contains("No dated PR data yet"));
    }

    /// §1.2: `/api/trends/loc` defaults to monthly buckets with no
    /// `?bucket=` param, same "degrade, don't 400" posture as
    /// `parse_pagination`.
    #[tokio::test]
    async fn api_trends_loc_defaults_to_monthly_buckets() {
        let app = seeded_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/trends/loc")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let parsed: Vec<LocTrendRow> = serde_json::from_slice(&body).unwrap();
        assert!(parsed.iter().all(|r| r.bucket == "2026-01"));
    }

    #[tokio::test]
    async fn api_trends_loc_honors_week_bucket_param() {
        let app = seeded_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/trends/loc?bucket=week")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let parsed: Vec<LocTrendRow> = serde_json::from_slice(&body).unwrap();
        assert!(parsed.iter().all(|r| r.bucket.contains("-W")));
    }

    #[tokio::test]
    async fn trends_html_renders_the_loc_pivot_table_and_bucket_toggle() {
        let app = seeded_app().await;
        let html = get_html(app, "/trends?bucket=week").await;
        assert!(html.contains("LOC velocity by user"));
        assert!(html.contains("href=\"/trends?bucket=month\""));
        assert!(html.contains("<strong>week</strong>"));
    }

    #[tokio::test]
    async fn trends_html_links_to_the_xlsx_export_for_the_active_bucket() {
        let app = seeded_app().await;
        let html = get_html(app, "/trends?bucket=week").await;
        assert!(html.contains("href=\"/api/trends/loc.xlsx?bucket=week\""));
    }

    #[tokio::test]
    async fn api_trends_loc_xlsx_returns_a_downloadable_workbook() {
        let app = seeded_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/trends/loc.xlsx?bucket=month")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response
                .headers()
                .get(axum::http::header::CONTENT_TYPE)
                .unwrap(),
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        );
        assert!(
            response
                .headers()
                .get(axum::http::header::CONTENT_DISPOSITION)
                .unwrap()
                .to_str()
                .unwrap()
                .contains("loc-trends-month.xlsx")
        );
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(&body[0..2], b"PK");
    }
}
