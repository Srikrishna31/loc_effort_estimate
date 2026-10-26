use anyhow::Result;
use globset::{Glob, GlobSet, GlobSetBuilder};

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
}

impl ExcludeMatcher {
    pub fn new(patterns: &[String]) -> Result<Self> {
        let mut builder = GlobSetBuilder::new();
        for pattern in patterns {
            builder.add(Glob::new(pattern)?);
        }
        Ok(Self {
            set: builder.build()?,
        })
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
}
