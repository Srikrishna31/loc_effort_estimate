#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::weighted_loc::{
    ArtifactTotals, Bucket, BucketWeights, ByShapeRawSplit, CategoryTotals, ComparisonMode,
    FileScoringTotals, MoveConfidence, MoveDetectParams, NeutralContentSplit, RawContentSplit,
    SpanOrigin, WeightedLocSummary,
};
use std::collections::HashMap as StdHashMap;

fn diff(lines: &[&str]) -> String {
    let mut s = lines.join("\n");
    s.push('\n');
    s
}

fn input(diff_text: &str) -> DiffAnalysisInput {
    DiffAnalysisInput {
        diff_text: diff_text.to_string(),
        source_commit_hash: "abc123".to_string(),
        dest_commit_hash: "def456".to_string(),
        comparison_mode: ComparisonMode::DirectDiff,
        original_snapshots: StdHashMap::new(),
        completeness: super::super::InputCompleteness::default(),
    }
}

fn fixtures() -> (
    CommentStyleTable,
    ComplexityStyleTable,
    CompiledTagPatterns,
    ExcludeMatcher,
    ExcludeMatcher,
    EffortWeights,
) {
    (
        CommentStyleTable::built_in(),
        ComplexityStyleTable::built_in(),
        CompiledTagPatterns::new(&[]).unwrap(),
        ExcludeMatcher::new(&[]).unwrap(),
        ExcludeMatcher::new(&[]).unwrap(),
        EffortWeights::default(),
    )
}

#[test]
fn nested_polyspace_and_both_ctc_forms_score_separately_from_code() {
    let (cs, cx, tags, test_m, excl_m, mut weights) = fixtures();
    weights.traceability.polyspace_justification_weight = 2.0;
    weights.traceability.ctc_justification_weight = 0.5;
    let lines = [
        "// polyspace-begin RULE_OUTER",
        "// outer rationale",
        "// polyspace-begin RULE_INNER",
        "// inner rationale",
        "int wrapped = 1;",
        "// polyspace-end RULE_INNER",
        "// still in the outer rationale",
        "// polyspace-end RULE_OUTER",
        "// CTC++ Justify False >> |",
        "// branch cannot be forced",
        "",
        "// Coverage: allocation failure cannot be forced.",
        "#ifdef __CTC__",
        "#pragma CTC SKIP",
        "#endif",
        "int still_code = 2;",
        "#ifdef __CTC__",
        "#pragma CTC ENDSKIP",
        "#endif",
        "// ordinary comment",
    ];
    let mut patch = format!(
        "diff --git a/a.cc b/a.cc\nnew file mode 100644\n--- /dev/null\n+++ b/a.cc\n@@ -0,0 +1,{} @@\n",
        lines.len()
    );
    for line in lines {
        patch.push('+');
        patch.push_str(line);
        patch.push('\n');
    }
    let summary = score_pr_diff(&input(&patch), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    let totals = summary.result.by_artifact.justifications;
    assert_eq!((totals.polyspace_lines, totals.ctc_lines), (7, 9));
    assert_eq!((totals.polyspace_points, totals.ctc_points), (14.0, 4.5));
    let code_only = diff(&[
        "diff --git a/a.cc b/a.cc",
        "new file mode 100644",
        "--- /dev/null",
        "+++ b/a.cc",
        "@@ -0,0 +1,3 @@",
        "+int wrapped = 1;",
        "+int still_code = 2;",
        "+// ordinary comment",
    ]);
    let code = score_pr_diff(&input(&code_only), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.result.added_points, code.result.added_points);
    assert_eq!(summary.result.by_artifact.comment, code.result.by_artifact.comment);
}

#[test]
fn empty_diff_text_returns_empty_summary_not_error() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let summary = score_pr_diff(&input(""), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.result.added_points, 0.0);
    assert_eq!(summary.result.removed_points, 0.0);
    assert!(summary.result.by_category.is_empty());
    assert!(summary.provenance.evidence.is_empty());
}

#[test]
fn extracts_multiple_moves_from_one_rewritten_block() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let routine = |name: &str| {
        [
            format!("int {name}(int input) {{"),
            format!("    int {name}_scaled = input * 3;"),
            format!("    int {name}_offset = {name}_scaled + 2;"),
            format!("    if ({name}_offset > 7) {{"),
            format!("        return {name}_offset;"),
            "    }".into(),
            format!("    return {name}_scaled;"),
            "}".into(),
        ]
    };
    let a = routine("alpha");
    let b = routine("bravo");
    let mut patch = String::from(
        "diff --git a/main.c b/main.c\n--- a/main.c\n+++ b/main.c\n@@ -1,16 +1 @@\n",
    );
    for line in a.iter().chain(&b) {
        patch.push_str(&format!("-{line}\n"));
    }
    patch.push_str("+int dispatch(void) { return alpha(1) + bravo(2); }\n");
    for (path, code) in [("alpha.c", a), ("bravo.c", b)] {
        patch.push_str(&format!(
            "diff --git a/{path} b/{path}\nnew file mode 100644\n--- /dev/null\n+++ b/{path}\n@@ -0,0 +1,9 @@\n+#include \"common.h\"\n"
        ));
        for line in code {
            patch.push_str(&format!("+{line}\n"));
        }
    }
    let score = score_pr_diff(&input(&patch), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(score.result.by_category[&Bucket::Move].unit_count, 2);
    for path in ["alpha.c", "bravo.c"] {
        let evidence = score
            .provenance
            .evidence
            .iter()
            .find(|e| e.path == path && e.bucket == Bucket::Move)
            .unwrap();
        assert_eq!(evidence.line_range, (2, 9));
        assert_eq!(evidence.move_pairing.as_ref().unwrap().other_path, "main.c");
    }
    assert!(score.result.per_file["main.c"].added_points > 0.0);
    assert_eq!(score.result.removed_points, 0.0);
    assert_eq!(score.metadata.pr_touched_lines, 19);
    let moved = score.result.by_category[&Bucket::Move].points;
    assert!(moved > 0.0 && score.result.added_points > moved);
}

#[test]
fn diff_without_git_header_is_unparsable() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let err = score_pr_diff(
        &input("not a real diff\n"),
        &cs,
        &cx,
        &tags,
        &test_m,
        &excl_m,
        &weights,
    )
    .unwrap_err();
    assert!(matches!(err, WeightedLocError::UnparsableDiff { .. }));
}

#[test]
fn excluded_file_is_dropped_and_counted_not_scored() {
    let (cs, cx, tags, test_m, weights) = (
        CommentStyleTable::built_in(),
        ComplexityStyleTable::built_in(),
        CompiledTagPatterns::new(&[]).unwrap(),
        ExcludeMatcher::new(&[]).unwrap(),
        EffortWeights::default(),
    );
    let excl_m = ExcludeMatcher::new(&["vendor/**".to_string()]).unwrap();
    let d = diff(&[
        "diff --git a/vendor/lib.c b/vendor/lib.c",
        "--- a/vendor/lib.c",
        "+++ b/vendor/lib.c",
        "@@ -1,2 +1,2 @@",
        "-int a = 1;",
        "+int a = 22222;",
        " int b;",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(
        summary.metadata.excluded_counts.generated_or_vendored_files,
        1
    );
    assert_eq!(summary.result.added_points, 0.0);
    assert!(summary.provenance.evidence.is_empty());
}

#[test]
fn mixed_edit_block_scores_into_a_bucket_with_evidence() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,2 +1,2 @@",
        "-int a = 1;",
        "+int a = 222222222;",
        " int b;",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.provenance.evidence.len(), 1);
    assert!(summary.result.added_points > 0.0);
    assert_eq!(summary.result.removed_points, 0.0);
    assert!(
        summary
            .result
            .by_category
            .contains_key(&summary.provenance.evidence[0].bucket)
    );
}

#[test]
fn pure_insertion_scores_as_new_bucket_with_evidence() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,1 +1,2 @@",
        " int b;",
        "+int totally_new_function_body_marker = 99;",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.provenance.evidence.len(), 1);
    assert_eq!(summary.provenance.evidence[0].bucket, Bucket::New);
    assert!(summary.result.added_points > 0.0);
    assert_eq!(summary.result.removed_points, 0.0);
}

#[test]
fn pure_deletion_scores_as_removed_points_with_no_evidence_row() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,2 +1,1 @@",
        "-int totally_removed_function_body_marker = 99;",
        " int b;",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert!(summary.provenance.evidence.is_empty());
    assert_eq!(summary.result.added_points, 0.0);
    assert!(summary.result.removed_points > 0.0);
}

