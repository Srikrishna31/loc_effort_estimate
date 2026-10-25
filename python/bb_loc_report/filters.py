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
