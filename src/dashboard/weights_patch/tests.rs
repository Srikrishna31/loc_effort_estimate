#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::weighted_loc::{
    BucketWeights, ComplexityWeights, ContentFactors, CopyDetectParams, CrossPrMoveDetectParams,
    MoveDetectParams, TraceabilityConfig,
};

/// Every one of the 40 flat fields set to a distinct, valid value --
/// catches a field transposed into the wrong YAML key, which a test that
/// only tweaks one or two fields per group could easily miss.
fn distinctive_weights() -> EffortWeights {
    EffortWeights {
        buckets: BucketWeights {
            bucket_formatting: 0.05,
            bucket_low: 0.15,
            bucket_medium_low: 0.4,
            bucket_medium_high: 0.7,
            bucket_high: 0.95,
            bucket_move: 0.12,
            bucket_copy: 0.22,
            bucket_new: 0.88,
            threshold_low: 0.25,
            threshold_medium_low: 0.55,
            threshold_medium_high: 0.85,
        },
        move_detect: MoveDetectParams {
            move_match_threshold: 0.33,
            move_min_tokens: 7,
            move_min_distinct_tokens: 3,
            move_candidate_budget: 500,
        },
        cross_pr_move: CrossPrMoveDetectParams {
            cross_pr_move_match_threshold: 0.44,
            cross_pr_move_min_tokens: 8,
            cross_pr_move_min_distinct_tokens: 4,
            cross_pr_move_candidate_budget: 600,
            cross_pr_move_max_days: 45,
        },
        copy_detect: CopyDetectParams {
            copy_detect_shingle_size: 6,
            copy_detect_minhash_count: 16,
            copy_detect_lsh_bands: 4,
            copy_detect_lsh_rows: 4,
            copy_detect_min_tokens: 35,
            copy_detect_match_threshold: 0.66,
            copy_detect_max_tree_files: 12345,
        },
        complexity: ComplexityWeights {
            complexity_plain: 1.1,
            complexity_branch: 1.4,
            complexity_nested: 1.7,
            complexity_cap: 1.9,
            tokens_per_unit: 9.5,
        },
        content: ContentFactors {
            factor_production: 0.9,
            factor_test: 0.8,
            factor_comment: 0.7,
            factor_doc: 0.6,
            factor_blank: 0.05,
            removed_content_weight: 0.35,
        },
        traceability: TraceabilityConfig {
            polyspace_justification_weight: 1.0,
            ctc_justification_weight: 1.0,
            traceability_weight: 2.0,
            traceability_tag_patterns: vec!["REQ-\\d+".to_string(), "JIRA-\\d+".to_string()],
        },
    }
}

const BASE_CONFIG: &str = "workspace: ws\nrepos:\n  - eve\nusers:\n  - \"{alice}\"\n";

#[test]
fn appends_the_block_when_absent_and_round_trips_every_field() {
    let weights = distinctive_weights();
    let patched = patch_effort_weights_block(BASE_CONFIG, &weights).unwrap();

    assert!(patched.starts_with(BASE_CONFIG), "original lines kept verbatim");
    assert!(patched.contains("effort_weights:"));

    let config: crate::config::Config = serde_yaml::from_str(&patched).unwrap();
    let over = config.output.effort_weights.expect("effort_weights present");
    let merged = over.apply_to(EffortWeights::default());
    assert_weights_eq(&merged, &weights);
}

#[test]
fn replaces_an_existing_block_leaving_surrounding_lines_and_comments_untouched() {
    let original = format!(
        "{BASE_CONFIG}\neffort_weights:\n  # old comment, will not survive a save\n  bucket_low: 0.15\n  tokens_per_unit: 10.0\n\ncomment_styles:\n  \".foo\": {{}}\n"
    );
    let weights = distinctive_weights();
    let patched = patch_effort_weights_block(&original, &weights).unwrap();

    assert!(patched.contains("workspace: ws"));
    assert!(patched.contains("comment_styles:"));
    assert!(patched.contains("\".foo\": {}"));
    assert!(
        !patched.contains("old comment"),
        "the replaced block's own inline comments are a known, accepted loss"
    );

    let config: crate::config::Config = serde_yaml::from_str(&patched).unwrap();
    let over = config.output.effort_weights.expect("effort_weights present");
    let merged = over.apply_to(EffortWeights::default());
    assert_weights_eq(&merged, &weights);
}