#[test]
fn unresolved_spans_capture_unmatched_new_and_old_leftovers() {
    // Both blocks are well under `move_min_tokens` (10), so Stage 2 never
    // even attempts to match them to each other -- both land `TooSmall`
    // and must flow into `metadata.unresolved_spans` (Step 1 of
    // `CROSS_PR_MOVE_DETECTION_PLAN.md`), not just score-and-discard.
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,1 +1,2 @@",
        " int b;",
        "+int totally_new_function_body_marker = 99;",
        "diff --git a/g.c b/g.c",
        "--- a/g.c",
        "+++ b/g.c",
        "@@ -1,2 +1,1 @@",
        "-int totally_removed_function_body_marker = 99;",
        " int b;",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.metadata.unresolved_spans.len(), 2);

    let new_span = summary
        .metadata
        .unresolved_spans
        .iter()
        .find(|s| s.origin == SpanOrigin::New)
        .expect("new-origin span present");
    assert_eq!(new_span.file_path, "f.c");
    assert_eq!(new_span.bucket, Some(Bucket::New));
    assert!(new_span.charged_points > 0.0);
    assert_eq!(new_span.charged_points, summary.result.added_points);
    assert!(!new_span.tokens.is_empty());

    let old_span = summary
        .metadata
        .unresolved_spans
        .iter()
        .find(|s| s.origin == SpanOrigin::Old)
        .expect("old-origin span present");
    assert_eq!(old_span.file_path, "g.c");
    assert_eq!(old_span.bucket, None);
    assert!(old_span.charged_points > 0.0);
    assert_eq!(old_span.charged_points, summary.result.removed_points);
    assert!(!old_span.tokens.is_empty());
}

#[test]
fn pure_to_pure_exact_move_scores_bucket_move_with_pairing() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    // A 12+-distinct-token function body, deleted from a.c and
    // inserted verbatim into b.c -- clears move_min_tokens/
    // move_min_distinct_tokens and matches exactly.
    let d = diff(&[
        "diff --git a/a.c b/a.c",
        "--- a/a.c",
        "+++ a/a.c",
        "@@ -1,2 +1,1 @@",
        "-int compute(int alpha, int beta) { return alpha + beta; }",
        " int unrelated_anchor_line;",
        "diff --git a/b.c b/b.c",
        "--- a/b.c",
        "+++ a/b.c",
        "@@ -1,1 +1,2 @@",
        " int another_unrelated_anchor;",
        "+int compute(int alpha, int beta) { return alpha + beta; }",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    let move_rows: Vec<_> = summary
        .provenance
        .evidence
        .iter()
        .filter(|e| e.bucket == Bucket::Move)
        .collect();
    assert_eq!(move_rows.len(), 1);
    let pairing = move_rows[0]
        .move_pairing
        .as_ref()
        .expect("move has pairing");
    assert_eq!(pairing.other_path, "a.c");
    assert_eq!(move_rows[0].path, "b.c");
    assert_eq!(
        pairing.other_pr_id, None,
        "in-PR move has no other PR to point at"
    );
    assert_eq!(pairing.other_repo, None);
    assert!(
        summary.result.removed_points == 0.0
            || summary.result.removed_points < summary.result.added_points
    );
    // Raw magnitude: one line matched/reused (the moved function
    // body on its new-side span); pr_touched_lines counts both the
    // a.c deletion and the b.c insertion -- see `types.rs`'s
    // `moved_lines`/`pr_touched_lines` doc.
    assert_eq!(summary.metadata.moved_lines, 1);
    assert_eq!(
        summary.metadata.moved_lines_cross_pr, 0,
        "Stage 2's in-PR match must never attribute to the cross-PR pass"
    );
    assert_eq!(summary.metadata.pr_touched_lines, 2);
}

#[test]
fn traceability_added_tag_counts_once_into_by_artifact() {
    let (cs, cx, test_m, excl_m, weights) = (
        CommentStyleTable::built_in(),
        ComplexityStyleTable::built_in(),
        ExcludeMatcher::new(&[]).unwrap(),
        ExcludeMatcher::new(&[]).unwrap(),
        EffortWeights::default(),
    );
    let tags = CompiledTagPatterns::new(&["REQ-\\d+".to_string()]).unwrap();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,1 +1,2 @@",
        " int b;",
        "+// REQ-42 implements the thing",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(
        summary.result.by_artifact.traceability,
        weights.traceability.traceability_weight
    );
    assert_eq!(
        summary.result.by_artifact.traceability_added_removed_count, 1.0,
        "one Added-tag occurrence must count once into the raw \
         Added/Updated/Removed count (dynamic-weights panel's \
         client-side recompute replays this against a live \
         traceability_weight slider)"
    );
    assert_eq!(
        summary.result.by_artifact.traceability_relocated_count, 0.0,
        "no Relocated occurrence here, so the relocated count must stay zero"
    );
}

#[test]
fn traceability_id_changed_in_test_name_counts_once() {
    let (cs, cx, _, _, excl_m, weights) = fixtures();
    let tests = ExcludeMatcher::new(&["test_*.cc".into()]).unwrap();
    let tags = CompiledTagPatterns::new(&[r"MPB_SWUnitVerTest_\d+".into()]).unwrap();
    let d = diff(&[
        "diff --git a/test_angle.cc b/test_angle.cc",
        "--- a/test_angle.cc",
        "+++ b/test_angle.cc",
        "@@ -1,2 +1,2 @@",
        "-TEST(Angle, Empty_MPB_SWUnitVerTest_1008) {",
        "+TEST(Angle, Empty_MPB_SWUnitVerTest_545) {",
        " }",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &tests, &excl_m, &weights).unwrap();
    let file = &summary.result.per_file["test_angle.cc"];
    for artifact in [&summary.result.by_artifact, &file.by_artifact] {
        assert_eq!(artifact.traceability_added_removed_count, 1.0);
        assert_eq!(
            artifact.traceability,
            weights.traceability.traceability_weight
        );
        assert!(artifact.test > 0.0);
    }
}

#[test]
fn config_fingerprint_changes_when_weights_change() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,1 +1,2 @@",
        " int b;",
        "+int x = 1;",
    ]);
    let summary_a = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    let mut other_weights = weights.clone();
    other_weights.buckets.bucket_new = 0.5;
    let summary_b = score_pr_diff(
        &input(&d),
        &cs,
        &cx,
        &tags,
        &test_m,
        &excl_m,
        &other_weights,
    )
    .unwrap();
    assert_ne!(
        summary_a.provenance.config_fingerprint,
        summary_b.provenance.config_fingerprint
    );
}

#[test]
fn matching_limited_budget_surfaces_in_limitations_and_excluded_counts() {
    let (cs, cx, tags, test_m, excl_m, _) = fixtures();
    let weights = EffortWeights {
        move_detect: MoveDetectParams {
            move_candidate_budget: 1,
            ..MoveDetectParams::default()
        },
        ..EffortWeights::default()
    };
    // Two old/new pairs, both eligible for approximate matching but
    // distinct enough to force at least one comparison beyond a
    // budget of 1.
    let d = diff(&[
        "diff --git a/a.c b/a.c",
        "--- a/a.c",
        "+++ a/a.c",
        "@@ -1,1 +1,0 @@",
        "-int compute_alpha(int x, int y) { return x - y; }",
        "diff --git a/b.c b/b.c",
        "--- a/b.c",
        "+++ a/b.c",
        "@@ -1,0 +1,1 @@",
        "+int compute_beta(int x, int y) { return x + y; }",
        "diff --git a/c.c b/c.c",
        "--- a/c.c",
        "+++ a/c.c",
        "@@ -1,0 +1,1 @@",
        "+int compute_gamma(int x, int y) { return x * y; }",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    if summary.metadata.excluded_counts.matching_limited_units > 0 {
        assert!(!summary.metadata.limitations.is_empty());
    }
}

#[test]
fn new_file_contributes_a_known_zero_original_count() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/f.py b/f.py",
        "new file mode 100644",
        "--- /dev/null",
        "+++ b/f.py",
        "@@ -0,0 +1,2 @@",
        "+def foo():",
        "+    return 1",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.metadata.raw_counts.original_lines, Some(0));
    assert_eq!(summary.metadata.baseline_scope.files_with_known_original, 1);
    assert_eq!(
        summary.metadata.baseline_scope.files_with_unknown_original,
        0
    );
}

#[test]
fn deleted_file_contributes_a_known_zero_final_count() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/f.py b/f.py",
        "deleted file mode 100644",
        "--- a/f.py",
        "+++ /dev/null",
        "@@ -1,2 +0,0 @@",
        "-def foo():",
        "-    return 1",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.metadata.raw_counts.final_lines, Some(0));
}

#[test]
fn modified_file_without_a_snapshot_has_unknown_original() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,2 +1,2 @@",
        "-int a = 1;",
        "+int a = 2;",
        " int b;",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.metadata.raw_counts.original_lines, None);
    assert_eq!(summary.metadata.baseline_scope.files_with_known_original, 0);
    assert_eq!(
        summary.metadata.baseline_scope.files_with_unknown_original,
        1
    );
    // No fetch was ever attempted for this test input -- "unknown" is
    // not the same thing as "a recorded failure".
    assert!(
        summary
            .metadata
            .completeness
            .snapshot_fetch_failed_paths
            .is_empty()
    );
}

#[test]
fn modified_file_with_a_snapshot_sums_into_original_lines() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,2 +1,2 @@",
        "-int a = 1;",
        "+int a = 2;",
        " int b;",
    ]);
    let mut in_ = input(&d);
    in_.original_snapshots
        .insert("f.c".to_string(), Some("line1\nline2\nline3\n".to_string()));
    let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.metadata.raw_counts.original_lines, Some(3));
    assert_eq!(summary.metadata.baseline_scope.files_with_known_original, 1);
    assert_eq!(
        summary.metadata.baseline_scope.files_with_unknown_original,
        0
    );
}

