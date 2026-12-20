//! Core types for the Weighted Change Score model (Phase 1 of
//! `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md`): config-facing weights
//! (`EffortWeights`/`EffortWeightsOverride`), the scorer's input contract
//! (`DiffAnalysisInput`), and its output contract (`WeightedLocSummary`/
//! `WeightedLocError`). No scoring behavior lives here -- see
//! `WEIGHTED_LOC_PLAN_UPDATED.md` for the design these types encode.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// `types` is otherwise a "Phase 1, no scoring behavior" module (see the
// module doc) with no deps on its sibling modules; `UnresolvedSpan` is
// the one deliberate exception, since `ScoringMetadata` -- defined here
// -- must carry it as part of the cached-summary output contract (see
// `UnresolvedSpan`'s own doc comment for why it has to survive a cache
// round-trip).
use super::complexity::ComplexityShape;
use super::move_detect::UnresolvedSpan;

/// Stage 1 discrete bucket weights, keyed by `edit_fraction`, plus the
/// `threshold_*` boundaries separating them. See
/// `WEIGHTED_LOC_PLAN_UPDATED.md`'s "Discrete bucket weights" table for the
/// values below -- with one deliberate deviation: `bucket_move` (see its
/// own doc) was retuned below `bucket_low` after the design doc's original
/// 0.2 proved to outweigh a trivial edit, contradicting "moved/reused
/// content is the cheapest kind of change".
// `elm_codegen` derives below (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 1
// task 4) are dev-only, gated on the `elm_codegen` Cargo feature -- never
// compiled for a normal scan/report/dashboard build. Unlike `rows.rs`'s
// `Row`/`WeightedLocBreakdown` (Elm-decode-only, since the dashboard never
// sends them back), `EffortWeights` and its sub-structs round-trip (the
// dashboard serves them for Elm-side editing, then deserializes an edited
// copy back -- see `EffortWeights`'s own doc), so they derive both
// `ElmEncode` and `ElmDecode`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(
    feature = "elm_codegen",
    derive(elm_rs::Elm, elm_rs::ElmEncode, elm_rs::ElmDecode)
)]
pub struct BucketWeights {
    pub bucket_formatting: f64,
    pub bucket_low: f64,
    pub bucket_medium_low: f64,
    pub bucket_medium_high: f64,
    pub bucket_high: f64,
    /// Weight applied to the *reused* portion of a whole-PR move match
    /// (Phase 5), distinct from the edit-fraction buckets above.
    /// Deliberately kept *below* `bucket_low`: moved/renamed content is
    /// not new work, and should always score cheaper than even a
    /// trivially-edited line, not just cheaper than `bucket_high`/`bucket_new`.
    pub bucket_move: f64,
    /// Weight for verified reused content. Zero by default so the score
    /// measures the adaptation, not the volume brought over.
    pub bucket_copy: f64,
    /// Weight for content with no match anywhere (new-side leftover with
    /// no acceptable move candidate).
    pub bucket_new: f64,
    // `edit_fraction` upper bounds separating the buckets above; must be
    // strictly increasing (enforced by `validate`).
    pub threshold_low: f64,
    pub threshold_medium_low: f64,
    pub threshold_medium_high: f64,
}

impl Default for BucketWeights {
    fn default() -> Self {
        BucketWeights {
            bucket_formatting: 0.0,
            bucket_low: 0.15,
            bucket_medium_low: 0.4,
            bucket_medium_high: 0.7,
            bucket_high: 1.0,
            bucket_move: 0.1,
            bucket_copy: 0.0,
            bucket_new: 1.0,
            threshold_low: 0.2,
            threshold_medium_low: 0.5,
            threshold_medium_high: 0.8,
        }
    }
}

impl BucketWeights {
    fn validate(&self) -> Result<(), String> {
        let fraction_fields: [(&str, f64); 11] = [
            ("bucket_formatting", self.bucket_formatting),
            ("bucket_low", self.bucket_low),
            ("bucket_medium_low", self.bucket_medium_low),
            ("bucket_medium_high", self.bucket_medium_high),
            ("bucket_high", self.bucket_high),
            ("bucket_move", self.bucket_move),
            ("bucket_copy", self.bucket_copy),
            ("bucket_new", self.bucket_new),
            ("threshold_low", self.threshold_low),
            ("threshold_medium_low", self.threshold_medium_low),
            ("threshold_medium_high", self.threshold_medium_high),
        ];
        for (name, value) in fraction_fields {
            if !value.is_finite() || !(0.0..=1.0).contains(&value) {
                return Err(format!("{name}: must be finite and in [0, 1], got {value}"));
            }
        }

        if !(self.threshold_low < self.threshold_medium_low
            && self.threshold_medium_low < self.threshold_medium_high)
        {
            return Err(format!(
                "threshold_low < threshold_medium_low < threshold_medium_high must hold, got {} / {} / {}",
                self.threshold_low, self.threshold_medium_low, self.threshold_medium_high
            ));
        }

        Ok(())
    }
}

/// Stage 2 (Phase 5) whole-PR move-detection parameters.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(
    feature = "elm_codegen",
    derive(elm_rs::Elm, elm_rs::ElmEncode, elm_rs::ElmDecode)
)]
pub struct MoveDetectParams {
    /// Maximum bidirectional `edit_fraction` for an approximate-match
    /// candidate pair to be accepted as a move (exact-hash moves are
    /// always accepted at `edit_fraction = 0.0`, independent of this).
    pub move_match_threshold: f64,
    /// Minimum substantive token count for a leftover span to be
    /// considered for move-matching at all (smaller spans are marked
    /// `unmatched`/too-small, never silently dropped).
    pub move_min_tokens: usize,
    /// Minimum distinct substantive token *values* a leftover span must
    /// contain to be considered for move-matching (guards against e.g. a
    /// span of ten identical tokens matching anything).
    pub move_min_distinct_tokens: usize,
    /// Cap on total candidate-pair comparisons during move matching
    /// (Phase 5's budget-enforcement step); a provisional value pending
    /// empirical tuning in Phase 13's calibration pass, not a value with
    /// documented design-doc provenance like the others in this struct.
    pub move_candidate_budget: u64,
}

impl Default for MoveDetectParams {
    fn default() -> Self {
        MoveDetectParams {
            move_match_threshold: 0.3,
            move_min_tokens: 10,
            move_min_distinct_tokens: 3,
            move_candidate_budget: 50_000,
        }
    }
}

impl MoveDetectParams {
    fn validate(&self) -> Result<(), String> {
        if !self.move_match_threshold.is_finite()
            || !(0.0..=1.0).contains(&self.move_match_threshold)
        {
            return Err(format!(
                "move_match_threshold: must be finite and in [0, 1], got {}",
                self.move_match_threshold
            ));
        }
        if self.move_candidate_budget == 0 {
            return Err("move_candidate_budget: must be > 0, got 0".to_string());
        }
        Ok(())
    }
}

/// Cross-PR move-detection parameters (`CROSS_PR_MOVE_DETECTION_PLAN.md`
/// step 3+) -- the sibling of `MoveDetectParams` above for the global,
/// post-scan matching pass (`cross_pr_move.rs`) that pairs one PR's
/// `UnresolvedSpan`s against every *other* scanned PR's. A separate
/// struct rather than reusing `MoveDetectParams` directly: the plan's
/// sign-off keeps the in-PR and cross-PR thresholds independently
/// tunable (no forced same-repo-vs-cross-repo confidence split, but the
/// two match thresholds are free to diverge), and
/// `cross_pr_move_max_days` has no in-PR analog at all -- every in-PR
/// candidate pair comes from the same diff by construction, so there is
/// nothing to window there.
///
/// Wired into `EffortWeights`/`EffortWeightsOverride`/`validate()`/
/// `hash_weights` as of step 4 ("config plumbing"); see
/// `EffortWeights::cross_pr_move` and
/// `EffortWeightsOverride::cross_pr_move`. The CLI/YAML surface
/// (`--cross-pr-move-detect`, `effort_weights.cross_pr_move_*` in
/// `report_settings.yaml`) is this same step's `cli.rs`/`config.rs`
/// changes -- see those modules' own doc comments.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(
    feature = "elm_codegen",
    derive(elm_rs::Elm, elm_rs::ElmEncode, elm_rs::ElmDecode)
)]
pub struct CrossPrMoveDetectParams {
    /// Maximum bidirectional `edit_fraction` for a cross-PR approximate
    /// match to be accepted as a move -- the cross-PR analog of
    /// `MoveDetectParams::move_match_threshold`.
    pub cross_pr_move_match_threshold: f64,
    /// The cross-PR analog of `MoveDetectParams::move_min_tokens`.
    pub cross_pr_move_min_tokens: usize,
    /// The cross-PR analog of `MoveDetectParams::move_min_distinct_tokens`.
    pub cross_pr_move_min_distinct_tokens: usize,
    /// The cross-PR analog of `MoveDetectParams::move_candidate_budget` --
    /// likely needs a larger provisional value than the in-PR default
    /// given the much larger candidate pool a whole scan run pools
    /// together, pending the same empirical tuning note as its in-PR
    /// sibling.
    pub cross_pr_move_candidate_budget: u64,
    /// Maximum days between the two PRs' `merged_on` timestamps for a
    /// candidate match to be accepted. Applied as a post-filter over
    /// `detect_moves`'s own output (`cross_pr_move.rs`), not folded into
    /// the matcher itself -- `detect_moves` has no notion of per-span
    /// metadata beyond tokens/origin, and giving it one just for this
    /// single cross-PR-only concern would leak cross-PR shape into the
    /// shared in-PR/cross-PR matcher.
    pub cross_pr_move_max_days: i64,
}

impl Default for CrossPrMoveDetectParams {
    fn default() -> Self {
        CrossPrMoveDetectParams {
            cross_pr_move_match_threshold: 0.3,
            cross_pr_move_min_tokens: 10,
            cross_pr_move_min_distinct_tokens: 3,
            cross_pr_move_candidate_budget: 50_000,
            cross_pr_move_max_days: 180,
        }
    }
}

