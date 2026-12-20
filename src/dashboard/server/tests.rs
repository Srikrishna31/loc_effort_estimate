#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::dashboard::store::{
    DashboardPrRow, LocTrendRow, MonthlyTrendRow, PrIdentity, PrLifecycle, PrRecord, PrScanStats,
    connect, migrate, replace_prs,
};
use axum::body::to_bytes;
use axum::http::Request;
use tower::ServiceExt;

fn test_config(workspace: &str) -> Config {
    Config {
        scope: crate::config::ScopeConfig {
            workspace: workspace.to_string(),
            repos: vec!["eve".to_string()],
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
            comment_styles: HashMap::new(),
            modules: None,
            effort_weights: None,
        },
    }
}

/// `base_url` only matters to tests that actually exercise `POST
/// /api/scan`; every other route never touches `state.scan_ctx.client`. Built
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
    let client =
        tokio::task::spawn_blocking(move || BitbucketClient::for_tests("tok", &base_url).unwrap())
            .await
            .unwrap();
    Arc::new(AppState {
        db: DbContext {
            pool,
            workspace: workspace.clone(),
        },
        scan_ctx: ScanContext {
            config: test_config(&workspace),
            config_path: "report_settings.yaml".to_string(),
            client,
            scan: ScanHandle::new(),
            report_options: DashboardReportOptions::default(),
            rescan_slots: rescan_slots(),
        },
        security: SecurityConfig {
            api_token: api_token.map(str::to_string),
        },
        report_diffs: Arc::default(),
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
                identity: PrIdentity {
                    repo: "eve".to_string(),
                    pr_id: 1,
                    user_name: "Alice".to_string(),
                    title: "Add widget".to_string(),
                    pr_url: "https://bitbucket.org/aevainc/eve/pull-requests/1".to_string(),
                    source_commit_hash: String::new(),
                    dest_commit_hash: String::new(),
                },
                lifecycle: PrLifecycle {
                    created_on: "2026-01-01T00:00:00Z".to_string(),
                    pr_state: "open".to_string(),
                    updated_on: "2026-01-01T00:00:00Z".to_string(),
                },
                scan: PrScanStats {
                    lines_added: 20,
                    lines_removed: 5,
                    scanned_at: "2026-01-02T00:00:00Z".to_string(),
                    weighted_loc_json: None,
                },
            },
            PrRecord {
                identity: PrIdentity {
                    repo: "eve".to_string(),
                    pr_id: 2,
                    user_name: "Bob".to_string(),
                    title: "Fix bug".to_string(),
                    pr_url: "https://bitbucket.org/aevainc/eve/pull-requests/2".to_string(),
                    source_commit_hash: String::new(),
                    dest_commit_hash: String::new(),
                },
                lifecycle: PrLifecycle {
                    created_on: "2026-01-03T00:00:00Z".to_string(),
                    pr_state: "merged".to_string(),
                    updated_on: "2026-01-03T00:00:00Z".to_string(),
                },
                scan: PrScanStats {
                    lines_added: 3,
                    lines_removed: 1,
                    scanned_at: "2026-01-02T00:00:00Z".to_string(),
                    weighted_loc_json: None,
                },
            },
        ],
    )
    .await
    .unwrap();

    let state = test_state(pool, "aevainc", "http://127.0.0.1:1").await;
    build_router(state)
}