#[test]
fn pure_rename_with_known_snapshot_scores_as_bucket_move() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/old.c b/new.c",
        "similarity index 100%",
        "rename from old.c",
        "rename to new.c",
    ]);
    let mut in_ = input(&d);
    in_.original_snapshots.insert(
        "old.c".to_string(),
        Some("int compute(int alpha, int beta) { return alpha + beta; }\n".to_string()),
    );
    let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    let move_rows: Vec<_> = summary
        .provenance
        .evidence
        .iter()
        .filter(|e| e.bucket == Bucket::Move)
        .collect();
    assert_eq!(move_rows.len(), 1);
    assert_eq!(move_rows[0].path, "new.c");
    let pairing = move_rows[0]
        .move_pairing
        .as_ref()
        .expect("move has pairing");
    assert_eq!(pairing.other_path, "old.c");
    assert_eq!(pairing.confidence, MoveConfidence::VerifiedRelocation);
    assert!((move_rows[0].move_weight_scale() * weights.buckets.bucket_move - 0.01).abs() < 1e-9);
    assert!(summary.result.added_points > 0.0);
    assert!(summary.result.by_category.contains_key(&Bucket::Move));
    // Also folded into baseline counts, same as any other non-new/
    // non-deleted file (see the `files.extend` comment in
    // `score_pr_diff`).
    assert_eq!(summary.metadata.baseline_scope.files_with_known_original, 1);
    // Whole-file raw line count (one line of text, no trailing blank
    // beyond the final "\n") -- see `types.rs`'s `moved_lines` doc.
    assert_eq!(summary.metadata.moved_lines, 1);
    assert_eq!(summary.metadata.pr_touched_lines, 1);
}

#[test]
fn forwarding_relocation_aligns_against_destination_with_justifications_masked() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let original = (0..20)
        .map(|i| format!("int field_{i} = setting_{i} * factor_{i};"))
        .collect::<Vec<_>>()
        .join("\n");
    let destination = format!(
        "// polyspace-begin RULE\n// Existing invariant justifies the diagnostic.\n{original}\n// polyspace-end RULE"
    );
    let deleted = original.lines().map(|line| format!("-{line}\n")).collect::<String>();
    let added = destination.lines().map(|line| format!("+{line}\n")).collect::<String>();
    let patch = format!(
        "diff --git a/legacy.h b/legacy.h\n--- a/legacy.h\n+++ b/legacy.h\n@@ -1,20 +1 @@\n{deleted}+#include \"safe/legacy.h\"\n\
         diff --git a/safe/legacy.h b/safe/legacy.h\nnew file mode 100644\n--- /dev/null\n+++ b/safe/legacy.h\n@@ -0,0 +1,23 @@\n{added}"
    );
    let mut pr = input(&patch);
    pr.original_snapshots.insert("legacy.h".into(), Some(original));
    let result = score_pr_diff(&pr, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(result.metadata.moved_lines, 20);
    assert_eq!(result.result.removed_points, 0.0);
    assert_eq!(result.result.by_artifact.justifications.polyspace_lines, 3);
    assert!(result.provenance.evidence.iter().any(|e| {
        e.move_pairing.as_ref().is_some_and(|pair| pair.confidence == MoveConfidence::VerifiedRelocation)
            && e.line_range == (3, 22)
    }));
    assert_per_file_sums_reconcile(&result);
}

#[test]
fn moved_implementation_with_a_forwarding_stub_is_scored_once() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let original = (0..20)
        .map(|i| format!("int field_{i} = setting_{i} * factor_{i};\n"))
        .collect::<String>();
    let moved = original.replacen("setting_7", "updated_setting", 1);
    let prefixed = |text: &str, prefix: char| {
        text.lines()
            .map(|line| format!("{prefix}{line}\n"))
            .collect::<String>()
    };
    let d = format!(
        "diff --git a/legacy.h b/legacy.h\n--- a/legacy.h\n+++ b/legacy.h\n@@ -1,20 +1,2 @@\n{}+#include \"safe/legacy.h\"\n+using LegacyAlias = SafeType;\n\
         diff --git a/safe/legacy.h b/safe/legacy.h\n--- /dev/null\n+++ b/safe/legacy.h\n@@ -0,0 +1,20 @@\n{}",
        prefixed(&original, '-'),
        prefixed(&moved, '+'),
    );
    let mut verified = input(&d);
    verified
        .original_snapshots
        .insert("legacy.h".into(), Some(original.clone()));
    let score = |input: &DiffAnalysisInput| {
        score_pr_diff(input, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap()
    };
    let result = score(&verified);
    let old = &result.result.per_file["legacy.h"];
    let new = &result.result.per_file["safe/legacy.h"];
    assert_eq!(old.by_category[&Bucket::New].points, 0.6);
    assert!((new.by_category[&Bucket::Move].points - 0.139).abs() < 1e-9);
    assert_eq!(new.by_category[&Bucket::High].points, 0.1);
    // Both PR and file What-if calculations use this grid. They must
    // reconstruct the verified rate with the ordinary Move coefficient.
    assert!(
        (new.raw_grid[&Bucket::Move].production * weights.buckets.bucket_move - 0.139).abs() < 1e-9
    );
    assert_eq!(result.result.removed_points, 0.0);
    assert_eq!(result.metadata.moved_lines, 20);
    assert_eq!(result.metadata.copied_lines, 0);
    assert_per_file_sums_reconcile(&result);
    assert!(result.provenance.evidence.iter().any(|e| {
        e.bucket == Bucket::Move
            && e.move_pairing
                .as_ref()
                .is_some_and(|pair| pair.other_path == "legacy.h")
    }));
    assert!(
        !result
            .metadata
            .unresolved_spans
            .iter()
            .any(|s| s.file_path == "safe/legacy.h")
    );

    // A stale snapshot must not get the verified forwarding-stub rate.
    // Exact subranges can still be established independently from the diff.
    verified.original_snapshots.insert(
        "legacy.h".into(),
        Some(original.replacen("setting_0", "stale", 1)),
    );
    let fallback = score(&verified);
    assert!(fallback.result.added_points > result.result.added_points);
    assert_eq!(fallback.metadata.moved_lines, 12);
    assert!(fallback.provenance.evidence.iter().all(|e| {
        e.move_pairing
            .as_ref()
            .is_none_or(|pair| pair.confidence == MoveConfidence::Exact)
    }));
    assert_eq!(
        fallback.metadata.raw_counts.added,
        result.metadata.raw_counts.added
    );
    assert_eq!(
        fallback.metadata.raw_counts.removed,
        result.metadata.raw_counts.removed
    );

    let unrelated = (0..20)
        .map(|i| format!("void action_{i}() {{ execute_{i}(); }}\n"))
        .collect::<String>();
    let mut wrong_target = input(&d.replace(&prefixed(&moved, '+'), &prefixed(&unrelated, '+')));
    wrong_target
        .original_snapshots
        .insert("legacy.h".into(), Some(original));
    assert_eq!(score(&wrong_target).metadata.moved_lines, 0);
}

#[test]
fn rename_with_a_trivial_edit_credits_the_untouched_majority_as_move() {
    // A real-world "migration" rename is rarely byte-identical -- it
    // typically also updates something file-local like an import
    // path or package declaration to match the new location. The
    // instant a rename carries *any* hunk, git emits `--- `/`+++ `
    // lines and `diff_blocks.rs` routes it through the ordinary
    // `FileBaseline`/`ReplaceBlock` path instead of `PureRenameFile`
    // (see its own doc comment, ~line 276), so Step D's whole-file
    // credit never fires, and Step B's cross-file move-matching
    // doesn't either (this is a *single* file with one old/new path
    // pair, not two separate files' spans to pair up). Step D2
    // covers exactly this case: `old_path != path` on the
    // `FileBaseline` is itself proof of identity, so the 19
    // untouched lines (never part of any `ReplaceBlock`) are
    // credited as `Bucket::Move`, leaving the one literally-changed
    // import line to ordinary edit scoring.
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let old_lines: Vec<String> = (1..=20)
        .map(|i| {
            if i == 1 {
                "#include \"old/pkg/util.h\"".to_string()
            } else {
                format!("int line_{i};")
            }
        })
        .collect();
    let mut new_lines = old_lines.clone();
    new_lines[0] = "#include \"new/pkg/util.h\"".to_string();
    let original_text = format!("{}\n", old_lines.join("\n"));

    let mut diff_lines = vec![
        "diff --git a/old/pkg/mod.c b/new/pkg/mod.c".to_string(),
        "rename from old/pkg/mod.c".to_string(),
        "rename to new/pkg/mod.c".to_string(),
        "--- a/old/pkg/mod.c".to_string(),
        "+++ b/new/pkg/mod.c".to_string(),
        "@@ -1,20 +1,20 @@".to_string(),
        format!("-{}", old_lines[0]),
        format!("+{}", new_lines[0]),
    ];
    diff_lines.extend(old_lines[1..].iter().map(|l| format!(" {l}")));
    let d = diff(&diff_lines.iter().map(String::as_str).collect::<Vec<_>>());

    let mut in_ = input(&d);
    in_.original_snapshots
        .insert("old/pkg/mod.c".to_string(), Some(original_text));
    let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

    // 19 lines moved (untouched majority, Step D2) + the 1 edited
    // import line (Step C) = all 20 lines of the file accounted for.
    assert_eq!(summary.metadata.moved_lines, 19);
    assert_eq!(summary.metadata.pr_touched_lines, 20);
    assert!(summary.result.by_category.contains_key(&Bucket::Move));
}

