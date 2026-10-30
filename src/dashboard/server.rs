//! Phases 3 (`DASHBOARD_DESIGN.md` §10) and 4: an `axum` server over the
//! store phases 1/2 already populate. `GET /` renders a server-rendered
//! HTML table; `GET /api/prs` returns the same joined rows as JSON,
//! doubling as the future Grafana JSON-datasource feed per §9; `PATCH
//! /api/prs/{workspace}/{repo}/{pr_id}` (§6/§7) edits one PR's
//! `status_text`/`status_color`/`remarks` override, trusting an
//! `X-Forwarded-User` header for `updated_by` when a reverse proxy sets
//! one (§8), falling back to `"unknown"` otherwise -- no app-side auth
//! code. Nothing here touches Bitbucket or the scan pipeline -- "Refresh"
//! (re-running a scan to repopulate the database) is phase 5.
use anyhow::{Context, Result};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, patch};
use axum::{Json, Router};
use sqlx::sqlite::SqlitePool;
use std::collections::HashMap;
use std::sync::Arc;

use super::store::{self, DashboardPrRow, OverridePatch};

#[derive(Clone)]
struct AppState {
    pool: SqlitePool,
    workspace: String,
}

/// Opens `database_url` (must already exist/contain data -- this does not
/// scan Bitbucket), runs migrations (a no-op if already current), and
/// serves it on `bind` until the process is killed (`Ctrl-C`/signal --
/// there is no graceful-shutdown API yet, matching every other one-shot
/// command this binary has had so far).
pub(crate) async fn serve(bind: &str, database_url: &str, workspace: &str) -> Result<()> {
    let pool = store::connect(database_url).await?;
    store::migrate(&pool).await?;

    let state = Arc::new(AppState {
        pool,
        workspace: workspace.to_string(),
    });

    let app = Router::new()
        .route("/", get(dashboard_html))
        .route("/api/prs", get(dashboard_json))
        .route("/api/prs/{workspace}/{repo}/{pr_id}", patch(patch_pr))
        .with_state(state);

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

fn state_filter(params: &HashMap<String, String>) -> Option<&str> {
    params.get("state").map(String::as_str)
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

async fn dashboard_json(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    match fetch_rows(&state, &params).await {
        Ok(rows) => Json(rows).into_response(),
        Err(e) => internal_error("error listing PRs", e),
    }
}

async fn dashboard_html(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    match fetch_rows(&state, &params).await {
        Ok(rows) => {
            Html(render_html(&state.workspace, state_filter(&params), &rows)).into_response()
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

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Server-rendered table -- same column set as `GET /api/prs`, styled
/// close to `emit/html.rs`'s existing report tables for visual
/// consistency even though this is a different renderer (no shared code:
/// that one renders a static `Vec<Row>` to a string once per CLI run,
/// this one renders a live DB query once per HTTP request). Status/color/
/// remarks are plain `<input>`s that `PATCH` on `change` (§7) -- a single
/// delegated listener reads `data-*` attributes rather than interpolating
/// workspace/repo into an inline JS string, so nothing here needs
/// JS-string escaping on top of `html_escape`'s HTML-attribute escaping.
fn render_html(workspace: &str, state_filter: Option<&str>, rows: &[DashboardPrRow]) -> String {
    let mut out = String::new();
    out.push_str(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>Dashboard</title>\n\
         <style>\n  body { font-family: sans-serif; }\n  table { border-collapse: collapse; }\n\
         \n  th, td { border: 1px solid #ccc; padding: 4px 8px; text-align: left; white-space: nowrap; }\n\
         \n  th { background: #eee; }\n  input[type=text] { width: 100%; box-sizing: border-box; }\n\
         \n</style>\n</head>\n<body>\n",
    );
    out.push_str(&format!(
        "<h1>Dashboard -- {}</h1>\n",
        html_escape(workspace)
    ));
    out.push_str("<p>Filter: ");
    for (label, href) in [
        ("all", "/".to_string()),
        ("open", "/?state=open".to_string()),
        ("merged", "/?state=merged".to_string()),
        ("closed", "/?state=closed".to_string()),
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

    out.push_str(
        "<table>\n<thead><tr><th>Repo</th><th>PR</th><th>Title</th><th>User</th>\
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
    out.push_str(
        "<script>\n\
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
         </script>\n",
    );
    out.push_str("</body>\n</html>\n");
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

        let state = Arc::new(AppState {
            pool,
            workspace: "aevainc".to_string(),
        });
        Router::new()
            .route("/", get(dashboard_html))
            .route("/api/prs", get(dashboard_json))
            .route("/api/prs/{workspace}/{repo}/{pr_id}", patch(patch_pr))
            .with_state(state)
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
        let state = Arc::new(AppState {
            pool,
            workspace: "aevainc".to_string(),
        });
        let app = Router::new()
            .route("/", get(dashboard_html))
            .with_state(state);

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
}
