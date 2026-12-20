//! Phase 7 Tier 2 "save as defaults" (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`
//! decision 13): writes a reviewer's adjusted `EffortWeights` back into
//! the project's config YAML (`report_settings.yaml` by default) as a
//! full, explicit `effort_weights:` block -- a surgical text patch of
//! just that one top-level section, leaving every other line in the
//! file untouched byte-for-byte (comments, key ordering, everything
//! else's formatting).
//!
//! Deliberately *not* a round-trip through a general YAML
//! parse/re-serialize of the whole document: `serde_yaml` (or any other
//! full-document YAML library this crate depends on) has no concept of
//! "preserve this comment" or "preserve this key's original formatting"
//! -- re-emitting the entire parsed document would silently drop every
//! comment in the file, not just the ones inside `effort_weights:`
//! itself. Patching only the `effort_weights:` block's own text keeps
//! that blast radius contained to the one section this feature actually
//! owns.
//!
//! Known, explicitly-accepted limitation: inline comments *within* the
//! `effort_weights:` block itself (e.g. `report_settings.yaml`'s own
//! per-field explanations) are not preserved by a save -- the whole
//! block is replaced with a fresh, comment-free rendering of all 40
//! fields. Preserving per-key comments would need a real YAML CST
//! (concrete syntax tree) editor, which is a bigger dependency than this
//! one feature justifies; every other section of the file keeps its
//! comments exactly as-is.
use crate::weighted_loc::EffortWeights;
use anyhow::{Context, Result};

/// Builds the 40-field flat mapping `RawEffortWeightsOverride`
/// (`weighted_loc/types.rs`) expects on load, in that same field order,
/// from `weights`'s fully-resolved (grouped) shape -- the save path
/// always writes every field explicitly (a full override), never a
/// partial one, so a freshly loaded config always reflects exactly what
/// was on screen when "save as defaults" was confirmed, independent of
/// whatever `EffortWeights::default()` happens to be at load time.
fn effort_weights_mapping(weights: &EffortWeights) -> serde_yaml::Mapping {
    let mut m = serde_yaml::Mapping::new();
    macro_rules! put {
        ($key:literal, $value:expr) => {
            m.insert(
                serde_yaml::Value::String($key.to_string()),
                serde_yaml::to_value($value)
                    .expect("every effort_weights field is a plain scalar/list, always serializes"),
            );
        };
    }
    put!("bucket_formatting", weights.buckets.bucket_formatting);
    put!("bucket_low", weights.buckets.bucket_low);
    put!("bucket_medium_low", weights.buckets.bucket_medium_low);
    put!("bucket_medium_high", weights.buckets.bucket_medium_high);
    put!("bucket_high", weights.buckets.bucket_high);
    put!("bucket_move", weights.buckets.bucket_move);
    put!("bucket_copy", weights.buckets.bucket_copy);
    put!("bucket_new", weights.buckets.bucket_new);
    put!("threshold_low", weights.buckets.threshold_low);
    put!("threshold_medium_low", weights.buckets.threshold_medium_low);
    put!("threshold_medium_high", weights.buckets.threshold_medium_high);
    put!("move_match_threshold", weights.move_detect.move_match_threshold);
    put!("move_min_tokens", weights.move_detect.move_min_tokens);
    put!(
        "move_min_distinct_tokens",
        weights.move_detect.move_min_distinct_tokens
    );
    put!("move_candidate_budget", weights.move_detect.move_candidate_budget);
    put!(
        "cross_pr_move_match_threshold",
        weights.cross_pr_move.cross_pr_move_match_threshold
    );
    put!(
        "cross_pr_move_min_tokens",
        weights.cross_pr_move.cross_pr_move_min_tokens
    );
    put!(
        "cross_pr_move_min_distinct_tokens",
        weights.cross_pr_move.cross_pr_move_min_distinct_tokens
    );
    put!(
        "cross_pr_move_candidate_budget",
        weights.cross_pr_move.cross_pr_move_candidate_budget
    );
    put!("cross_pr_move_max_days", weights.cross_pr_move.cross_pr_move_max_days);
    put!("copy_detect_shingle_size", weights.copy_detect.copy_detect_shingle_size);
    put!("copy_detect_minhash_count", weights.copy_detect.copy_detect_minhash_count);
    put!("copy_detect_lsh_bands", weights.copy_detect.copy_detect_lsh_bands);
    put!("copy_detect_lsh_rows", weights.copy_detect.copy_detect_lsh_rows);
    put!("copy_detect_min_tokens", weights.copy_detect.copy_detect_min_tokens);
    put!(
        "copy_detect_match_threshold",
        weights.copy_detect.copy_detect_match_threshold
    );
    put!(
        "copy_detect_max_tree_files",
        weights.copy_detect.copy_detect_max_tree_files
    );
    put!("complexity_plain", weights.complexity.complexity_plain);
    put!("complexity_branch", weights.complexity.complexity_branch);
    put!("complexity_nested", weights.complexity.complexity_nested);
    put!("complexity_cap", weights.complexity.complexity_cap);
    put!("tokens_per_unit", weights.complexity.tokens_per_unit);
    put!("factor_production", weights.content.factor_production);
    put!("factor_test", weights.content.factor_test);
    put!("factor_comment", weights.content.factor_comment);
    put!("factor_doc", weights.content.factor_doc);
    put!("factor_blank", weights.content.factor_blank);
    put!("removed_content_weight", weights.content.removed_content_weight);
    put!("traceability_weight", weights.traceability.traceability_weight);
    put!("polyspace_justification_weight", weights.traceability.polyspace_justification_weight);
    put!("ctc_justification_weight", weights.traceability.ctc_justification_weight);
    put!(
        "traceability_tag_patterns",
        weights.traceability.traceability_tag_patterns.clone()
    );
    m
}

