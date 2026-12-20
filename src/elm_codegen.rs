//! Dev-only: generates `frontend/elm/src/Generated/Types.elm` from the
//! Rust wire-format structs via `elm_rs`
//! (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 1 task 4). Invoked
//! manually via the `gen-elm-types` subcommand (`cargo run --features
//! elm_codegen -- gen-elm-types`, wrapped by `scripts/gen-elm-types.sh`);
//! never run as part of a normal scan/report/dashboard build. Unlike the
//! JavaScript produced by `build.rs`, these generated Elm source files
//! are committed and regenerated when the Rust wire formats change.
//!
//! `rows::Row`/`rows::WeightedLocInfo`/`rows::WeightedLocBreakdown` can't
//! derive `elm_rs`'s traits directly: all three transitively carry a
//! `#[serde(flatten)]` field, which `elm_rs` 0.2.3 doesn't support (its own
//! docs list `flatten` under "Planned", not yet implemented). Separately,
//! `rows::ModuleInfo` can't derive them directly either: its `module`
//! field is an Elm reserved word, and `elm_rs` emits the Rust field
//! identifier verbatim as the Elm record field name, so `module` itself
//! would make the generated `Generated/Types.elm` fail to parse (caught
//! only by actually running `elm make` against it -- `Main.elm` doesn't
//! import `Generated.Types`, so the pre-commit hook's Elm build can't
//! catch this on its own).
//! `Row`/`WeightedLocInfo`/`WeightedLocBreakdown`/`ModuleInfo` below are
//! parallel, codegen-only mirrors of those four (deliberately reusing
//! the same names -- they live in this module only, never imported
//! alongside the real `rows::` types, and it keeps the generated Elm code
//! free of an artificial naming suffix). Every field name/type matches the
//! real struct's actual JSON wire shape exactly (cross-checked against
//! `rows.rs`'s struct definitions), so `elm_rs`'s derived decoder reads
//! the same JSON the production code actually emits. These mirrors still
//! derive `elm_rs`'s traits -- the decoder body itself is machine-
//! generated, nothing here hand-writes one (Phase 1 exit criteria:
//! "no hand-maintained decoder for any `RawScoringGrid`-adjacent type").
//! Each mirror also derives `serde::Serialize` (never actually invoked at
//! runtime -- these types are only ever introspected by `elm_rs`'s derive
//! macros): `elm_rs`'s own `#[serde(rename = ...)]` field-rename support is
//! gated on the `serde` helper attribute being registered, which only
//! happens when a `serde` derive (`Serialize` or `Deserialize`) is also
//! present on the struct, so a bare `#[serde(rename = ...)]` with no
//! `serde` derive present is a hard compile error, not a silent no-op.
#![allow(dead_code)] // every field below exists only for elm_rs's derive macros to introspect; never constructed on the Rust side.

use anyhow::{Context, Result};
use elm_rs::{Elm, ElmDecode};
use serde::Serialize;
use std::fs;
use std::path::PathBuf;

