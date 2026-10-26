"""Exclude-pattern resolution and matching, shared by the diffstat and
line-stats summarizers.
"""
import fnmatch

# Files matching any of these glob patterns (matched against the full path
# and against the basename) are dropped from every LOC total, so generated
# build metadata doesn't inflate a contributor's numbers. Overridable via
# `exclude_patterns` in the config, or appended to via --exclude.
DEFAULT_EXCLUDE_PATTERNS = ["BUILD", "BUILD.bazel", "*.bzl", "WORKSPACE", "WORKSPACE.bazel"]


def resolve_exclude_patterns(config: dict, cli_excludes: list[str] | None) -> list[str]:
    """Config's `exclude_patterns` replaces the built-in default list when
    given; --exclude always appends on top of whichever list that resolves
    to, so a user can both override the defaults and bolt on a one-off
    pattern for a single run.
    """
    base = config.get("exclude_patterns")
    patterns = list(base) if base else list(DEFAULT_EXCLUDE_PATTERNS)
    patterns.extend(cli_excludes or [])
    return patterns


def is_excluded(path: str, patterns: list[str]) -> bool:
    """Match `path` against each glob pattern, both as the full path and as
    just its basename, so a bare pattern like "BUILD" matches
    "services/foo/BUILD" the way a .gitignore entry would, while a pattern
    containing "/" or other glob metacharacters can still target a full
    path.
    """
    if not path:
        return False
    basename = path.rsplit("/", 1)[-1]
    for pattern in patterns:
        if fnmatch.fnmatch(path, pattern) or fnmatch.fnmatch(basename, pattern):
            return True
    return False


# Files matching any of these glob patterns are classified as "test" files
# (as opposed to "production") when splitting Lines Added/Removed into the
# Test/Production columns. A deliberately broad, cross-language default:
# common per-file test-naming conventions (*_test.*, test_*, *.test.*,
# *.spec.*, JUnit's *Test(s).java) plus common test-directory conventions
# (test/, tests/, __tests__/, spec/). Overridable via `test_file_patterns`
# in the config, or appended to via --test-pattern.
DEFAULT_TEST_FILE_PATTERNS = [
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
]


def resolve_test_file_patterns(config: dict, cli_patterns: list[str] | None) -> list[str]:
    """Config's `test_file_patterns` replaces the built-in default list
    when given; --test-pattern always appends on top of whichever list
    that resolves to -- the same override shape as resolve_exclude_patterns.
    """
    base = config.get("test_file_patterns")
    patterns = list(base) if base else list(DEFAULT_TEST_FILE_PATTERNS)
    patterns.extend(cli_patterns or [])
    return patterns


def is_test_file(path: str, patterns: list[str]) -> bool:
    """Same matching rules as is_excluded, against an independently
    configured pattern list (see DEFAULT_TEST_FILE_PATTERNS) -- a separate
    pattern list is built from resolve_test_file_patterns, so this is just
    a readability alias for is_excluded with that list.
    """
    return is_excluded(path, patterns)
