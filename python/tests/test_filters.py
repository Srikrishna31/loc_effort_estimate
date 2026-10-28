from bb_loc_report.filters import (
    DEFAULT_EXCLUDE_PATTERNS,
    DEFAULT_TEST_FILE_PATTERNS,
    build_module_matchers,
    classify_module,
    is_excluded,
    is_test_file,
    matches_branch,
    resolve_dest_branch_patterns,
    resolve_exclude_patterns,
    resolve_test_file_patterns,
)


class TestResolveExcludePatterns:
    def test_no_config_no_cli_uses_default(self):
        assert resolve_exclude_patterns({}, None) == DEFAULT_EXCLUDE_PATTERNS

    def test_config_replaces_default(self):
        result = resolve_exclude_patterns({"exclude_patterns": ["*.foo"]}, None)
        assert result == ["*.foo"]

    def test_empty_config_list_falls_back_to_default(self):
        result = resolve_exclude_patterns({"exclude_patterns": []}, None)
        assert result == DEFAULT_EXCLUDE_PATTERNS

    def test_cli_appends_to_default(self):
        result = resolve_exclude_patterns({}, ["*.generated.go"])
        assert result == DEFAULT_EXCLUDE_PATTERNS + ["*.generated.go"]

    def test_cli_appends_to_config_override(self):
        result = resolve_exclude_patterns({"exclude_patterns": ["*.foo"]}, ["*.bar"])
        assert result == ["*.foo", "*.bar"]

    def test_cli_none_is_a_noop(self):
        result = resolve_exclude_patterns({"exclude_patterns": ["*.foo"]}, None)
        assert result == ["*.foo"]


class TestIsExcluded:
    def test_empty_path_never_excluded(self):
        assert is_excluded("", ["*"]) is False

    def test_matches_full_path(self):
        assert is_excluded("services/foo/BUILD", ["services/foo/BUILD"]) is True

    def test_matches_basename_only(self):
        assert is_excluded("services/foo/BUILD", ["BUILD"]) is True

    def test_glob_wildcard_matches(self):
        assert is_excluded("pkg/gen/thing.bzl", ["*.bzl"]) is True

    def test_no_match(self):
        assert is_excluded("src/main.py", ["BUILD", "*.bzl"]) is False

    def test_no_patterns_never_excluded(self):
        assert is_excluded("src/main.py", []) is False


class TestResolveTestFilePatterns:
    def test_no_config_no_cli_uses_default(self):
        assert resolve_test_file_patterns({}, None) == DEFAULT_TEST_FILE_PATTERNS

    def test_config_replaces_default(self):
        result = resolve_test_file_patterns({"test_file_patterns": ["*_itest.py"]}, None)
        assert result == ["*_itest.py"]

    def test_cli_appends(self):
        result = resolve_test_file_patterns({}, ["fixtures/**"])
        assert result == DEFAULT_TEST_FILE_PATTERNS + ["fixtures/**"]


class TestIsTestFile:
    def test_matches_default_pattern(self):
        assert is_test_file("pkg/foo_test.go", DEFAULT_TEST_FILE_PATTERNS) is True

    def test_matches_test_directory(self):
        assert is_test_file("services/foo/tests/bar.py", DEFAULT_TEST_FILE_PATTERNS) is True

    def test_production_file_not_matched(self):
        assert is_test_file("src/main.py", DEFAULT_TEST_FILE_PATTERNS) is False


class TestResolveDestBranchPatterns:
    def test_no_config_no_cli_is_empty_no_default(self):
        assert resolve_dest_branch_patterns({}, None) == []

    def test_config_only(self):
        assert resolve_dest_branch_patterns({"dest_branch_patterns": ["main"]}, None) == ["main"]

    def test_cli_only(self):
        assert resolve_dest_branch_patterns({}, ["release/*"]) == ["release/*"]

    def test_config_and_cli_are_additive_not_override(self):
        result = resolve_dest_branch_patterns({"dest_branch_patterns": ["main"]}, ["release/*"])
        assert result == ["main", "release/*"]

    def test_empty_config_list_plus_cli(self):
        result = resolve_dest_branch_patterns({"dest_branch_patterns": []}, ["main"])
        assert result == ["main"]


class TestMatchesBranch:
    def test_exact_match(self):
        assert matches_branch("main", ["main"]) is True

    def test_glob_match(self):
        assert matches_branch("release/2026.1", ["release/*"]) is True

    def test_no_match(self):
        assert matches_branch("feature/x", ["main", "release/*"]) is False

    def test_empty_patterns_never_matches(self):
        assert matches_branch("main", []) is False

    def test_empty_branch_never_matches(self):
        assert matches_branch("", ["*"]) is False


def _module_rule(name, patterns):
    return {"name": name, "patterns": patterns}


class TestBuildModuleMatchers:
    def test_none_is_empty(self):
        assert build_module_matchers(None) == []

    def test_empty_list_is_empty(self):
        assert build_module_matchers([]) == []

    def test_builds_name_pattern_pairs(self):
        matchers = build_module_matchers([_module_rule("Comms", ["src/comms/**"])])
        assert matchers == [("Comms", ["src/comms/**"])]


class TestClassifyModule:
    def test_falls_back_to_other_with_no_matchers(self):
        assert classify_module("src/comms/handler.c", []) == "(other)"

    def test_matches_first_configured_rule(self):
        matchers = build_module_matchers([
            _module_rule("Comms", ["src/comms/**"]),
            _module_rule("Diagnostics", ["src/diag/**", "src/uds/**"]),
        ])
        assert classify_module("src/comms/uds/handler.c", matchers) == "Comms"
        assert classify_module("src/diag/report.c", matchers) == "Diagnostics"
        assert classify_module("src/uds/session.c", matchers) == "Diagnostics"

    def test_unmatched_file_falls_back_to_other(self):
        matchers = build_module_matchers([_module_rule("Comms", ["src/comms/**"])])
        assert classify_module("src/misc/util.c", matchers) == "(other)"

    def test_first_rule_wins_on_overlap(self):
        matchers = build_module_matchers([
            _module_rule("Everything", ["src/**"]),
            _module_rule("Comms", ["src/comms/**"]),
        ])
        assert classify_module("src/comms/handler.c", matchers) == "Everything"
