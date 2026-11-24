//! Phases 3 (`DASHBOARD_DESIGN.md` §10) through 7: an `axum` server over
//! the store phases 1/2 already populate. `GET /` is the open/WIP board
//! and `GET /history` is the merged/closed history, `?state=merged`/
//! `?state=closed`-filterable (Phase 6 Slice 6a then 6b: both are now
//! the same `render_dashboard_shell` empty mount plus `DashboardMain.elm`'s
//! own compiled bundle, differing only in the `data-page`/`data-state-filter`
//! flags that mount passes into Elm -- the table itself is always
//! client-rendered, fetched from `GET /api/prs`, no longer a server-rendered
//! HTML table on either route). `/trends` (phase 9) is still the original
//! server-rendered page -- migrating it is deferred (Slice 6c). `GET /api/prs`
//! returns the same joined rows as JSON (any/all states, unlike the two
//! Elm-rendered pages' own default filtering),
//! paginated (`?limit=&offset=`, via an `X-Total-Count` response header)
//! and optionally token-gated (`DASHBOARD_API_TOKEN`) now that it also
//! serves as Grafana's JSON API/Infinity datasource feed per §9 (phase
//! 6); `GET /api/version` (phase 6) returns the running binary's own
//! `CARGO_PKG_VERSION` so the Elm dashboard can detect a server restart
//! onto a newer build and prompt a refresh; `PATCH
//! /api/prs/{workspace}/{repo}/{pr_id}` (§6/§7) edits one PR's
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
use super::store::{self, Bucket, LocTrendRow, MonthlyTrendRow, OverridePatch};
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
/// `ScanHandle` guarding against a second concurrent scan.
#[derive(Clone)]
struct ScanContext {
    config: Config,
    client: BitbucketClient,
    scan: ScanHandle,
}

/// §9 phase 6 hardening: when `api_token` is set (from
/// `DASHBOARD_API_TOKEN`), `GET /api/prs` requires `Authorization:
/// Bearer <token>`. `None` (the default) skips the check entirely --
/// same zero-config, "small, trusted" posture as every other route
/// (§1/§8); this only exists because `/api/prs` may now be hit by an
/// external BI tool instead of just the single trusted browser session
/// the rest of the app assumes.
#[derive(Clone)]
struct SecurityConfig {
    api_token: Option<String>,
}

#[derive(Clone)]
struct AppState {
    db: DbContext,
    scan_ctx: ScanContext,
    security: SecurityConfig,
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
    let workspace = config.scope.workspace.clone();

