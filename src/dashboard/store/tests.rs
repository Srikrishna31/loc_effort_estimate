#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

async fn test_pool() -> SqlitePool {
    let pool = connect("sqlite::memory:").await.unwrap();
    migrate(&pool).await.unwrap();
    pool
}

fn record(repo: &str, pr_id: i64, user: &str, state: &str, added: i64) -> PrRecord {
    PrRecord {
        identity: PrIdentity {
            repo: repo.to_string(),
            pr_id,
            user_name: user.to_string(),
            title: format!("PR {pr_id}"),
            pr_url: format!("https://bitbucket.org/ws/{repo}/pull-requests/{pr_id}"),
            source_commit_hash: String::new(),
            dest_commit_hash: String::new(),
        },
        lifecycle: PrLifecycle {
            created_on: "2026-01-01T00:00:00Z".to_string(),
            pr_state: state.to_string(),
            updated_on: "2026-01-01T00:00:00Z".to_string(),
        },
        scan: PrScanStats {
            lines_added: added,
            lines_removed: 0,
            scanned_at: "2026-01-02T00:00:00Z".to_string(),
            weighted_loc_json: None,
        },
    }
}

/// Like `record`, but with explicit `created_on`/`updated_on` dates --
/// used by the `monthly_trends` tests below, which need PRs spread
/// across different months.
fn dated_record(
    repo: &str,
    pr_id: i64,
    user: &str,
    state: &str,
    created_on: &str,
    updated_on: &str,
) -> PrRecord {
    let base = record(repo, pr_id, user, state, 0);
    PrRecord {
        lifecycle: PrLifecycle {
            created_on: created_on.to_string(),
            updated_on: updated_on.to_string(),
            ..base.lifecycle
        },
        ..base
    }
}

#[tokio::test]
async fn migrate_is_idempotent() {
    let pool = test_pool().await;
    migrate(&pool).await.unwrap();
}

#[tokio::test]
async fn replace_then_list_round_trips() {
    let pool = test_pool().await;
    replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
        .await
        .unwrap();

    let rows = list_prs(&pool, "aevainc", None).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].identity.pr_id, 1);
    assert_eq!(rows[0].identity.user_name, "Alice");
    assert_eq!(rows[0].scan.lines_added, 20);
    assert!(rows[0].overlay.status_text.is_none());
}

#[tokio::test]
async fn replace_prs_is_wholesale_per_workspace() {
    let pool = test_pool().await;
    replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
        .await
        .unwrap();
    // A second refresh with a disjoint PR set drops the first entirely.
    replace_prs(&pool, "aevainc", &[record("eve", 2, "Bob", "merged", 5)])
        .await
        .unwrap();

    let rows = list_prs(&pool, "aevainc", None).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].identity.pr_id, 2);
    assert_eq!(rows[0].identity.user_name, "Bob");
}

#[tokio::test]
async fn replace_prs_does_not_touch_other_workspaces() {
    let pool = test_pool().await;
    replace_prs(&pool, "ws-a", &[record("eve", 1, "Alice", "open", 20)])
        .await
        .unwrap();
    replace_prs(&pool, "ws-b", &[record("eve", 2, "Bob", "open", 5)])
        .await
        .unwrap();

    assert_eq!(list_prs(&pool, "ws-a", None).await.unwrap().len(), 1);
    assert_eq!(list_prs(&pool, "ws-b", None).await.unwrap().len(), 1);
}

#[tokio::test]
async fn list_prs_filters_by_state() {
    let pool = test_pool().await;
    replace_prs(
        &pool,
        "aevainc",
        &[
            record("eve", 1, "Alice", "open", 20),
            record("eve", 2, "Alice", "merged", 10),
        ],
    )
    .await
    .unwrap();

    let open = list_prs(&pool, "aevainc", Some("open")).await.unwrap();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].identity.pr_id, 1);
}