impl CrossPrMoveDetectParams {
    /// Mirrors `MoveDetectParams::validate` for the three fields it
    /// shares the same shape as, plus `cross_pr_move_max_days`.
    /// Negative `cross_pr_move_max_days` is accepted, not rejected:
    /// `cross_pr_move.rs`'s own doc documents it as a deliberate escape
    /// hatch (disables the day-window filter entirely) rather than a
    /// configuration mistake.
    fn validate(&self) -> Result<(), String> {
        if !self.cross_pr_move_match_threshold.is_finite()
            || !(0.0..=1.0).contains(&self.cross_pr_move_match_threshold)
        {
            return Err(format!(
                "cross_pr_move_match_threshold: must be finite and in [0, 1], got {}",
                self.cross_pr_move_match_threshold
            ));
        }
        if self.cross_pr_move_candidate_budget == 0 {
            return Err("cross_pr_move_candidate_budget: must be > 0, got 0".to_string());
        }
        Ok(())
    }
}

/// Copy-from-untouched-code detection parameters
/// (`COPY_FROM_UNTOUCHED_CODE_DETECTION_PLAN.md`) -- the follow-on
/// feature to `CrossPrMoveDetectParams` above, matching a PR's `New`-side
/// unresolved spans against historical repository content rather than
/// other PRs' leftover spans. Tree paths and MinHash are used for bounded
/// discovery, not to verify Copy credit. Used by dashboard Refresh unless
/// disabled, and by standalone scans with `--copy-detect`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(
    feature = "elm_codegen",
    derive(elm_rs::Elm, elm_rs::ElmEncode, elm_rs::ElmDecode)
)]
pub struct CopyDetectParams {
    /// Token-count width of each shingle fed into MinHash -- the
    /// substrate is the same per-language `tokenize` module `move_detect.rs`
    /// already uses, not a separate tokenizer.
    pub copy_detect_shingle_size: usize,
    /// Number of MinHash permutations (signature length) per shingled
    /// span/file. Must equal `copy_detect_lsh_bands *
    /// copy_detect_lsh_rows` (enforced by `validate`) -- the LSH banding
    /// step partitions the full signature with no leftover or overlap.
    pub copy_detect_minhash_count: usize,
    /// Number of LSH bands the MinHash signature is partitioned into.
    pub copy_detect_lsh_bands: usize,
    /// Number of signature rows per LSH band.
    pub copy_detect_lsh_rows: usize,
    /// Minimum substantive token count for a `New`-origin unresolved
    /// span to be evaluated for copy-detection at all -- deliberately
    /// higher than `cross_pr_move_min_tokens`: whole-tree-scale candidate
    /// volume makes small spans both noisier and costlier to evaluate.
    pub copy_detect_min_tokens: usize,
    /// Minimum shingle-set Jaccard similarity for an indexed file to be
    /// suggested as a candidate. Historical verification is separate.
    pub copy_detect_match_threshold: f64,
    /// Hard cap on the number of files cataloged per repository tree.
    /// Above it only nearby path candidates are tried.
    pub copy_detect_max_tree_files: u64,
}

impl Default for CopyDetectParams {
    fn default() -> Self {
        CopyDetectParams {
            copy_detect_shingle_size: 8,
            copy_detect_minhash_count: 128,
            copy_detect_lsh_bands: 32,
            copy_detect_lsh_rows: 4,
            copy_detect_min_tokens: 40,
            copy_detect_match_threshold: 0.5,
            copy_detect_max_tree_files: 20_000,
        }
    }
}

impl CopyDetectParams {
    /// Mirrors `CrossPrMoveDetectParams::validate`'s shape for the
    /// threshold/budget fields, plus the LSH banding cross-field
    /// invariant the plan doc's sub-decision C flagged as needing
    /// verification rather than being assumed correct from a table.
    fn validate(&self) -> Result<(), String> {
        if !self.copy_detect_match_threshold.is_finite()
            || !(0.0..=1.0).contains(&self.copy_detect_match_threshold)
        {
            return Err(format!(
                "copy_detect_match_threshold: must be finite and in [0, 1], got {}",
                self.copy_detect_match_threshold
            ));
        }
        if self.copy_detect_shingle_size == 0 {
            return Err("copy_detect_shingle_size: must be > 0, got 0".to_string());
        }
        if self.copy_detect_minhash_count == 0 {
            return Err("copy_detect_minhash_count: must be > 0, got 0".to_string());
        }
        if self.copy_detect_lsh_bands == 0 || self.copy_detect_lsh_rows == 0 {
            return Err(format!(
                "copy_detect_lsh_bands and copy_detect_lsh_rows must both be > 0, got {} / {}",
                self.copy_detect_lsh_bands, self.copy_detect_lsh_rows
            ));
        }
        if self.copy_detect_lsh_bands * self.copy_detect_lsh_rows != self.copy_detect_minhash_count
        {
            return Err(format!(
                "copy_detect_lsh_bands * copy_detect_lsh_rows must equal copy_detect_minhash_count, got {} * {} = {} != {}",
                self.copy_detect_lsh_bands,
                self.copy_detect_lsh_rows,
                self.copy_detect_lsh_bands * self.copy_detect_lsh_rows,
                self.copy_detect_minhash_count
            ));
        }
        if self.copy_detect_max_tree_files == 0 {
            return Err("copy_detect_max_tree_files: must be > 0, got 0".to_string());
        }
        Ok(())
    }
}

/// Stage 3 (Phase 6) complexity multiplier, applied on top of a
/// `ChangeUnit`'s bucket weight.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(
    feature = "elm_codegen",
    derive(elm_rs::Elm, elm_rs::ElmEncode, elm_rs::ElmDecode)
)]
pub struct ComplexityWeights {
    pub complexity_plain: f64,
    pub complexity_branch: f64,
    pub complexity_nested: f64,
    /// Upper bound any computed complexity multiplier is clamped to.
    pub complexity_cap: f64,
    /// Substantive tokens per one "size unit" (a `ChangeUnit`'s
    /// `size_units` is its token count divided by this).
    pub tokens_per_unit: f64,
}

impl Default for ComplexityWeights {
    fn default() -> Self {
        ComplexityWeights {
            complexity_plain: 1.0,
            complexity_branch: 1.3,
            complexity_nested: 1.6,
            complexity_cap: 1.6,
            tokens_per_unit: 10.0,
        }
    }
}

impl ComplexityWeights {
    fn validate(&self) -> Result<(), String> {
        let nonnegative_fields: [(&str, f64); 4] = [
            ("complexity_plain", self.complexity_plain),
            ("complexity_branch", self.complexity_branch),
            ("complexity_nested", self.complexity_nested),
            ("complexity_cap", self.complexity_cap),
        ];
        for (name, value) in nonnegative_fields {
            if !value.is_finite() || value < 0.0 {
                return Err(format!("{name}: must be finite and >= 0, got {value}"));
            }
        }

        if !self.tokens_per_unit.is_finite() || self.tokens_per_unit <= 0.0 {
            return Err(format!(
                "tokens_per_unit: must be finite and > 0, got {}",
                self.tokens_per_unit
            ));
        }

        Ok(())
    }
}

/// Content-type factors (Phase 7). As of `ALGORITHM_VERSION` 4,
/// Production/Test/Comment/Doc Pts are all routed from a block's
/// already-computed bucket-weighted points (see `summary.rs`'s
/// `score_content_factors` doc comment), not priced as an independent
/// `factor * line_units` measurement. `factor_comment`/`factor_doc` act
/// as *relative* split-weights over that routing: they change how much of
/// the block's points Comment/Doc carve out, but Comment + Doc always
/// stays an exact share of it. `factor_production`/`factor_test`
/// (`ALGORITHM_VERSION` 9 onward -- dead config from 4 through 8, see
/// `version.rs`'s bump note) are different: a live multiplier applied
/// *after* Comment/Doc are carved out, scaling Production Pts/Test Pts up
/// or down from their routed share. `1.0` (the default) is a no-op, so
/// `Production + Test + Comment + Doc == added_points` still holds
/// exactly at the default -- away from `1.0` it deliberately does not,
/// trading that invariant for a tunable Production/Test weighting (see
/// `apply_content_split`'s own doc in `summary/stages/content.rs`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(
    feature = "elm_codegen",
    derive(elm_rs::Elm, elm_rs::ElmEncode, elm_rs::ElmDecode)
)]
pub struct ContentFactors {
    pub factor_production: f64,
    pub factor_test: f64,
    /// NOT 0.3 -- the design doc explicitly removes the old blanket
    /// comment discount; see `WEIGHTED_LOC_PLAN_UPDATED.md`.
    pub factor_comment: f64,
    /// Doxygen/docstring-tagged documentation content.
    pub factor_doc: f64,
    pub factor_blank: f64,
    /// Weight applied to old-side content with no reuse/move match
    /// anywhere (pure deletions), distinct from `bucket_new`'s new-side
    /// counterpart.
    pub removed_content_weight: f64,
}

impl Default for ContentFactors {
    fn default() -> Self {
        ContentFactors {
            factor_production: 1.0,
            factor_test: 1.0,
            factor_comment: 1.0,
            factor_doc: 1.0,
            factor_blank: 0.0,
            removed_content_weight: 0.3,
        }
    }
}

impl ContentFactors {
    fn validate(&self) -> Result<(), String> {
        let nonnegative_fields: [(&str, f64); 6] = [
            ("factor_production", self.factor_production),
            ("factor_test", self.factor_test),
            ("factor_comment", self.factor_comment),
            ("factor_doc", self.factor_doc),
            ("factor_blank", self.factor_blank),
            ("removed_content_weight", self.removed_content_weight),
        ];
        for (name, value) in nonnegative_fields {
            if !value.is_finite() || value < 0.0 {
                return Err(format!("{name}: must be finite and >= 0, got {value}"));
            }
        }
        Ok(())
    }
}

/// Traceability (Phase 7).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(
    feature = "elm_codegen",
    derive(elm_rs::Elm, elm_rs::ElmEncode, elm_rs::ElmDecode)
)]
#[serde(default)]
pub struct TraceabilityConfig {
    pub polyspace_justification_weight: f64,
    pub ctc_justification_weight: f64,
    /// Points awarded per traceability-tag occurrence (e.g. a requirement
    /// ID comment), counted once even if the same tag reappears across a
    /// relocation vs. a genuinely new occurrence.
    pub traceability_weight: f64,
    /// User-configured regexes/patterns identifying a traceability tag
    /// (e.g. `REQ-\d+`); no built-in default -- an empty list disables
    /// traceability scoring entirely.
    pub traceability_tag_patterns: Vec<String>,
}

fn justification_weight_default() -> f64 {
    1.0
}

fn validate_justification_weights(polyspace: Option<f64>, ctc: Option<f64>) -> Result<(), String> {
    for (name, value) in [("polyspace_justification_weight", polyspace), ("ctc_justification_weight", ctc)] {
        if value.is_some_and(|v| !v.is_finite() || v < 0.0) {
            return Err(format!("{name}: must be finite and >= 0"));
        }
    }
    Ok(())
}

