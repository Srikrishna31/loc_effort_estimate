//! Lexical/heuristic "Weighted Change Score" model (opt-in via
//! `--weighted-loc`): scores a PR diff's novelty (trivial edit / rewrite /
//! moved-or-refactored / new) and lexical control-flow shape, instead of
//! raw added/removed line counts. See `WEIGHTED_LOC_PLAN_UPDATED.md` (the
//! binding design) and `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` (the phased
//! build-out this module follows) at the repo root.
//!
//! This is deliberately lexical/heuristic scoring, not semantic/AST
//! analysis, and the resulting points are not calibrated effort-hours --
//! see the legend text any `--weighted-loc` report run emits.
//!
//! Module layout grows phase by phase per the implementation plan;
//! `version` (Phase 0), `types` (Phase 1, core types/config surface, no
//! scoring behavior yet), `tokenize`/`classify` (Phase 2, lexical
//! tokenization and content classification), and `diff_blocks` (Phase 3,
//! replace-block diff parsing) exist so far.
//!
//! Token-diff dependency: `similar` (resolved 2.7.0 as of this writing,
//! Apache-2.0, zero further transitive dependencies per `cargo tree -p
//! similar` -- consistent with this crate's `unsafe_code = "forbid"`
//! posture, though that lint only covers this crate's own code, not
//! `similar`'s internals).
mod classify;
mod complexity;
mod copy_detect;
mod cross_pr_move;
mod diff_blocks;
mod edit_score;
mod move_detect;
mod relocation;
mod summary;
mod tokenize;
mod traceability;
mod types;
mod version;

pub(crate) use summary::{hash_weights, score_pr_diff};

pub(crate) use version::{ALGORITHM_VERSION, MODEL_ID};

pub(crate) use diff_blocks::parse_hunk_header;
pub(crate) use tokenize::{Lang, Token, TokenKind, lang_for_path, tokenize};

pub(crate) use classify::{
    ArtifactCategory, ContentKind, classify_c_style_span, classify_span, content_factor,
    python_docstring_confidence,
};

pub(crate) use diff_blocks::{FileBaseline, PureRenameFile, ReplaceBlock, parse_replace_blocks};

pub(crate) use edit_score::{
    BlockScore, ChangeUnit, LeftoverIndexes, ScoredBlock, TokenId, bucket_for_edit_fraction,
    score_block,
};

pub(crate) use move_detect::{
    LeftoverSpan, ScoredFileBlock, SpanOrigin, SpanOutcome, UnresolvedSpan, collect_leftover_spans,
    detect_moves,
};

pub(crate) use cross_pr_move::{
    apply_cross_pr_corrections, collect_cross_pr_spans, detect_cross_pr_moves,
    resolved_new_span_locators,
};

pub(crate) use complexity::{ComplexityShape, ComplexityStyleTable, score_complexity};

pub(crate) use traceability::{
    CompiledTagPatterns, TraceabilityAction, diff_tag_occurrences, resolve_relocated,
};

pub(crate) use types::{
    ArtifactTotals, BaselineScope, Bucket, ByShapeRawSplit, CategoryTotals, ChangeEvidence,
    ComparisonIdentity, ComparisonMode, CopyDetectParams, CopySource, CrossPrMoveDetectParams,
    DiffAnalysisInput, ExcludedCounts, FileScoringTotals, InputCompleteness, JustificationTotals, MoveConfidence,
    MoveDetectParams, MovePairing, NeutralContentSplit, RawContentRatio, RawContentSplit, RawCounts,
    ScoringMetadata, ScoringProvenance, ScoringResult, WeightedLocError, WeightedLocSummary,
    diff_fingerprint,
};