#[tokio::test]
async fn list_prs_page_slices_rows_and_reports_the_unsliced_total() {
    let pool = test_pool().await;
    replace_prs(
        &pool,
        "aevainc",
        &[
            record("eve", 1, "Alice", "open", 1),
            record("eve", 2, "Alice", "open", 2),
            record("eve", 3, "Alice", "open", 3),
        ],
    )
    .await
    .unwrap();

    let (page, total) = list_prs_page(&pool, "aevainc", None, 2, 0).await.unwrap();
    assert_eq!(page.len(), 2);
    assert_eq!(
        total, 3,
        "total must reflect all matching rows, not just the page"
    );

    let (page2, total2) = list_prs_page(&pool, "aevainc", None, 2, 2).await.unwrap();
    assert_eq!(page2.len(), 1);
    assert_eq!(total2, 3);
}

#[tokio::test]
async fn list_prs_page_total_respects_the_state_filter() {
    let pool = test_pool().await;
    replace_prs(
        &pool,
        "aevainc",
        &[
            record("eve", 1, "Alice", "open", 1),
            record("eve", 2, "Alice", "merged", 2),
        ],
    )
    .await
    .unwrap();

    let (page, total) = list_prs_page(&pool, "aevainc", Some("open"), 50, 0)
        .await
        .unwrap();
    assert_eq!(page.len(), 1);
    assert_eq!(total, 1);
}

#[tokio::test]
async fn upsert_override_then_list_joins_it() {
    let pool = test_pool().await;
    replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
        .await
        .unwrap();

    upsert_override(
        &pool,
        "aevainc",
        "eve",
        1,
        &OverridePatch {
            status_text: Some("Blocked".to_string()),
            status_color: Some("#e53935".to_string()),
            remarks: Some("waiting on infra".to_string()),
            updated_by: Some("alice".to_string()),
            updated_at: "2026-01-03T00:00:00Z".to_string(),
        },
    )
    .await
    .unwrap();

    let rows = list_prs(&pool, "aevainc", None).await.unwrap();
    assert_eq!(rows[0].overlay.status_text.as_deref(), Some("Blocked"));
    assert_eq!(rows[0].overlay.status_color.as_deref(), Some("#e53935"));
    assert_eq!(rows[0].overlay.remarks.as_deref(), Some("waiting on infra"));
    assert_eq!(
        rows[0].overlay.override_updated_by.as_deref(),
        Some("alice")
    );
}

#[tokio::test]
async fn upsert_override_partial_update_leaves_other_fields_unchanged() {
    let pool = test_pool().await;
    replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
        .await
        .unwrap();

    upsert_override(
        &pool,
        "aevainc",
        "eve",
        1,
        &OverridePatch {
            status_text: Some("Blocked".to_string()),
            status_color: Some("#e53935".to_string()),
            remarks: Some("first remark".to_string()),
            updated_by: Some("alice".to_string()),
            updated_at: "2026-01-03T00:00:00Z".to_string(),
        },
    )
    .await
    .unwrap();

    // Only remarks changes; status_text/status_color/updated_by must survive.
    upsert_override(
        &pool,
        "aevainc",
        "eve",
        1,
        &OverridePatch {
            status_text: None,
            status_color: None,
            remarks: Some("updated remark".to_string()),
            updated_by: None,
            updated_at: "2026-01-04T00:00:00Z".to_string(),
        },
    )
    .await
    .unwrap();

    let rows = list_prs(&pool, "aevainc", None).await.unwrap();
    assert_eq!(rows[0].overlay.status_text.as_deref(), Some("Blocked"));
    assert_eq!(rows[0].overlay.status_color.as_deref(), Some("#e53935"));
    assert_eq!(rows[0].overlay.remarks.as_deref(), Some("updated remark"));
    assert_eq!(
        rows[0].overlay.override_updated_by.as_deref(),
        Some("alice")
    );
    assert_eq!(
        rows[0].overlay.override_updated_at.as_deref(),
        Some("2026-01-04T00:00:00Z")
    );
}