#[test]
fn pure_rename_without_snapshot_scores_zero_but_counts_as_unknown_baseline() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/old.c b/new.c",
        "similarity index 100%",
        "rename from old.c",
        "rename to new.c",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.result.added_points, 0.0);
    assert!(summary.provenance.evidence.is_empty());
    assert_eq!(
        summary.metadata.baseline_scope.files_with_unknown_original,
        1
    );
}

#[test]
fn pure_rename_matching_exclude_pattern_is_dropped_and_counted() {
    let (cs, cx, tags, test_m, weights) = (
        CommentStyleTable::built_in(),
        ComplexityStyleTable::built_in(),
        CompiledTagPatterns::new(&[]).unwrap(),
        ExcludeMatcher::new(&[]).unwrap(),
        EffortWeights::default(),
    );
    let excl_m = ExcludeMatcher::new(&["vendor/**".to_string()]).unwrap();
    let d = diff(&[
        "diff --git a/old.c b/vendor/new.c",
        "similarity index 100%",
        "rename from old.c",
        "rename to vendor/new.c",
    ]);
    let mut in_ = input(&d);
    in_.original_snapshots
        .insert("old.c".to_string(), Some("int a = 1;\n".to_string()));
    let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.result.added_points, 0.0);
    assert!(summary.provenance.evidence.is_empty());
    assert_eq!(
        summary.metadata.excluded_counts.generated_or_vendored_files,
        1
    );
}

#[test]
fn renamed_file_snapshot_is_looked_up_by_old_path() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/old.c b/new.c",
        "--- a/old.c",
        "+++ b/new.c",
        "@@ -1,1 +1,1 @@",
        "-int a = 1;",
        "+int a = 2;",
    ]);
    let mut in_ = input(&d);
    in_.original_snapshots
        .insert("old.c".to_string(), Some("x\ny\n".to_string()));
    let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.metadata.raw_counts.original_lines, Some(2));
    assert_eq!(summary.metadata.baseline_scope.files_with_known_original, 1);
}

#[test]
fn a_failed_snapshot_fetch_is_recorded_in_completeness() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,2 +1,2 @@",
        "-int a = 1;",
        "+int a = 2;",
        " int b;",
    ]);
    let mut in_ = input(&d);
    in_.original_snapshots.insert("f.c".to_string(), None);
    let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(
        summary.metadata.baseline_scope.files_with_unknown_original,
        1
    );
    assert_eq!(
        summary.metadata.completeness.snapshot_fetch_failed_paths,
        vec!["f.c".to_string()]
    );
}

#[test]
fn excluded_file_never_counted_in_baseline_scope() {
    let (cs, cx, tags, test_m, weights) = (
        CommentStyleTable::built_in(),
        ComplexityStyleTable::built_in(),
        CompiledTagPatterns::new(&[]).unwrap(),
        ExcludeMatcher::new(&[]).unwrap(),
        EffortWeights::default(),
    );
    let excl_m = ExcludeMatcher::new(&["vendor/**".to_string()]).unwrap();
    let d = diff(&[
        "diff --git a/vendor/lib.c b/vendor/lib.c",
        "--- a/vendor/lib.c",
        "+++ b/vendor/lib.c",
        "@@ -1,2 +1,2 @@",
        "-int a = 1;",
        "+int a = 22222;",
        " int b;",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.metadata.baseline_scope.files_with_known_original, 0);
    assert_eq!(
        summary.metadata.baseline_scope.files_with_unknown_original,
        0
    );
}

/// Confirms the token-level classification from
/// `tokenize/c_family.rs`'s
/// `type_suffix_is_a_single_identifier_token_change` carries through
/// the full `score_pr_diff` pipeline: a type-suffix rename (`uint32`
/// -> `uint32_t`) inside an otherwise-unchanged function signature is
/// a single-token replace against a long unchanged token stream, so
/// its `edit_fraction` lands in the cheapest nonzero bucket, not
/// `High`/`New`. This only proves the low-bucket classification --
/// it is not itself an effort estimate; the legend's "not an effort
/// estimate" disclaimer (tested separately in `src/emit/legend.rs`)
/// is what prevents this low-bucket score from being read as "low
/// effort".
#[test]
fn type_suffix_edit_scores_as_low_change_end_to_end() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,2 +1,2 @@",
        "-uint32 compute(uint32 a, uint32 b) { return a + b; }",
        "+uint32_t compute(uint32 a, uint32 b) { return a + b; }",
        " int unrelated_anchor;",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.provenance.evidence.len(), 1);
    let bucket = summary.provenance.evidence[0].bucket;
    assert_ne!(bucket, Bucket::High);
    assert_ne!(bucket, Bucket::New);
    assert_eq!(bucket, Bucket::Low);
    assert!(summary.result.added_points > 0.0);
}

/// `removed_content_weight` is the only weight that scales a pure
/// deletion's `removed_points` contribution (see
/// `score_unmatched_pure_span`'s `SpanOrigin::Old` arm) -- doubling
/// it on an otherwise-identical diff and weight set must double
/// `removed_points`, holding every other weight (and thus the
/// complexity multiplier) fixed.
#[test]
fn removed_points_scales_with_removed_content_weight() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,2 +1,1 @@",
        "-int totally_removed_function_body_marker = 99;",
        " int b;",
    ]);
    let base = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert!(base.result.removed_points > 0.0);

    let mut doubled = weights.clone();
    doubled.content.removed_content_weight = weights.content.removed_content_weight * 2.0;
    let scaled = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &doubled).unwrap();

    assert!((scaled.result.removed_points - 2.0 * base.result.removed_points).abs() < 1e-9);
}

/// The module doc's "Traceability/comment double-charge" note: a
/// line carrying a recorded traceability occurrence is excluded from
/// that same pass's Comment/Doc scoring, so it must not also land in
/// `by_artifact.comment`/`.doc` on top of its own flat
/// `traceability_weight` -- the other half of this invariant, that
/// the tag itself counts exactly once into `by_artifact.traceability`,
/// is `traceability_added_tag_counts_once_into_by_artifact` above.
/// Its share of the block's points is *not* dropped, though: with no
/// comment/doc content left to carve out of this single-line block,
/// it falls through to Production/Test like ordinary code, so this
/// block's own Production + Test + Comment + Doc still reconciles to
/// its Added Points exactly (see
/// `traceability_only_block_still_reconciles_to_added_points` below
/// for a case where that reconciliation used to break).
#[test]
fn traceability_line_is_not_also_charged_as_comment_or_doc() {
    let (cs, cx, test_m, excl_m, weights) = (
        CommentStyleTable::built_in(),
        ComplexityStyleTable::built_in(),
        ExcludeMatcher::new(&[]).unwrap(),
        ExcludeMatcher::new(&[]).unwrap(),
        EffortWeights::default(),
    );
    let tags = CompiledTagPatterns::new(&["REQ-\\d+".to_string()]).unwrap();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,1 +1,2 @@",
        " int b;",
        "+// REQ-42 implements the thing",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(
        summary.result.by_artifact.traceability,
        weights.traceability.traceability_weight
    );
    assert_eq!(summary.result.by_artifact.comment, 0.0);
    assert_eq!(summary.result.by_artifact.doc, 0.0);
    assert!(
        (summary.result.by_artifact.production - summary.result.added_points).abs() < 1e-9,
        "the tagged line's own share of block_points has nowhere else to go but \
         Production (no comment/doc content left in this single-line block), so it \
         must equal this block's Added Points exactly, not 0.0"
    );
}

/// `by_category`'s per-bucket `points` are already the fully-weighted
/// contribution folded into `added_points` (every `added_points +=
/// points` site in `score_pr_diff`'s Step A/B updates the matching
/// `by_category` entry with that exact same `points` value), so
/// summing `by_category` across a PR touching several distinct
/// buckets must reproduce `added_points` exactly.
#[test]
fn by_category_rollup_reproduces_added_points_total() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/a.c b/a.c",
        "--- a/a.c",
        "+++ a/a.c",
        "@@ -1,2 +1,2 @@",
        "-int a = 1;",
        "+int a = 222222222;",
        " int unrelated_anchor_one;",
        "diff --git a/b.c b/b.c",
        "--- a/b.c",
        "+++ b/b.c",
        "@@ -1,1 +1,2 @@",
        " int unrelated_anchor_two;",
        "+int totally_new_function_body_marker = 99;",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert!(summary.result.by_category.len() >= 2);
    let category_sum: f64 = summary.result.by_category.values().map(|t| t.points).sum();
    assert!((category_sum - summary.result.added_points).abs() < 1e-9);
}

