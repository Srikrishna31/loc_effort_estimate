use crate::bitbucket::DiffstatFile;
use crate::filters::ExcludeMatcher;

/// Result of applying exclusion patterns to a PR's raw diffstat files, then
/// totaling lines added/removed overall, split by whether the file is
/// brand-new ("added" status) or an edit to an existing file
/// (modified/removed/renamed), and independently split by whether the
/// file's path matches a test-file pattern (test vs. production code).
/// The new-vs-modified split and the test-vs-production split are
/// orthogonal classifiers run over the same kept file list, not nested
/// under each other.
pub struct DiffstatSummary {
    pub files: Vec<DiffstatFile>,
    pub added: i64,
    pub removed: i64,
    pub added_new: i64,
    pub removed_new: i64,
    pub added_modified: i64,
    pub removed_modified: i64,
    pub added_test: i64,
    pub removed_test: i64,
    pub added_production: i64,
    pub removed_production: i64,
}

pub fn summarize_diffstat(
    files: &[DiffstatFile],
    matcher: &ExcludeMatcher,
    test_matcher: &ExcludeMatcher,
) -> DiffstatSummary {
    let kept: Vec<DiffstatFile> = files
        .iter()
        .filter(|f| !matcher.is_excluded(&f.path))
        .cloned()
        .collect();

    let added: i64 = kept.iter().map(|f| f.lines_added).sum();
    let removed: i64 = kept.iter().map(|f| f.lines_removed).sum();
    let added_new: i64 = kept
        .iter()
        .filter(|f| f.status == "added")
        .map(|f| f.lines_added)
        .sum();
    let removed_new: i64 = kept
        .iter()
        .filter(|f| f.status == "added")
        .map(|f| f.lines_removed)
        .sum();
    let added_test: i64 = kept
        .iter()
        .filter(|f| test_matcher.is_test_file(&f.path))
        .map(|f| f.lines_added)
        .sum();
    let removed_test: i64 = kept
        .iter()
        .filter(|f| test_matcher.is_test_file(&f.path))
        .map(|f| f.lines_removed)
        .sum();

    DiffstatSummary {
        added,
        removed,
        added_new,
        removed_new,
        added_modified: added - added_new,
        removed_modified: removed - removed_new,
        added_test,
        removed_test,
        added_production: added - added_test,
        removed_production: removed - removed_test,
        files: kept,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::filters::DEFAULT_EXCLUDE_PATTERNS;

    fn file(path: &str, status: &str, added: i64, removed: i64) -> DiffstatFile {
        DiffstatFile {
            path: path.to_string(),
            status: status.to_string(),
            lines_added: added,
            lines_removed: removed,
            old_path: None,
            pre_pr_lines: None,
        }
    }

    fn test_matcher() -> ExcludeMatcher {
        let patterns: Vec<String> = crate::filters::DEFAULT_TEST_FILE_PATTERNS
            .iter()
            .map(|s| s.to_string())
            .collect();
        ExcludeMatcher::new(&patterns).unwrap()
    }

    #[test]
    fn splits_new_vs_modified_and_applies_exclusions() {
        let patterns: Vec<String> = DEFAULT_EXCLUDE_PATTERNS
            .iter()
            .map(|s| s.to_string())
            .collect();
        let matcher = ExcludeMatcher::new(&patterns).unwrap();
        let test_matcher = test_matcher();

        let files = vec![
            file("src/new_file.py", "added", 50, 0),
            file("src/existing.py", "modified", 10, 4),
            file("BUILD", "modified", 100, 100),
            file("bin.so", "modified", 0, 0),
        ];

        let summary = summarize_diffstat(&files, &matcher, &test_matcher);

        assert_eq!(summary.files.len(), 3, "BUILD should be excluded");
        assert!(!summary.files.iter().any(|f| f.path == "BUILD"));
        assert_eq!(summary.added, 60);
        assert_eq!(summary.removed, 4);
        assert_eq!(summary.added_new, 50);
        assert_eq!(summary.removed_new, 0);
        assert_eq!(summary.added_modified, 10);
        assert_eq!(summary.removed_modified, 4);
    }

    #[test]
    fn splits_test_vs_production() {
        let matcher = ExcludeMatcher::new(&[]).unwrap();
        let test_matcher = test_matcher();

        let files = vec![
            file("src/new_file.py", "added", 50, 0),
            file("src/new_file_test.py", "added", 20, 0),
            file("src/existing.py", "modified", 10, 4),
            file("src/existing_test.py", "modified", 5, 2),
        ];

        let summary = summarize_diffstat(&files, &matcher, &test_matcher);

        assert_eq!(summary.added, 85);
        assert_eq!(summary.removed, 6);
        assert_eq!(summary.added_test, 25);
        assert_eq!(summary.removed_test, 2);
        assert_eq!(summary.added_production, 60);
        assert_eq!(summary.removed_production, 4);
    }

    #[test]
    fn empty_input_yields_zeroed_summary() {
        let matcher = ExcludeMatcher::new(&[]).unwrap();
        let test_matcher = test_matcher();
        let summary = summarize_diffstat(&[], &matcher, &test_matcher);
        assert!(summary.files.is_empty());
        assert_eq!(summary.added, 0);
        assert_eq!(summary.removed, 0);
        assert_eq!(summary.added_new, 0);
        assert_eq!(summary.removed_new, 0);
        assert_eq!(summary.added_modified, 0);
        assert_eq!(summary.removed_modified, 0);
        assert_eq!(summary.added_test, 0);
        assert_eq!(summary.removed_test, 0);
        assert_eq!(summary.added_production, 0);
        assert_eq!(summary.removed_production, 0);
    }
}