impl Default for TraceabilityConfig {
    fn default() -> Self {
        TraceabilityConfig {
            polyspace_justification_weight: justification_weight_default(),
            ctc_justification_weight: justification_weight_default(),
            traceability_weight: 1.0,
            traceability_tag_patterns: Vec::new(),
        }
    }
}

impl TraceabilityConfig {
    fn validate(&self) -> Result<(), String> {
        validate_justification_weights(
            Some(self.polyspace_justification_weight),
            Some(self.ctc_justification_weight),
        )?;
        if !self.traceability_weight.is_finite() || self.traceability_weight < 0.0 {
            return Err(format!(
                "traceability_weight: must be finite and >= 0, got {}",
                self.traceability_weight
            ));
        }
        Ok(())
    }
}

/// Tunable weights/thresholds for every stage of the scoring model, grouped
/// by the pipeline stage/concern each sub-struct belongs to (see each
/// sub-struct's own doc). `Default` matches
/// `WEIGHTED_LOC_PLAN_UPDATED.md`'s tables exactly, so an absent
/// `effort_weights:` config section reproduces the documented design.
/// The config file (`report_settings.yaml`) still never deserializes this
/// type directly -- only `EffortWeightsOverride` (below) is read from
/// config, then merged onto `EffortWeights::default()` via `apply_to`.
/// `Serialize`/`Deserialize` here (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`
/// Phase 1) are for the dashboard's Elm-side weight-editing round trip
/// instead: the dashboard serves the effective weights as JSON for
/// display/editing, and later deserializes an edited copy back -- a
/// completely separate path from the YAML config loader above.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(
    feature = "elm_codegen",
    derive(elm_rs::Elm, elm_rs::ElmEncode, elm_rs::ElmDecode)
)]
pub struct EffortWeights {
    pub buckets: BucketWeights,
    pub move_detect: MoveDetectParams,
    /// Cross-PR move-detection knobs (`CROSS_PR_MOVE_DETECTION_PLAN.md`);
    /// only consulted when `--cross-pr-move-detect` is passed (`cli.rs`)
    /// -- an absent config section/CLI flag means `cross_pr_move.rs`'s
    /// matching pass never runs at all, independent of these defaults.
    pub cross_pr_move: CrossPrMoveDetectParams,
    /// Copy-from-untouched-code detection knobs
    /// (`COPY_FROM_UNTOUCHED_CODE_DETECTION_PLAN.md`); only consulted
    /// when `--copy-detect` is passed (`cli.rs`) -- same opt-in spirit
    /// as `cross_pr_move` above.
    pub copy_detect: CopyDetectParams,
    pub complexity: ComplexityWeights,
    pub content: ContentFactors,
    pub traceability: TraceabilityConfig,
}

impl EffortWeights {
    /// Full-struct validation: every field is finite, bucket/threshold
    /// fields are fractions in `[0, 1]`, the three `threshold_*` fields
    /// are strictly increasing, `tokens_per_unit` is positive, and
    /// `move_candidate_budget` is nonzero -- delegated to each sub-struct's
    /// own `validate`. Called on the fully-merged weights (defaults + any
    /// config override applied) so cross-field checks like threshold
    /// ordering see the real, final values -- `EffortWeightsOverride::validate`
    /// below only checks fields the config actually set, in isolation.
    pub fn validate(&self) -> Result<(), String> {
        self.buckets.validate()?;
        self.move_detect.validate()?;
        self.cross_pr_move.validate()?;
        self.copy_detect.validate()?;
        self.complexity.validate()?;
        self.content.validate()?;
        self.traceability.validate()?;
        Ok(())
    }
}

/// Partial override of `BucketWeights`, every field `Option<T>`.
#[derive(Debug, Clone, Default)]
pub struct BucketWeightsOverride {
    pub bucket_formatting: Option<f64>,
    pub bucket_low: Option<f64>,
    pub bucket_medium_low: Option<f64>,
    pub bucket_medium_high: Option<f64>,
    pub bucket_high: Option<f64>,
    pub bucket_move: Option<f64>,
    pub bucket_copy: Option<f64>,
    pub bucket_new: Option<f64>,
    pub threshold_low: Option<f64>,
    pub threshold_medium_low: Option<f64>,
    pub threshold_medium_high: Option<f64>,
}

impl BucketWeightsOverride {
    fn validate(&self) -> Result<(), String> {
        let fraction_fields: [(&str, Option<f64>); 11] = [
            ("bucket_formatting", self.bucket_formatting),
            ("bucket_low", self.bucket_low),
            ("bucket_medium_low", self.bucket_medium_low),
            ("bucket_medium_high", self.bucket_medium_high),
            ("bucket_high", self.bucket_high),
            ("bucket_move", self.bucket_move),
            ("bucket_copy", self.bucket_copy),
            ("bucket_new", self.bucket_new),
            ("threshold_low", self.threshold_low),
            ("threshold_medium_low", self.threshold_medium_low),
            ("threshold_medium_high", self.threshold_medium_high),
        ];
        for (name, value) in fraction_fields {
            if let Some(value) = value
                && (!value.is_finite() || !(0.0..=1.0).contains(&value))
            {
                return Err(format!("{name}: must be finite and in [0, 1], got {value}"));
            }
        }
        Ok(())
    }

    fn apply_to(self, base: BucketWeights) -> BucketWeights {
        BucketWeights {
            bucket_formatting: self.bucket_formatting.unwrap_or(base.bucket_formatting),
            bucket_low: self.bucket_low.unwrap_or(base.bucket_low),
            bucket_medium_low: self.bucket_medium_low.unwrap_or(base.bucket_medium_low),
            bucket_medium_high: self.bucket_medium_high.unwrap_or(base.bucket_medium_high),
            bucket_high: self.bucket_high.unwrap_or(base.bucket_high),
            bucket_move: self.bucket_move.unwrap_or(base.bucket_move),
            bucket_copy: self.bucket_copy.unwrap_or(base.bucket_copy),
            bucket_new: self.bucket_new.unwrap_or(base.bucket_new),
            threshold_low: self.threshold_low.unwrap_or(base.threshold_low),
            threshold_medium_low: self
                .threshold_medium_low
                .unwrap_or(base.threshold_medium_low),
            threshold_medium_high: self
                .threshold_medium_high
                .unwrap_or(base.threshold_medium_high),
        }
    }
}

/// Partial override of `MoveDetectParams`, every field `Option<T>`.
#[derive(Debug, Clone, Default)]
pub struct MoveDetectParamsOverride {
    pub move_match_threshold: Option<f64>,
    pub move_min_tokens: Option<usize>,
    pub move_min_distinct_tokens: Option<usize>,
    pub move_candidate_budget: Option<u64>,
}

impl MoveDetectParamsOverride {
    fn validate(&self) -> Result<(), String> {
        if let Some(value) = self.move_match_threshold
            && (!value.is_finite() || !(0.0..=1.0).contains(&value))
        {
            return Err(format!(
                "move_match_threshold: must be finite and in [0, 1], got {value}"
            ));
        }
        if self.move_candidate_budget == Some(0) {
            return Err("move_candidate_budget: must be > 0, got 0".to_string());
        }
        Ok(())
    }

    fn apply_to(self, base: MoveDetectParams) -> MoveDetectParams {
        MoveDetectParams {
            move_match_threshold: self
                .move_match_threshold
                .unwrap_or(base.move_match_threshold),
            move_min_tokens: self.move_min_tokens.unwrap_or(base.move_min_tokens),
            move_min_distinct_tokens: self
                .move_min_distinct_tokens
                .unwrap_or(base.move_min_distinct_tokens),
            move_candidate_budget: self
                .move_candidate_budget
                .unwrap_or(base.move_candidate_budget),
        }
    }
}

/// Partial override of `CrossPrMoveDetectParams`, every field
/// `Option<T>` -- mirrors `MoveDetectParamsOverride` above exactly,
/// field-for-field, with the addition of `cross_pr_move_max_days` (no
/// in-PR analog to mirror).
#[derive(Debug, Clone, Default)]
pub struct CrossPrMoveDetectParamsOverride {
    pub cross_pr_move_match_threshold: Option<f64>,
    pub cross_pr_move_min_tokens: Option<usize>,
    pub cross_pr_move_min_distinct_tokens: Option<usize>,
    pub cross_pr_move_candidate_budget: Option<u64>,
    pub cross_pr_move_max_days: Option<i64>,
}

impl CrossPrMoveDetectParamsOverride {
    fn validate(&self) -> Result<(), String> {
        if let Some(value) = self.cross_pr_move_match_threshold
            && (!value.is_finite() || !(0.0..=1.0).contains(&value))
        {
            return Err(format!(
                "cross_pr_move_match_threshold: must be finite and in [0, 1], got {value}"
            ));
        }
        if self.cross_pr_move_candidate_budget == Some(0) {
            return Err("cross_pr_move_candidate_budget: must be > 0, got 0".to_string());
        }
        Ok(())
    }

    fn apply_to(self, base: CrossPrMoveDetectParams) -> CrossPrMoveDetectParams {
        CrossPrMoveDetectParams {
            cross_pr_move_match_threshold: self
                .cross_pr_move_match_threshold
                .unwrap_or(base.cross_pr_move_match_threshold),
            cross_pr_move_min_tokens: self
                .cross_pr_move_min_tokens
                .unwrap_or(base.cross_pr_move_min_tokens),
            cross_pr_move_min_distinct_tokens: self
                .cross_pr_move_min_distinct_tokens
                .unwrap_or(base.cross_pr_move_min_distinct_tokens),
            cross_pr_move_candidate_budget: self
                .cross_pr_move_candidate_budget
                .unwrap_or(base.cross_pr_move_candidate_budget),
            cross_pr_move_max_days: self
                .cross_pr_move_max_days
                .unwrap_or(base.cross_pr_move_max_days),
        }
    }
}

/// Partial override of `CopyDetectParams`, every field `Option<T>`.
/// Mirrors `CopyDetectParams`'s own field set exactly; the LSH banding
/// cross-field invariant (`bands * rows == minhash_count`) is checked on
/// the merged result (`CopyDetectParams::validate`), not here -- same
/// convention as `BucketWeightsOverride`'s threshold ordering check.
#[derive(Debug, Clone, Default)]
pub struct CopyDetectParamsOverride {
    pub copy_detect_shingle_size: Option<usize>,
    pub copy_detect_minhash_count: Option<usize>,
    pub copy_detect_lsh_bands: Option<usize>,
    pub copy_detect_lsh_rows: Option<usize>,
    pub copy_detect_min_tokens: Option<usize>,
    pub copy_detect_match_threshold: Option<f64>,
    pub copy_detect_max_tree_files: Option<u64>,
}