/// Two files scored in one PR: the test-path file's content lands
/// under `by_artifact.test`, the production-path file's content
/// lands under `by_artifact.production`, and scoring them together
/// reproduces exactly the same per-artifact totals and the same
/// summed `added_points` as scoring each file alone -- no
/// cross-file double-counting from scoring them in one pass.
#[test]
fn mixed_test_and_production_files_score_independently_with_no_double_count() {
    let (cs, cx, tags, excl_m, weights) = (
        CommentStyleTable::built_in(),
        ComplexityStyleTable::built_in(),
        CompiledTagPatterns::new(&[]).unwrap(),
        ExcludeMatcher::new(&[]).unwrap(),
        EffortWeights::default(),
    );
    let test_m = ExcludeMatcher::new(&["*_test.*".to_string()]).unwrap();

    let prod_lines = [
        "diff --git a/src/calc.c b/src/calc.c",
        "--- a/src/calc.c",
        "+++ b/src/calc.c",
        "@@ -1,2 +1,2 @@",
        "-int x = 1;",
        "+int x = 222222222;",
        " int unrelated_anchor_one;",
    ];
    let test_lines = [
        "diff --git a/src/calc_test.c b/src/calc_test.c",
        "--- a/src/calc_test.c",
        "+++ b/src/calc_test.c",
        "@@ -1,2 +1,2 @@",
        "-int y = 5;",
        "+int y = 5555555555;",
        " int unrelated_anchor_two;",
    ];
    let mut combined_lines: Vec<&str> = prod_lines.to_vec();
    combined_lines.extend_from_slice(&test_lines);

    let d_prod = diff(&prod_lines);
    let d_test = diff(&test_lines);
    let d_combined = diff(&combined_lines);

    let prod_only =
        score_pr_diff(&input(&d_prod), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    let test_only =
        score_pr_diff(&input(&d_test), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    let combined = score_pr_diff(
        &input(&d_combined),
        &cs,
        &cx,
        &tags,
        &test_m,
        &excl_m,
        &weights,
    )
    .unwrap();

    assert!(combined.result.by_artifact.production > 0.0);
    assert!(combined.result.by_artifact.test > 0.0);
    assert_eq!(
        combined.result.by_artifact.production,
        prod_only.result.by_artifact.production
    );
    assert_eq!(
        combined.result.by_artifact.test,
        test_only.result.by_artifact.test
    );
    assert!(
        (combined.result.added_points
            - (prod_only.result.added_points + test_only.result.added_points))
            .abs()
            < 1e-9
    );
}

/// `ALGORITHM_VERSION` 4's core invariant: Production/Test/Comment/
/// Doc Pts strictly partition Added Points, across every scoring
/// path (ordinary mixed edits, pure insertions, pure renames, and
/// rename+edit's Step D2), not just the simple single-bucket case.
#[test]
fn production_test_comment_doc_pts_sum_to_added_points() {
    let (cs, cx, tags, excl_m, weights) = (
        CommentStyleTable::built_in(),
        ComplexityStyleTable::built_in(),
        CompiledTagPatterns::new(&[]).unwrap(),
        ExcludeMatcher::new(&[]).unwrap(),
        EffortWeights::default(),
    );
    let test_m = ExcludeMatcher::new(&["*_test.*".to_string()]).unwrap();

    let d = diff(&[
        "diff --git a/src/calc.c b/src/calc.c",
        "--- a/src/calc.c",
        "+++ b/src/calc.c",
        "@@ -1,2 +1,3 @@",
        "-int x = 1;",
        "+// what this does\n+int x = 222222222;",
        " int unrelated_anchor_one;",
        "diff --git a/src/calc_test.c b/src/calc_test.c",
        "--- a/src/calc_test.c",
        "+++ b/src/calc_test.c",
        "@@ -1,1 +1,2 @@",
        " int y = 5;",
        "+int z = 9;",
        "diff --git a/src/new_file.c b/src/new_file.c",
        "new file mode 100644",
        "--- /dev/null",
        "+++ b/src/new_file.c",
        "@@ -0,0 +1,2 @@",
        "+/// Doc comment.",
        "+int brand_new = 1;",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

    let by_artifact_total = summary.result.by_artifact.production
        + summary.result.by_artifact.test
        + summary.result.by_artifact.comment
        + summary.result.by_artifact.doc;
    assert!(
        (by_artifact_total - summary.result.added_points).abs() < 1e-9,
        "Production {} + Test {} + Comment {} + Doc {} = {} should equal Added Points {}",
        summary.result.by_artifact.production,
        summary.result.by_artifact.test,
        summary.result.by_artifact.comment,
        summary.result.by_artifact.doc,
        by_artifact_total,
        summary.result.added_points,
    );
    assert!(summary.result.by_artifact.production > 0.0);
    assert!(summary.result.by_artifact.test > 0.0);
}

/// `ALGORITHM_VERSION` 9's reinstated live multiplier (see
/// `apply_content_split`'s own doc comment): away from the shared `1.0`
/// default, `factor_production`/`factor_test` deliberately break
/// `production_test_comment_doc_pts_sum_to_added_points`'s own
/// invariant -- Production/Test Pts scale by the tuned factor while
/// Added Points (and Comment/Doc Pts) do not, so the four no longer sum
/// back to Added Points. That is this feature's whole point, not a
/// regression of the test just above.
#[test]
fn production_test_factor_away_from_default_breaks_the_sum_to_added_points_invariant() {
    let (cs, cx, tags, excl_m) = (
        CommentStyleTable::built_in(),
        ComplexityStyleTable::built_in(),
        CompiledTagPatterns::new(&[]).unwrap(),
        ExcludeMatcher::new(&[]).unwrap(),
    );
    let test_m = ExcludeMatcher::new(&["*_test.*".to_string()]).unwrap();
    let mut weights = EffortWeights::default();
    weights.content.factor_production = 2.0;
    weights.content.factor_test = 0.5;

    let d = diff(&[
        "diff --git a/src/calc.c b/src/calc.c",
        "--- a/src/calc.c",
        "+++ b/src/calc.c",
        "@@ -1,2 +1,3 @@",
        "-int x = 1;",
        "+// what this does\n+int x = 222222222;",
        " int unrelated_anchor_one;",
        "diff --git a/src/calc_test.c b/src/calc_test.c",
        "--- a/src/calc_test.c",
        "+++ b/src/calc_test.c",
        "@@ -1,1 +1,2 @@",
        " int y = 5;",
        "+int z = 9;",
        "diff --git a/src/new_file.c b/src/new_file.c",
        "new file mode 100644",
        "--- /dev/null",
        "+++ b/src/new_file.c",
        "@@ -0,0 +1,2 @@",
        "+/// Doc comment.",
        "+int brand_new = 1;",
    ]);

    let baseline = score_pr_diff(
        &input(&d),
        &cs,
        &cx,
        &tags,
        &test_m,
        &excl_m,
        &EffortWeights::default(),
    )
    .unwrap();
    let scaled = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

    // Added Points (and the underlying bucket/content routing that
    // produces it) never sees the multiplier -- only the two by_artifact
    // fields it is applied to post hoc do.
    assert!((scaled.result.added_points - baseline.result.added_points).abs() < 1e-9);
    assert!(
        (scaled.result.by_artifact.production - baseline.result.by_artifact.production * 2.0).abs()
            < 1e-9
    );
    assert!((scaled.result.by_artifact.test - baseline.result.by_artifact.test * 0.5).abs() < 1e-9);

    let by_artifact_total = scaled.result.by_artifact.production
        + scaled.result.by_artifact.test
        + scaled.result.by_artifact.comment
        + scaled.result.by_artifact.doc;
    assert!(
        (by_artifact_total - scaled.result.added_points).abs() > 1e-6,
        "Production {} + Test {} + Comment {} + Doc {} = {} must NOT equal Added Points {} \
         once factor_production/factor_test are tuned away from 1.0 -- that is the deliberate \
         effect of ALGORITHM_VERSION 9's live multiplier, not a reconciliation bug",
        scaled.result.by_artifact.production,
        scaled.result.by_artifact.test,
        scaled.result.by_artifact.comment,
        scaled.result.by_artifact.doc,
        by_artifact_total,
        scaled.result.added_points,
    );
}

/// `PR_FILE_LEVEL_CHARTS_PLAN.md` Phase B's regression-test requirement
/// (same flavor as `production_test_factor_away_from_default_breaks_the_sum_to_added_points_invariant`
/// just above): every entry in `ScoringResult::per_file` must sum back
/// to that PR's own PR-level totals, bit-for-bit, field for field --
/// `FileScoringTotals`'s own doc comment promises exactly this. Folds
/// every file's `FileScoringTotals` into one aggregate using the same
/// field shapes the PR-level totals use, then compares the aggregate
/// against `ScoringResult`/`ScoringMetadata` directly instead of
/// re-deriving expected numbers by hand, so this test can't drift from
/// whatever `credit_file_added_points`/`credit_file_removed_points` (and
/// the two correction passes) actually do.
fn merge_category_totals(
    acc: &mut StdHashMap<Bucket, CategoryTotals>,
    other: &StdHashMap<Bucket, CategoryTotals>,
) {
    for (bucket, totals) in other {
        let entry = acc.entry(*bucket).or_default();
        entry.points += totals.points;
        entry.unit_count += totals.unit_count;
    }
}

fn merge_raw_content_split(a: &mut RawContentSplit, b: &RawContentSplit) {
    a.production += b.production;
    a.test += b.test;
    a.comment += b.comment;
    a.doc += b.doc;
}

fn merge_raw_grid(
    acc: &mut StdHashMap<Bucket, RawContentSplit>,
    other: &StdHashMap<Bucket, RawContentSplit>,
) {
    for (bucket, split) in other {
        merge_raw_content_split(acc.entry(*bucket).or_default(), split);
    }
}

fn merge_raw_grid_by_shape(
    acc: &mut StdHashMap<Bucket, ByShapeRawSplit>,
    other: &StdHashMap<Bucket, ByShapeRawSplit>,
) {
    for (bucket, shape) in other {
        let entry = acc.entry(*bucket).or_default();
        merge_raw_content_split(&mut entry.plain, &shape.plain);
        merge_raw_content_split(&mut entry.branch, &shape.branch);
        merge_raw_content_split(&mut entry.nested, &shape.nested);
    }
}

fn merge_neutral_content_grid(
    acc: &mut StdHashMap<Bucket, NeutralContentSplit>,
    other: &StdHashMap<Bucket, NeutralContentSplit>,
) {
    for (bucket, split) in other {
        let entry = acc.entry(*bucket).or_default();
        entry.comment += split.comment;
        entry.doc += split.doc;
        entry.code += split.code;
    }
}

fn merge_artifact_totals(acc: &mut ArtifactTotals, other: &ArtifactTotals) {
    acc.production += other.production;
    acc.test += other.test;
    acc.comment += other.comment;
    acc.doc += other.doc;
    acc.traceability += other.traceability;
    acc.traceability_added_removed_count += other.traceability_added_removed_count;
    acc.traceability_relocated_count += other.traceability_relocated_count;
}

/// Asserts `summary.result.per_file` sums back to `summary.result`'s/
/// `summary.metadata`'s own PR-level totals, field for field, within
/// float epsilon (u64 counters compared exactly).
fn assert_per_file_sums_reconcile(summary: &WeightedLocSummary) {
    let result = &summary.result;
    let metadata = &summary.metadata;

    let mut agg = FileScoringTotals::default();
    for totals in result.per_file.values() {
        agg.added_points += totals.added_points;
        agg.removed_points += totals.removed_points;
        merge_category_totals(&mut agg.by_category, &totals.by_category);
        merge_artifact_totals(&mut agg.by_artifact, &totals.by_artifact);
        merge_raw_grid(&mut agg.raw_grid, &totals.raw_grid);
        merge_raw_grid_by_shape(&mut agg.raw_grid_by_shape, &totals.raw_grid_by_shape);
        merge_neutral_content_grid(&mut agg.neutral_content_grid, &totals.neutral_content_grid);
        agg.moved_lines += totals.moved_lines;
        agg.moved_lines_cross_pr += totals.moved_lines_cross_pr;
        agg.copied_lines += totals.copied_lines;
        agg.pr_touched_lines += totals.pr_touched_lines;
    }

    assert!((agg.added_points - result.added_points).abs() < 1e-9);
    assert!((agg.removed_points - result.removed_points).abs() < 1e-9);
    assert_eq!(agg.moved_lines, metadata.moved_lines);
    assert_eq!(agg.moved_lines_cross_pr, metadata.moved_lines_cross_pr);
    assert_eq!(agg.copied_lines, metadata.copied_lines);
    assert_eq!(agg.pr_touched_lines, metadata.pr_touched_lines);

    let buckets: std::collections::HashSet<Bucket> = result
        .by_category
        .keys()
        .chain(agg.by_category.keys())
        .copied()
        .collect();
    for bucket in buckets {
        let whole = result.by_category.get(&bucket).copied().unwrap_or_default();
        let summed = agg.by_category.get(&bucket).copied().unwrap_or_default();
        assert!(
            (whole.points - summed.points).abs() < 1e-9,
            "{bucket:?} points"
        );
        assert_eq!(whole.unit_count, summed.unit_count, "{bucket:?} unit_count");
    }

    assert!((result.by_artifact.production - agg.by_artifact.production).abs() < 1e-9);
    assert!((result.by_artifact.test - agg.by_artifact.test).abs() < 1e-9);
    assert!((result.by_artifact.comment - agg.by_artifact.comment).abs() < 1e-9);
    assert!((result.by_artifact.doc - agg.by_artifact.doc).abs() < 1e-9);
    assert!((result.by_artifact.traceability - agg.by_artifact.traceability).abs() < 1e-9);
    assert!(
        (result.by_artifact.traceability_added_removed_count
            - agg.by_artifact.traceability_added_removed_count)
            .abs()
            < 1e-9
    );
    assert!(
        (result.by_artifact.traceability_relocated_count
            - agg.by_artifact.traceability_relocated_count)
            .abs()
            < 1e-9
    );
}

#[test]
fn per_file_sums_reconcile_for_single_file_pr() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/a.c b/a.c",
        "--- a/a.c",
        "+++ a/a.c",
        "@@ -1,2 +1,2 @@",
        "-int a = 1;",
        "+int a = 222222222;",
        " int unrelated_anchor_one;",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.result.per_file.len(), 1);
    assert!(summary.result.per_file.contains_key("a.c"));
    assert_per_file_sums_reconcile(&summary);
}

#[test]
fn per_file_sums_reconcile_for_multi_file_pr() {
    let (cs, cx, tags, excl_m, weights) = (
        CommentStyleTable::built_in(),
        ComplexityStyleTable::built_in(),
        CompiledTagPatterns::new(&[]).unwrap(),
        ExcludeMatcher::new(&[]).unwrap(),
        EffortWeights::default(),
    );
    let test_m = ExcludeMatcher::new(&["*_test.*".to_string()]).unwrap();

    let d = diff(&[
        "diff --git a/src/calc.c b/src/calc.c",
        "--- a/src/calc.c",
        "+++ b/src/calc.c",
        "@@ -1,2 +1,3 @@",
        "-int x = 1;",
        "+// what this does\n+int x = 222222222;",
        " int unrelated_anchor_one;",
        "diff --git a/src/calc_test.c b/src/calc_test.c",
        "--- a/src/calc_test.c",
        "+++ b/src/calc_test.c",
        "@@ -1,1 +1,2 @@",
        " int y = 5;",
        "+int z = 9;",
        "diff --git a/src/new_file.c b/src/new_file.c",
        "new file mode 100644",
        "--- /dev/null",
        "+++ b/src/new_file.c",
        "@@ -0,0 +1,2 @@",
        "+/// Doc comment.",
        "+int brand_new = 1;",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.result.per_file.len(), 3);
    assert_per_file_sums_reconcile(&summary);
}

#[test]
fn per_file_sums_reconcile_for_pure_rename_pr() {
    // Step D's whole-file-rename path.
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/old.c b/new.c",
        "similarity index 100%",
        "rename from old.c",
        "rename to new.c",
    ]);
    let mut in_ = input(&d);
    in_.original_snapshots.insert(
        "old.c".to_string(),
        Some("int compute(int alpha, int beta) { return alpha + beta; }\n".to_string()),
    );
    let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.result.per_file.len(), 1);
    assert!(summary.result.per_file.contains_key("new.c"));
    assert_per_file_sums_reconcile(&summary);
}

