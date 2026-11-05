//! Model/algorithm identifiers recorded in every `WeightedLocSummary` and
//! used as part of the cache-invalidation fingerprint (see
//! `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 10's cache-key design).
//!
//! `ALGORITHM_VERSION` must be bumped any time scoring semantics change in
//! a way that makes an old cached score non-comparable to a freshly
//! computed one (e.g. a change to the bidirectional edit-fraction
//! formula, bucket thresholds, move-matching rules, or complexity
//! heuristics) -- never silently reuse a stale score across a semantics
//! change.

/// Stable identifier for this scoring model, distinct from its version
/// number, so a future unrelated model could coexist without ambiguity.
///
/// `#[allow(dead_code)]`: unused until Phase 8 (`WeightedLocSummary`
/// provenance) and Phase 10 (cache fingerprint) start consuming it --
/// remove the allow once they do.
#[allow(dead_code)]
pub(crate) const MODEL_ID: &str = "weighted_change_v1";

/// Bump on any scoring-semantics change (see module docs). Starts at 1 for
/// the initial implementation described in `WEIGHTED_LOC_PLAN_UPDATED.md`.
#[allow(dead_code)]
pub(crate) const ALGORITHM_VERSION: u32 = 1;