impl CopyDetectParamsOverride {
    fn validate(&self) -> Result<(), String> {
        if let Some(value) = self.copy_detect_match_threshold
            && (!value.is_finite() || !(0.0..=1.0).contains(&value))
        {
            return Err(format!(
                "copy_detect_match_threshold: must be finite and in [0, 1], got {value}"
            ));
        }
        if self.copy_detect_shingle_size == Some(0) {
            return Err("copy_detect_shingle_size: must be > 0, got 0".to_string());
        }
        if self.copy_detect_minhash_count == Some(0) {
            return Err("copy_detect_minhash_count: must be > 0, got 0".to_string());
        }
        if self.copy_detect_lsh_bands == Some(0) {
            return Err("copy_detect_lsh_bands: must be > 0, got 0".to_string());
        }
        if self.copy_detect_lsh_rows == Some(0) {
            return Err("copy_detect_lsh_rows: must be > 0, got 0".to_string());
        }
        if self.copy_detect_max_tree_files == Some(0) {
            return Err("copy_detect_max_tree_files: must be > 0, got 0".to_string());
        }
        Ok(())
    }

    fn apply_to(self, base: CopyDetectParams) -> CopyDetectParams {
        CopyDetectParams {
            copy_detect_shingle_size: self
                .copy_detect_shingle_size
                .unwrap_or(base.copy_detect_shingle_size),
            copy_detect_minhash_count: self
                .copy_detect_minhash_count
                .unwrap_or(base.copy_detect_minhash_count),
            copy_detect_lsh_bands: self
                .copy_detect_lsh_bands
                .unwrap_or(base.copy_detect_lsh_bands),
            copy_detect_lsh_rows: self
                .copy_detect_lsh_rows
                .unwrap_or(base.copy_detect_lsh_rows),
            copy_detect_min_tokens: self
                .copy_detect_min_tokens
                .unwrap_or(base.copy_detect_min_tokens),
            copy_detect_match_threshold: self
                .copy_detect_match_threshold
                .unwrap_or(base.copy_detect_match_threshold),
            copy_detect_max_tree_files: self
                .copy_detect_max_tree_files
                .unwrap_or(base.copy_detect_max_tree_files),
        }
    }
}

/// Partial override of `ComplexityWeights`, every field `Option<T>`.
#[derive(Debug, Clone, Default)]
pub struct ComplexityWeightsOverride {
    pub complexity_plain: Option<f64>,
    pub complexity_branch: Option<f64>,
    pub complexity_nested: Option<f64>,
    pub complexity_cap: Option<f64>,
    pub tokens_per_unit: Option<f64>,
}

impl ComplexityWeightsOverride {
    fn validate(&self) -> Result<(), String> {
        let nonnegative_fields: [(&str, Option<f64>); 4] = [
            ("complexity_plain", self.complexity_plain),
            ("complexity_branch", self.complexity_branch),
            ("complexity_nested", self.complexity_nested),
            ("complexity_cap", self.complexity_cap),
        ];
        for (name, value) in nonnegative_fields {
            if let Some(value) = value
                && (!value.is_finite() || value < 0.0)
            {
                return Err(format!("{name}: must be finite and >= 0, got {value}"));
            }
        }

        if let Some(value) = self.tokens_per_unit
            && (!value.is_finite() || value <= 0.0)
        {
            return Err(format!(
                "tokens_per_unit: must be finite and > 0, got {value}"
            ));
        }

        Ok(())
    }

    fn apply_to(self, base: ComplexityWeights) -> ComplexityWeights {
        ComplexityWeights {
            complexity_plain: self.complexity_plain.unwrap_or(base.complexity_plain),
            complexity_branch: self.complexity_branch.unwrap_or(base.complexity_branch),
            complexity_nested: self.complexity_nested.unwrap_or(base.complexity_nested),
            complexity_cap: self.complexity_cap.unwrap_or(base.complexity_cap),
            tokens_per_unit: self.tokens_per_unit.unwrap_or(base.tokens_per_unit),
        }
    }
}

/// Partial override of `ContentFactors`, every field `Option<T>`.
#[derive(Debug, Clone, Default)]
pub struct ContentFactorsOverride {
    pub factor_production: Option<f64>,
    pub factor_test: Option<f64>,
    pub factor_comment: Option<f64>,
    pub factor_doc: Option<f64>,
    pub factor_blank: Option<f64>,
    pub removed_content_weight: Option<f64>,
}

impl ContentFactorsOverride {
    fn validate(&self) -> Result<(), String> {
        let nonnegative_fields: [(&str, Option<f64>); 6] = [
            ("factor_production", self.factor_production),
            ("factor_test", self.factor_test),
            ("factor_comment", self.factor_comment),
            ("factor_doc", self.factor_doc),
            ("factor_blank", self.factor_blank),
            ("removed_content_weight", self.removed_content_weight),
        ];
        for (name, value) in nonnegative_fields {
            if let Some(value) = value
                && (!value.is_finite() || value < 0.0)
            {
                return Err(format!("{name}: must be finite and >= 0, got {value}"));
            }
        }
        Ok(())
    }

    fn apply_to(self, base: ContentFactors) -> ContentFactors {
        ContentFactors {
            factor_production: self.factor_production.unwrap_or(base.factor_production),
            factor_test: self.factor_test.unwrap_or(base.factor_test),
            factor_comment: self.factor_comment.unwrap_or(base.factor_comment),
            factor_doc: self.factor_doc.unwrap_or(base.factor_doc),
            factor_blank: self.factor_blank.unwrap_or(base.factor_blank),
            removed_content_weight: self
                .removed_content_weight
                .unwrap_or(base.removed_content_weight),
        }
    }
}

/// Partial override of `TraceabilityConfig`, every field `Option<T>`.
#[derive(Debug, Clone, Default)]
pub struct TraceabilityConfigOverride {
    pub polyspace_justification_weight: Option<f64>,
    pub ctc_justification_weight: Option<f64>,
    pub traceability_weight: Option<f64>,
    pub traceability_tag_patterns: Option<Vec<String>>,
}

impl TraceabilityConfigOverride {
    fn validate(&self) -> Result<(), String> {
        validate_justification_weights(self.polyspace_justification_weight, self.ctc_justification_weight)?;
        if let Some(value) = self.traceability_weight
            && (!value.is_finite() || value < 0.0)
        {
            return Err(format!(
                "traceability_weight: must be finite and >= 0, got {value}"
            ));
        }
        Ok(())
    }

    fn apply_to(self, base: TraceabilityConfig) -> TraceabilityConfig {
        TraceabilityConfig {
            polyspace_justification_weight: self.polyspace_justification_weight.unwrap_or(base.polyspace_justification_weight),
            ctc_justification_weight: self.ctc_justification_weight.unwrap_or(base.ctc_justification_weight),
            traceability_weight: self.traceability_weight.unwrap_or(base.traceability_weight),
            traceability_tag_patterns: self
                .traceability_tag_patterns
                .unwrap_or(base.traceability_tag_patterns),
        }
    }
}

/// Partial `effort_weights:` config override, merged onto
/// `EffortWeights::default()` -- mirrors `CommentStyleOverride`
/// (`comments/styles.rs:43-50`): every field `Option<T>`, unknown config
/// keys rejected rather than silently ignored, and a `validate()` that
/// only looks at fields the config actually set. Grouped into the same
/// sub-structs as `EffortWeights` for Rust-side ergonomics, but the wire
/// format (`RawEffortWeightsOverride` below) stays flat: serde's
/// `deny_unknown_fields` does not propagate reliably through
/// `#[serde(flatten)]` boundaries, so the actual deserialization happens
/// against a flat shape and is then redistributed into these groups.
#[derive(Debug, Clone, Default)]
pub struct EffortWeightsOverride {
    pub buckets: BucketWeightsOverride,
    pub move_detect: MoveDetectParamsOverride,
    pub cross_pr_move: CrossPrMoveDetectParamsOverride,
    pub copy_detect: CopyDetectParamsOverride,
    pub complexity: ComplexityWeightsOverride,
    pub content: ContentFactorsOverride,
    pub traceability: TraceabilityConfigOverride,
}

/// Flat wire-format mirror of `EffortWeightsOverride`'s 40 fields -- see
/// `EffortWeightsOverride`'s doc for why this stays flat instead of using
/// `#[serde(flatten)]` directly on the public, grouped type.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEffortWeightsOverride {
    #[serde(default)]
    bucket_formatting: Option<f64>,
    #[serde(default)]
    bucket_low: Option<f64>,
    #[serde(default)]
    bucket_medium_low: Option<f64>,
    #[serde(default)]
    bucket_medium_high: Option<f64>,
    #[serde(default)]
    bucket_high: Option<f64>,
    #[serde(default)]
    bucket_move: Option<f64>,
    #[serde(default)]
    bucket_copy: Option<f64>,
    #[serde(default)]
    bucket_new: Option<f64>,
    #[serde(default)]
    threshold_low: Option<f64>,
    #[serde(default)]
    threshold_medium_low: Option<f64>,
    #[serde(default)]
    threshold_medium_high: Option<f64>,
    #[serde(default)]
    move_match_threshold: Option<f64>,
    #[serde(default)]
    move_min_tokens: Option<usize>,
    #[serde(default)]
    move_min_distinct_tokens: Option<usize>,
    #[serde(default)]
    move_candidate_budget: Option<u64>,
    #[serde(default)]
    cross_pr_move_match_threshold: Option<f64>,
    #[serde(default)]
    cross_pr_move_min_tokens: Option<usize>,
    #[serde(default)]
    cross_pr_move_min_distinct_tokens: Option<usize>,
    #[serde(default)]
    cross_pr_move_candidate_budget: Option<u64>,
    #[serde(default)]
    cross_pr_move_max_days: Option<i64>,
    #[serde(default)]
    copy_detect_shingle_size: Option<usize>,
    #[serde(default)]
    copy_detect_minhash_count: Option<usize>,
    #[serde(default)]
    copy_detect_lsh_bands: Option<usize>,
    #[serde(default)]
    copy_detect_lsh_rows: Option<usize>,
    #[serde(default)]
    copy_detect_min_tokens: Option<usize>,
    #[serde(default)]
    copy_detect_match_threshold: Option<f64>,
    #[serde(default)]
    copy_detect_max_tree_files: Option<u64>,
    #[serde(default)]
    complexity_plain: Option<f64>,
    #[serde(default)]
    complexity_branch: Option<f64>,
    #[serde(default)]
    complexity_nested: Option<f64>,
    #[serde(default)]
    complexity_cap: Option<f64>,
    #[serde(default)]
    tokens_per_unit: Option<f64>,
    #[serde(default)]
    factor_production: Option<f64>,
    #[serde(default)]
    factor_test: Option<f64>,
    #[serde(default)]
    factor_comment: Option<f64>,
    #[serde(default)]
    factor_doc: Option<f64>,
    #[serde(default)]
    factor_blank: Option<f64>,
    #[serde(default)]
    removed_content_weight: Option<f64>,
    #[serde(default)]
    polyspace_justification_weight: Option<f64>,
    #[serde(default)]
    ctc_justification_weight: Option<f64>,
    #[serde(default)]
    traceability_weight: Option<f64>,
    #[serde(default)]
    traceability_tag_patterns: Option<Vec<String>>,
}