#[test]
fn per_file_sums_reconcile_for_rename_with_trivial_edit_pr() {
    // Step D2's rename-with-edits untouched-majority path.
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let old_lines: Vec<String> = (1..=20)
        .map(|i| {
            if i == 1 {
                "#include \"old/pkg/util.h\"".to_string()
            } else {
                format!("int line_{i};")
            }
        })
        .collect();
    let mut new_lines = old_lines.clone();
    new_lines[0] = "#include \"new/pkg/util.h\"".to_string();
    let original_text = format!("{}\n", old_lines.join("\n"));

    let mut diff_lines = vec![
        "diff --git a/old/pkg/mod.c b/new/pkg/mod.c".to_string(),
        "rename from old/pkg/mod.c".to_string(),
        "rename to new/pkg/mod.c".to_string(),
        "--- a/old/pkg/mod.c".to_string(),
        "+++ b/new/pkg/mod.c".to_string(),
        "@@ -1,20 +1,20 @@".to_string(),
        format!("-{}", old_lines[0]),
        format!("+{}", new_lines[0]),
    ];
    diff_lines.extend(old_lines[1..].iter().map(|l| format!(" {l}")));
    let d = diff(&diff_lines.iter().map(String::as_str).collect::<Vec<_>>());

    let mut in_ = input(&d);
    in_.original_snapshots
        .insert("old/pkg/mod.c".to_string(), Some(original_text));
    let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert_eq!(summary.result.per_file.len(), 1);
    assert!(summary.result.per_file.contains_key("new/pkg/mod.c"));
    assert_per_file_sums_reconcile(&summary);
}