/// Flatten-free mirror of `rows::WeightedLocBreakdown` -- see this
/// module's doc comment. Grouped in the same order as
/// `WeightedLocBreakdown`'s own `#[serde(flatten)]` fields (`WlbRollup`,
/// `NoveltyBucketPoints`, `ArtifactBucketPoints`, `RawScoringGrid`,
/// `RawScoringGridByShape`, `NeutralContentGrid`) for easy side-by-side
/// comparison with `rows.rs`; JSON decoding is keyed by field name, not
/// position, so this grouping is documentation only.
#[derive(Elm, ElmDecode, Serialize)]
struct WeightedLocBreakdown {
    // WlbRollup
    added_points: f64,
    removed_points: f64,
    // NoveltyBucketPoints
    formatting_points: f64,
    low_points: f64,
    medium_low_points: f64,
    medium_high_points: f64,
    high_points: f64,
    move_points: f64,
    copy_points: f64,
    new_points: f64,
    // ArtifactBucketPoints
    production_points: f64,
    test_points: f64,
    comment_points: f64,
    doc_points: f64,
    traceability_points: f64,
    traceability_added_removed_count: f64,
    traceability_relocated_count: f64,
    // RawScoringGrid
    formatting_production: f64,
    formatting_test: f64,
    formatting_comment: f64,
    formatting_doc: f64,
    low_production: f64,
    low_test: f64,
    low_comment: f64,
    low_doc: f64,
    medium_low_production: f64,
    medium_low_test: f64,
    medium_low_comment: f64,
    medium_low_doc: f64,
    medium_high_production: f64,
    medium_high_test: f64,
    medium_high_comment: f64,
    medium_high_doc: f64,
    high_production: f64,
    high_test: f64,
    high_comment: f64,
    high_doc: f64,
    move_production: f64,
    move_test: f64,
    move_comment: f64,
    move_doc: f64,
    copy_production: f64,
    copy_test: f64,
    copy_comment: f64,
    copy_doc: f64,
    new_production: f64,
    new_test: f64,
    new_comment: f64,
    new_doc: f64,
    // RawScoringGridByShape
    formatting_plain_production: f64,
    formatting_plain_test: f64,
    formatting_plain_comment: f64,
    formatting_plain_doc: f64,
    formatting_branch_production: f64,
    formatting_branch_test: f64,
    formatting_branch_comment: f64,
    formatting_branch_doc: f64,
    formatting_nested_production: f64,
    formatting_nested_test: f64,
    formatting_nested_comment: f64,
    formatting_nested_doc: f64,
    low_plain_production: f64,
    low_plain_test: f64,
    low_plain_comment: f64,
    low_plain_doc: f64,
    low_branch_production: f64,
    low_branch_test: f64,
    low_branch_comment: f64,
    low_branch_doc: f64,
    low_nested_production: f64,
    low_nested_test: f64,
    low_nested_comment: f64,
    low_nested_doc: f64,
    medium_low_plain_production: f64,
    medium_low_plain_test: f64,
    medium_low_plain_comment: f64,
    medium_low_plain_doc: f64,
    medium_low_branch_production: f64,
    medium_low_branch_test: f64,
    medium_low_branch_comment: f64,
    medium_low_branch_doc: f64,
    medium_low_nested_production: f64,
    medium_low_nested_test: f64,
    medium_low_nested_comment: f64,
    medium_low_nested_doc: f64,
    medium_high_plain_production: f64,
    medium_high_plain_test: f64,
    medium_high_plain_comment: f64,
    medium_high_plain_doc: f64,
    medium_high_branch_production: f64,
    medium_high_branch_test: f64,
    medium_high_branch_comment: f64,
    medium_high_branch_doc: f64,
    medium_high_nested_production: f64,
    medium_high_nested_test: f64,
    medium_high_nested_comment: f64,
    medium_high_nested_doc: f64,
    high_plain_production: f64,
    high_plain_test: f64,
    high_plain_comment: f64,
    high_plain_doc: f64,
    high_branch_production: f64,
    high_branch_test: f64,
    high_branch_comment: f64,
    high_branch_doc: f64,
    high_nested_production: f64,
    high_nested_test: f64,
    high_nested_comment: f64,
    high_nested_doc: f64,
    move_plain_production: f64,
    move_plain_test: f64,
    move_plain_comment: f64,
    move_plain_doc: f64,
    move_branch_production: f64,
    move_branch_test: f64,
    move_branch_comment: f64,
    move_branch_doc: f64,
    move_nested_production: f64,
    move_nested_test: f64,
    move_nested_comment: f64,
    move_nested_doc: f64,
    copy_plain_production: f64,
    copy_plain_test: f64,
    copy_plain_comment: f64,
    copy_plain_doc: f64,
    copy_branch_production: f64,
    copy_branch_test: f64,
    copy_branch_comment: f64,
    copy_branch_doc: f64,
    copy_nested_production: f64,
    copy_nested_test: f64,
    copy_nested_comment: f64,
    copy_nested_doc: f64,
    new_plain_production: f64,
    new_plain_test: f64,
    new_plain_comment: f64,
    new_plain_doc: f64,
    new_branch_production: f64,
    new_branch_test: f64,
    new_branch_comment: f64,
    new_branch_doc: f64,
    new_nested_production: f64,
    new_nested_test: f64,
    new_nested_comment: f64,
    new_nested_doc: f64,
    // NeutralContentGrid
    formatting_neutral_comment: f64,
    formatting_neutral_doc: f64,
    formatting_neutral_code: f64,
    low_neutral_comment: f64,
    low_neutral_doc: f64,
    low_neutral_code: f64,
    medium_low_neutral_comment: f64,
    medium_low_neutral_doc: f64,
    medium_low_neutral_code: f64,
    medium_high_neutral_comment: f64,
    medium_high_neutral_doc: f64,
    medium_high_neutral_code: f64,
    high_neutral_comment: f64,
    high_neutral_doc: f64,
    high_neutral_code: f64,
    move_neutral_comment: f64,
    move_neutral_doc: f64,
    move_neutral_code: f64,
    copy_neutral_comment: f64,
    copy_neutral_doc: f64,
    copy_neutral_code: f64,
    new_neutral_comment: f64,
    new_neutral_doc: f64,
    new_neutral_code: f64,
    // WeightedLocBreakdown's own trailing (non-flattened) fields
    moved_lines: u64,
    moved_lines_cross_pr: u64,
    copied_lines: u64,
    pr_touched_lines: u64,
}