    let state = Arc::new(AppState {
        db: DbContext { pool, workspace },
        scan_ctx: ScanContext {
            config,
            client,
            scan: ScanHandle::new(),
        },
        security: SecurityConfig { api_token },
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
        .route("/api/version", get(get_version))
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

/// `GET /` (the open/WIP board, §0's original ask): Phase 6 Slice 6a
/// (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`) moved this from server-rendered
/// HTML (`render_html`) to `DashboardMain.elm`'s own shell
/// (`render_dashboard_shell`) -- the board no longer needs a DB query at
/// all on this route, since `DashboardMain.elm` fetches its own rows from
/// `GET /api/prs?state=open` once mounted (its own module doc comment).
async fn dashboard_html(State(state): State<Arc<AppState>>) -> Response {
    Html(render_dashboard_shell(&state.db.workspace, "board", None)).into_response()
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

/// `POST /api/scan` (§5/§6): rejects with `409 Conflict` if a scan is
/// already running (the in-progress guard), otherwise returns `202
/// Accepted` immediately and runs the scan in the background -- the
/// response doesn't wait for the scan to finish; poll `GET
/// /api/scan/status` for that. The blocking scan pipeline itself runs on
/// `spawn_blocking` (§5) so it never ties up an async worker thread;
/// success or failure is written back into `state.scan_ctx.scan` and, on success,
/// into the store via `sync::sync_rows_on_pool`.
async fn post_scan(State(state): State<Arc<AppState>>) -> Response {
    if !state.scan_ctx.scan.try_start() {
        return (
            StatusCode::CONFLICT,
            Json(serde_json::json!({"error": "a scan is already in progress"})),
        )
            .into_response();
    }

    let client = state.scan_ctx.client.clone();
    let config = state.scan_ctx.config.clone();
    let pool = state.db.pool.clone();
    let workspace = state.db.workspace.clone();
    let scan = state.scan_ctx.scan.clone();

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
    Json(state.scan_ctx.scan.snapshot()).into_response()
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
    let monthly = match store::monthly_trends(&state.db.pool, &state.db.workspace).await {
        Ok(rows) => rows,
        Err(e) => return internal_error("error computing monthly trends", e),
    };
    let loc = match store::loc_trends(&state.db.pool, &state.db.workspace, bucket).await {
        Ok(rows) => rows,
        Err(e) => return internal_error("error computing loc trends", e),
    };
    Html(render_trends_html(
        &state.db.workspace,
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

/// `GET /` (board) and `GET /history` (merged/closed) both render this:
/// an empty `#dashboard-app-root` mount carrying `data-workspace`/
/// `data-version`/`data-page` (`"board"`/`"history"`) attributes, plus
/// `DashboardMain.elm`'s own compiled bundle/mount script --
/// `page`/`state_filter` are the only two things that differ between the
/// callers (`dashboard_html` always passes `("board", None)`;
/// `history_html` passes `("history", state_filter(&params))`), carried
/// through as `data-page`/`data-state-filter` for `dashboard_mount.js` to
/// read into `DashboardMain.elm`'s own `Flags` (its module doc comment
/// has the rest: fetch-rows-from-`/api/prs`, editable-cell, and
/// refresh/scan-poll logic -- the latter only actually rendered on the
/// board, see `DashboardMain.elm`'s `viewRefreshControls`/`view`).
/// `env!("CARGO_PKG_VERSION")` is the same value `GET /api/version`
/// serves -- `DashboardMain.elm` compares its own periodic poll of that
/// route against this page-load-time baseline to detect a server restart
/// onto a newer build (see `DashboardMain.elm`'s module doc comment).
fn render_dashboard_shell(workspace: &str, page: &str, state_filter: Option<&str>) -> String {
    let title = if page == "history" {
        "PR History"
    } else {
        "Dashboard"
    };
    let mut out = crate::webtemplates::HeadTemplate::render_static(title);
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
    out.push_str("></div>\n");
    out.push_str(&crate::webtemplates::DashboardAppScript::render_static());
    out.push_str(&crate::webtemplates::DashboardMountScript::render_static());
    out.push_str("</body>\n</html>\n");
    out
}

/// `GET /trends` (phase 9, `DASHBOARD_DESIGN.md` §10, + §1.2): a CSS bar
/// chart of `GET /api/trends/monthly`'s opened/merged-by-month series,
/// plus a pivot table (buckets as columns, per the user's answer for
/// this feature -- see `ROADMAP.md` §1.2) of `GET /api/trends/loc`'s
/// per-user LOC velocity, hand-rolled like every other dashboard page --
/// no chart library or client-side JS dependency, unlike the CLI's own
/// `terezka/elm-charts` charts (the dashboard has never reused CLI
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
    let mut out = crate::webtemplates::HeadTemplate::render_static("Monthly Trends");
    out.push_str("<body>\n");
    out.push_str(&format!(
        "<h1>Monthly Trends -- {}</h1>\n",
        html_escape(workspace)
    ));
    out.push_str(&crate::webtemplates::ThemeToggleButton::render_static());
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

    out.push_str(&crate::webtemplates::ThemeToggleScript::render_static());
    out.push_str(&crate::webtemplates::TableControlsScript::render_static());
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
mod tests;