/// The original motivating complaint: a moved production/test file's
/// content used to score Production/Test Pts at full price (flat
/// `factor_production`/`factor_test`, no bucket/complexity discount)
/// even though the identical content's Added Points were already
/// discounted to `bucket_move`. As of `ALGORITHM_VERSION` 4,
/// Production/Test Pts are routed from the same discounted points,
/// so a pure rename's whole-file Move Pts equal its Production Pts
/// exactly (single-category file, nothing carved out for Comment/
/// Doc), and that figure must be cheaper per raw line than an
/// ordinary (non-moved) edit of equivalent size -- not just on Added
/// Points, but on Production Pts too.
#[test]
fn moved_production_file_shows_discounted_production_pts() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/old.c b/new.c",
        "similarity index 100%",
        "rename from old.c",
        "rename to new.c",
    ]);
    let mut in_ = input(&d);
    in_.original_snapshots.insert(
        "old.c".to_string(),
        Some("int compute(int alpha, int beta) { return alpha + beta; }\n".to_string()),
    );
    let summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

    // No comments/docs in this file, so Production Pts should equal
    // Added Points (and both equal the single Move Pts evidence row)
    // exactly -- the whole point of the routing.
    assert!(summary.result.by_artifact.production > 0.0);
    assert_eq!(summary.result.by_artifact.test, 0.0);
    assert_eq!(summary.result.by_artifact.comment, 0.0);
    assert_eq!(summary.result.by_artifact.doc, 0.0);
    assert!((summary.result.by_artifact.production - summary.result.added_points).abs() < 1e-9);

    // Cross-check against an ordinary (non-moved) edit of equivalent
    // raw size: per-token, the moved file's Production Pts must be
    // strictly cheaper, since it inherits `bucket_move` (0.1,
    // strictly below every edit-fraction bucket) instead of an
    // edit/new bucket weight.
    let edit_d = diff(&[
        "diff --git a/other.c b/other.c",
        "--- a/other.c",
        "+++ b/other.c",
        "@@ -0,0 +1,1 @@",
        "+int compute(int alpha, int beta) { return alpha + beta; }",
    ]);
    let edit_summary =
        score_pr_diff(&input(&edit_d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();
    assert!(edit_summary.result.by_artifact.production > summary.result.by_artifact.production);
}

/// REPRO: a block whose only changed line is a traceability
/// occurrence must still show up in Production/Test/Comment/Doc Pts
/// -- `score_content_factors` must not drop `block_points` on the
/// floor just because every line in the block was excluded
/// (traceability-tagged) and so contributed nothing to the
/// weighting denominator.
#[test]
fn traceability_only_block_still_reconciles_to_added_points() {
    let (cs, cx, test_m, excl_m, weights) = (
        CommentStyleTable::built_in(),
        ComplexityStyleTable::built_in(),
        ExcludeMatcher::new(&[]).unwrap(),
        ExcludeMatcher::new(&[]).unwrap(),
        EffortWeights::default(),
    );
    let tags = CompiledTagPatterns::new(&["REQ-\\d+".to_string()]).unwrap();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "new file mode 100644",
        "--- /dev/null",
        "+++ b/f.c",
        "@@ -0,0 +1,1 @@",
        "+// REQ-42",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

    assert!(
        summary.result.added_points > 0.0,
        "a brand-new line must score Added Points"
    );
    let by_artifact_total = summary.result.by_artifact.production
        + summary.result.by_artifact.test
        + summary.result.by_artifact.comment
        + summary.result.by_artifact.doc;
    assert!(
        (by_artifact_total - summary.result.added_points).abs() < 1e-9,
        "Production {} + Test {} + Comment {} + Doc {} = {} should equal Added Points {} \
         even when the block's only line was excluded as a traceability occurrence",
        summary.result.by_artifact.production,
        summary.result.by_artifact.test,
        summary.result.by_artifact.comment,
        summary.result.by_artifact.doc,
        by_artifact_total,
        summary.result.added_points,
    );
}

/// End-to-end wiring check for `classify_span`'s Python-docstring
/// overlay: a new `.py` file whose only content is a module docstring
/// must score `factor_doc`/`ArtifactCategory::Doc`, not fall through to
/// `factor_production` as plain `Source` the way it silently did before
/// `classify_span` existed (`classify_c_style_span` alone never
/// produces `ContentKind::DocString`).
#[test]
fn new_python_file_module_docstring_scores_doc_pts_not_production() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/mod.py b/mod.py",
        "new file mode 100644",
        "--- /dev/null",
        "+++ b/mod.py",
        "@@ -0,0 +1,1 @@",
        "+\"\"\"Module doc.\"\"\"",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

    assert!(summary.result.by_artifact.doc > 0.0);
    assert_eq!(summary.result.by_artifact.production, 0.0);
}

/// `ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 1's closing exit
/// criterion: `ScoringResult::raw_grid` (pre-weight, pre-complexity
/// size units, see `RawContentSplit`'s own doc) must be able to
/// reproduce `added_points` by the same `size_units * bucket_weight *
/// complexity.multiplier` formula `summary.rs`'s module doc describes
/// -- i.e. the grid really is a faithful "dashboard weight-recompute
/// cache" and not just a cosmetic breakdown. This fixture is
/// deliberately complexity-plain (no branch/nested constructs in
/// either hunk) so every unit's `complexity.multiplier` is exactly
/// `1.0`, which collapses the formula to `grid_cell_sum *
/// bucket_weight` -- asserted explicitly below rather than assumed, so
/// a future complexity-detection change that stops treating this
/// fixture as plain fails loudly here instead of silently invalidating
/// the comparison.
///
/// Two hunks in one production file exercise two different buckets:
/// a mixed in-place edit (Step A) and a pure insertion carrying one
/// comment line, so `raw_grid`'s `comment` cell is also non-zero, not
/// just `production`.
#[test]
fn raw_grid_weighted_by_bucket_reproduces_added_points() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,2 +1,2 @@",
        "-int a = 1;",
        "+int a = 222222222;",
        " int b;",
        "@@ -10,0 +11,3 @@",
        "+int newvar = 5;",
        "+// a new helper comment",
        "+int othervar = 6;",
    ]);
    let summary = score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

    assert!(
        !summary.result.raw_grid.is_empty(),
        "fixture must actually populate the grid, not just added_points"
    );
    assert!(
        summary.result.raw_grid.len() >= 2,
        "fixture must cover more than one bucket to be a meaningful regression test, got {:?}",
        summary.result.raw_grid.keys().collect::<Vec<_>>()
    );
    for ev in &summary.provenance.evidence {
        assert_eq!(
            ev.complexity_multiplier, 1.0,
            "fixture must stay complexity-plain for the formula below to hold bit-for-bit"
        );
    }

    let bucket_weight = |bucket: Bucket| match bucket {
        Bucket::Formatting => weights.buckets.bucket_formatting,
        Bucket::Low => weights.buckets.bucket_low,
        Bucket::MediumLow => weights.buckets.bucket_medium_low,
        Bucket::MediumHigh => weights.buckets.bucket_medium_high,
        Bucket::High => weights.buckets.bucket_high,
        Bucket::Move => weights.buckets.bucket_move,
        Bucket::Copy => weights.buckets.bucket_copy,
        Bucket::New => weights.buckets.bucket_new,
    };

    let grid_weighted: f64 = summary
        .result
        .raw_grid
        .iter()
        .map(|(&bucket, split)| {
            (split.production + split.test + split.comment + split.doc) * bucket_weight(bucket)
        })
        .sum();

    assert!(
        (grid_weighted - summary.result.added_points).abs() < 1e-9,
        "grid-reproduced total {grid_weighted} must equal added_points {} (bucket x complexity \
         formula): raw_grid={:?}",
        summary.result.added_points,
        summary.result.raw_grid,
    );

    // `raw_grid` has no axis for independently-removed (old-origin)
    // content -- there is no `Bucket::Removed` (see `Bucket`'s own
    // doc), so `removed_points` stays its own flat scalar, untouched by
    // this grid-reproduction formula (Option A, see this module's own
    // "Traceability/comment double-charge" note). This fixture has no
    // old-side leftovers, so the companion half of the exit criterion
    // is simply "stays exactly zero, not perturbed by the grid work".
    assert_eq!(summary.result.removed_points, 0.0);
}