/// Flatten-free mirror of `rows::PerFileBreakdown` -- `path` plus
/// `WeightedLocBreakdown`'s own fields inlined verbatim (same reasoning
/// as `WeightedLocBreakdown`'s own mirror above: `elm_rs` 0.2.3 can't
/// derive through a `#[serde(flatten)]` field).
#[derive(Elm, ElmDecode, Serialize)]
struct PerFileBreakdown {
    path: String,
    // WeightedLocBreakdown, flattened
    added_points: f64,
    removed_points: f64,
    formatting_points: f64,
    low_points: f64,
    medium_low_points: f64,
    medium_high_points: f64,
    high_points: f64,
    move_points: f64,
    copy_points: f64,
    new_points: f64,
    production_points: f64,
    test_points: f64,
    comment_points: f64,
    doc_points: f64,
    traceability_points: f64,
    traceability_added_removed_count: f64,
    traceability_relocated_count: f64,
    formatting_production: f64,
    formatting_test: f64,
    formatting_comment: f64,
    formatting_doc: f64,
    low_production: f64,
    low_test: f64,
    low_comment: f64,
    low_doc: f64,
    medium_low_production: f64,
    medium_low_test: f64,
    medium_low_comment: f64,
    medium_low_doc: f64,
    medium_high_production: f64,
    medium_high_test: f64,
    medium_high_comment: f64,
    medium_high_doc: f64,
    high_production: f64,
    high_test: f64,
    high_comment: f64,
    high_doc: f64,
    move_production: f64,
    move_test: f64,
    move_comment: f64,
    move_doc: f64,
    copy_production: f64,
    copy_test: f64,
    copy_comment: f64,
    copy_doc: f64,
    new_production: f64,
    new_test: f64,
    new_comment: f64,
    new_doc: f64,
    formatting_plain_production: f64,
    formatting_plain_test: f64,
    formatting_plain_comment: f64,
    formatting_plain_doc: f64,
    formatting_branch_production: f64,
    formatting_branch_test: f64,
    formatting_branch_comment: f64,
    formatting_branch_doc: f64,
    formatting_nested_production: f64,
    formatting_nested_test: f64,
    formatting_nested_comment: f64,
    formatting_nested_doc: f64,
    low_plain_production: f64,
    low_plain_test: f64,
    low_plain_comment: f64,
    low_plain_doc: f64,
    low_branch_production: f64,
    low_branch_test: f64,
    low_branch_comment: f64,
    low_branch_doc: f64,
    low_nested_production: f64,
    low_nested_test: f64,
    low_nested_comment: f64,
    low_nested_doc: f64,
    medium_low_plain_production: f64,
    medium_low_plain_test: f64,
    medium_low_plain_comment: f64,
    medium_low_plain_doc: f64,
    medium_low_branch_production: f64,
    medium_low_branch_test: f64,
    medium_low_branch_comment: f64,
    medium_low_branch_doc: f64,
    medium_low_nested_production: f64,
    medium_low_nested_test: f64,
    medium_low_nested_comment: f64,
    medium_low_nested_doc: f64,
    medium_high_plain_production: f64,
    medium_high_plain_test: f64,
    medium_high_plain_comment: f64,
    medium_high_plain_doc: f64,
    medium_high_branch_production: f64,
    medium_high_branch_test: f64,
    medium_high_branch_comment: f64,
    medium_high_branch_doc: f64,
    medium_high_nested_production: f64,
    medium_high_nested_test: f64,
    medium_high_nested_comment: f64,
    medium_high_nested_doc: f64,
    high_plain_production: f64,
    high_plain_test: f64,
    high_plain_comment: f64,
    high_plain_doc: f64,
    high_branch_production: f64,
    high_branch_test: f64,
    high_branch_comment: f64,
    high_branch_doc: f64,
    high_nested_production: f64,
    high_nested_test: f64,
    high_nested_comment: f64,
    high_nested_doc: f64,
    move_plain_production: f64,
    move_plain_test: f64,
    move_plain_comment: f64,
    move_plain_doc: f64,
    move_branch_production: f64,
    move_branch_test: f64,
    move_branch_comment: f64,
    move_branch_doc: f64,
    move_nested_production: f64,
    move_nested_test: f64,
    move_nested_comment: f64,
    move_nested_doc: f64,
    copy_plain_production: f64,
    copy_plain_test: f64,
    copy_plain_comment: f64,
    copy_plain_doc: f64,
    copy_branch_production: f64,
    copy_branch_test: f64,
    copy_branch_comment: f64,
    copy_branch_doc: f64,
    copy_nested_production: f64,
    copy_nested_test: f64,
    copy_nested_comment: f64,
    copy_nested_doc: f64,
    new_plain_production: f64,
    new_plain_test: f64,
    new_plain_comment: f64,
    new_plain_doc: f64,
    new_branch_production: f64,
    new_branch_test: f64,
    new_branch_comment: f64,
    new_branch_doc: f64,
    new_nested_production: f64,
    new_nested_test: f64,
    new_nested_comment: f64,
    new_nested_doc: f64,
    formatting_neutral_comment: f64,
    formatting_neutral_doc: f64,
    formatting_neutral_code: f64,
    low_neutral_comment: f64,
    low_neutral_doc: f64,
    low_neutral_code: f64,
    medium_low_neutral_comment: f64,
    medium_low_neutral_doc: f64,
    medium_low_neutral_code: f64,
    medium_high_neutral_comment: f64,
    medium_high_neutral_doc: f64,
    medium_high_neutral_code: f64,
    high_neutral_comment: f64,
    high_neutral_doc: f64,
    high_neutral_code: f64,
    move_neutral_comment: f64,
    move_neutral_doc: f64,
    move_neutral_code: f64,
    copy_neutral_comment: f64,
    copy_neutral_doc: f64,
    copy_neutral_code: f64,
    new_neutral_comment: f64,
    new_neutral_doc: f64,
    new_neutral_code: f64,
    moved_lines: u64,
    moved_lines_cross_pr: u64,
    copied_lines: u64,
    pr_touched_lines: u64,
}

