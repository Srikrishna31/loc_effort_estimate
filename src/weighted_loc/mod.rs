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
mod diff_blocks;
mod edit_score;
mod move_detect;
mod summary;
mod tokenize;
mod traceability;
mod types;
mod version;

#[allow(unused_imports)] // re-exported for use starting Phase 10 (fetch_weighted_loc calls this)
pub(crate) use summary::score_pr_diff;

#[allow(unused_imports)] // re-exported for use once later phases consume them
pub(crate) use version::{ALGORITHM_VERSION, MODEL_ID};

#[allow(unused_imports)] // re-exported for use starting Phase 3 (diff_blocks tokenizes replace blocks)
pub(crate) use tokenize::{lang_for_path, tokenize, Lang, Token, TokenKind};

#[allow(unused_imports)] // re-exported for use starting Phase 3/4 (diff_blocks + content-factor scoring)
pub(crate) use classify::{
    classify_c_style_span, content_factor, python_docstring_confidence, ArtifactCategory,
    ContentKind, DocConfidence, LineClassification,
};

#[allow(unused_imports)] // re-exported for use starting Phase 4 (Stage 1 token diff consumes blocks)
pub(crate) use diff_blocks::{parse_replace_blocks, FileBaseline, ParsedDiffBlocks, ReplaceBlock};

#[allow(unused_imports)] // re-exported for use starting Phase 5 (move detection consumes leftovers)
pub(crate) use edit_score::{bucket_for_edit_fraction, score_block, ChangeUnit, ScoredBlock, TokenId};

#[allow(unused_imports)] // re-exported for use starting Phase 6+ (complexity/assembly consume move outcomes)
pub(crate) use move_detect::{
    collect_leftover_spans, detect_moves, LeftoverSpan, ScoredFileBlock, SpanOrigin, SpanOutcome,
};

#[allow(unused_imports)] // re-exported for use starting Phase 8 (assembly wires real units through this)
pub(crate) use complexity::{
    score_complexity, ComplexityResult, ComplexityShape, ComplexityStyleTable,
    LanguageComplexityRules, NestingConfidence,
};

#[allow(unused_imports)] // re-exported for use starting Phase 8 (assembly wires real occurrences through this)
pub(crate) use traceability::{
    diff_tag_occurrences, find_tag_occurrences, resolve_relocated, CompiledTagPatterns, TagMatch,
    TraceabilityAction, TraceabilityOccurrence,
};

pub use types::{EffortWeights, EffortWeightsOverride};
#[allow(unused_imports)] // re-exported for use starting Phase 4+ (assembled in Phase 10)
pub(crate) use types::{
    ArtifactTotals, BaselineScope, Bucket, CategoryTotals, ChangeEvidence, ComparisonIdentity,
    ComparisonMode, DiffAnalysisInput, ExcludedCounts, InputCompleteness, MoveConfidence,
    MovePairing, RawCounts, WeightedLocError, WeightedLocSummary,
};
