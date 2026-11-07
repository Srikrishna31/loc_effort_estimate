//! Traceability annotation scanning (`WEIGHTED_LOC_IMPLEMENTATION_PLAN.md`
//! Phase 7's second half): finds occurrences of configured tag patterns
//! (e.g. a project requirement-ID convention like `REQ-\d+`) inside
//! comment/doc text and turns an old-side/new-side pair of occurrence
//! lists into `Added`/`Removed`/`Updated` facts.
//!
//! Scope, matching this phase's other modules: these functions operate
//! on one `ReplaceBlock`'s old/new text at a time and are pure/lexical,
//! with no cross-file knowledge. Two things are explicitly **not** this
//! module's job, and are deferred to Phase 8's assembly step, which has
//! the whole-PR context these need:
//! - Attaching Stage 2 (Phase 5) move-match confirmation to flip an
//!   `Added` occurrence to `Relocated` -- see `resolve_relocated`, which
//!   this module exposes as a small pure helper but never calls itself.
//! - Carving a matched tag span's tokens out of its enclosing comment's
//!   `size_units` before that comment is scored under
//!   `factor_comment`/`factor_doc` (`classify::content_factor`) -- this
//!   module only reports each match's byte span within its line so a
//!   caller can do that subtraction.
//!
//! "Tag pattern" here means a user-configured *regex*
//! (`EffortWeights::traceability_tag_patterns`), not a glob: patterns
//! like `REQ-\d+` need to be found as a substring anywhere in a line of
//! free text, which is a different problem from `globset`'s whole-path
//! matching (no `\d`-style classes, and no substring search), so this
//! module uses the `regex` crate instead of reusing `filters::ExcludeMatcher`.
//!
//! `#![allow(dead_code)]`: nothing outside this module calls these yet --
//! Phase 8 (assembly) is the first consumer, same as Phase 6's
//! `complexity.rs`.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use regex::Regex;

/// One configured tag-pattern list, compiled once up front.
/// `EffortWeights::traceability_tag_patterns` has no built-in default --
/// an empty list is a valid, fully-supported "traceability scoring is
/// off" configuration, not an error.
#[derive(Debug)]
pub(crate) struct CompiledTagPatterns {
    regexes: Vec<Regex>,
}