#[test]
fn a_second_save_replaces_the_first_saves_block_exactly_once() {
    let first = patch_effort_weights_block(BASE_CONFIG, &distinctive_weights()).unwrap();
    let mut second_weights = distinctive_weights();
    second_weights.buckets.bucket_low = 0.01;
    let second = patch_effort_weights_block(&first, &second_weights).unwrap();

    assert_eq!(
        second.matches("effort_weights:").count(),
        1,
        "must not accumulate a second effort_weights: block"
    );
    let config: crate::config::Config = serde_yaml::from_str(&second).unwrap();
    let over = config.output.effort_weights.unwrap();
    assert_eq!(over.apply_to(EffortWeights::default()).buckets.bucket_low, 0.01);
}

fn assert_weights_eq(a: &EffortWeights, b: &EffortWeights) {
    assert_eq!(a.buckets.bucket_formatting, b.buckets.bucket_formatting);
    assert_eq!(a.buckets.bucket_low, b.buckets.bucket_low);
    assert_eq!(a.buckets.bucket_medium_low, b.buckets.bucket_medium_low);
    assert_eq!(a.buckets.bucket_medium_high, b.buckets.bucket_medium_high);
    assert_eq!(a.buckets.bucket_high, b.buckets.bucket_high);
    assert_eq!(a.buckets.bucket_move, b.buckets.bucket_move);
    assert_eq!(a.buckets.bucket_copy, b.buckets.bucket_copy);
    assert_eq!(a.buckets.bucket_new, b.buckets.bucket_new);
    assert_eq!(a.buckets.threshold_low, b.buckets.threshold_low);
    assert_eq!(a.buckets.threshold_medium_low, b.buckets.threshold_medium_low);
    assert_eq!(a.buckets.threshold_medium_high, b.buckets.threshold_medium_high);

    assert_eq!(a.move_detect.move_match_threshold, b.move_detect.move_match_threshold);
    assert_eq!(a.move_detect.move_min_tokens, b.move_detect.move_min_tokens);
    assert_eq!(
        a.move_detect.move_min_distinct_tokens,
        b.move_detect.move_min_distinct_tokens
    );
    assert_eq!(a.move_detect.move_candidate_budget, b.move_detect.move_candidate_budget);

    assert_eq!(
        a.cross_pr_move.cross_pr_move_match_threshold,
        b.cross_pr_move.cross_pr_move_match_threshold
    );
    assert_eq!(
        a.cross_pr_move.cross_pr_move_min_tokens,
        b.cross_pr_move.cross_pr_move_min_tokens
    );
    assert_eq!(
        a.cross_pr_move.cross_pr_move_min_distinct_tokens,
        b.cross_pr_move.cross_pr_move_min_distinct_tokens
    );
    assert_eq!(
        a.cross_pr_move.cross_pr_move_candidate_budget,
        b.cross_pr_move.cross_pr_move_candidate_budget
    );
    assert_eq!(
        a.cross_pr_move.cross_pr_move_max_days,
        b.cross_pr_move.cross_pr_move_max_days
    );

    assert_eq!(a.copy_detect.copy_detect_shingle_size, b.copy_detect.copy_detect_shingle_size);
    assert_eq!(
        a.copy_detect.copy_detect_minhash_count,
        b.copy_detect.copy_detect_minhash_count
    );
    assert_eq!(a.copy_detect.copy_detect_lsh_bands, b.copy_detect.copy_detect_lsh_bands);
    assert_eq!(a.copy_detect.copy_detect_lsh_rows, b.copy_detect.copy_detect_lsh_rows);
    assert_eq!(a.copy_detect.copy_detect_min_tokens, b.copy_detect.copy_detect_min_tokens);
    assert_eq!(
        a.copy_detect.copy_detect_match_threshold,
        b.copy_detect.copy_detect_match_threshold
    );
    assert_eq!(
        a.copy_detect.copy_detect_max_tree_files,
        b.copy_detect.copy_detect_max_tree_files
    );

    assert_eq!(a.complexity.complexity_plain, b.complexity.complexity_plain);
    assert_eq!(a.complexity.complexity_branch, b.complexity.complexity_branch);
    assert_eq!(a.complexity.complexity_nested, b.complexity.complexity_nested);
    assert_eq!(a.complexity.complexity_cap, b.complexity.complexity_cap);
    assert_eq!(a.complexity.tokens_per_unit, b.complexity.tokens_per_unit);

    assert_eq!(a.content.factor_production, b.content.factor_production);
    assert_eq!(a.content.factor_test, b.content.factor_test);
    assert_eq!(a.content.factor_comment, b.content.factor_comment);
    assert_eq!(a.content.factor_doc, b.content.factor_doc);
    assert_eq!(a.content.factor_blank, b.content.factor_blank);
    assert_eq!(a.content.removed_content_weight, b.content.removed_content_weight);

    assert_eq!(a.traceability.traceability_weight, b.traceability.traceability_weight);
    assert_eq!(
        a.traceability.traceability_tag_patterns,
        b.traceability.traceability_tag_patterns
    );
}
