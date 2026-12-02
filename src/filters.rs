use crate::config::ModuleRule;
use anyhow::Result;
use globset::{Glob, GlobSet, GlobSetBuilder};

/// Classification name used for a changed file that doesn't match any
/// configured module rule's patterns -- the catch-all bucket for the
/// per-module LOC summary (`--modules` config key; see
/// `module_stats::build_module_rows`).
pub const OTHER_MODULE: &str = "(other)";

/// Files matching any of these glob patterns (matched against the full
/// path and against the basename) are dropped from every LOC total, so
/// generated build metadata doesn't inflate a contributor's numbers.
/// Overridable via `exclude_patterns` in the config, or appended to via
/// `--exclude`.
pub const DEFAULT_EXCLUDE_PATTERNS: &[&str] = &[
    "BUILD",
    "BUILD.bazel",
    "*.bzl",
    "WORKSPACE",
    "WORKSPACE.bazel",
];

/// Config's `exclude_patterns` replaces the built-in default list when
/// given; `--exclude` always appends on top of whichever list that
/// resolves to, so a user can both override the defaults and bolt on a
/// one-off pattern for a single run.
pub fn resolve_exclude_patterns(
    config_patterns: Option<&[String]>,
    cli_excludes: &[String],
) -> Vec<String> {
    let mut patterns: Vec<String> = match config_patterns {
        Some(p) if !p.is_empty() => p.to_vec(),
        _ => DEFAULT_EXCLUDE_PATTERNS
            .iter()
            .map(|s| s.to_string())
            .collect(),
    };
    patterns.extend(cli_excludes.iter().cloned());
    patterns
}

/// Files matching any of these glob patterns are classified as "test"
/// files (as opposed to "production") when splitting Lines Added/Removed
/// into the Test/Production columns. A deliberately broad, cross-language
/// default: common per-file test-naming conventions (`*_test.*`,
/// `test_*`, `*.test.*`, `*.spec.*`, JUnit's `*Test(s).java`) plus common
/// test-directory conventions (`test/`, `tests/`, `__tests__/`, `spec/`).
/// Overridable via `test_file_patterns` in the config, or appended to via
/// `--test-pattern`.
pub const DEFAULT_TEST_FILE_PATTERNS: &[&str] = &[
    "*_test.*",
    "*_tests.*",
    "test_*",
    "*.test.*",
    "*.spec.*",
    "*_spec.*",
    "*Test.java",
    "*Tests.java",
    "**/test/**",
    "**/tests/**",
    "**/__tests__/**",
    "**/spec/**",
];

/// Config's `test_file_patterns` replaces the built-in default list when
/// given; `--test-pattern` always appends on top of whichever list that
/// resolves to — the same override shape as `resolve_exclude_patterns`.
pub fn resolve_test_file_patterns(
    config_patterns: Option<&[String]>,
    cli_patterns: &[String],
) -> Vec<String> {
    let mut patterns: Vec<String> = match config_patterns {
        Some(p) if !p.is_empty() => p.to_vec(),
        _ => DEFAULT_TEST_FILE_PATTERNS
            .iter()
            .map(|s| s.to_string())
            .collect(),
    };
    patterns.extend(cli_patterns.iter().cloned());
    patterns
}

/// Compiled matcher built from a list of glob patterns, matching a file
/// path against each pattern both as the full path and as just its
/// basename, so a bare pattern like "BUILD" matches "services/foo/BUILD"
/// the way a .gitignore entry would, while a pattern containing "/" or
/// other glob metacharacters can still target a full path. Used both for
/// exclude-pattern matching (`is_excluded`) and, with an independent
/// pattern list, for test-file classification (`is_test_file`) — the two
/// are orthogonal classifiers run over the same file list.
pub struct ExcludeMatcher {
    set: GlobSet,
    fingerprint: u64,
}

impl ExcludeMatcher {
    pub fn new(patterns: &[String]) -> Result<Self> {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        patterns.hash(&mut hasher);
        let mut builder = GlobSetBuilder::new();
        for pattern in patterns {
            builder.add(Glob::new(pattern)?);
        }
        Ok(Self {
            set: builder.build()?,
            fingerprint: hasher.finish(),
        })
    }

    pub(crate) fn fingerprint(&self) -> u64 {
        self.fingerprint
    }

    fn matches(&self, path: &str) -> bool {
        if path.is_empty() {
            return false;
        }
        if self.set.is_match(path) {
            return true;
        }
        let basename = path.rsplit('/').next().unwrap_or(path);
        self.set.is_match(basename)
    }

    pub fn is_excluded(&self, path: &str) -> bool {
        self.matches(path)
    }

    /// Same matching rules as `is_excluded`, against an independently
    /// configured pattern list (see `DEFAULT_TEST_FILE_PATTERNS`) — a
    /// separate `ExcludeMatcher` instance is built from
    /// `resolve_test_file_patterns`, so this is just a readability alias
    /// for that instance's `is_excluded`.
    pub fn is_test_file(&self, path: &str) -> bool {
        self.matches(path)
    }