/// Mirror of `rows::WeightedLocInfo`, redirecting `breakdown` at
/// `WeightedLocBreakdown` above; every other field matches
/// `rows::WeightedLocInfo` exactly.
#[derive(Elm, Serialize)]
struct WeightedLocInfo {
    status: String,
    points_added: Option<f64>,
    points_removed: Option<f64>,
    breakdown: Option<WeightedLocBreakdown>,
    per_file: Vec<PerFileBreakdown>,
}

// Existing hosted report snapshots predate `per_file`. Keep those reports
// readable without mutating their stored JSON or accepting invalid file data.
impl ElmDecode for WeightedLocInfo {
    fn decoder_type() -> String {
        "weightedLocInfoDecoder".into()
    }

    fn decoder_definition() -> Option<String> {
        Some(
            r#"weightedLocInfoDecoder : Json.Decode.Decoder WeightedLocInfo
weightedLocInfoDecoder =
    Json.Decode.map5 WeightedLocInfo
        (Json.Decode.field "status" Json.Decode.string)
        (Json.Decode.field "points_added" (Json.Decode.nullable Json.Decode.float))
        (Json.Decode.field "points_removed" (Json.Decode.nullable Json.Decode.float))
        (Json.Decode.field "breakdown" (Json.Decode.nullable weightedLocBreakdownDecoder))
        (Json.Decode.maybe (Json.Decode.field "per_file" Json.Decode.value)
            |> Json.Decode.andThen
                (\raw ->
                    case raw of
                        Nothing ->
                            Json.Decode.succeed []

                        Just _ ->
                            Json.Decode.field "per_file" (Json.Decode.list perFileBreakdownDecoder)
                )
        )
"#
            .into(),
        )
    }
}