impl From<RawEffortWeightsOverride> for EffortWeightsOverride {
    fn from(raw: RawEffortWeightsOverride) -> Self {
        EffortWeightsOverride {
            buckets: BucketWeightsOverride {
                bucket_formatting: raw.bucket_formatting,
                bucket_low: raw.bucket_low,
                bucket_medium_low: raw.bucket_medium_low,
                bucket_medium_high: raw.bucket_medium_high,
                bucket_high: raw.bucket_high,
                bucket_move: raw.bucket_move,
                bucket_copy: raw.bucket_copy,
                bucket_new: raw.bucket_new,
                threshold_low: raw.threshold_low,
                threshold_medium_low: raw.threshold_medium_low,
                threshold_medium_high: raw.threshold_medium_high,
            },
            move_detect: MoveDetectParamsOverride {
                move_match_threshold: raw.move_match_threshold,
                move_min_tokens: raw.move_min_tokens,
                move_min_distinct_tokens: raw.move_min_distinct_tokens,
                move_candidate_budget: raw.move_candidate_budget,
            },
            cross_pr_move: CrossPrMoveDetectParamsOverride {
                cross_pr_move_match_threshold: raw.cross_pr_move_match_threshold,
                cross_pr_move_min_tokens: raw.cross_pr_move_min_tokens,
                cross_pr_move_min_distinct_tokens: raw.cross_pr_move_min_distinct_tokens,
                cross_pr_move_candidate_budget: raw.cross_pr_move_candidate_budget,
                cross_pr_move_max_days: raw.cross_pr_move_max_days,
            },
            copy_detect: CopyDetectParamsOverride {
                copy_detect_shingle_size: raw.copy_detect_shingle_size,
                copy_detect_minhash_count: raw.copy_detect_minhash_count,
                copy_detect_lsh_bands: raw.copy_detect_lsh_bands,
                copy_detect_lsh_rows: raw.copy_detect_lsh_rows,
                copy_detect_min_tokens: raw.copy_detect_min_tokens,
                copy_detect_match_threshold: raw.copy_detect_match_threshold,
                copy_detect_max_tree_files: raw.copy_detect_max_tree_files,
            },
            complexity: ComplexityWeightsOverride {
                complexity_plain: raw.complexity_plain,
                complexity_branch: raw.complexity_branch,
                complexity_nested: raw.complexity_nested,
                complexity_cap: raw.complexity_cap,
                tokens_per_unit: raw.tokens_per_unit,
            },
            content: ContentFactorsOverride {
                factor_production: raw.factor_production,
                factor_test: raw.factor_test,
                factor_comment: raw.factor_comment,
                factor_doc: raw.factor_doc,
                factor_blank: raw.factor_blank,
                removed_content_weight: raw.removed_content_weight,
            },
            traceability: TraceabilityConfigOverride {
                polyspace_justification_weight: raw.polyspace_justification_weight,
                ctc_justification_weight: raw.ctc_justification_weight,
                traceability_weight: raw.traceability_weight,
                traceability_tag_patterns: raw.traceability_tag_patterns,
            },
        }
    }
}

impl<'de> Deserialize<'de> for EffortWeightsOverride {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        RawEffortWeightsOverride::deserialize(deserializer).map(EffortWeightsOverride::from)
    }
}

impl EffortWeightsOverride {
    /// Checks only the fields this override actually sets, each in
    /// isolation (no cross-field ordering check -- that needs the merged
    /// result, see `EffortWeights::validate`). Error messages name the
    /// offending field, mirroring `comment_styles.{key}: ...`'s shape
    /// (`config.rs:67`) -- delegated to each sub-struct's own `validate`.
    pub fn validate(&self) -> Result<(), String> {
        self.buckets.validate()?;
        self.move_detect.validate()?;
        self.cross_pr_move.validate()?;
        self.copy_detect.validate()?;
        self.complexity.validate()?;
        self.content.validate()?;
        self.traceability.validate()?;
        Ok(())
    }

    /// Merge this override onto `base`, replacing exactly the fields the
    /// config set and leaving every other field untouched.
    pub fn apply_to(self, base: EffortWeights) -> EffortWeights {
        EffortWeights {
            buckets: self.buckets.apply_to(base.buckets),
            move_detect: self.move_detect.apply_to(base.move_detect),
            cross_pr_move: self.cross_pr_move.apply_to(base.cross_pr_move),
            copy_detect: self.copy_detect.apply_to(base.copy_detect),
            complexity: self.complexity.apply_to(base.complexity),
            content: self.content.apply_to(base.content),
            traceability: self.traceability.apply_to(base.traceability),
        }
    }
}

/// How `DiffAnalysisInput::diff_text` was obtained relative to
/// `source_commit_hash`/`dest_commit_hash`: confirmed in Phase 0
/// (`bitbucket/prs.rs`'s `fetch_pr_diff` doc comment) to always be
/// `DirectDiff` today -- `MergeBase` is reserved for Phase 9's open
/// question about switching the comparison baseline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum ComparisonMode {
    DirectDiff,
    #[allow(dead_code)] // reserved for Phase 9, not produced anywhere yet
    MergeBase,
}

/// Everything `score_pr_diff` (Phase 8) needs to score one PR's diff.
/// Assembled by orchestration code (Phase 10's `fetch_weighted_loc`); the
/// scorer itself never performs I/O.
#[derive(Debug, Clone)]
pub(crate) struct DiffAnalysisInput {
    pub diff_text: String,
    pub source_commit_hash: String,
    pub dest_commit_hash: String,
    pub comparison_mode: ComparisonMode,
    /// Full file content by path, for blocks that need lexical context
    /// beyond the diff hunk (Phase 9); `None` means the fetch was
    /// attempted and failed/was skipped, not "file doesn't exist".
    pub original_snapshots: HashMap<String, Option<String>>,
    pub completeness: InputCompleteness,
}

/// Discrete Stage 1 novelty/origin bucket a `ChangeUnit` falls into (see
/// `WEIGHTED_LOC_PLAN_UPDATED.md`'s bucket-weight table). `Formatting`
/// through `High` are ordered by `edit_fraction`; `Move`/`Copy`/`New`
/// come from Stage 2 instead of an `edit_fraction` bucket. `Copy` is a
/// Step 6 addition (`COPY_FROM_UNTOUCHED_CODE_DETECTION_PLAN.md`):
/// `New`-origin content `find_copy_candidates` (`copy_detect.rs`)
/// matched against untouched repo-tree content, reclassified here by
/// `apply_copy_detect_corrections`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub(crate) enum Bucket {
    Formatting,
    Low,
    MediumLow,
    MediumHigh,
    High,
    Move,
    Copy,
    New,
}

impl BucketWeights {
    pub(crate) fn weight(&self, bucket: Bucket) -> f64 {
        match bucket {
            Bucket::Formatting => self.bucket_formatting,
            Bucket::Low => self.bucket_low,
            Bucket::MediumLow => self.bucket_medium_low,
            Bucket::MediumHigh => self.bucket_medium_high,
            Bucket::High => self.bucket_high,
            Bucket::Move => self.bucket_move,
            Bucket::Copy => self.bucket_copy,
            Bucket::New => self.bucket_new,
        }
    }
}

/// Aggregate points/count for one `Bucket` across an entire PR.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct CategoryTotals {
    pub points: f64,
    pub unit_count: u64,
}

/// Points broken out by content type (Phase 7). `traceability` is an
/// independent add-on, not folded into `added_points`/`removed_points`.
/// `production`/`test`/`comment`/`doc` are **not** independent of the
/// `Bucket`/complexity breakdown above (`ALGORITHM_VERSION` 4 onward):
/// each routes its own share of the same block's already-computed
/// bucket-weighted points -- see `summary.rs`'s `score_content_factors`
/// doc comment and `docs/ideation_production_test_from_added_points.md`'s
/// "Resolved direction". At `ContentFactors`'s default weights (`factor_production
/// = factor_test = 1.0`) the four still sum back to `added_points` exactly
/// (modulo float epsilon); away from that default `factor_production`/
/// `factor_test` scale `production`/`test` independently of that share
/// (`ALGORITHM_VERSION` 9 onward, see `version.rs`'s bump note), so the
/// sum no longer holds in general -- see `ContentFactors`'s own doc.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct ArtifactTotals {
    pub production: f64,
    pub test: f64,
    pub comment: f64,
    pub doc: f64,
    pub traceability: f64,
    #[serde(default)]
    pub justifications: JustificationTotals,
    /// Raw occurrence count behind `traceability` above, for the
    /// Added/Updated/Removed actions only (each scored at
    /// `traceability_weight`) -- kept separately from the already-weighted
    /// `traceability` sum so a client-side recompute (the dynamic-weights
    /// panel's Traceability slider) can replay
    /// `traceability_added_removed_count * live_traceability_weight +
    /// traceability_relocated_count * live_bucket_move` without
    /// re-running diff analysis. See `Score.elm`'s own doc comment for the
    /// Tier-1-style wire-field rationale. `#[serde(default)]` so a cache
    /// entry written before this field existed still deserializes (as
    /// `0.0`), same convention `raw_grid` above already uses.
    #[serde(default)]
    pub traceability_added_removed_count: f64,
    /// Raw occurrence count behind `traceability` above, for the
    /// Relocated action only (scored at `bucket_move`, not
    /// `traceability_weight`) -- see
    /// `traceability_added_removed_count`'s own doc for why this is
    /// tracked separately and `#[serde(default)]`.
    #[serde(default)]
    pub traceability_relocated_count: f64,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct JustificationTotals {
    pub polyspace_lines: u64,
    pub ctc_lines: u64,
    pub polyspace_points: f64,
    pub ctc_points: f64,
}