    /// Same matching rules as `is_excluded`, against an independently
    /// configured pattern list (see `resolve_dest_branch_patterns`) — used
    /// by the `--dest-branch` filter, where the matched value is a branch
    /// name rather than a file path. A readability alias, like
    /// `is_test_file`.
    pub fn matches_branch(&self, branch: &str) -> bool {
        self.matches(branch)
    }
}

/// `--dest-branch` (and/or config's `dest_branch_patterns`) restricts
/// matched PRs to those merged/declined into a destination branch matching
/// one of these patterns. Unlike `exclude_patterns`/`test_file_patterns`,
/// there is no built-in default list: an empty result means "no filter",
/// so omitting this entirely is fully backward compatible. Config and
/// `--dest-branch` are both additive (not override-and-replace like the
/// other two resolvers), since there's no built-in list to override.
pub fn resolve_dest_branch_patterns(
    config_patterns: Option<&[String]>,
    cli_patterns: &[String],
) -> Vec<String> {
    let mut patterns: Vec<String> = config_patterns.map(<[String]>::to_vec).unwrap_or_default();
    patterns.extend(cli_patterns.iter().cloned());
    patterns
}

/// One compiled module rule: a name paired with the `ExcludeMatcher` built
/// from that rule's glob patterns. Rules are tried in config order, first
/// match wins -- see `classify_module`.
pub struct ModuleMatcher {
    name: String,
    matcher: ExcludeMatcher,
}