/// Mirror of `rows::ModuleInfo` -- see this module's doc comment. `module`
/// is renamed to `module_info` here (with a `#[serde(rename)]` back to the
/// real `"module"` wire name) so the Elm field name avoids the reserved
/// word while the generated decoder still reads the `"module"` JSON key
/// the real `rows::ModuleInfo` actually serializes.
#[derive(Elm, ElmDecode, Serialize)]
struct ModuleInfo {
    #[serde(rename = "module")]
    module_info: String,
    prs: u64,
    file_count: u64,
    delivered: crate::rows::ModuleEffortTotals,
    closed: crate::rows::ModuleEffortTotals,
    no_activity: bool,
}

/// Mirror of `rows::Row`, redirecting `weighted_loc` at
/// `WeightedLocInfo` above and `module` at `ModuleInfo` above (same
/// reserved-word reasoning as `ModuleInfo`'s own mirror); every other
/// field reuses the real `rows`/`comments`/`stats` types directly (none
/// of them flatten or collide with a reserved word).
#[derive(Elm, ElmDecode, Serialize)]
struct Row {
    identity: crate::rows::PrIdentity,
    counts: crate::rows::RowLineCounts,
    summary: Option<crate::rows::SummaryTotals>,
    file: Option<crate::rows::FileInfo>,
    #[serde(rename = "module")]
    module_info: Option<ModuleInfo>,
    monthly_trend: Option<crate::rows::MonthlyTrendInfo>,
    loc_velocity: Option<crate::rows::LocVelocityInfo>,
    churn: Option<crate::rows::ChurnInfo>,
    weighted_loc: Option<WeightedLocInfo>,
}

/// Mirror of `dashboard::store::PrIdentity` (Phase 6, board page) --
/// `Dashboard`-prefixed (unlike `WeightedLocBreakdown`'s/`ModuleInfo`'s
/// mirrors above) because the real `rows::PrIdentity` already claims
/// the unprefixed Elm type name with a different shape; `elm_rs` has no
/// type-level rename, only `#[serde(rename)]` for fields, so the two
/// can't share a name in one generated module. This module is never
/// compiled together with `src/dashboard/` (the `elm_codegen` Cargo
/// feature doesn't imply `dashboard`, deliberately -- see this module's
/// doc comment on why codegen stays independent of the sqlx/tokio/axum
/// dependency chain), so these are hand-kept mirrors, not a direct
/// `crate::dashboard::store` import; cross-check field names/types
/// against `store.rs` by hand when either side changes.
#[derive(Elm, ElmDecode, Serialize)]
struct DashboardPrIdentity {
    repo: String,
    pr_id: i64,
    user_name: String,
    title: String,
    pr_url: String,
}

/// Mirror of `dashboard::store::PrLifecycle` -- see `DashboardPrIdentity`'s
/// doc comment for why this is prefixed/hand-mirrored.
#[derive(Elm, ElmDecode, Serialize)]
struct DashboardPrLifecycle {
    created_on: String,
    pr_state: String,
    updated_on: String,
}

/// Mirror of `dashboard::store::PrScanStats` -- see `DashboardPrIdentity`'s
/// doc comment for why this is prefixed/hand-mirrored. `weighted_loc`
/// reuses `WeightedLocInfo` above (already registered as a decoder for
/// `Row`'s own `weighted_loc` field) rather than introducing a second
/// mirror -- the real `PrScanStats::weighted_loc_json`'s raw-JSON-
/// passthrough (de)serializers mean its JSON wire shape under the
/// `"weighted_loc"` key is a real nested object matching
/// `rows::WeightedLocInfo` exactly (`None` -> JSON `null`), not the
/// double-encoded string the Rust field's own `_json` name suggests --
/// see that field's doc comment in `dashboard::store`.
#[derive(Elm, ElmDecode, Serialize)]
struct DashboardPrScanStats {
    lines_added: i64,
    lines_removed: i64,
    scanned_at: String,
    weighted_loc: Option<WeightedLocInfo>,
}

/// Mirror of `dashboard::store::PrOverlay` -- see `DashboardPrIdentity`'s
/// doc comment for why this is prefixed/hand-mirrored. Every field is
/// `Option` (absent override row serializes as all-`null`, not an
/// absent/omitted `overlay` key -- it's a `LEFT JOIN`, always present).
#[derive(Elm, ElmDecode, Serialize)]
struct DashboardPrOverlay {
    status_text: Option<String>,
    status_color: Option<String>,
    remarks: Option<String>,
    override_updated_by: Option<String>,
    override_updated_at: Option<String>,
}