/// One `Bucket`'s raw (pre-bucket-weight, pre-complexity-multiplier)
/// size units, split across the same four content-type categories as
/// `ArtifactTotals` -- the joint bucket x content-type cell
/// `ScoringResult::raw_grid` is keyed by `Bucket` to produce
/// (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 1's dashboard weight-
/// recompute cache: the dashboard can reconstruct an alternate
/// `by_category`/`by_artifact` split for a hypothetical `EffortWeights`
/// edit from `size_units * bucket_weight(bucket) * complexity` without
/// re-running diff analysis, provided it also knows the per-cell
/// complexity multiplier it's holding fixed -- see `summary/stages/
/// content.rs`'s accumulation doc for exactly how these cells are
/// populated). Deliberately *not* independent of `factor_comment`/
/// `factor_doc`, though: the production/test vs. comment/doc split
/// ratio for a cell is computed the same way `ArtifactTotals`'s own
/// split already is (`content.rs`'s `score_content_factors`), so it
/// bakes in whatever those two weights were at scoring time -- same
/// pre-existing limitation `ArtifactTotals` already has today, not a
/// new one introduced here. No `traceability` cell: traceability stays
/// a flat add-on independent of the bucket axis, same as on
/// `ArtifactTotals`.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct RawContentSplit {
    pub production: f64,
    pub test: f64,
    pub comment: f64,
    pub doc: f64,
}

/// `RawContentSplit`'s per-bucket cell, further split by Stage 3's
/// `ComplexityShape` -- `ScoringResult::raw_grid_by_shape`'s per-bucket
/// value. Reuses `RawContentSplit`'s own four content-type fields
/// unchanged per shape, rather than a `(Bucket, ComplexityShape)` tuple
/// map key: `serde_json` only supports a plain enum (not a tuple) as a
/// `HashMap` key (see `Bucket`'s own existing precedent as `raw_grid`'s
/// key), so nesting one more single-enum-keyed level inside
/// `RawContentSplit`'s existing per-bucket shape is what still
/// round-trips through `cache.rs`'s JSON exactly like `raw_grid`
/// already does.
///
/// Each shape's cell stores the exact same pre-bucket-weight,
/// pre-complexity-multiplier size units `raw_grid`'s own cells do (see
/// its doc) -- summing `plain + branch + nested` field-for-field
/// reproduces `raw_grid`'s own bucket cell exactly, since a
/// `(block_id, bucket)` raw-unit contribution always resolves to
/// exactly one shape (`score_complexity`'s own old/new "maximum of the
/// two" rule still applies before this ever splits by shape). This is
/// what lets `Score.elm`'s Complexity sliders recompute bit-for-bit
/// exactly, unlike the Content-Type Factor sliders' `neutral_content_grid`
/// below (see its own doc for why that one can't be exact in general).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct ByShapeRawSplit {
    pub plain: RawContentSplit,
    pub branch: RawContentSplit,
    pub nested: RawContentSplit,
}

impl ByShapeRawSplit {
    /// Mutable handle to one shape's cell -- the one call site (Step C,
    /// `content.rs`) that needs to route a raw-unit contribution to the
    /// right shape without a `match` at every call site.
    pub(crate) fn cell_mut(&mut self, shape: ComplexityShape) -> &mut RawContentSplit {
        match shape {
            ComplexityShape::Plain => &mut self.plain,
            ComplexityShape::Branch => &mut self.branch,
            ComplexityShape::Nested => &mut self.nested,
        }
    }
}

/// `ScoringResult::neutral_content_grid`'s per-bucket cell -- the same
/// content-type split `RawContentSplit` already makes, but computed
/// with `factor_comment`/`factor_doc` pinned to a neutral `1.0` instead
/// of whatever this run's actual `ContentFactors` were, so a
/// client-side recompute under a *different* live `factor_comment`/
/// `factor_doc` (the dynamic-weights panel's Content-Type Factor
/// sliders) has a pre-factor baseline to reapply a new factor onto --
/// see `Score.elm`'s own doc for the recompute formula.
///
/// Pooled per-bucket only (no shape/per-block axis), same scope
/// decision as `raw_grid` itself originally shipped with before this
/// struct's `ByShapeRawSplit` sibling added the shape axis: exact when
/// a bucket's scored content is dominated by one comment:doc:code
/// density (the common case -- most buckets' blocks share a language/
/// file-type), a named, documented approximation when a single bucket
/// pools blocks of very different density, in the same spirit as
/// `Score.elm`'s pre-existing Tier-1 caveat ("only bit-for-bit exact
/// when complexity multiplier is 1.0"). Production/Test are
/// deliberately *not* split out here (unlike `RawContentSplit`'s four
/// fields): the Production:Test ratio within `code` is independent of
/// `factor_comment`/`factor_doc` entirely (neither factor touches
/// Production/Test classification), so `Score.elm` rescales
/// `RawContentSplit`'s own already-known Production/Test split by the
/// live-recomputed `code` share instead of needing it twice.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct NeutralContentSplit {
    pub comment: f64,
    pub doc: f64,
    pub code: f64,
}

/// One block's raw size-unit content-type split, as four per-size-unit
/// fractions -- retained past Step C's own scoring (same "retained past
/// its own scoring" rationale as `UnresolvedSpan`'s doc) so a later
/// correction pass that only has a `SpanOrigin::New` span's own
/// `size_units` (no access to the original diff text any more) can
/// still split a corrected bucket's raw units across
/// `RawContentSplit`'s four fields using the *exact* proportions Step C
/// already computed for that block, instead of guessing or crediting
/// the whole span as undifferentiated code -- see
/// `apply_copy_detect_corrections`'s own doc (`copy_detect.rs`) for the
/// one caller that needs this today.
///
/// Keyed by `(file_path, new_range)`, deliberately matching
/// `UnresolvedSpan::line_range`'s own convention for a `SpanOrigin::New`
/// span exactly: the whole originating block's new range, not the
/// leftover span's own sub-range (`score_unmatched_pure_span` always
/// pushes `block.new_range` there) -- so a lookup keyed by a
/// `UnresolvedSpan`'s own fields finds the right entry. A flat `Vec`,
/// not a `HashMap<(String, (u64, u64)), _>`: this type round-trips
/// through JSON (`cache.rs`), and a tuple can't serialize as a JSON
/// object key.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct RawContentRatio {
    pub file_path: String,
    pub new_range: (u64, u64),
    /// Already resolved for this block's own `is_test`-ness (a file-level
    /// fact) at the time Step C ran -- a correction pass never needs to
    /// re-derive or re-pass `is_test` itself. The four fractions always
    /// sum to `1.0` (mod float epsilon).
    pub comment_frac: f64,
    pub doc_frac: f64,
    pub production_frac: f64,
    pub test_frac: f64,
    #[serde(default)]
    pub copy_attribution: Option<CopyAttribution>,
}

/// Extra axes needed to move a verified share of a New span into Copy
/// without leaving the What-if grids or artifact totals at the old score.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub(crate) struct CopyAttribution {
    pub shape: ComplexityShape,
    pub neutral: NeutralContentSplit,
}

/// Raw physical line counts, scoped to changed files only -- never to be
/// conflated with repo-wide totals (design doc requirement).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct RawCounts {
    /// `None` means the original line count is unknown for this file
    /// (e.g. snapshot fetch failed) -- never silently treated as zero.
    pub original_lines: Option<u64>,
    pub final_lines: Option<u64>,
    pub added: u64,
    pub removed: u64,
}

/// Confidence of a Stage 2 move/reuse pairing (Phase 5's greedy
/// assignment is explicitly not globally optimal -- `Ambiguous` flags a
/// tie that was not forced to a pick).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum MoveConfidence {
    Exact,
    Approximate,
    Ambiguous,
    VerifiedRelocation,
}

/// A tenth of the ordinary Move rate (0.01 by default). Keep the Move
/// slider applicable to both kinds of reuse without changing their ratio.
pub(crate) const VERIFIED_MOVE_SCALE: f64 = 0.1;

/// The other side of a Stage 2 move/reuse match, when a `ChangeEvidence`
/// entry's bucket is `Bucket::Move`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct MovePairing {
    pub other_path: String,
    pub confidence: MoveConfidence,
    /// The other side's repo and PR id, populated only by the global
    /// cross-PR pass (`cross_pr_move.rs`) -- `None` for every in-PR match
    /// (Stage 2, pure renames, mixed-block pairing), which has no notion
    /// of "another PR" at all. When `other_pr_id` is `Some`, `other_repo`
    /// is always `Some` too: equal to the current PR's own repo for a
    /// same-repo cross-PR match, or a different repo for a literal
    /// cross-repo match (`CROSS_PR_MOVE_DETECTION_PLAN.md`'s "New/changed
    /// types" table). `#[serde(default)]` so a cache entry written before
    /// this field existed still deserializes, as `None` -- "in-PR or
    /// unknown", never misread as a cross-PR match.
    #[serde(default)]
    pub other_repo: Option<String>,
    #[serde(default)]
    pub other_pr_id: Option<u64>,
}

/// One scored `ChangeUnit`'s retained evidence -- the design doc's
/// requirement that a displayed score stay reconstructible from
/// per-change detail, not just rollup totals.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ChangeEvidence {
    pub path: String,
    pub line_range: (u64, u64),
    pub bucket: Bucket,
    pub size_units: f64,
    /// `None` for units with no `edit_fraction` concept (pure `New`/
    /// removed-content units).
    pub edit_fraction: Option<f64>,
    pub complexity_multiplier: f64,
    pub move_pairing: Option<MovePairing>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copy_sources: Vec<CopySource>,
}

