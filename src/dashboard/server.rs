//! Phase 3 (`DASHBOARD_DESIGN.md` §10): a read-only `axum` server over
//! the data phase 1/2 already populate. `GET /` renders a plain
//! server-rendered HTML table (no editing -- that's phase 4); `GET
//! /api/prs` returns the same joined rows as JSON, doubling as the future
//! Grafana JSON-datasource feed per §9. Neither route touches Bitbucket
//! or the scan pipeline -- "Refresh" (re-running a scan to repopulate the
//! database) is phase 5. Mutation (`PATCH /api/prs/{...}`) is phase 4.
use anyhow::{Context, Result};
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use sqlx::sqlite::SqlitePool;
use std::collections::HashMap;
use std::sync::Arc;

use super::store::{self, DashboardPrRow};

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

async fn fetch_rows(
    state: &AppState,
    params: &HashMap<String, String>,
) -> Result<Vec<DashboardPrRow>, sqlx::Error> {
    store::list_prs(&state.pool, &state.workspace, state_filter(params))
        .await
        .map_err(|e| match e.downcast::<sqlx::Error>() {
            Ok(sqlx_err) => sqlx_err,
            Err(other) => sqlx::Error::Protocol(other.to_string()),
        })
}

async fn dashboard_json(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    match fetch_rows(&state, &params).await {
        Ok(rows) => Json(rows).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("error listing PRs: {e}"),
        )
            .into_response(),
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
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("error listing PRs: {e}"),
        )
            .into_response(),
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Server-rendered, read-only table -- same column set as `GET /api/prs`,
/// styled close to `emit/html.rs`'s existing report tables for visual
/// consistency even though this is a different renderer (no shared code:
/// that one renders a static `Vec<Row>` to a string once per CLI run,
/// this one renders a live DB query once per HTTP request).
fn render_html(workspace: &str, state_filter: Option<&str>, rows: &[DashboardPrRow]) -> String {
    let mut out = String::new();
    out.push_str(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>Dashboard</title>\n\
         <style>\n  body { font-family: sans-serif; }\n  table { border-collapse: collapse; }\n\
         \n  th, td { border: 1px solid #ccc; padding: 4px 8px; text-align: left; white-space: nowrap; }\n\
         \n  th { background: #eee; }\n</style>\n</head>\n<body>\n",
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
            "<tr><td>{}</td><td><a href=\"{}\">{}</a></td><td>{}</td><td>{}</td>\
             <td>{}</td><td>{}</td><td>{}</td><td>{}</td>\
             <td style=\"background:{}\">{}</td><td>{}</td></tr>\n",
            html_escape(&r.repo),
            html_escape(&r.pr_url),
            r.pr_id,
            html_escape(&r.title),
            html_escape(&r.user_name),
            html_escape(&r.pr_state),
            html_escape(&r.updated_on),
            r.lines_added,
            r.lines_removed,
            html_escape(color),
            html_escape(status),
            html_escape(remarks),
        ));
    }
    out.push_str("</tbody>\n</table>\n</body>\n</html>\n");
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

    #[test]
    fn html_escape_covers_the_five_special_characters() {
        assert_eq!(
            html_escape("<a href=\"x\">&amp;</a>"),
            "&lt;a href=&quot;x&quot;&gt;&amp;amp;&lt;/a&gt;"
        );
    }
}