// `RepoTreeIndex` is cache.rs's on-disk shape for copy-detect's Step 4
// index (`CacheEntry::TreeIndex`) -- re-exported crate-wide the same way
// `WeightedLocSummary` above is, even though nothing else in
// `weighted_loc` itself constructs one outside `copy_detect`'s own tests
// yet.
pub(crate) use copy_detect::RepoTreeIndex;
// `FileFingerprint` is only named from outside this module by
// `cache.rs`'s own tests (building a `RepoTreeIndex` fixture by hand) --
// same "test-only re-export" gating as `BucketWeights`/`ComplexityWeights`
// below.
#[cfg(test)]
pub(crate) use copy_detect::FileFingerprint;
pub(crate) use copy_detect::{COPY_INCOMPLETE, run_copy_detect};
pub use types::{EffortWeights, EffortWeightsOverride};
// `BucketWeights`/`ComplexityWeights`/`ContentFactors`/`TraceabilityConfig`
// are only named from outside this module by tests (constructing a
// partial-override `EffortWeights` literal) and by `elm_codegen::generate`
// (listing every `EffortWeights` sub-struct explicitly in the `elm_rs`
// export macro, since it doesn't yet auto-include a listed type's own
// field-type dependencies); gate the re-export accordingly so a plain
// build doesn't warn about them as unused. `MoveDetectParams` moved out
// of this gate in the cross-PR move detection work
// (`CROSS_PR_MOVE_DETECTION_PLAN.md` step 3): `cross_pr_move.rs` now
// constructs one directly in production code (not just tests), to fold
// `CrossPrMoveDetectParams`'s cross-PR knobs into a throwaway
// `EffortWeights` clone for `detect_moves`.
#[cfg(any(test, feature = "elm_codegen"))]
pub use types::{BucketWeights, ComplexityWeights, ContentFactors, TraceabilityConfig};

/// Bundled scan-time extras `--weighted-loc` needs beyond what `scan.rs`
/// already threads through every repo scan (`comment_styles`,
/// `test_matcher`, `exclude_matcher`): built once in `main.rs`/
/// `dashboard::refresh` so every repo/PR this run scores shares one
/// compiled `ComplexityStyleTable`/`CompiledTagPatterns` instance and one
/// pre-computed cache fingerprint, instead of threading
/// `ComplexityStyleTable`/`CompiledTagPatterns`/`EffortWeights`/a
/// `weighted_loc: bool` as four separate raw parameters through
/// `scan::ScanRepoFn` (Phase 10 plan-mode design call, approved over the
/// 4-raw-param alternative).
#[derive(Debug)]
pub(crate) struct WeightedLocConfig {
    /// Source exports need proof their fetched diff matches the scored one.
    pub(crate) require_diff_fingerprint: bool,
    /// `--weighted-loc` itself; always `false` on scan paths that must
    /// never run `fetch_weighted_loc` regardless of the CLI flag (Open/
    /// WIP PRs only -- see `Self::disabled`). `dashboard::refresh` is
    /// Phase 7's one exception: it always passes `true` here, since the
    /// board's Tier-1 weights panel needs every merged/closed PR scored
    /// regardless of whether a CLI-equivalent `--weighted-loc` flag was
    /// ever set for that workspace.
    pub(crate) enabled: bool,
    pub(crate) weights: EffortWeights,
    pub(crate) complexity_styles: ComplexityStyleTable,
    pub(crate) tag_patterns: CompiledTagPatterns,
    /// `hash_weights(&weights)`, precomputed once here rather than
    /// per PR -- `cache::cached_weighted_loc`'s invalidation check
    /// against a stored entry's `config_fingerprint`.
    pub(crate) config_fingerprint: u64,
}

impl WeightedLocConfig {
    /// Fallible only because `tag_patterns` compiles user-supplied
    /// regexes (`EffortWeights::traceability_tag_patterns`) -- a bad
    /// pattern is reported once here (same place `config::load_config`
    /// reports other `effort_weights` problems), never discovered lazily
    /// mid-scan. Called once per run regardless of `enabled`, so a bad
    /// pattern is still caught even on a run that didn't pass
    /// `--weighted-loc` this time.
    pub(crate) fn new(enabled: bool, weights: EffortWeights) -> Result<Self, String> {
        let tag_patterns =
            CompiledTagPatterns::new(&weights.traceability.traceability_tag_patterns)?;
        let config_fingerprint = hash_weights(&weights);
        Ok(Self {
            require_diff_fingerprint: false,
            enabled,
            complexity_styles: ComplexityStyleTable::built_in(),
            tag_patterns,
            config_fingerprint,
            weights,
        })
    }

    /// A harmless always-off instance for scan paths that must never
    /// score weighted-loc regardless of CLI flags (Open/WIP PRs -- see
    /// `scan_all_open_repos`'s own doc comment for why).
    /// `EffortWeights::default()`'s empty `traceability_tag_patterns`
    /// means this never needs `CompiledTagPatterns::new`'s fallible path.
    pub(crate) fn disabled() -> Self {
        let weights = EffortWeights::default();
        let config_fingerprint = hash_weights(&weights);
        Self {
            require_diff_fingerprint: false,
            enabled: false,
            complexity_styles: ComplexityStyleTable::built_in(),
            tag_patterns: CompiledTagPatterns::default(),
            config_fingerprint,
            weights,
        }
    }
}