impl ChangeEvidence {
    pub(crate) fn move_weight_scale(&self) -> f64 {
        if self.bucket == Bucket::Move
            && self
                .move_pairing
                .as_ref()
                .is_some_and(|pair| pair.confidence == MoveConfidence::VerifiedRelocation)
        {
            VERIFIED_MOVE_SCALE
        } else {
            1.0
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct CopySource {
    pub path: String,
    pub commit: String,
    pub line_range: (u64, u64),
    pub kind: CopyKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CopyKind {
    ExactTokens,
    AlignedTokens,
    IntegerInitializer,
    IntegerSuffixRewrite,
}

impl CopyKind {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::ExactTokens => "Exact token match",
            Self::AlignedTokens => "Unchanged tokens in an adapted file",
            Self::IntegerInitializer => "Same ordered integer values",
            Self::IntegerSuffixRewrite => {
                "Same ordered integer values; uniform unsigned suffix rewrite"
            }
        }
    }
}

/// Per-file original/final-count availability across the whole PR --
/// "unknown" is a distinct state from "zero", never collapsed together.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct BaselineScope {
    pub files_with_known_original: u64,
    pub files_with_unknown_original: u64,
}

/// Input-completeness flags carried from fetch (Phase 10) through to the
/// summary, so a partial diff fetch never silently presents as a
/// complete one.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct InputCompleteness {
    pub diff_truncated: bool,
    pub diff_paginated: bool,
    pub fetch_failed: bool,
    pub snapshot_fetch_failed_paths: Vec<String>,
}

/// Counts of content excluded from scoring entirely (generated/vendor/
/// binary paths) or dropped by a documented min-span/budget rule --
/// always counted, never silently vanished.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct ExcludedCounts {
    pub generated_or_vendored_files: u64,
    pub matching_limited_units: u64,
    /// Files whose diff entry was a `Binary files ... differ` marker
    /// (Phase 3) -- the whole file is skipped, never silently scored as
    /// zero-content source.
    pub binary_files: u64,
}

/// Frozen comparison identity a `WeightedLocSummary` was computed
/// against (Phase 0's `DirectDiff` finding lives in `comparison_mode`
/// here).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ComparisonIdentity {
    pub source_commit_hash: String,
    pub dest_commit_hash: String,
    pub mode: ComparisonMode,
}

/// One file's scoring totals -- the file-keyed analog of `ScoringResult`'s
/// bucket/artifact/raw-grid axes plus `ScoringMetadata`'s move/copy/
/// touched-line counters, flattened into one struct (unlike the PR-level
/// `ScoringResult`/`ScoringMetadata` split) since there's no equivalent
/// "composability" reason to keep them apart at file granularity -- one
/// file row wants one breakdown. Populated at exactly the same call
/// sites that already fold into `ScoringResult`/`ScoringMetadata`'s own
/// PR-wide totals (`summary/stages/edits.rs`, `summary/stages/content.rs`),
/// using the same already-computed amounts, so every merged PR's
/// `ScoringResult::per_file` sums back to that PR's own totals, bit-for-
/// bit, field for field (see `PR_FILE_LEVEL_CHARTS_PLAN.md` Phase B's
/// regression-test requirement). The two later global correction passes
/// (`cross_pr_move.rs::apply_cross_pr_corrections`,
/// `copy_detect.rs::apply_copy_detect_corrections`) also keep this map in
/// sync wherever they adjust the PR-level totals.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct FileScoringTotals {
    pub added_points: f64,
    pub removed_points: f64,
    pub by_category: HashMap<Bucket, CategoryTotals>,
    pub by_artifact: ArtifactTotals,
    pub raw_grid: HashMap<Bucket, RawContentSplit>,
    pub raw_grid_by_shape: HashMap<Bucket, ByShapeRawSplit>,
    pub neutral_content_grid: HashMap<Bucket, NeutralContentSplit>,
    pub moved_lines: u64,
    pub moved_lines_cross_pr: u64,
    pub copied_lines: u64,
    pub pr_touched_lines: u64,
}

/// Compatibility rollups + category/artifact breakdowns -- the headline
/// scoring numbers a caller sums/compares across PRs (`stats.rs`,
/// `row_builders.rs`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct ScoringResult {
    /// Compatibility rollup: total points across added/modified content.
    pub added_points: f64,
    /// Compatibility rollup: total points across independently-removed
    /// content (old-side leftovers with no reuse/move match).
    pub removed_points: f64,
    pub by_category: HashMap<Bucket, CategoryTotals>,
    pub by_artifact: ArtifactTotals,
    /// The bucket x content-type joint breakdown behind `by_category`/
    /// `by_artifact` above -- see `RawContentSplit`'s own doc. A bucket
    /// absent from this map had no scored content in that bucket this
    /// PR, same "absent means never touched, not necessarily zero"
    /// convention `by_category` itself already uses. `#[serde(default)]`
    /// so a cache entry written before this field existed still
    /// deserializes (as an empty map, i.e. "not yet available") instead
    /// of becoming an unreadable cache entry.
    #[serde(default)]
    pub raw_grid: HashMap<Bucket, RawContentSplit>,
    /// `raw_grid`'s own cells, further split by `ComplexityShape` -- see
    /// `ByShapeRawSplit`'s own doc. `#[serde(default)]` for the same
    /// pre-existing-cache-entry reason `raw_grid` itself has it.
    #[serde(default)]
    pub raw_grid_by_shape: HashMap<Bucket, ByShapeRawSplit>,
    /// Pre-`factor_comment`/`factor_doc` content-type split, pooled per
    /// bucket -- see `NeutralContentSplit`'s own doc. `#[serde(default)]`
    /// for the same pre-existing-cache-entry reason `raw_grid` itself
    /// has it.
    #[serde(default)]
    pub neutral_content_grid: HashMap<Bucket, NeutralContentSplit>,
    /// Every scored file's own breakdown, keyed by path -- always
    /// computed, for every merged PR unconditionally (`PR_FILE_LEVEL_CHARTS_PLAN.md`
    /// §1's "when to compute" decision: simplest mental model, no flag).
    /// `#[serde(default)]` so a cache entry written before this field
    /// existed still deserializes (as an empty map) rather than becoming
    /// unreadable; such a PR simply shows no per-file breakdown until it
    /// is naturally rescanned (no forced `ALGORITHM_VERSION` bump -- see
    /// the plan's Phase B task 4 "open call", resolved as a lazy
    /// backfill).
    #[serde(default)]
    pub per_file: HashMap<String, FileScoringTotals>,
}

/// Retained per-change evidence + the comparison/model identity a
/// `WeightedLocSummary` was computed against -- what a reader needs to
/// verify *how* a score was produced, as distinct from the score itself
/// (`ScoringResult`) or its completeness caveats (`ScoringMetadata`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ScoringProvenance {
    pub evidence: Vec<ChangeEvidence>,
    /// Identifies the exact scored input without storing its contents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff_fingerprint: Option<String>,
    pub comparison: ComparisonIdentity,
    pub algorithm_version: u32,
    /// Hash of the effective `EffortWeights` used, so a cached summary
    /// can be invalidated when config changes even if the diff didn't
    /// (Phase 10's cache key).
    pub config_fingerprint: u64,
}

pub(crate) fn diff_fingerprint(text: &str) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Raw counts, move-volume figures, and completeness/limitation caveats
/// -- everything about a `WeightedLocSummary` that isn't itself a score
/// (`ScoringResult`) or that score's supporting evidence
/// (`ScoringProvenance`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct ScoringMetadata {
    pub raw_counts: RawCounts,
    /// Raw (unweighted) line count behind every `Bucket::Move` evidence
    /// row this PR produced -- a cross-file matched block's full line
    /// span (prorated against any residual, see `summary.rs`'s Step B),
    /// plus a whole file's line count for every pure `git mv` rename
    /// (Step D). Deliberately *not* multiplied by `bucket_move`/
    /// complexity: this is the volume a reader sees was moved, distinct
    /// from `by_category[Bucket::Move].points`'s already-discounted
    /// weighted contribution to `added_points` -- the point of this
    /// field is to show "high volume, low cost" side by side with it.
    #[serde(default)]
    pub moved_lines: u64,
    /// The subset of `moved_lines` that came from the global cross-PR
    /// pass (`cross_pr_move.rs`'s `apply_cross_pr_corrections`), same-repo
    /// or cross-repo -- never incremented by Stage 2's in-PR matching.
    /// `moved_lines - moved_lines_cross_pr` is this PR's in-PR-only moved
    /// volume (not stored separately, to avoid a redundant invariant).
    /// Always `0` when `--cross-pr-move-detect` is off, matching that
    /// flag's zero-default-behavior-change requirement. `#[serde(default)]`
    /// so a cache entry written before this field existed deserializes as
    /// `0`, i.e. "no cross-PR correction was ever applied" -- correct,
    /// since cross-PR summaries are never cached (see `cache.rs`).
    #[serde(default)]
    pub moved_lines_cross_pr: u64,
    /// Raw (unweighted) line count behind every `Bucket::Copy` evidence
    /// row this PR produced (`COPY_FROM_UNTOUCHED_CODE_DETECTION_PLAN.md`
    /// Step 6) -- the volume `apply_copy_detect_corrections` reclassified
    /// from `Bucket::New`, distinct from `moved_lines`/
    /// `moved_lines_cross_pr` since copy and move are different effort
    /// semantics (see `BucketWeights::bucket_copy`'s own doc). Always `0`
    /// when `--copy-detect` is off, matching `moved_lines_cross_pr`'s own
    /// zero-default-behavior-change convention. `#[serde(default)]` so a
    /// cache entry written before this field existed still deserializes
    /// as `0` -- correct, since copy-detect-corrected summaries are never
    /// cached either (same reasoning as `moved_lines_cross_pr`'s doc).
    #[serde(default)]
    pub copied_lines: u64,
    /// Total raw (unweighted) line volume this PR touched -- every
    /// scored block's old+new line counts, plus every successfully
    /// snapshotted pure rename's whole-file line count (same scope
    /// `moved_lines` draws from, so `moved_lines as f64 /
    /// pr_touched_lines as f64` is a meaningful share). `0` only for a
    /// genuinely empty diff; a renderer must treat `0` as "0%", never
    /// divide by it.
    #[serde(default)]
    pub pr_touched_lines: u64,
    pub baseline_scope: BaselineScope,
    pub completeness: InputCompleteness,
    pub excluded_counts: ExcludedCounts,
    /// Human-readable limitation notes (e.g. "matching limited: candidate
    /// budget exceeded for 3 files") -- must surface here, not just in
    /// logs, whenever scoring was less than fully exhaustive.
    pub limitations: Vec<String>,
    /// Every pure-block leftover span this PR's own Stage 2 could not
    /// resolve to an in-PR move partner -- retained so a later, global
    /// cross-PR pass can attempt to pair it against another PR's own
    /// unresolved spans instead of it silently vanishing once this PR's
    /// own scoring is done. See `UnresolvedSpan`'s doc comment for the
    /// full rationale, including why this is cached rather than
    /// recomputed. `#[serde(default)]` so an existing cache entry from
    /// before this field existed still deserializes (as `Vec::new()`,
    /// meaning "not yet available for cross-PR matching", not "PR had no
    /// unresolved content" -- a cache written before Step 1 landed will
    /// need one more fetch/rescore before its PR takes part in any
    /// cross-PR match).
    #[serde(default)]
    pub unresolved_spans: Vec<UnresolvedSpan>,
    /// One entry per Step-C-scored block whose `new_text` was non-empty,
    /// retained so `apply_copy_detect_corrections` can move a
    /// reclassified `SpanOrigin::New` span's raw units from
    /// `raw_grid[Bucket::New]` to its new bucket's cell using this
    /// block's own original content-type split -- see
    /// `RawContentRatio`'s own doc for the full rationale.
    /// `#[serde(default)]` so a cache entry written before this field
    /// existed still deserializes (as `Vec::new()`): copy-detect
    /// correction then simply can't fix up `raw_grid` fidelity for that
    /// PR's spans (same already-accepted degradation
    /// `apply_copy_detect_corrections` has for `by_artifact` today), not
    /// a hard failure.
    #[serde(default)]
    pub block_content_ratios: Vec<RawContentRatio>,
}