#[tokio::test]
async fn report_routes_work_before_a_snapshot_and_protect_its_data() {
    let app = seeded_app().await;
    let response = app
        .clone()
        .oneshot(
            Request::get("/report")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let html = String::from_utf8(
        to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(html.contains("data-page=\"report\""));

    let request = || {
        Request::get("/api/report")
            .body(axum::body::Body::empty())
            .unwrap()
    };
    let response = app.clone().oneshot(request()).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[axum::http::header::CACHE_CONTROL],
        "no-store"
    );
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(body.as_ref(), b"null");
    let download = || Request::get("/report/download").body(axum::body::Body::empty()).unwrap();
    assert_eq!(
        app.oneshot(download()).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );

    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    let state = test_state_with_token(pool, "ws", "http://127.0.0.1:1", Some("test")).await;
    let app = build_router(state);
    assert_eq!(
        app.clone().oneshot(download()).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        app.clone().oneshot(request()).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
    let response = app
        .oneshot(
            Request::get("/api/report")
                .header("Authorization", "Bearer test")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

const REVIEW_DIFF: &str = "\
diff --git a/src/widget.py b/src/widget.py\n--- a/src/widget.py\n+++ b/src/widget.py\n@@ -1 +1 @@\n-old_widget = 1\n+secret_widget = make_widget(42)\n\
diff --git a/private.py b/private.py\n--- a/private.py\n+++ b/private.py\n@@ -1 +1 @@\n-absent\n+excluded_content\n";

async fn publish_review_fixture(pool: &SqlitePool, scan: &str, diff: &str) {
    let payload = serde_json::json!({
        "version": 1,
        "scanned_at": scan,
        "file_review": [{
            "repo": "eve",
            "pr_id": 1,
            "fingerprint": crate::weighted_loc::diff_fingerprint(diff),
            "source_commit_hash": "source",
            "dest_commit_hash": "dest",
            "files": {"src/widget.py": true}
        }]
    });
    store::replace_scan(pool, "ws", &[], Some(&payload.to_string()))
        .await
        .unwrap();
}

fn review_request(scan: &str, pr_id: u64) -> Request<axum::body::Body> {
    Request::get(format!("/api/report/file-review?scan={scan}&repo=eve&pr_id={pr_id}"))
        .body(axum::body::Body::empty())
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn file_review_coalesces_fetches_and_persists_only_source_free_metadata() {
    let mut bitbucket = mockito::Server::new_async().await;
    let fetch = bitbucket
        .mock("GET", "/repositories/ws/eve/pullrequests/1/diff")
        .with_body(REVIEW_DIFF)
        .expect(1)
        .create_async()
        .await;
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    publish_review_fixture(&pool, "scan-1", REVIEW_DIFF).await;
    let app = build_router(test_state(pool.clone(), "ws", &bitbucket.url()).await);

    assert_eq!(
        app.clone().oneshot(review_request("different", 1)).await.unwrap().status(),
        StatusCode::CONFLICT
    );
    assert_eq!(
        app.clone().oneshot(review_request("scan-1", 99)).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );
    let (a, b) = tokio::join!(
        app.clone().oneshot(review_request("scan-1", 1)),
        app.oneshot(review_request("scan-1", 1)),
    );
    for response in [a.unwrap(), b.unwrap()] {
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[axum::http::header::CACHE_CONTROL], "no-store");
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let files: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let file = &files["src/widget.py"];
        assert_eq!(file["is_test"], true);
        assert_eq!(file["has_source_text"], false);
        assert!(file["rows"][2]["tokens"].as_u64().unwrap() > 0);
        assert!(file["rows"][2].get("text").is_none());
        assert!(files.get("private.py").is_none());
    }

    // A new server state and publication reuse the persisted fingerprint.
    publish_review_fixture(&pool, "scan-2", REVIEW_DIFF).await;
    let reopened = build_router(test_state(pool.clone(), "ws", "http://127.0.0.1:1").await);
    assert_eq!(
        reopened.oneshot(review_request("scan-2", 1)).await.unwrap().status(),
        StatusCode::OK
    );
    fetch.assert_async().await;

    let saved: String = sqlx::query_scalar("SELECT files_json FROM report_diff_cache")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!saved.contains("secret_widget"));
    assert!(!saved.contains("excluded_content"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn file_review_checks_token_and_fingerprint_and_can_reuse_a_cached_rescore_diff() {
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    publish_review_fixture(&pool, "scan-1", REVIEW_DIFF).await;
    raw_hunk_cache::store(
        &pool,
        "ws",
        "eve",
        1,
        "source",
        "dest",
        &raw_hunk_cache::CachedHunk {
            diff_text: REVIEW_DIFF.to_owned(),
            original_snapshots: HashMap::new(),
        },
    )
    .await
    .unwrap();
    let mut bitbucket = mockito::Server::new_async().await;
    let updated = bitbucket
        .mock("GET", "/repositories/ws/eve/pullrequests/1/diff")
        .with_body("different diff")
        .expect(1)
        .create_async()
        .await;
    let app = build_router(test_state_with_token(pool.clone(), "ws", &bitbucket.url(), Some("test")).await);
    assert_eq!(
        app.clone().oneshot(review_request("scan-1", 1)).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
    let authorized = |scan| {
        let mut request = review_request(scan, 1);
        request.headers_mut().insert(axum::http::header::AUTHORIZATION, HeaderValue::from_static("Bearer test"));
        request
    };
    assert_eq!(app.clone().oneshot(authorized("scan-1")).await.unwrap().status(), StatusCode::OK);
    publish_review_fixture(&pool, "scan-2", "expected other diff").await;
    assert_eq!(app.oneshot(authorized("scan-2")).await.unwrap().status(), StatusCode::CONFLICT);
    updated.assert_async().await;
    let fingerprint: String = sqlx::query_scalar("SELECT fingerprint FROM report_diff_cache")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        fingerprint,
        crate::dashboard::report_diff::metadata_fingerprint(
            &crate::weighted_loc::diff_fingerprint(REVIEW_DIFF)
        )
    );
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
    assert_eq!(parsed[0].identity.pr_id, 2);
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
    assert_eq!(parsed[0].identity.pr_id, 1);
}

#[tokio::test]
async fn api_prs_rejects_requests_without_the_configured_token() {
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    let state = test_state_with_token(pool, "aevainc", "http://127.0.0.1:1", Some("secret")).await;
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
    let state = test_state_with_token(pool, "aevainc", "http://127.0.0.1:1", Some("secret")).await;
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
    let state = test_state_with_token(pool, "aevainc", "http://127.0.0.1:1", Some("secret")).await;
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
async fn api_version_returns_the_crate_version() {
    let app = seeded_app().await;
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/version")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(parsed["version"], env!("CARGO_PKG_VERSION"));
}

/// Phase 7 Tier 1: `/api/weights` serves `EffortWeights::default()`
/// (`test_config`'s `effort_weights: None`) as plain JSON -- just enough
/// of a spot-check (one field per nested group) to confirm the route is
/// wired to `refresh::resolve_effort_weights` and not, say, an empty
/// object or a 404.
#[tokio::test]
async fn api_weights_returns_effective_effort_weights() {
    let app = seeded_app().await;
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/weights")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(parsed["buckets"]["bucket_low"], 0.15);
    assert_eq!(parsed["traceability"]["traceability_weight"], 1.0);
    assert_eq!(parsed["content"]["factor_comment"], 1.0);
}

/// Phase 6 Slice 6a: `/` is now `render_dashboard_shell`'s empty
/// `#dashboard-app-root` mount, not a server-rendered table -- the only
/// thing this route still interpolates into HTML itself is the
/// workspace name (`data-workspace`), so that's the one escaping case
/// left to check here (row data's own escaping, e.g. a PR title, is
/// `DashboardMain.elm`'s problem now, via `Html.text`, not this
/// module's).
#[tokio::test]
async fn dashboard_html_renders_an_elm_shell_and_escapes_the_workspace() {
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    let state = test_state(pool, "<script>alert(1)</script>", "http://127.0.0.1:1").await;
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
    assert!(html.contains(".shell { display: grid;"));
    assert!(html.contains("id=\"dashboard-app-root\""));
    let dashboard_app_js = crate::webtemplates::DASHBOARD_APP_JS;
    let bundle_script = format!("<script>\n{dashboard_app_js}</script>");
    let (_, after_bundle) = html
        .split_once(&bundle_script)
        .expect("the generated app is embedded as a script");
    assert!(after_bundle.contains("Elm.DashboardMain.init"));
    assert!(html.contains("&lt;script&gt;"));
    assert!(!html.contains("<script>alert"));
}

fn three_state_pr_records() -> Vec<PrRecord> {
    vec![
        PrRecord {
            identity: PrIdentity {
                repo: "eve".to_string(),
                pr_id: 1,
                user_name: "Alice".to_string(),
                title: "SentinelOpenPrRow".to_string(),
                pr_url: "https://bitbucket.org/aevainc/eve/pull-requests/1".to_string(),
                source_commit_hash: String::new(),
                dest_commit_hash: String::new(),
            },
            lifecycle: PrLifecycle {
                created_on: "2026-01-01T00:00:00Z".to_string(),
                pr_state: "open".to_string(),
                updated_on: "2026-01-01T00:00:00Z".to_string(),
            },
            scan: PrScanStats {
                lines_added: 1,
                lines_removed: 0,
                scanned_at: "2026-01-02T00:00:00Z".to_string(),
                weighted_loc_json: None,
            },
        },
        PrRecord {
            identity: PrIdentity {
                repo: "eve".to_string(),
                pr_id: 2,
                user_name: "Bob".to_string(),
                title: "SentinelMergedPrRow".to_string(),
                pr_url: "https://bitbucket.org/aevainc/eve/pull-requests/2".to_string(),
                source_commit_hash: String::new(),
                dest_commit_hash: String::new(),
            },
            lifecycle: PrLifecycle {
                created_on: "2026-01-01T00:00:00Z".to_string(),
                pr_state: "merged".to_string(),
                updated_on: "2026-01-01T00:00:00Z".to_string(),
            },
            scan: PrScanStats {
                lines_added: 2,
                lines_removed: 0,
                scanned_at: "2026-01-02T00:00:00Z".to_string(),
                weighted_loc_json: None,
            },
        },
        PrRecord {
            identity: PrIdentity {
                repo: "eve".to_string(),
                pr_id: 3,
                user_name: "Carol".to_string(),
                title: "SentinelClosedPrRow".to_string(),
                pr_url: "https://bitbucket.org/aevainc/eve/pull-requests/3".to_string(),
                source_commit_hash: String::new(),
                dest_commit_hash: String::new(),
            },
            lifecycle: PrLifecycle {
                created_on: "2026-01-01T00:00:00Z".to_string(),
                pr_state: "closed".to_string(),
                updated_on: "2026-01-01T00:00:00Z".to_string(),
            },
            scan: PrScanStats {
                lines_added: 3,
                lines_removed: 0,
                scanned_at: "2026-01-02T00:00:00Z".to_string(),
                weighted_loc_json: None,
            },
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

/// §10 phase 7 originally asserted the board (`/`) only ever shows
/// `pr_state = 'open'` rows server-side, regardless of what else is in
/// the store. Phase 6 Slice 6a moved that scoping to `DashboardMain.elm`
/// fetching `GET /api/prs?state=open` itself (covered by
/// `api_prs_filters_by_state`) -- what's left to check here is that `/`
/// itself stays a content-free shell no matter what rows exist, i.e. it
/// never leaks row data (or a server-rendered `/history` link, now also
/// `DashboardMain.elm`'s job) into the HTML `GET /` responds with.
#[tokio::test]
async fn board_html_is_a_content_free_shell_regardless_of_store_contents() {
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    replace_prs(&pool, "aevainc", &three_state_pr_records())
        .await
        .unwrap();
    let state = test_state(pool, "aevainc", "http://127.0.0.1:1").await;

    let html = get_html(build_router(state), "/").await;
    assert!(!html.contains("SentinelOpenPrRow"));
    assert!(!html.contains("SentinelMergedPrRow"));
    assert!(!html.contains("SentinelClosedPrRow"));
    assert!(html.contains("id=\"dashboard-app-root\""));
}

/// §10 phase 7 originally asserted unfiltered `/history` shows merged
/// and closed rows but not open ones, server-side. Phase 6 Slice 6b
/// moved that scoping to `DashboardMain.elm`'s own `rowsForPage`
/// (unfiltered history asks `GET /api/prs` for everything, then filters
/// out `open` client-side -- covered by `api_prs_filters_by_state` for
/// the wire data, and by Elm's own test suite for `rowsForPage`) --
/// what's left to check here is that `/history` itself stays a
/// content-free shell no matter what rows exist, carrying `data-page`
/// (`"history"`) but no `data-state-filter` when unfiltered.
#[tokio::test]
async fn history_html_is_a_content_free_shell_regardless_of_store_contents() {
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    replace_prs(&pool, "aevainc", &three_state_pr_records())
        .await
        .unwrap();
    let state = test_state(pool, "aevainc", "http://127.0.0.1:1").await;

    let html = get_html(build_router(state), "/history").await;
    assert!(!html.contains("SentinelOpenPrRow"));
    assert!(!html.contains("SentinelMergedPrRow"));
    assert!(!html.contains("SentinelClosedPrRow"));
    assert!(html.contains("id=\"dashboard-app-root\""));
    assert!(html.contains("data-page=\"history\""));
    // Not `!html.contains("data-state-filter")` -- `dashboard_mount.js`'s
    // own `node.getAttribute('data-state-filter')` call means that
    // substring is always present (it's JS source, embedded on every
    // page); what actually varies is whether the mount `<div>` itself
    // carries the attribute, i.e. the `="` form.
    assert!(!html.contains("data-state-filter=\""));
}

/// `/history?state=merged` carries the requested filter through to the
/// mount as `data-state-filter="merged"` -- `DashboardMain.elm`'s
/// `fetchRowsFor` is what actually turns that into `?state=merged` on
/// `GET /api/prs` (covered by `api_prs_filters_by_state` for the exact-
/// match semantics itself); this only checks the shell passes the flag
/// through unchanged, same content-free assertion as the unfiltered case.
#[tokio::test]
async fn history_state_param_is_carried_through_as_a_data_attribute() {
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    replace_prs(&pool, "aevainc", &three_state_pr_records())
        .await
        .unwrap();
    let state = test_state(pool, "aevainc", "http://127.0.0.1:1").await;

    let html = get_html(build_router(state), "/history?state=merged").await;
    assert!(!html.contains("SentinelOpenPrRow"));
    assert!(!html.contains("SentinelMergedPrRow"));
    assert!(!html.contains("SentinelClosedPrRow"));
    assert!(html.contains("data-page=\"history\""));
    assert!(html.contains("data-state-filter=\"merged\""));
}

fn patch_request(uri: &str, header: Option<(&str, &str)>, body: &str) -> Request<axum::body::Body> {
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
    assert_eq!(row.overlay.status_text.as_deref(), Some("Blocked"));
    assert_eq!(row.overlay.status_color.as_deref(), Some("#e53935"));
    assert_eq!(row.overlay.override_updated_by.as_deref(), Some("unknown"));
    assert!(row.overlay.remarks.is_none());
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
    assert_eq!(row.overlay.override_updated_by.as_deref(), Some("alice"));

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
    assert_eq!(row.overlay.remarks.as_deref(), Some("waiting on infra"));
    assert_eq!(row.overlay.status_text.as_deref(), Some("Blocked"));
    assert_eq!(row.overlay.status_color.as_deref(), Some("#e53935"));
    assert_eq!(row.overlay.override_updated_by.as_deref(), Some("unknown"));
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
    let pr1 = parsed.iter().find(|r| r.identity.pr_id == 1).unwrap();
    assert_eq!(pr1.overlay.status_text.as_deref(), Some("In review"));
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
    assert!(!status.run.running);
    assert!(status.run.progress.is_none());
    assert!(status.last.last_result.is_none());
}

#[tokio::test]
async fn scan_status_reports_live_progress_with_no_cache() {
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    let state = test_state(pool, "aevainc", "http://127.0.0.1:1").await;
    assert!(state.scan_ctx.scan.try_start(3));
    let response = build_router(state)
        .oneshot(
            Request::builder()
                .uri("/api/scan/status")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[axum::http::header::CACHE_CONTROL],
        "no-store"
    );
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let status: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(status["running"], true);
    assert_eq!(
        status["progress"],
        serde_json::json!({
            "phase": "preparing",
            "completed_repository_passes": 0,
            "total_repository_passes": 6,
        })
    );
}

#[tokio::test]
async fn post_scan_rejects_a_second_concurrent_request() {
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    let state = test_state(pool, "aevainc", "http://127.0.0.1:1").await;
    // Simulate a scan already in progress, without actually running
    // one, to exercise the §5 in-progress guard deterministically.
    assert!(state.scan_ctx.scan.try_start(1));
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
                {"id": 1, "state": "MERGED", "title": "Add widget </script><script>unexpected</script>",
                 "updated_on": "2026-01-01T00:00:00Z",
                 "author": {"uuid": "{alice}", "display_name": "Alice"},
                 "source": {"commit": {"hash": "src"}},
                 "destination": {"branch": {"name": "main"}, "commit": {"hash": "dst"}}}
            ]}"#,
        )
        .create();
    let merged_diffstat = server
        .mock("GET", "/repositories/ws/eve/pullrequests/1/diffstat")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(
            r#"{"values": [
                {"status": "added", "lines_added": 20, "lines_removed": 0, "new": {"path": "a.py"}}
            ]}"#,
        )
        .create();
    // Both triggers should publish the corrected score, not just publish
    // a report with no copy candidates.
    let source = "answer = compute_value(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21)\n";
    let diff = format!(
        "diff --git a/a.py b/a.py\nnew file mode 100644\n--- /dev/null\n+++ b/a.py\n@@ -0,0 +1 @@\n+{source}"
    );
    let _merged_diff = server
        .mock("GET", "/repositories/ws/eve/pullrequests/1/diff")
        .with_status(200)
        .with_body(diff)
        .create();
    let _merge_base = server
        .mock("GET", "/repositories/ws/eve/merge-base/src..dst")
        .with_body(r#"{"hash":"base"}"#)
        .create();
    let _hint_tree = server
        .mock("GET", "/repositories/ws/eve/src/dst/")
        .match_query(mockito::Matcher::Any)
        .with_body(r#"{"values":[{"type":"commit_file","path":"helper.py"}]}"#)
        .create();
    let _hint_file = server
        .mock("GET", "/repositories/ws/eve/src/dst/helper.py")
        .with_body(source)
        .create();
    let historical = server
        .mock("GET", "/repositories/ws/eve/src/base/helper.py")
        .with_body(source)
        .expect(2)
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
    let mut state = test_state(pool.clone(), "ws", &server.url()).await;
    Arc::get_mut(&mut state).unwrap().scan_ctx.config.output.modules =
        Some(vec![crate::config::ModuleRule {
            name: "Python".to_owned(),
            patterns: vec!["*.py".to_owned()],
        }]);
    let scan = state.scan_ctx.scan.clone();
    let app = build_router(state.clone());

    let scheduler = tokio::spawn(run_background_scan_loop(state, 60));
    tokio::time::timeout(std::time::Duration::from_secs(2), async {
        while scan.snapshot().last.finished_at_unix.is_none() {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    scheduler.abort();
    let scheduled = scan.snapshot();
    assert_eq!(scheduled.last.last_result.as_deref(), Some("ok"));
    assert!(scheduled.next_scan_at_unix > scheduled.last.finished_at_unix);
    let scheduled_response = app
        .clone()
        .oneshot(Request::get("/api/report").body(axum::body::Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(scheduled_response.status(), StatusCode::OK);
    let scheduled_report: serde_json::Value =
        serde_json::from_slice(&to_bytes(scheduled_response.into_body(), usize::MAX).await.unwrap())
            .unwrap();
    assert_eq!(
        scheduled_report["file_evidence"][0]["files"]["a.py"][0]["copy_sources"][0]["path"],
        "helper.py"
    );

    {
        let response = app
            .clone()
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
            if !scan.snapshot().run.running {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        let snapshot = scan.snapshot();
        assert!(!snapshot.run.running, "scan should have finished by now");
        assert_eq!(snapshot.last.last_result.as_deref(), Some("ok"));
        assert_eq!(snapshot.last.last_pr_count, Some(1));
        assert_eq!(snapshot.next_scan_at_unix, scheduled.next_scan_at_unix);
    }
    merged_diffstat.assert_async().await;

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/report")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let report: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(report["rows"][0]["identity"]["pr_id"], 1);
    assert!(!report["rows"][0]["weighted_loc"].is_null());
    assert_eq!(report["scope"]["repos"], serde_json::json!(["eve"]));
    assert_eq!(report["file_details"], true);
    assert!(
        report["rows"].as_array().unwrap().iter().any(|r| r["file"]["path"] == "a.py")
    );
    assert!(report["file_evidence"].is_array());
    assert_eq!(scheduled_report["file_evidence"], report["file_evidence"]);
    assert_eq!(report["rows"][0]["weighted_loc"]["points_added"], 0.0);
    historical.assert_async().await;
    assert_eq!(report["file_review"][0]["repo"], "eve");
    assert_eq!(report["file_review"][0]["pr_id"], 1);
    assert_eq!(report["file_review"][0]["files"]["a.py"], false);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/module-summary")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let modules: Vec<serde_json::Value> =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(modules.len(), 1);
    let published_module = report["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["identity"]["row_type"] == "module")
        .unwrap();
    assert_eq!(&modules[0], published_module);
    merged_diffstat.assert_async().await;

    let download_uri = format!(
        "/report/download?scan={}",
        report["scanned_at"].as_str().unwrap().replace('+', "%2B")
    );
    let download = app.clone().oneshot(
        Request::get(download_uri).body(axum::body::Body::empty()).unwrap()
    ).await.unwrap();
    assert_eq!(download.status(), StatusCode::OK);
    assert_eq!(
        download.headers()[axum::http::header::CONTENT_DISPOSITION],
        "attachment; filename=\"loc-report.html\""
    );
    let html = String::from_utf8(
        to_bytes(download.into_body(), usize::MAX).await.unwrap().to_vec()
    ).unwrap();
    let embedded = html.split_once("id=\"page-data\">").unwrap().1.split_once("</script>").unwrap().0;
    assert_eq!(serde_json::from_str::<serde_json::Value>(embedded).unwrap(), report);
    assert!(html.contains("Elm.ReportApp.init"));
    assert!(!html.contains("</script><script>unexpected"));
    assert_eq!(
        app.oneshot(
            Request::get("/report/download?scan=stale").body(axum::body::Body::empty()).unwrap()
        ).await.unwrap().status(),
        StatusCode::CONFLICT
    );

    let written = store::list_prs(&pool, "ws", None).await.unwrap();
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].identity.pr_id, 1);
    assert_eq!(written[0].scan.lines_added, 20);
    let (_, cached) = crate::cache::ScanCheckpoint::load(pool, "ws").await.unwrap();
    assert_eq!(
        crate::cache::cached_files(
            &cached,
            "ws/eve/1",
            &written[0].identity.source_commit_hash,
            &written[0].identity.dest_commit_hash,
        )
        .unwrap()[0]
            .lines_added,
        20
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failed_scan_leaves_the_last_report_available() {
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    super::super::sync::publish_scan(
        &pool,
        "ws",
        &[],
        &EffortWeights::default(),
        super::super::sync::ReportScope {
            repos: &[],
            since: None,
            until: None,
            includes_open: true,
        },
        super::super::sync::ReportEvidence::default(),
    )
    .await
    .unwrap();
    let snapshot = store::report_snapshot(&pool, "ws").await.unwrap();
    let mut state = test_state(pool.clone(), "ws", "http://127.0.0.1:1").await;
    let state_ref = Arc::get_mut(&mut state).unwrap();
    state_ref.scan_ctx.config.scope.users.clear();
    let scan = state_ref.scan_ctx.scan.clone();
    let response = build_router(state)
        .oneshot(
            Request::post("/api/scan")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    tokio::time::timeout(std::time::Duration::from_secs(2), async {
        while scan.snapshot().run.running {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(scan.snapshot().last.last_result.as_deref(), Some("error"));
    assert_eq!(store::report_snapshot(&pool, "ws").await.unwrap(), snapshot);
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

/// Phase 6 Slice 6c moved `/trends`'s content (the monthly chart plus
/// the LOC-velocity pivot, previously rendered server-side by
/// `render_trends_html`/`render_loc_trends_section`) onto
/// `DashboardMain.elm`, fetching `GET /api/trends/monthly`/
/// `GET /api/trends/loc` itself (covered by
/// `api_trends_monthly_returns_zero_filled_json` and the `api_trends_loc_*`
/// tests below for the wire data) -- what's left to check here is that
/// `/trends` itself stays a content-free shell, same as
/// `board_html_is_a_content_free_shell_regardless_of_store_contents`/
/// `history_html_is_a_content_free_shell_regardless_of_store_contents`,
/// carrying `data-page="trends"` and (defaulting to month) `data-bucket="month"`.
#[tokio::test]
async fn trends_html_is_a_content_free_shell_regardless_of_store_contents() {
    let app = seeded_app().await;
    let html = get_html(app, "/trends").await;
    assert!(!html.contains("2026-01"));
    assert!(html.contains("Monthly Trends"));
    assert!(html.contains("id=\"dashboard-app-root\""));
    assert!(html.contains("data-page=\"trends\""));
    assert!(html.contains("data-bucket=\"month\""));
}

/// `/trends?bucket=week` carries the requested bucket through to the
/// mount as `data-bucket="week"` -- `DashboardMain.elm`'s own
/// `fetchLocTrend` is what actually turns that into `?bucket=week` on
/// `GET /api/trends/loc` (covered by `api_trends_loc_honors_week_bucket_param`
/// for the exact-match semantics itself); this only checks the shell
/// passes the flag through unchanged, same content-free assertion as
/// `history_state_param_is_carried_through_as_a_data_attribute`.
#[tokio::test]
async fn trends_bucket_param_is_carried_through_as_a_data_attribute() {
    let app = seeded_app().await;
    let html = get_html(app, "/trends?bucket=week").await;
    assert!(html.contains("data-page=\"trends\""));
    assert!(html.contains("data-bucket=\"week\""));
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

// `trends_html_renders_the_loc_pivot_table_and_bucket_toggle`/
// `trends_html_links_to_the_xlsx_export_for_the_active_bucket` (the
// server-rendered LOC pivot table, bucket toggle links, and XLSX
// export link) were retired by Phase 6 Slice 6c: `/trends` is now a
// content-free shell (see `trends_html_is_a_content_free_shell_regardless_of_store_contents`/
// `trends_bucket_param_is_carried_through_as_a_data_attribute`) and
// `DashboardMain.elm`'s own `viewBucketFilter`/`viewLocTrendSection`
// render the pivot table, bucket toggle, and XLSX link client-side
// from `GET /api/trends/loc` -- Elm-side coverage for those lives in
// `DashboardMainTest.elm`, not here.

/// Like `test_state`, but lets a test override `config_path` -- needed
/// by every `POST /api/weights/save` test, which must never patch the
/// real repo-root `report_settings.yaml` `test_state`/`test_config`
/// point at by default.
async fn test_state_with_config_path(
    pool: SqlitePool,
    workspace: &str,
    base_url: &str,
    config_path: &str,
) -> Arc<AppState> {
    let workspace = workspace.to_string();
    let base_url = base_url.to_string();
    let client =
        tokio::task::spawn_blocking(move || BitbucketClient::for_tests("tok", &base_url).unwrap())
            .await
            .unwrap();
    Arc::new(AppState {
        db: DbContext {
            pool,
            workspace: workspace.clone(),
        },
        scan_ctx: ScanContext {
            config: test_config(&workspace),
            config_path: config_path.to_string(),
            client,
            scan: ScanHandle::new(),
            report_options: DashboardReportOptions::default(),
            rescan_slots: rescan_slots(),
        },
        security: SecurityConfig { api_token: None },
        report_diffs: Arc::default(),
    })
}

/// A unique path under the OS temp dir for one test's own scratch
/// config file -- `name` just needs to be unique per test function
/// (all tests share one process, so `std::process::id()` alone would
/// collide between tests run in the same binary).
fn temp_config_path(name: &str) -> String {
    format!(
        "{}/bb_loc_report_test_{name}_{}.yaml",
        std::env::temp_dir().display(),
        std::process::id()
    )
}

/// Same two PRs `seeded_app` seeds, but against a caller-supplied
/// `base_url` -- `seeded_app` itself hardcodes an unreachable
/// `http://127.0.0.1:1` (fine for routes that never touch the network),
/// but `POST /api/rescan` tests need a real mockito server behind the
/// client. Returns the pool alongside the router so tests can assert
/// directly against the store after an HTTP round trip.
async fn seeded_app_with_base_url(base_url: &str) -> (Router, SqlitePool) {
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    replace_prs(
        &pool,
        "aevainc",
        &[
            PrRecord {
                identity: PrIdentity {
                    repo: "eve".to_string(),
                    pr_id: 1,
                    user_name: "Alice".to_string(),
                    title: "Add widget".to_string(),
                    pr_url: "https://bitbucket.org/aevainc/eve/pull-requests/1".to_string(),
                    source_commit_hash: String::new(),
                    dest_commit_hash: String::new(),
                },
                lifecycle: PrLifecycle {
                    created_on: "2026-01-01T00:00:00Z".to_string(),
                    pr_state: "open".to_string(),
                    updated_on: "2026-01-01T00:00:00Z".to_string(),
                },
                scan: PrScanStats {
                    lines_added: 20,
                    lines_removed: 5,
                    scanned_at: "2026-01-02T00:00:00Z".to_string(),
                    weighted_loc_json: None,
                },
            },
            PrRecord {
                identity: PrIdentity {
                    repo: "eve".to_string(),
                    pr_id: 2,
                    user_name: "Bob".to_string(),
                    title: "Fix bug".to_string(),
                    pr_url: "https://bitbucket.org/aevainc/eve/pull-requests/2".to_string(),
                    source_commit_hash: String::new(),
                    dest_commit_hash: String::new(),
                },
                lifecycle: PrLifecycle {
                    created_on: "2026-01-03T00:00:00Z".to_string(),
                    pr_state: "merged".to_string(),
                    updated_on: "2026-01-03T00:00:00Z".to_string(),
                },
                scan: PrScanStats {
                    lines_added: 3,
                    lines_removed: 1,
                    scanned_at: "2026-01-02T00:00:00Z".to_string(),
                    weighted_loc_json: None,
                },
            },
        ],
    )
    .await
    .unwrap();

    let state = test_state(pool.clone(), "aevainc", base_url).await;
    (build_router(state), pool)
}

fn rescan_request(repo: &str, pr_id: i64, weights: &serde_json::Value) -> Request<axum::body::Body> {
    let body = serde_json::json!({ "repo": repo, "pr_id": pr_id, "weights": weights }).to_string();
    Request::builder()
        .method("POST")
        .uri("/api/rescan")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(body))
        .unwrap()
}

/// A single-file, `status: "added"` diffstat (as `rescan/tests.rs`'s own
/// `cache_miss_fetches_from_bitbucket_and_returns_a_fresh_entry` relies
/// on too) needs no pre-PR snapshot fetch, keeping each test's mock set
/// to just the diff + diffstat routes.
fn mock_pr_diff_and_diffstat(server: &mut mockito::ServerGuard, repo: &str, pr_id: i64) {
    server
        .mock(
            "GET",
            format!("/repositories/aevainc/{repo}/pullrequests/{pr_id}/diff").as_str(),
        )
        .with_status(200)
        .with_body("diff --git a/a.py b/a.py\nnew file mode 100644\n")
        .create();
    server
        .mock(
            "GET",
            format!("/repositories/aevainc/{repo}/pullrequests/{pr_id}/diffstat").as_str(),
        )
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(
            r#"{"values": [
                {"status": "added", "lines_added": 20, "lines_removed": 0, "new": {"path": "a.py"}}
            ]}"#,
        )
        .create();
}

/// Phase 7 Tier 2 exit criterion: a rescan under a reviewer-adjusted
/// `EffortWeights` re-scores the PR (not just echoes the request back)
/// and persists the result into `prs.weighted_loc_json` -- not just a
/// client-side-only preview, see `post_rescan`'s own doc comment.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn post_rescan_scores_the_pr_and_persists_the_result() {
    let mut server = mockito::Server::new_async().await;
    mock_pr_diff_and_diffstat(&mut server, "eve", 1);
    let (app, pool) = seeded_app_with_base_url(&server.url()).await;

    let weights = serde_json::to_value(EffortWeights::default()).unwrap();
    let response = app
        .oneshot(rescan_request("eve", 1, &weights))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let row: DashboardPrRow = serde_json::from_slice(&body).unwrap();
    assert_eq!(row.identity.pr_id, 1);
    let json = serde_json::to_value(&row).unwrap();
    assert!(
        json["scan"]["weighted_loc"].is_object(),
        "a successful rescan must persist a real score, got {:?}",
        json["scan"]["weighted_loc"]
    );

    // Persisted into the store, not just echoed in the response.
    let stored = store::get_pr(&pool, "aevainc", "eve", 1)
        .await
        .unwrap()
        .unwrap();
    assert!(stored.scan.weighted_loc_json.is_some());
}

#[tokio::test]
async fn post_rescan_rejects_invalid_weights() {
    let (app, _pool) = seeded_app_with_base_url("http://127.0.0.1:1").await;
    let mut weights = serde_json::to_value(EffortWeights::default()).unwrap();
    weights["buckets"]["bucket_low"] = serde_json::json!(-1.0);

    let response = app.oneshot(rescan_request("eve", 1, &weights)).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn post_rescan_404s_for_a_pr_that_was_never_scanned() {
    let (app, _pool) = seeded_app_with_base_url("http://127.0.0.1:1").await;
    let weights = serde_json::to_value(EffortWeights::default()).unwrap();

    let response = app
        .oneshot(rescan_request("eve", 999, &weights))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

/// Phase 7 Tier 2 exit criterion (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`
/// Phase 7): "a second Tier-2 rescan for the same PR completes with no
/// Bitbucket API call" -- `.expect(1)` on both mocks makes a second,
/// unexpected fetch fail the `assert()` call below rather than just
/// silently succeeding twice.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn post_rescan_second_call_for_the_same_pr_hits_the_raw_hunk_cache_not_bitbucket() {
    let mut server = mockito::Server::new_async().await;
    let diff_mock = server
        .mock("GET", "/repositories/aevainc/eve/pullrequests/1/diff")
        .with_status(200)
        .with_body("diff --git a/a.py b/a.py\nnew file mode 100644\n")
        .expect(1)
        .create();
    let diffstat_mock = server
        .mock("GET", "/repositories/aevainc/eve/pullrequests/1/diffstat")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(
            r#"{"values": [
                {"status": "added", "lines_added": 20, "lines_removed": 0, "new": {"path": "a.py"}}
            ]}"#,
        )
        .expect(1)
        .create();
    let (app, _pool) = seeded_app_with_base_url(&server.url()).await;

    let mut weights_v1 = serde_json::to_value(EffortWeights::default()).unwrap();
    weights_v1["content"]["factor_comment"] = serde_json::json!(0.5);
    let response = app
        .clone()
        .oneshot(rescan_request("eve", 1, &weights_v1))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    // A different weight set, same PR -- must reuse the cached raw
    // hunk rather than re-fetching, since only the PR's own commit
    // hashes (unchanged here) invalidate that cache, not the weights.
    let mut weights_v2 = serde_json::to_value(EffortWeights::default()).unwrap();
    weights_v2["content"]["factor_comment"] = serde_json::json!(2.0);
    let response = app
        .oneshot(rescan_request("eve", 1, &weights_v2))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    diff_mock.assert();
    diffstat_mock.assert();
}

/// Two simultaneous rescans against two different PRs must not
/// deadlock or cross-contaminate each other's persisted result -- each
/// request's own `spawn_blocking` scoring work and DB write are
/// independent of the other's.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_rescans_for_different_prs_do_not_deadlock_or_corrupt_rows() {
    let mut server = mockito::Server::new_async().await;
    mock_pr_diff_and_diffstat(&mut server, "eve", 1);
    mock_pr_diff_and_diffstat(&mut server, "eve", 2);
    let (app, pool) = seeded_app_with_base_url(&server.url()).await;

    let weights = serde_json::to_value(EffortWeights::default()).unwrap();
    let (response1, response2) = tokio::join!(
        app.clone().oneshot(rescan_request("eve", 1, &weights)),
        app.oneshot(rescan_request("eve", 2, &weights))
    );
    assert_eq!(response1.unwrap().status(), StatusCode::OK);
    assert_eq!(response2.unwrap().status(), StatusCode::OK);

    let row1 = store::get_pr(&pool, "aevainc", "eve", 1)
        .await
        .unwrap()
        .unwrap();
    let row2 = store::get_pr(&pool, "aevainc", "eve", 2)
        .await
        .unwrap()
        .unwrap();
    assert!(row1.scan.weighted_loc_json.is_some());
    assert!(row2.scan.weighted_loc_json.is_some());
    // Each row kept its own identity -- no cross-write between the two
    // concurrent requests.
    assert_eq!(row1.identity.user_name, "Alice");
    assert_eq!(row2.identity.user_name, "Bob");
}

fn save_weights_request(
    weights: &serde_json::Value,
    header: Option<(&str, &str)>,
) -> Request<axum::body::Body> {
    let mut builder = Request::builder()
        .method("POST")
        .uri("/api/weights/save")
        .header("content-type", "application/json");
    if let Some((name, value)) = header {
        builder = builder.header(name, value);
    }
    let body = serde_json::json!({ "weights": weights }).to_string();
    builder.body(axum::body::Body::from(body)).unwrap()
}

#[derive(sqlx::FromRow)]
struct WeightsAuditRow {
    updated_by: String,
    weights_json: String,
}

async fn weights_audit_rows(pool: &SqlitePool, workspace: &str) -> Vec<WeightsAuditRow> {
    sqlx::query_as(
        "SELECT updated_by, weights_json FROM weights_audit WHERE workspace = ? ORDER BY updated_at",
    )
    .bind(workspace)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Phase 7 Tier 2 ("save as defaults") exit criterion: a save
/// surgically patches the server's config file (`weights_patch`) and
/// records exactly one audit-trail row -- the full flow `post_save_weights`'s
/// own doc comment describes, exercised end to end through the HTTP layer.
#[tokio::test]
async fn post_save_weights_patches_the_config_file_and_records_an_audit_row() {
    let config_path = temp_config_path("patches_config_and_audits");
    std::fs::write(&config_path, "workspace: ws\nrepos:\n  - eve\nusers: []\n").unwrap();
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    let state = test_state_with_config_path(pool.clone(), "ws", "http://127.0.0.1:1", &config_path).await;
    let app = build_router(state);

    let mut weights = serde_json::to_value(EffortWeights::default()).unwrap();
    weights["content"]["factor_comment"] = serde_json::json!(0.42);

    let response = app
        .oneshot(save_weights_request(
            &weights,
            Some(("x-forwarded-user", "alice")),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(parsed["status"], "saved");
    assert_eq!(parsed["updated_by"], "alice");

    let patched = std::fs::read_to_string(&config_path).unwrap();
    assert!(patched.contains("effort_weights:"));
    assert!(patched.contains("factor_comment: 0.42"));
    // The rest of the file survives the surgical patch untouched.
    assert!(patched.contains("workspace: ws"));

    let audit_rows = weights_audit_rows(&pool, "ws").await;
    assert_eq!(audit_rows.len(), 1);
    assert_eq!(audit_rows[0].updated_by, "alice");
    assert!(audit_rows[0].weights_json.contains("0.42"));

    let _ = std::fs::remove_file(&config_path);
}

#[tokio::test]
async fn post_save_weights_defaults_updated_by_to_unknown_without_the_forwarded_user_header() {
    let config_path = temp_config_path("defaults_updated_by");
    std::fs::write(&config_path, "workspace: ws\nrepos:\n  - eve\nusers: []\n").unwrap();
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    let state = test_state_with_config_path(pool.clone(), "ws", "http://127.0.0.1:1", &config_path).await;
    let app = build_router(state);

    let weights = serde_json::to_value(EffortWeights::default()).unwrap();
    let response = app
        .oneshot(save_weights_request(&weights, None))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(parsed["updated_by"], "unknown");

    let audit_rows = weights_audit_rows(&pool, "ws").await;
    assert_eq!(audit_rows[0].updated_by, "unknown");

    let _ = std::fs::remove_file(&config_path);
}

/// Invalid weights must reject with `400` *before* touching the config
/// file or the audit trail -- a rejected save must be a true no-op, not
/// a partially-applied one.
#[tokio::test]
async fn post_save_weights_rejects_invalid_weights_without_touching_the_file_or_audit_trail() {
    let config_path = temp_config_path("rejects_invalid");
    let original = "workspace: ws\nrepos:\n  - eve\nusers: []\n";
    std::fs::write(&config_path, original).unwrap();
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    let state = test_state_with_config_path(pool.clone(), "ws", "http://127.0.0.1:1", &config_path).await;
    let app = build_router(state);

    let mut weights = serde_json::to_value(EffortWeights::default()).unwrap();
    weights["buckets"]["bucket_low"] = serde_json::json!(-1.0);

    let response = app
        .oneshot(save_weights_request(&weights, None))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    assert_eq!(std::fs::read_to_string(&config_path).unwrap(), original);
    assert!(weights_audit_rows(&pool, "ws").await.is_empty());

    let _ = std::fs::remove_file(&config_path);
}

/// End-to-end "save as defaults -> patched config -> next scan reflects
/// new weights" (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` decision 13):
/// loading the patched file back through the real `config::load_config`
/// + `refresh::resolve_effort_weights` path -- exactly what the next
/// process start (or a restarted dashboard) would do -- must resolve to
/// the saved weights, not whatever `EffortWeights::default()` was before.
#[tokio::test]
async fn post_save_weights_then_loading_the_config_reflects_the_new_weights() {
    let config_path = temp_config_path("end_to_end_reflects");
    std::fs::write(&config_path, "workspace: ws\nrepos:\n  - eve\nusers: []\n").unwrap();
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    let state = test_state_with_config_path(pool.clone(), "ws", "http://127.0.0.1:1", &config_path).await;
    let app = build_router(state);

    let mut weights = serde_json::to_value(EffortWeights::default()).unwrap();
    weights["content"]["factor_comment"] = serde_json::json!(3.25);
    let response = app
        .oneshot(save_weights_request(&weights, None))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let reloaded_config = crate::config::load_config(&config_path).unwrap();
    let effective = refresh::resolve_effort_weights(&reloaded_config);
    assert_eq!(effective.content.factor_comment, 3.25);

    let _ = std::fs::remove_file(&config_path);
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