/// `ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 2 task 3's parity test,
/// Rust side: this is the same synthetic diff as
/// `raw_grid_weighted_by_bucket_reproduces_added_points` above (same
/// fixture, so the same "complexity-plain" guarantee holds), but rather
/// than checking the grid-reproduction formula against one weight set,
/// it re-scores under four fixed `BucketWeights` ("defaults", "all
/// bucket weights zero", "all bucket weights at their max of 1.0", and
/// one more arbitrary "custom" set) and locks in the resulting
/// `raw_grid`/`added_points` pairs as literal expected values.
///
/// `frontend/elm/tests/ScoreTest.elm` hand-copies these same four
/// `(raw_grid, weights, added_points)` triples (grid is identical across
/// all four, since `raw_grid` is pre-weight) and asserts `Score.points`
/// reproduces the same `added_points` -- so this is a genuine
/// cross-language parity check (the Elm side's expected numbers come
/// from the real Rust pipeline, not from independently-reimplemented
/// arithmetic on both sides) even without the fuller golden-JSON-fixture
/// pipeline `ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 1 task 5
/// envisioned (still not built -- see that task's own note). If this
/// fixture or its raw_grid numbers ever change, update both files
/// together.
#[test]
fn raw_grid_parity_fixture_for_elm_score_test() {
    let (cs, cx, tags, test_m, excl_m, _) = fixtures();
    let d = diff(&[
        "diff --git a/f.c b/f.c",
        "--- a/f.c",
        "+++ b/f.c",
        "@@ -1,2 +1,2 @@",
        "-int a = 1;",
        "+int a = 222222222;",
        " int b;",
        "@@ -10,0 +11,3 @@",
        "+int newvar = 5;",
        "+// a new helper comment",
        "+int othervar = 6;",
    ]);

    let weight_sets: [(&str, BucketWeights, f64); 4] = [
        ("defaults", BucketWeights::default(), 1.675),
        (
            "all-zero",
            BucketWeights {
                bucket_formatting: 0.0,
                bucket_low: 0.0,
                bucket_medium_low: 0.0,
                bucket_medium_high: 0.0,
                bucket_high: 0.0,
                bucket_move: 0.0,
                bucket_copy: 0.0,
                bucket_new: 0.0,
                ..BucketWeights::default()
            },
            0.0,
        ),
        (
            "all-max",
            BucketWeights {
                bucket_formatting: 1.0,
                bucket_low: 1.0,
                bucket_medium_low: 1.0,
                bucket_medium_high: 1.0,
                bucket_high: 1.0,
                bucket_move: 1.0,
                bucket_copy: 1.0,
                bucket_new: 1.0,
                ..BucketWeights::default()
            },
            2.1,
        ),
        (
            "custom",
            BucketWeights {
                bucket_low: 0.2,
                bucket_new: 0.9,
                ..BucketWeights::default()
            },
            1.54,
        ),
    ];

    for (label, buckets, expected_added_points) in weight_sets {
        let weights = EffortWeights {
            buckets,
            ..EffortWeights::default()
        };
        let summary =
            score_pr_diff(&input(&d), &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

        assert!(
            (summary.result.added_points - expected_added_points).abs() < 1e-9,
            "[{label}] added_points {} must equal the locked-in expected {expected_added_points} \
             -- raw_grid={:?}",
            summary.result.added_points,
            summary.result.raw_grid,
        );

        // `raw_grid` is pre-weight, so it must be identical across all
        // four weight sets -- the whole point of the "recompute cache"
        // design this fixture is proving.
        assert_eq!(
            summary
                .result
                .raw_grid
                .get(&Bucket::Low)
                .copied()
                .unwrap_or_default()
                .production,
            0.5,
            "[{label}] Low/production raw unit must stay 0.5 regardless of weights"
        );
        assert_eq!(
            summary
                .result
                .raw_grid
                .get(&Bucket::New)
                .copied()
                .unwrap_or_default()
                .production,
            1.6,
            "[{label}] New/production raw unit must stay 1.6 regardless of weights"
        );
    }
}

/// `ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 1 Task 5's golden fixture: one
/// multi-file diff deliberately built (snippet pairs confirmed by probing real
/// `score_block` output first, not guessed) to exercise every `Bucket` variant
/// in one pass -- Formatting/Low/MediumLow/MediumHigh/High/New from ordinary
/// edits and new files, Move from a pure rename (needs `original_snapshots`,
/// see `content.rs`'s `score_pure_renames`), and Copy from a real
/// `apply_copy_detect_corrections` pass (`copy_detect.rs`) reclassifying one
/// of the New spans. Unlike `raw_grid_weighted_by_bucket_reproduces_added_points`
/// (and the Task 2/3 parity fixture that reuses it), this one is NOT
/// complexity-plain on purpose -- the MediumHigh/High snippets need real
/// branching/token-divergence to land in those buckets at all -- so
/// `added_points` here is not expected to equal the raw-grid-weighted sum;
/// this test locks in the real pipeline's actual numbers instead, as a
/// regression fixture over bucket coverage and the move/copy paths, not a
/// cross-language parity check.
fn golden_fixture_diff() -> String {
    diff(&[
        "diff --git a/src/calc_format.c b/src/calc_format.c",
        "--- a/src/calc_format.c",
        "+++ b/src/calc_format.c",
        "@@ -1,3 +1,4 @@",
        " int anchor_fmt;",
        "-foo(a, b);",
        "+foo(",
        "+    a, b);",
        " int anchor_fmt_end;",
        "diff --git a/src/calc_low.c b/src/calc_low.c",
        "--- a/src/calc_low.c",
        "+++ b/src/calc_low.c",
        "@@ -1,2 +1,2 @@",
        "-int a = 1;",
        "+int a = 222222222;",
        " int b;",
        "diff --git a/src/calc_medium_low.c b/src/calc_medium_low.c",
        "--- a/src/calc_medium_low.c",
        "+++ b/src/calc_medium_low.c",
        "@@ -1,2 +1,2 @@",
        "-int result = add(first_value, second_value);",
        "+int total = subtract(first_value, second_value, third_value);",
        " int anchor_ml;",
        "diff --git a/src/calc_medium_high.c b/src/calc_medium_high.c",
        "--- a/src/calc_medium_high.c",
        "+++ b/src/calc_medium_high.c",
        "@@ -1,2 +1,2 @@",
        "-if (is_ready && has_access) { process(item); }",
        "+while (needs_review || blocked) { escalate(owner); notify(team); log(reason); }",
        " int anchor_mh;",
        "diff --git a/src/calc_high.c b/src/calc_high.c",
        "--- a/src/calc_high.c",
        "+++ b/src/calc_high.c",
        "@@ -1,2 +1,2 @@",
        "-alpha beta gamma delta epsilon zeta eta theta",
        "+completely different unrelated token stream entirely now",
        " int anchor_high;",
        "diff --git a/src/calc_new.c b/src/calc_new.c",
        "new file mode 100644",
        "--- /dev/null",
        "+++ b/src/calc_new.c",
        "@@ -0,0 +1,1 @@",
        "+int brand_new_value = 42;",
        "diff --git a/src/calc_copied.c b/src/calc_copied.c",
        "new file mode 100644",
        "--- /dev/null",
        "+++ b/src/calc_copied.c",
        "@@ -0,0 +1,2 @@",
        "+// borrowed from shared helpers",
        "+int shared_helper(int x) { return x; }",
        "diff --git a/src/legacy/util_old.c b/src/legacy/util_new.c",
        "similarity index 100%",
        "rename from src/legacy/util_old.c",
        "rename to src/legacy/util_new.c",
    ])
}

fn golden_fixture_rename_snapshot() -> String {
    "// Utility helpers for the legacy package.\nint legacy_add(int a, int b) { return a + b; }\n"
        .to_string()
}

#[test]
fn golden_fixture_covers_all_buckets_including_move_and_copy() {
    let (cs, cx, tags, test_m, excl_m, weights) = fixtures();
    let d = golden_fixture_diff();
    let mut in_ = input(&d);
    in_.original_snapshots.insert(
        "src/legacy/util_old.c".to_string(),
        Some(golden_fixture_rename_snapshot()),
    );
    let mut summary = score_pr_diff(&in_, &cs, &cx, &tags, &test_m, &excl_m, &weights).unwrap();

    let bucket_of = |path: &str| {
        summary
            .provenance
            .evidence
            .iter()
            .find(|ev| ev.path == path)
            .unwrap_or_else(|| panic!("evidence for path {path} must be present"))
            .bucket
    };
    assert_eq!(bucket_of("src/calc_format.c"), Bucket::Formatting);
    assert_eq!(bucket_of("src/calc_low.c"), Bucket::Low);
    assert_eq!(bucket_of("src/calc_medium_low.c"), Bucket::MediumLow);
    assert_eq!(bucket_of("src/calc_medium_high.c"), Bucket::MediumHigh);
    assert_eq!(bucket_of("src/calc_high.c"), Bucket::High);
    assert_eq!(bucket_of("src/legacy/util_new.c"), Bucket::Move);

    let raw = |b: Bucket| {
        summary
            .result
            .raw_grid
            .get(&b)
            .copied()
            .unwrap_or_default()
            .production
    };
    assert!((raw(Bucket::Formatting) - 0.7).abs() < 1e-9);
    assert!((raw(Bucket::Low) - 0.5).abs() < 1e-9);
    assert!((raw(Bucket::MediumLow) - 1.2).abs() < 1e-9);
    assert!((raw(Bucket::MediumHigh) - 2.3).abs() < 1e-9);
    assert!((raw(Bucket::High) - 0.8).abs() < 1e-9);
    assert!((raw(Bucket::Move) - 0.25).abs() < 1e-9);
    // New carries both calc_new.c (0.5) and calc_copied.c (1.7) before copy
    // correction reclassifies the latter.
    assert!((raw(Bucket::New) - 2.2).abs() < 1e-9);
    assert!(summary.result.raw_grid.get(&Bucket::Copy).is_none());
    assert!(
        (summary.result.added_points - 5.673).abs() < 1e-9,
        "pre-copy-correction added_points drifted: {}",
        summary.result.added_points
    );

    let copy_span = summary
        .metadata
        .unresolved_spans
        .iter()
        .find(|s| s.file_path == "src/calc_copied.c")
        .expect("calc_copied.c span present")
        .clone();
    assert!(crate::weighted_loc::copy_detect::apply_test_copy(
        &mut summary,
        &copy_span,
        &weights
    ));

    let raw = |b: Bucket| {
        summary
            .result
            .raw_grid
            .get(&b)
            .copied()
            .unwrap_or_default()
            .production
    };
    assert!(
        (raw(Bucket::Copy) - 1.7).abs() < 1e-9,
        "calc_copied.c must move New -> Copy"
    );
    assert!(
        (raw(Bucket::New) - 0.5).abs() < 1e-9,
        "New must drop back to just calc_new.c's 0.5 after copy correction"
    );
    // Every other bucket's raw units are untouched by the copy correction.
    assert!((raw(Bucket::Formatting) - 0.7).abs() < 1e-9);
    assert!((raw(Bucket::Low) - 0.5).abs() < 1e-9);
    assert!((raw(Bucket::MediumLow) - 1.2).abs() < 1e-9);
    assert!((raw(Bucket::MediumHigh) - 2.3).abs() < 1e-9);
    assert!((raw(Bucket::High) - 0.8).abs() < 1e-9);
    assert!((raw(Bucket::Move) - 0.25).abs() < 1e-9);
    assert!(
        (summary.result.added_points - 3.973).abs() < 1e-9,
        "post-copy-correction added_points drifted: {}",
        summary.result.added_points
    );
}