#[tokio::test]
async fn override_survives_a_prs_state_transition() {
    let pool = test_pool().await;
    replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
        .await
        .unwrap();
    upsert_override(
        &pool,
        "aevainc",
        "eve",
        1,
        &OverridePatch {
            remarks: Some("still tracked".to_string()),
            updated_at: "2026-01-03T00:00:00Z".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    // Simulate the PR merging: a refresh rewrites `prs` (new state),
    // but `pr_overrides` is untouched since replace_prs never deletes
    // from it.
    replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "merged", 20)])
        .await
        .unwrap();

    let rows = list_prs(&pool, "aevainc", None).await.unwrap();
    assert_eq!(rows[0].lifecycle.pr_state, "merged");
    assert_eq!(rows[0].overlay.remarks.as_deref(), Some("still tracked"));
}

#[tokio::test]
async fn list_prs_on_empty_workspace_is_empty() {
    let pool = test_pool().await;
    let rows = list_prs(&pool, "aevainc", None).await.unwrap();
    assert!(rows.is_empty());
}

#[tokio::test]
async fn get_pr_returns_none_for_an_unknown_pr() {
    let pool = test_pool().await;
    replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
        .await
        .unwrap();

    assert!(get_pr(&pool, "aevainc", "eve", 2).await.unwrap().is_none());
    assert!(
        get_pr(&pool, "other-workspace", "eve", 1)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn get_pr_returns_the_joined_row_including_its_override() {
    let pool = test_pool().await;
    replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
        .await
        .unwrap();
    upsert_override(
        &pool,
        "aevainc",
        "eve",
        1,
        &OverridePatch {
            status_text: Some("Blocked".to_string()),
            updated_at: "2026-01-03T00:00:00Z".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    let row = get_pr(&pool, "aevainc", "eve", 1).await.unwrap().unwrap();
    assert_eq!(row.identity.user_name, "Alice");
    assert_eq!(row.overlay.status_text.as_deref(), Some("Blocked"));
}

/// Phase 7 Tier 1: `weighted_loc_json` round-trips through the
/// `replace_prs` -> `get_pr` DB layer as a real embedded JSON object
/// (`WeightsPanel`/`GT.weightedLocInfoDecoder`'s expected wire shape),
/// never as a double-encoded JSON string -- see
/// `PrScanStats::weighted_loc_json`'s own doc comment for why the
/// raw-JSON-passthrough (de)serializers exist.
#[tokio::test]
async fn weighted_loc_json_round_trips_as_a_nested_object_not_a_string() {
    let pool = test_pool().await;
    let mut pr = record("eve", 1, "Alice", "merged", 20);
    pr.scan.weighted_loc_json = Some(
        r#"{"status":"complete","points_added":12.5,"points_removed":1.0}"#.to_string(),
    );
    replace_prs(&pool, "aevainc", &[pr]).await.unwrap();

    let row = get_pr(&pool, "aevainc", "eve", 1).await.unwrap().unwrap();
    assert_eq!(
        row.scan.weighted_loc_json.as_deref(),
        Some(r#"{"status":"complete","points_added":12.5,"points_removed":1.0}"#)
    );

    let json = serde_json::to_value(&row).unwrap();
    let weighted_loc = &json["scan"]["weighted_loc"];
    assert!(
        weighted_loc.is_object(),
        "expected a nested object, got {weighted_loc:?}"
    );
    assert_eq!(weighted_loc["status"], "complete");
    assert_eq!(weighted_loc["points_added"], 12.5);
}

/// A `weighted_loc_json` blob cached before `per_file` existed on
/// `rows::WeightedLocInfo` (`PR_FILE_LEVEL_CHARTS_PLAN.md` Phase B) must
/// still decode on the Elm side: `GT.weightedLocInfoDecoder` requires the
/// key, so the serving boundary patches it in as `[]` rather than
/// forwarding the legacy blob verbatim (`serialize_raw_json_opt`).
#[tokio::test]
async fn weighted_loc_json_missing_per_file_is_backfilled_as_empty_on_read() {
    let pool = test_pool().await;
    let mut pr = record("eve", 1, "Alice", "merged", 20);
    pr.scan.weighted_loc_json =
        Some(r#"{"status":"complete","points_added":12.5,"points_removed":1.0}"#.to_string());
    replace_prs(&pool, "aevainc", &[pr]).await.unwrap();

    let row = get_pr(&pool, "aevainc", "eve", 1).await.unwrap().unwrap();
    // The DB column itself is untouched -- only the HTTP-facing
    // serialization patches it.
    assert!(!row
        .scan
        .weighted_loc_json
        .as_deref()
        .unwrap()
        .contains("per_file"));

    let json = serde_json::to_value(&row).unwrap();
    let weighted_loc = &json["scan"]["weighted_loc"];
    assert_eq!(weighted_loc["per_file"], serde_json::json!([]));
    assert_eq!(weighted_loc["status"], "complete");
}

/// A PR scanned without `--weighted-loc`-equivalent scoring (the common
/// case for most rows) must serialize `scan.weighted_loc` as JSON `null`,
/// not an absent field or an empty string.
#[tokio::test]
async fn weighted_loc_json_absent_serializes_as_null() {
    let pool = test_pool().await;
    replace_prs(&pool, "aevainc", &[record("eve", 1, "Alice", "open", 20)])
        .await
        .unwrap();

    let row = get_pr(&pool, "aevainc", "eve", 1).await.unwrap().unwrap();
    let json = serde_json::to_value(&row).unwrap();
    assert!(json["scan"]["weighted_loc"].is_null());
}

#[test]
fn month_range_walks_inclusive_and_wraps_year_boundaries() {
    assert_eq!(
        month_range("2025-11", "2026-02"),
        vec!["2025-11", "2025-12", "2026-01", "2026-02"]
    );
    assert_eq!(month_range("2026-03", "2026-03"), vec!["2026-03"]);
}

#[test]
fn month_range_returns_empty_on_unparsable_input() {
    assert!(month_range("not-a-month", "2026-02").is_empty());
}

#[tokio::test]
async fn monthly_trends_is_empty_with_no_data() {
    let pool = test_pool().await;
    assert!(monthly_trends(&pool, "aevainc").await.unwrap().is_empty());
}

#[tokio::test]
async fn monthly_trends_zero_fills_months_with_no_activity() {
    let pool = test_pool().await;
    replace_prs(
        &pool,
        "aevainc",
        &[
            // Opened in January, merged in February.
            dated_record(
                "eve",
                1,
                "Alice",
                "merged",
                "2026-01-15T00:00:00Z",
                "2026-02-01T00:00:00Z",
            ),
            // Opened and closed (declined) in March -- counts as
            // "opened" but never "merged".
            dated_record(
                "eve",
                2,
                "Alice",
                "closed",
                "2026-03-20T00:00:00Z",
                "2026-03-25T00:00:00Z",
            ),
        ],
    )
    .await
    .unwrap();

    let trends = monthly_trends(&pool, "aevainc").await.unwrap();
    let months: Vec<&str> = trends.iter().map(|r| r.month.as_str()).collect();
    assert_eq!(months, vec!["2026-01", "2026-02", "2026-03"]);
    assert_eq!(trends[0].opened_prs, 1);
    assert_eq!(trends[0].merged_prs, 0);
    assert_eq!(trends[1].opened_prs, 0);
    assert_eq!(trends[1].merged_prs, 1);
    assert_eq!(trends[2].opened_prs, 1);
    assert_eq!(trends[2].merged_prs, 0);
}

#[tokio::test]
async fn monthly_trends_scopes_to_one_workspace() {
    let pool = test_pool().await;
    replace_prs(
        &pool,
        "ws-a",
        &[dated_record(
            "eve",
            1,
            "Alice",
            "open",
            "2026-01-10T00:00:00Z",
            "2026-01-10T00:00:00Z",
        )],
    )
    .await
    .unwrap();

    assert!(monthly_trends(&pool, "ws-b").await.unwrap().is_empty());
    assert_eq!(monthly_trends(&pool, "ws-a").await.unwrap().len(), 1);
}

/// Like `dated_record`, but also sets `lines_added`/`lines_removed`
/// -- `loc_trends` tests need to control those independently of
/// `created_on`/`updated_on`.
fn merged_loc_record(
    repo: &str,
    pr_id: i64,
    user: &str,
    updated_on: &str,
    added: i64,
    removed: i64,
) -> PrRecord {
    let base = dated_record(repo, pr_id, user, "merged", updated_on, updated_on);
    PrRecord {
        scan: PrScanStats {
            lines_added: added,
            lines_removed: removed,
            ..base.scan
        },
        ..base
    }
}

#[test]
fn bucket_parse_accepts_week_and_month_only() {
    assert_eq!(Bucket::parse("week"), Some(Bucket::Week));
    assert_eq!(Bucket::parse("month"), Some(Bucket::Month));
    assert_eq!(Bucket::parse("day"), None);
    assert_eq!(Bucket::parse(""), None);
}

#[test]
fn week_range_walks_inclusive_and_handles_a_53_week_year() {
    // ISO week 2026-W01 starts Monday 2025-12-29; 2026 has 53 ISO
    // weeks (its Dec 31 is a Thursday), so the week after 2026-W52 is
    // 2026-W53, not 2027-W01 -- this is the case a naive "52 weeks a
    // year" arithmetic walk would get wrong.
    assert_eq!(
        week_range("2026-W52", "2027-W01"),
        vec!["2026-W52", "2026-W53", "2027-W01"]
    );
}

#[test]
fn week_range_returns_empty_on_unparsable_input() {
    assert!(week_range("not-a-week", "2026-W02").is_empty());
    assert!(week_range("2026-W54", "2026-W55").is_empty());
}

#[tokio::test]
async fn loc_trends_is_empty_with_no_merged_prs() {
    let pool = test_pool().await;
    replace_prs(
        &pool,
        "aevainc",
        &[dated_record(
            "eve",
            1,
            "Alice",
            "open",
            "2026-01-10T00:00:00Z",
            "2026-01-10T00:00:00Z",
        )],
    )
    .await
    .unwrap();

    assert!(
        loc_trends(&pool, "aevainc", Bucket::Month)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn loc_trends_zero_fills_the_user_by_bucket_matrix() {
    let pool = test_pool().await;
    replace_prs(
        &pool,
        "aevainc",
        &[
            // Alice merges in January and March; Bob only in
            // February -- the matrix must still emit Alice's zero
            // row for February and Bob's zero rows for January/March.
            merged_loc_record("eve", 1, "Alice", "2026-01-15T00:00:00Z", 100, 10),
            merged_loc_record("eve", 2, "Bob", "2026-02-10T00:00:00Z", 50, 5),
            merged_loc_record("eve", 3, "Alice", "2026-03-01T00:00:00Z", 20, 2),
        ],
    )
    .await
    .unwrap();

    let rows = loc_trends(&pool, "aevainc", Bucket::Month).await.unwrap();
    assert_eq!(rows.len(), 6, "3 months x 2 users");

    let find = |bucket: &str, user: &str| {
        rows.iter()
            .find(|r| r.bucket == bucket && r.user_name == user)
            .expect("missing row for bucket/user")
    };
    assert_eq!(find("2026-01", "Alice").lines_added, 100);
    assert_eq!(find("2026-01", "Bob").lines_added, 0);
    assert_eq!(find("2026-02", "Bob").lines_added, 50);
    assert_eq!(find("2026-02", "Alice").lines_added, 0);
    assert_eq!(find("2026-03", "Alice").lines_added, 20);
    assert_eq!(find("2026-03", "Alice").lines_removed, 2);
}

#[tokio::test]
async fn loc_trends_ignores_open_and_closed_prs() {
    let pool = test_pool().await;
    replace_prs(
        &pool,
        "aevainc",
        &[
            merged_loc_record("eve", 1, "Alice", "2026-01-15T00:00:00Z", 100, 10),
            {
                let base = dated_record(
                    "eve",
                    2,
                    "Alice",
                    "closed",
                    "2026-01-16T00:00:00Z",
                    "2026-01-16T00:00:00Z",
                );
                PrRecord {
                    scan: PrScanStats {
                        lines_added: 999,
                        lines_removed: 999,
                        ..base.scan
                    },
                    ..base
                }
            },
        ],
    )
    .await
    .unwrap();

    let rows = loc_trends(&pool, "aevainc", Bucket::Month).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].lines_added, 100);
}

#[tokio::test]
async fn loc_trends_sums_multiple_merged_prs_in_the_same_bucket() {
    let pool = test_pool().await;
    replace_prs(
        &pool,
        "aevainc",
        &[
            merged_loc_record("eve", 1, "Alice", "2026-01-05T00:00:00Z", 100, 10),
            merged_loc_record("eve", 2, "Alice", "2026-01-25T00:00:00Z", 50, 5),
        ],
    )
    .await
    .unwrap();

    let rows = loc_trends(&pool, "aevainc", Bucket::Month).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].lines_added, 150);
    assert_eq!(rows[0].lines_removed, 15);
}

#[tokio::test]
async fn loc_trends_buckets_by_iso_week_when_requested() {
    let pool = test_pool().await;
    replace_prs(
        &pool,
        "aevainc",
        &[
            // 2026-01-05 is a Monday, ISO week 2026-W02.
            merged_loc_record("eve", 1, "Alice", "2026-01-05T00:00:00Z", 100, 0),
            // 2026-01-12 is the following Monday, ISO week 2026-W03.
            merged_loc_record("eve", 2, "Alice", "2026-01-12T00:00:00Z", 10, 0),
        ],
    )
    .await
    .unwrap();

    let rows = loc_trends(&pool, "aevainc", Bucket::Week).await.unwrap();
    let buckets: Vec<&str> = rows.iter().map(|r| r.bucket.as_str()).collect();
    assert_eq!(buckets, vec!["2026-W02", "2026-W03"]);
}

/// Phase 7 Tier 2: `update_weighted_loc_json` overwrites only the one
/// targeted row's `weighted_loc_json`, leaving every other column
/// (and every other row) untouched -- unlike `replace_prs`, which
/// truncates+reinserts a whole workspace's `prs` rows wholesale.
#[tokio::test]
async fn update_weighted_loc_json_overwrites_only_the_targeted_row() {
    let pool = test_pool().await;
    replace_prs(
        &pool,
        "aevainc",
        &[
            record("eve", 1, "Alice", "merged", 20),
            record("eve", 2, "Bob", "merged", 5),
        ],
    )
    .await
    .unwrap();

    update_weighted_loc_json(
        &pool,
        "aevainc",
        "eve",
        1,
        Some(r#"{"status":"complete","points_added":9.0}"#),
    )
    .await
    .unwrap();

    let row1 = get_pr(&pool, "aevainc", "eve", 1).await.unwrap().unwrap();
    assert_eq!(
        row1.scan.weighted_loc_json.as_deref(),
        Some(r#"{"status":"complete","points_added":9.0}"#)
    );
    // Untouched sibling row, and the targeted row's other fields.
    let row2 = get_pr(&pool, "aevainc", "eve", 2).await.unwrap().unwrap();
    assert!(row2.scan.weighted_loc_json.is_none());
    assert_eq!(row1.identity.user_name, "Alice");
    assert_eq!(row1.scan.lines_added, 20);
}

/// `None` clears a previously-set `weighted_loc_json` back to
/// "unscored" -- see the function's own doc comment for why this path
/// is kept symmetrical even though no production caller exercises it
/// today.
#[tokio::test]
async fn update_weighted_loc_json_with_none_clears_the_column() {
    let pool = test_pool().await;
    let mut pr = record("eve", 1, "Alice", "merged", 20);
    pr.scan.weighted_loc_json = Some(r#"{"status":"complete"}"#.to_string());
    replace_prs(&pool, "aevainc", &[pr]).await.unwrap();

    update_weighted_loc_json(&pool, "aevainc", "eve", 1, None)
        .await
        .unwrap();

    let row = get_pr(&pool, "aevainc", "eve", 1).await.unwrap().unwrap();
    assert!(row.scan.weighted_loc_json.is_none());
}

/// A targeted `(workspace, repo, pr_id)` that doesn't exist is simply a
/// no-op `UPDATE` matching zero rows -- not an error -- mirroring
/// `sqlx`'s own semantics for an `UPDATE` whose `WHERE` clause matches
/// nothing.
#[tokio::test]
async fn update_weighted_loc_json_on_an_unknown_pr_is_a_harmless_no_op() {
    let pool = test_pool().await;
    update_weighted_loc_json(&pool, "aevainc", "eve", 999, Some("{}"))
        .await
        .unwrap();
    assert!(
        get_pr(&pool, "aevainc", "eve", 999)
            .await
            .unwrap()
            .is_none()
    );
}

/// Phase 7 Tier 2 ("save as defaults"): `insert_weights_audit` appends
/// one append-only row per call -- repeated saves for the same
/// workspace accumulate rather than overwrite, so "who changed this and
/// when" stays fully reconstructable (`0006_add_weights_audit.sql`'s own
/// doc comment).
#[tokio::test]
async fn insert_weights_audit_appends_one_row_per_call() {
    let pool = test_pool().await;
    insert_weights_audit(
        &pool,
        "aevainc",
        "alice",
        "2026-01-03T00:00:00Z",
        r#"{"buckets":{"bucket_low":0.2}}"#,
    )
    .await
    .unwrap();
    insert_weights_audit(
        &pool,
        "aevainc",
        "bob",
        "2026-01-04T00:00:00Z",
        r#"{"buckets":{"bucket_low":0.3}}"#,
    )
    .await
    .unwrap();

    #[derive(sqlx::FromRow)]
    struct AuditRow {
        updated_by: String,
        updated_at: String,
        weights_json: String,
    }
    let rows: Vec<AuditRow> = sqlx::query_as(
        "SELECT updated_by, updated_at, weights_json FROM weights_audit \
         WHERE workspace = ? ORDER BY updated_at",
    )
    .bind("aevainc")
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].updated_by, "alice");
    assert_eq!(rows[0].updated_at, "2026-01-03T00:00:00Z");
    assert_eq!(rows[0].weights_json, r#"{"buckets":{"bucket_low":0.2}}"#);
    assert_eq!(rows[1].updated_by, "bob");
    assert_eq!(rows[1].updated_at, "2026-01-04T00:00:00Z");
    assert_eq!(rows[1].weights_json, r#"{"buckets":{"bucket_low":0.3}}"#);
}

/// Audit rows are scoped per `workspace`, same posture as every other
/// table here (`replace_prs_does_not_touch_other_workspaces`) -- a save
/// in one workspace must never show up when querying another's trail.
#[tokio::test]
async fn weights_audit_scopes_to_one_workspace() {
    let pool = test_pool().await;
    insert_weights_audit(&pool, "ws-a", "alice", "2026-01-03T00:00:00Z", "{}")
        .await
        .unwrap();

    let rows_b: Vec<(String,)> =
        sqlx::query_as("SELECT updated_by FROM weights_audit WHERE workspace = ?")
            .bind("ws-b")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert!(rows_b.is_empty());

    let rows_a: Vec<(String,)> =
        sqlx::query_as("SELECT updated_by FROM weights_audit WHERE workspace = ?")
            .bind("ws-a")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(rows_a.len(), 1);
}

#[tokio::test]
async fn loc_trends_scopes_to_one_workspace() {
    let pool = test_pool().await;
    replace_prs(
        &pool,
        "ws-a",
        &[merged_loc_record(
            "eve",
            1,
            "Alice",
            "2026-01-10T00:00:00Z",
            100,
            0,
        )],
    )
    .await
    .unwrap();

    assert!(
        loc_trends(&pool, "ws-b", Bucket::Month)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        loc_trends(&pool, "ws-a", Bucket::Month)
            .await
            .unwrap()
            .len(),
        1
    );
}