/// A top-level (column-0) YAML key line, e.g. `"effort_weights:"` or
/// `"scope:"` -- used to find both the `effort_weights:` block's start
/// (if present) and its end (the next top-level key, or EOF).
fn is_top_level_key_line(line: &str) -> bool {
    !line.is_empty() && !line.starts_with([' ', '\t']) && line.contains(':')
}

/// Replaces (or appends) `yaml_text`'s top-level `effort_weights:` block
/// with a freshly rendered one built from `weights`, returning the
/// patched document text. Every other line is passed through unchanged.
/// `weights` should already be validated (`EffortWeights::validate`) by
/// the caller -- this function only serializes, it does not re-check
/// range/ordering constraints itself.
pub(crate) fn patch_effort_weights_block(yaml_text: &str, weights: &EffortWeights) -> Result<String> {
    let mapping = effort_weights_mapping(weights);
    let body = serde_yaml::to_string(&mapping).context("serializing effort_weights block")?;
    let indented_body: String = body
        .lines()
        .map(|line| if line.is_empty() { String::new() } else { format!("  {line}") })
        .collect::<Vec<_>>()
        .join("\n");
    let new_block = format!("effort_weights:\n{indented_body}\n");

    let lines: Vec<&str> = yaml_text.lines().collect();
    let start = lines
        .iter()
        .position(|&line| line.trim_end() == "effort_weights:");

    let patched = match start {
        Some(start) => {
            let end = lines[start + 1..]
                .iter()
                .position(|&line| is_top_level_key_line(line))
                .map(|offset| start + 1 + offset)
                .unwrap_or(lines.len());
            let mut out = String::new();
            for line in &lines[..start] {
                out.push_str(line);
                out.push('\n');
            }
            out.push_str(&new_block);
            for line in &lines[end..] {
                out.push_str(line);
                out.push('\n');
            }
            out
        }
        None => {
            let mut out = yaml_text.to_string();
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&new_block);
            out
        }
    };
    Ok(patched)
}

#[cfg(test)]
mod tests;