/// Mirror of `dashboard::store::DashboardPrRow` -- the shape `GET /` and
/// `GET /api/prs` (Phase 6 board page) actually return; no name
/// collision at this top level, so it keeps its real name unprefixed.
/// Decode-only: the Elm dashboard never re-serializes a whole row, only
/// the small `status_text`/`status_color`/`remarks` subset `PATCH
/// /api/prs/{...}` takes, which is simple enough to hand-encode in Elm
/// directly rather than round-tripping it through codegen.
#[derive(Elm, ElmDecode, Serialize)]
struct DashboardPrRow {
    workspace: String,
    identity: DashboardPrIdentity,
    lifecycle: DashboardPrLifecycle,
    scan: DashboardPrScanStats,
    overlay: DashboardPrOverlay,
}

/// Writes `frontend/elm/src/Generated/Types.elm` and returns `Ok(())` on
/// success -- the `gen-elm-types` subcommand's entire implementation
/// (`cli::Command::GenElmTypes`, dispatched from `main.rs`).
pub(crate) fn generate() -> Result<()> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let out_dir = manifest_dir.join("frontend/elm/src/Generated");
    fs::create_dir_all(&out_dir).context("creating frontend/elm/src/Generated")?;
    let out_file = out_dir.join("Types.elm");

    let mut target: Vec<u8> = Vec::new();
    elm_rs::export!("Generated.Types", &mut target, {
        // `EffortWeights` and its sub-structs round-trip (the dashboard
        // serves them for Elm-side editing, then deserializes an edited
        // copy back), so they need both directions.
        encoders: [
            crate::weighted_loc::EffortWeights,
            crate::weighted_loc::BucketWeights,
            crate::weighted_loc::MoveDetectParams,
            crate::weighted_loc::CrossPrMoveDetectParams,
            crate::weighted_loc::CopyDetectParams,
            crate::weighted_loc::ComplexityWeights,
            crate::weighted_loc::ContentFactors,
            crate::weighted_loc::TraceabilityConfig,
        ],
        // `Row` and everything under it are Rust -> JSON -> Elm only
        // (the dashboard never reads a `Row` back from the Elm side), so
        // decode-only.
        decoders: [
            crate::weighted_loc::EffortWeights,
            crate::weighted_loc::BucketWeights,
            crate::weighted_loc::MoveDetectParams,
            crate::weighted_loc::CrossPrMoveDetectParams,
            crate::weighted_loc::CopyDetectParams,
            crate::weighted_loc::ComplexityWeights,
            crate::weighted_loc::ContentFactors,
            crate::weighted_loc::TraceabilityConfig,
            crate::rows::RowType,
            crate::rows::PrIdentity,
            crate::rows::LineTotal,
            crate::rows::BreakdownCounts,
            crate::rows::RowLineCounts,
            crate::rows::EffortTotals,
            crate::rows::SummaryTotals,
            crate::rows::FileInfo,
            crate::rows::ModuleEffortTotals,
            ModuleInfo,
            crate::rows::MonthlyTrendInfo,
            crate::rows::LocVelocityInfo,
            crate::rows::ChurnInfo,
            crate::stats::LineDelta,
            crate::comments::LineCounts,
            WeightedLocBreakdown,
            PerFileBreakdown,
            WeightedLocInfo,
            Row,
            DashboardPrIdentity,
            DashboardPrLifecycle,
            DashboardPrScanStats,
            DashboardPrOverlay,
            DashboardPrRow,
        ],
        queries: [],
        query_fields: [],
    })
    .context("elm_rs::export! failed")?;

    let mut output = String::from_utf8(target).context("elm_rs output wasn't valid UTF-8")?;
    // Older published report snapshots don't carry these weights yet.
    for field in ["polyspace_justification_weight", "ctc_justification_weight"] {
        let decoder = format!("Json.Decode.field \"{field}\" (Json.Decode.float)");
        output = output.replace(
            &decoder,
            &format!("Json.Decode.oneOf [ {decoder}, Json.Decode.succeed 1 ]"),
        );
    }
    fs::write(&out_file, output).with_context(|| format!("writing {}", out_file.display()))?;
    println!("wrote {}", out_file.display());
    Ok(())
}