/// Full scoring result for one PR's diff -- field names are illustrative
/// per `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 8 and may be refined
/// as each producing phase lands, but the shape (compatibility rollups +
/// category/artifact breakdowns + raw counts + retained evidence +
/// completeness/limitations + comparison/model provenance) is final.
/// Split into `ScoringResult`/`ScoringProvenance`/`ScoringMetadata` for
/// composability; `#[serde(flatten)]` on all three keeps the on-disk
/// cache JSON (`cache.rs`'s `WeightedLocCacheEntry`) and
/// `--weighted-loc-detail` sidecar shape byte-for-byte identical to the
/// pre-split flat struct, so an existing cache file still deserializes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct WeightedLocSummary {
    #[serde(flatten)]
    pub result: ScoringResult,
    #[serde(flatten)]
    pub provenance: ScoringProvenance,
    #[serde(flatten)]
    pub metadata: ScoringMetadata,
}

/// Failure to score a PR's diff at all -- the caller (Phase 10's
/// `fetch_weighted_loc`) decides whether `PrDetail::weighted_loc` stays
/// `None` with a recorded reason; this must never become a silent
/// `Some(score: 0)`. Variants are illustrative and will grow as Phases
/// 2-9 identify concrete failure modes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum WeightedLocError {
    /// `diff_text` did not parse as a unified diff at all (Phase 3).
    UnparsableDiff { reason: String },
}

impl std::fmt::Display for WeightedLocError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnparsableDiff { reason } => {
                write!(f, "diff did not parse as a unified diff: {reason}")
            }
        }
    }
}

impl std::error::Error for WeightedLocError {}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn default_weights_are_valid() {
        EffortWeights::default().validate().unwrap();
    }

    #[test]
    fn validate_rejects_out_of_range_bucket_weight() {
        let weights = EffortWeights {
            buckets: BucketWeights {
                bucket_low: 1.5,
                ..BucketWeights::default()
            },
            ..EffortWeights::default()
        };
        let err = weights.validate().unwrap_err();
        assert!(err.contains("bucket_low"));
    }

    #[test]
    fn validate_rejects_non_finite_field() {
        let weights = EffortWeights {
            complexity: ComplexityWeights {
                tokens_per_unit: f64::NAN,
                ..ComplexityWeights::default()
            },
            ..EffortWeights::default()
        };
        let err = weights.validate().unwrap_err();
        assert!(err.contains("tokens_per_unit"));
    }

    #[test]
    fn validate_rejects_unordered_thresholds() {
        let weights = EffortWeights {
            buckets: BucketWeights {
                threshold_medium_low: 0.1,
                ..BucketWeights::default()
            },
            ..EffortWeights::default()
        };
        let err = weights.validate().unwrap_err();
        assert!(err.contains("threshold_low"));
    }

    #[test]
    fn validate_rejects_zero_move_candidate_budget() {
        let weights = EffortWeights {
            move_detect: MoveDetectParams {
                move_candidate_budget: 0,
                ..MoveDetectParams::default()
            },
            ..EffortWeights::default()
        };
        let err = weights.validate().unwrap_err();
        assert!(err.contains("move_candidate_budget"));
    }

    #[test]
    fn validate_rejects_out_of_range_cross_pr_move_match_threshold() {
        let weights = EffortWeights {
            cross_pr_move: CrossPrMoveDetectParams {
                cross_pr_move_match_threshold: 1.5,
                ..CrossPrMoveDetectParams::default()
            },
            ..EffortWeights::default()
        };
        let err = weights.validate().unwrap_err();
        assert!(err.contains("cross_pr_move_match_threshold"));
    }

    #[test]
    fn validate_rejects_zero_cross_pr_move_candidate_budget() {
        let weights = EffortWeights {
            cross_pr_move: CrossPrMoveDetectParams {
                cross_pr_move_candidate_budget: 0,
                ..CrossPrMoveDetectParams::default()
            },
            ..EffortWeights::default()
        };
        let err = weights.validate().unwrap_err();
        assert!(err.contains("cross_pr_move_candidate_budget"));
    }

    #[test]
    fn validate_accepts_negative_cross_pr_move_max_days_as_escape_hatch() {
        let weights = EffortWeights {
            cross_pr_move: CrossPrMoveDetectParams {
                cross_pr_move_max_days: -1,
                ..CrossPrMoveDetectParams::default()
            },
            ..EffortWeights::default()
        };
        weights.validate().unwrap();
    }

    #[test]
    fn validate_rejects_out_of_range_copy_detect_match_threshold() {
        let weights = EffortWeights {
            copy_detect: CopyDetectParams {
                copy_detect_match_threshold: 1.5,
                ..CopyDetectParams::default()
            },
            ..EffortWeights::default()
        };
        let err = weights.validate().unwrap_err();
        assert!(err.contains("copy_detect_match_threshold"));
    }

    #[test]
    fn validate_rejects_zero_copy_detect_max_tree_files() {
        let weights = EffortWeights {
            copy_detect: CopyDetectParams {
                copy_detect_max_tree_files: 0,
                ..CopyDetectParams::default()
            },
            ..EffortWeights::default()
        };
        let err = weights.validate().unwrap_err();
        assert!(err.contains("copy_detect_max_tree_files"));
    }

    #[test]
    fn validate_rejects_lsh_bands_rows_mismatched_with_minhash_count() {
        let weights = EffortWeights {
            copy_detect: CopyDetectParams {
                copy_detect_lsh_bands: 10,
                copy_detect_lsh_rows: 10,
                ..CopyDetectParams::default()
            },
            ..EffortWeights::default()
        };
        let err = weights.validate().unwrap_err();
        assert!(err.contains("copy_detect_lsh_bands"));
        assert!(err.contains("copy_detect_minhash_count"));
    }

    #[test]
    fn validate_accepts_default_copy_detect_lsh_banding() {
        EffortWeights::default().validate().unwrap();
    }

    #[test]
    fn copy_detect_override_apply_to_overrides_only_set_fields() {
        let over = EffortWeightsOverride {
            copy_detect: CopyDetectParamsOverride {
                copy_detect_max_tree_files: Some(5_000),
                ..Default::default()
            },
            ..Default::default()
        };
        let merged = over.apply_to(EffortWeights::default());
        assert_eq!(merged.copy_detect.copy_detect_max_tree_files, 5_000);
        assert_eq!(
            merged.copy_detect.copy_detect_match_threshold,
            EffortWeights::default()
                .copy_detect
                .copy_detect_match_threshold
        );
    }

    #[test]
    fn copy_detect_override_validate_rejects_out_of_range_set_field() {
        let over = EffortWeightsOverride {
            copy_detect: CopyDetectParamsOverride {
                copy_detect_match_threshold: Some(2.0),
                ..Default::default()
            },
            ..Default::default()
        };
        let err = over.validate().unwrap_err();
        assert!(err.contains("copy_detect_match_threshold"));
    }

    #[test]
    fn cross_pr_move_override_apply_to_overrides_only_set_fields() {
        let over = EffortWeightsOverride {
            cross_pr_move: CrossPrMoveDetectParamsOverride {
                cross_pr_move_max_days: Some(30),
                ..Default::default()
            },
            ..Default::default()
        };
        let merged = over.apply_to(EffortWeights::default());
        assert_eq!(merged.cross_pr_move.cross_pr_move_max_days, 30);
        assert_eq!(
            merged.cross_pr_move.cross_pr_move_match_threshold,
            EffortWeights::default()
                .cross_pr_move
                .cross_pr_move_match_threshold
        );
    }

    #[test]
    fn override_validate_ignores_unset_fields() {
        let over = EffortWeightsOverride::default();
        over.validate().unwrap();
    }

    #[test]
    fn override_validate_rejects_out_of_range_set_field() {
        let over = EffortWeightsOverride {
            buckets: BucketWeightsOverride {
                bucket_high: Some(2.0),
                ..Default::default()
            },
            ..Default::default()
        };
        let err = over.validate().unwrap_err();
        assert!(err.contains("bucket_high"));
    }

    #[test]
    fn apply_to_overrides_only_set_fields() {
        let over = EffortWeightsOverride {
            buckets: BucketWeightsOverride {
                bucket_low: Some(0.5),
                ..Default::default()
            },
            ..Default::default()
        };
        let merged = over.apply_to(EffortWeights::default());
        assert_eq!(merged.buckets.bucket_low, 0.5);
        assert_eq!(
            merged.buckets.bucket_high,
            EffortWeights::default().buckets.bucket_high
        );
    }

    #[test]
    fn apply_to_with_no_overrides_matches_default() {
        let merged = EffortWeightsOverride::default().apply_to(EffortWeights::default());
        assert_eq!(
            merged.buckets.bucket_low,
            EffortWeights::default().buckets.bucket_low
        );
        assert_eq!(
            merged.traceability.traceability_tag_patterns,
            EffortWeights::default()
                .traceability
                .traceability_tag_patterns
        );
    }

    #[test]
    fn weighted_loc_error_display_includes_reason() {
        let err = WeightedLocError::UnparsableDiff {
            reason: "no hunk headers".to_string(),
        };
        assert!(err.to_string().contains("no hunk headers"));
    }
}