impl ModuleMatcher {
    /// This rule's configured module name (see `config::ModuleRule::name`),
    /// used by `module_stats::build_module_rows` to pre-seed every
    /// configured module into the Module Summary output even when it
    /// matched zero files.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Compile config's `modules:` list (if present) into matchers ready for
/// `classify_module`. Returns an empty `Vec` when `modules` is absent or
/// empty, which `classify_module`/callers treat as "no module
/// classification configured" (distinct from "every file is `(other)`",
/// since the caller decides whether to build a module summary at all
/// based on whether this list is non-empty).
pub fn build_module_matchers(modules: Option<&[ModuleRule]>) -> Result<Vec<ModuleMatcher>> {
    let Some(modules) = modules else {
        return Ok(Vec::new());
    };
    modules
        .iter()
        .map(|rule| {
            Ok(ModuleMatcher {
                name: rule.name.clone(),
                matcher: ExcludeMatcher::new(&rule.patterns)?,
            })
        })
        .collect()
}

/// Classify a changed file's path against the first matching module rule
/// (config order, first match wins); falls back to `OTHER_MODULE` when no
/// rule matches (or `matchers` is empty).
pub fn classify_module<'a>(path: &str, matchers: &'a [ModuleMatcher]) -> &'a str {
    matchers
        .iter()
        .find(|m| m.matcher.is_excluded(path))
        .map(|m| m.name.as_str())
        .unwrap_or(OTHER_MODULE)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn resolve_without_config_or_cli_uses_default() {
        let patterns = resolve_exclude_patterns(None, &[]);
        assert_eq!(
            patterns,
            DEFAULT_EXCLUDE_PATTERNS
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn resolve_with_config_overrides_default_and_appends_cli() {
        let config = vec!["foo.txt".to_string()];
        let cli = vec!["bar.txt".to_string()];
        let patterns = resolve_exclude_patterns(Some(&config), &cli);
        assert_eq!(patterns, vec!["foo.txt".to_string(), "bar.txt".to_string()]);
    }

    #[test]
    fn empty_config_list_still_falls_back_to_default() {
        let patterns = resolve_exclude_patterns(Some(&[]), &[]);
        assert_eq!(
            patterns,
            DEFAULT_EXCLUDE_PATTERNS
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn matches_bare_pattern_against_nested_path() {
        let patterns = DEFAULT_EXCLUDE_PATTERNS
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        let matcher = ExcludeMatcher::new(&patterns).unwrap();
        assert!(matcher.is_excluded("services/foo/BUILD"));
        assert!(matcher.is_excluded("BUILD.bazel"));
        assert!(matcher.is_excluded("rules/foo.bzl"));
        assert!(!matcher.is_excluded("src/main.rs"));
        assert!(!matcher.is_excluded(""));
    }

    #[test]
    fn full_path_pattern_matches_only_that_path() {
        let patterns = vec!["src/vendor/*.rs".to_string()];
        let matcher = ExcludeMatcher::new(&patterns).unwrap();
        assert!(matcher.is_excluded("src/vendor/generated.rs"));
        assert!(!matcher.is_excluded("src/main.rs"));
    }

    #[test]
    fn resolve_test_patterns_without_config_or_cli_uses_default() {
        let patterns = resolve_test_file_patterns(None, &[]);
        assert_eq!(
            patterns,
            DEFAULT_TEST_FILE_PATTERNS
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn resolve_test_patterns_with_config_overrides_default_and_appends_cli() {
        let config = vec!["*_itest.py".to_string()];
        let cli = vec!["fixtures/**".to_string()];
        let patterns = resolve_test_file_patterns(Some(&config), &cli);
        assert_eq!(
            patterns,
            vec!["*_itest.py".to_string(), "fixtures/**".to_string()]
        );
    }

    #[test]
    fn empty_test_pattern_config_list_still_falls_back_to_default() {
        let patterns = resolve_test_file_patterns(Some(&[]), &[]);
        assert_eq!(
            patterns,
            DEFAULT_TEST_FILE_PATTERNS
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn default_test_patterns_match_common_conventions() {
        let patterns = DEFAULT_TEST_FILE_PATTERNS
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        let matcher = ExcludeMatcher::new(&patterns).unwrap();
        assert!(matcher.is_test_file("src/foo_test.py"));
        assert!(matcher.is_test_file("src/foo_test.go"));
        assert!(matcher.is_test_file("test_foo.py"));
        assert!(matcher.is_test_file("src/foo.test.ts"));
        assert!(matcher.is_test_file("src/foo.spec.ts"));
        assert!(matcher.is_test_file("src/FooTest.java"));
        assert!(matcher.is_test_file("src/FooTests.java"));
        assert!(matcher.is_test_file("services/foo/test/bar.rs"));
        assert!(matcher.is_test_file("services/foo/tests/bar.rs"));
        assert!(matcher.is_test_file("services/foo/__tests__/bar.ts"));
        assert!(matcher.is_test_file("services/foo/spec/bar.rb"));
        assert!(!matcher.is_test_file("src/main.rs"));
        assert!(!matcher.is_test_file("src/contest.py"));
        assert!(!matcher.is_test_file(""));
    }

    #[test]
    fn resolve_dest_branch_patterns_with_neither_config_nor_cli_is_empty() {
        assert_eq!(
            resolve_dest_branch_patterns(None, &[]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn resolve_dest_branch_patterns_is_additive_not_override() {
        let config = vec!["main".to_string()];
        let cli = vec!["release/*".to_string()];
        let patterns = resolve_dest_branch_patterns(Some(&config), &cli);
        assert_eq!(patterns, vec!["main".to_string(), "release/*".to_string()]);
    }

    #[test]
    fn empty_dest_branch_config_list_stays_empty_unless_cli_adds_to_it() {
        assert_eq!(
            resolve_dest_branch_patterns(Some(&[]), &[]),
            Vec::<String>::new()
        );
        assert_eq!(
            resolve_dest_branch_patterns(Some(&[]), &["main".to_string()]),
            vec!["main".to_string()]
        );
    }

    #[test]
    fn matches_branch_uses_same_glob_semantics_as_is_excluded() {
        let matcher = ExcludeMatcher::new(&["main".to_string(), "release/*".to_string()]).unwrap();
        assert!(matcher.matches_branch("main"));
        assert!(matcher.matches_branch("release/release/2026.1"));
        assert!(!matcher.matches_branch("feature/foo"));
        assert!(!matcher.matches_branch(""));
    }

    fn module_rule(name: &str, patterns: &[&str]) -> ModuleRule {
        ModuleRule {
            name: name.to_string(),
            patterns: patterns.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn build_module_matchers_with_none_is_empty() {
        let matchers = build_module_matchers(None).unwrap();
        assert!(matchers.is_empty());
    }

    #[test]
    fn classify_module_falls_back_to_other_with_no_matchers() {
        let matchers = build_module_matchers(None).unwrap();
        assert_eq!(classify_module("src/comms/handler.c", &matchers), "(other)");
    }

    #[test]
    fn classify_module_matches_first_configured_rule() {
        let rules = vec![
            module_rule("Comms", &["src/comms/**"]),
            module_rule("Diagnostics", &["src/diag/**", "src/uds/**"]),
        ];
        let matchers = build_module_matchers(Some(&rules)).unwrap();
        assert_eq!(
            classify_module("src/comms/uds/handler.c", &matchers),
            "Comms"
        );
        assert_eq!(
            classify_module("src/diag/report.c", &matchers),
            "Diagnostics"
        );
        assert_eq!(
            classify_module("src/uds/session.c", &matchers),
            "Diagnostics"
        );
    }

    #[test]
    fn classify_module_unmatched_file_falls_back_to_other() {
        let rules = vec![module_rule("Comms", &["src/comms/**"])];
        let matchers = build_module_matchers(Some(&rules)).unwrap();
        assert_eq!(classify_module("src/misc/util.c", &matchers), "(other)");
    }

    #[test]
    fn classify_module_first_rule_wins_on_overlap() {
        // A path matching two rules' patterns resolves to whichever rule
        // came first in config order, not the more "specific" one.
        let rules = vec![
            module_rule("Everything", &["src/**"]),
            module_rule("Comms", &["src/comms/**"]),
        ];
        let matchers = build_module_matchers(Some(&rules)).unwrap();
        assert_eq!(
            classify_module("src/comms/handler.c", &matchers),
            "Everything"
        );
    }
}