impl CompiledTagPatterns {
    /// Compiles every pattern up front so a malformed regex in config is
    /// reported once at load time (same place `EffortWeights::validate`
    /// reports other config problems), never discovered lazily mid-scan.
    pub(crate) fn new(patterns: &[String]) -> Result<Self, String> {
        let regexes = patterns
            .iter()
            .map(|pattern| {
                Regex::new(pattern)
                    .map_err(|err| format!("traceability_tag_patterns entry {pattern:?}: {err}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { regexes })
    }
}

impl Default for CompiledTagPatterns {
    /// No patterns configured -- `EffortWeights::default()`'s own
    /// default ("traceability scoring is off"), and
    /// `WeightedLocConfig::disabled()`'s fallback for scan paths that
    /// must never run `--weighted-loc` regardless of the CLI flag.
    /// Infallible, unlike `new`, since there are no patterns to compile.
    fn default() -> Self {
        Self {
            regexes: Vec::new(),
        }
    }
}

impl CompiledTagPatterns {
    pub(crate) fn is_empty(&self) -> bool {
        self.regexes.is_empty()
    }
}

/// One tag-pattern occurrence found in a scanned text, before old/new
/// pairing. `line`/`pattern_index`/`occurrence_on_line` together form
/// this occurrence's "site" key -- see `diff_tag_occurrences`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TagMatch {
    /// 0-based line index within the scanned text (`str::lines`).
    pub line: usize,
    /// Index into the `CompiledTagPatterns` that produced this match.
    pub pattern_index: usize,
    /// 0-based index of this match among same-pattern matches on this
    /// same line (left to right) -- distinguishes "REQ-1 ... REQ-2" on
    /// one line as two separate sites, never merged.
    pub occurrence_on_line: usize,
    pub value: String,
    /// Byte (not char) offsets of the match within its line, for a
    /// caller to carve this span out of the comment's token count. Most
    /// real tag patterns are ASCII, where byte and char offsets
    /// coincide, but this is named honestly rather than claiming char
    /// semantics it does not provide.
    pub byte_start: usize,
    pub byte_end: usize,
}

/// Scan every line of `text` against every compiled pattern, in pattern
/// configuration order, recording every non-overlapping match
/// (`Regex::find_iter`'s own non-overlap rule) left to right.
pub(crate) fn find_tag_occurrences(text: &str, patterns: &CompiledTagPatterns) -> Vec<TagMatch> {
    let mut out = Vec::new();
    for (line, content) in text.lines().enumerate() {
        for (pattern_index, re) in patterns.regexes.iter().enumerate() {
            for (occurrence_on_line, m) in re.find_iter(content).enumerate() {
                out.push(TagMatch {
                    line,
                    pattern_index,
                    occurrence_on_line,
                    value: m.as_str().to_string(),
                    byte_start: m.start(),
                    byte_end: m.end(),
                });
            }
        }
    }
    out
}

/// Added, Removed, Updated are produced by `diff_tag_occurrences` itself
/// from lexical old/new comparison; `Relocated` is never produced here
/// -- only `resolve_relocated`, once a caller has independently
/// confirmed a Stage 2 move match, ever assigns it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TraceabilityAction {
    Added,
    Removed,
    Updated,
    Relocated,
}

/// One scored traceability fact, ready for `WeightedLocSummary`'s
/// traceability rollup once `path` is attached by the caller (this
/// module is one-block-at-a-time and does not itself know which file
/// it's scanning).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TraceabilityOccurrence {
    pub path: String,
    /// The old-side line for `Removed`, the new-side line for
    /// `Added`/`Relocated`, and the shared site line for `Updated`
    /// (both sides align by construction -- see `diff_tag_occurrences`).
    pub line: usize,
    pub pattern_index: usize,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub action: TraceabilityAction,
}

/// Compare `old_text`'s and `new_text`'s tag occurrences and classify
/// each distinct "site" -- `(line, pattern_index, occurrence_on_line)`,
/// i.e. the same pattern's k-th match on the same line number on both
/// sides -- as `Updated` (value changed), `Removed` (old only),
/// `Added` (new only), or nothing at all (value unchanged, not a
/// traceability event).
///
/// This line-position-based "site" is a deliberate, simple lexical
/// heuristic for "the same logical annotation site, adjacent" (the
/// plan's wording): a replace block's old/new sides pairing line-for-line
/// is exactly what "removed on this line, added back on this line"
/// means for a single annotation edited in place. It does not track an
/// annotation that moved to a different line *within the same block*
/// (that still resolves correctly, just as a `Removed` at its old line
/// plus an `Added` at its new line, which is the conservative, honest
/// fallback rather than a wrong `Updated` guess) -- a named V1
/// limitation, not a bug to chase further.
pub(crate) fn diff_tag_occurrences(
    path: &str,
    old_text: &str,
    new_text: &str,
    patterns: &CompiledTagPatterns,
) -> Vec<TraceabilityOccurrence> {
    type Site = (usize, usize, usize);

    let to_site_map = |matches: Vec<TagMatch>| -> BTreeMap<Site, String> {
        matches
            .into_iter()
            .map(|m| ((m.line, m.pattern_index, m.occurrence_on_line), m.value))
            .collect()
    };

    let old_sites = to_site_map(find_tag_occurrences(old_text, patterns));
    let new_sites = to_site_map(find_tag_occurrences(new_text, patterns));

    let all_sites: BTreeSet<Site> = old_sites.keys().chain(new_sites.keys()).copied().collect();

    let mut out = Vec::new();
    for site in all_sites {
        let (line, pattern_index, _occurrence_on_line) = site;
        match (old_sites.get(&site), new_sites.get(&site)) {
            (Some(old_value), Some(new_value)) if old_value == new_value => {
                // Unchanged presence at this site: not a traceability event.
            }
            (Some(old_value), Some(new_value)) => out.push(TraceabilityOccurrence {
                path: path.to_string(),
                line,
                pattern_index,
                old_value: Some(old_value.clone()),
                new_value: Some(new_value.clone()),
                action: TraceabilityAction::Updated,
            }),
            (Some(old_value), None) => out.push(TraceabilityOccurrence {
                path: path.to_string(),
                line,
                pattern_index,
                old_value: Some(old_value.clone()),
                new_value: None,
                action: TraceabilityAction::Removed,
            }),
            (None, Some(new_value)) => out.push(TraceabilityOccurrence {
                path: path.to_string(),
                line,
                pattern_index,
                old_value: None,
                new_value: Some(new_value.clone()),
                action: TraceabilityAction::Added,
            }),
            (None, None) => unreachable!("site came from the union of both maps' keys"),
        }
    }
    out
}

/// Phase 8 calls this once Stage 2 (Phase 5) whole-PR move detection has
/// run: an `Added` occurrence whose enclosing span was confidently
/// move-matched to an old-side span carrying the *same* tag value is a
/// relocation, not a newly established requirement link, per the plan:
/// "a confidently moved unchanged annotation is recorded as relocated,
/// not a newly established requirement relationship." This function
/// only ever flips an occurrence the caller has independently verified
/// (`moved_with_unchanged_value`) -- it never guesses relocation from
/// the occurrence alone, and it is a no-op for any action other than
/// `Added` (an already-`Updated`/`Removed` occurrence is not a
/// relocation candidate).
pub(crate) fn resolve_relocated(
    mut occurrence: TraceabilityOccurrence,
    moved_with_unchanged_value: bool,
) -> TraceabilityOccurrence {
    if moved_with_unchanged_value && occurrence.action == TraceabilityAction::Added {
        occurrence.old_value = occurrence.new_value.clone();
        occurrence.action = TraceabilityAction::Relocated;
    }
    occurrence
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn req_patterns() -> CompiledTagPatterns {
        CompiledTagPatterns::new(&["REQ-\\d+".to_string()]).unwrap()
    }

    #[test]
    fn empty_pattern_list_is_valid_and_disables_scoring() {
        let patterns = CompiledTagPatterns::new(&[]).unwrap();
        assert!(patterns.is_empty());
        assert!(find_tag_occurrences("// REQ-1", &patterns).is_empty());
    }

    #[test]
    fn invalid_regex_is_a_validation_error_not_a_panic() {
        let result = CompiledTagPatterns::new(&["[unclosed".to_string()]);
        assert!(result.is_err());
    }

    #[test]
    fn find_tag_occurrences_reports_matched_text_and_byte_span() {
        let patterns = req_patterns();
        let matches = find_tag_occurrences("// see REQ-1234 for context", &patterns);
        assert_eq!(matches.len(), 1);
        let m = &matches[0];
        assert_eq!(m.value, "REQ-1234");
        assert_eq!(&"// see REQ-1234 for context"[m.byte_start..m.byte_end], "REQ-1234");
    }

    #[test]
    fn two_occurrences_of_same_tag_at_different_locations_are_separate() {
        let patterns = req_patterns();
        let occurrences = diff_tag_occurrences(
            "src/foo.c",
            "",
            "// REQ-1\nint x;\n// REQ-1\n",
            &patterns,
        );
        // Same tag text, two distinct sites (different lines): two
        // separate Added occurrences, never merged into one.
        assert_eq!(occurrences.len(), 2);
        assert!(occurrences
            .iter()
            .all(|o| o.action == TraceabilityAction::Added && o.new_value.as_deref() == Some("REQ-1")));
        let mut lines: Vec<usize> = occurrences.iter().map(|o| o.line).collect();
        lines.sort_unstable();
        assert_eq!(lines, vec![0, 2]);
    }

    #[test]
    fn paired_removal_and_addition_at_same_site_is_one_update_not_two() {
        let patterns = req_patterns();
        let occurrences = diff_tag_occurrences("src/foo.c", "// REQ-1\n", "// REQ-2\n", &patterns);
        assert_eq!(occurrences.len(), 1);
        assert_eq!(occurrences[0].action, TraceabilityAction::Updated);
        assert_eq!(occurrences[0].old_value.as_deref(), Some("REQ-1"));
        assert_eq!(occurrences[0].new_value.as_deref(), Some("REQ-2"));
    }

    #[test]
    fn unchanged_value_at_same_site_produces_no_occurrence() {
        let patterns = req_patterns();
        let occurrences = diff_tag_occurrences("src/foo.c", "// REQ-1\n", "// REQ-1\n", &patterns);
        assert!(occurrences.is_empty());
    }

    #[test]
    fn old_only_occurrence_is_removed() {
        let patterns = req_patterns();
        let occurrences = diff_tag_occurrences("src/foo.c", "// REQ-1\n", "", &patterns);
        assert_eq!(occurrences.len(), 1);
        assert_eq!(occurrences[0].action, TraceabilityAction::Removed);
        assert_eq!(occurrences[0].old_value.as_deref(), Some("REQ-1"));
        assert_eq!(occurrences[0].new_value, None);
    }

    #[test]
    fn new_only_occurrence_is_added() {
        let patterns = req_patterns();
        let occurrences = diff_tag_occurrences("src/foo.c", "", "// REQ-1\n", &patterns);
        assert_eq!(occurrences.len(), 1);
        assert_eq!(occurrences[0].action, TraceabilityAction::Added);
        assert_eq!(occurrences[0].old_value, None);
        assert_eq!(occurrences[0].new_value.as_deref(), Some("REQ-1"));
    }

    #[test]
    fn resolve_relocated_flips_added_to_relocated_with_matching_old_value() {
        let patterns = req_patterns();
        let occurrence = diff_tag_occurrences("src/foo.c", "", "// REQ-1\n", &patterns)
            .into_iter()
            .next()
            .unwrap();
        assert_eq!(occurrence.action, TraceabilityAction::Added);

        let relocated = resolve_relocated(occurrence, true);
        assert_eq!(relocated.action, TraceabilityAction::Relocated);
        assert_eq!(relocated.old_value.as_deref(), Some("REQ-1"));
        assert_eq!(relocated.new_value.as_deref(), Some("REQ-1"));
    }

    #[test]
    fn resolve_relocated_is_noop_without_confirmed_move() {
        let patterns = req_patterns();
        let occurrence = diff_tag_occurrences("src/foo.c", "", "// REQ-1\n", &patterns)
            .into_iter()
            .next()
            .unwrap();
        let unchanged = resolve_relocated(occurrence.clone(), false);
        assert_eq!(unchanged, occurrence);
    }

    #[test]
    fn resolve_relocated_never_touches_updated_or_removed_actions() {
        let patterns = req_patterns();
        let updated = diff_tag_occurrences("src/foo.c", "// REQ-1\n", "// REQ-2\n", &patterns)
            .into_iter()
            .next()
            .unwrap();
        let result = resolve_relocated(updated.clone(), true);
        assert_eq!(result, updated);

        let removed = diff_tag_occurrences("src/foo.c", "// REQ-1\n", "", &patterns)
            .into_iter()
            .next()
            .unwrap();
        let result = resolve_relocated(removed.clone(), true);
        assert_eq!(result, removed);
    }

    #[test]
    fn multiple_configured_patterns_are_tracked_independently() {
        let patterns =
            CompiledTagPatterns::new(&["REQ-\\d+".to_string(), "JIRA-[A-Z]+-\\d+".to_string()])
                .unwrap();
        let occurrences = diff_tag_occurrences(
            "src/foo.c",
            "",
            "// REQ-1 and JIRA-AB-2\n",
            &patterns,
        );
        assert_eq!(occurrences.len(), 2);
        let mut values: Vec<&str> = occurrences
            .iter()
            .map(|o| o.new_value.as_deref().unwrap())
            .collect();
        values.sort_unstable();
        assert_eq!(values, vec!["JIRA-AB-2", "REQ-1"]);
    }
}
