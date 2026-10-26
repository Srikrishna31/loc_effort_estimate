import pytest

from bb_loc_report.comments import (
    CommentStyle,
    build_comment_style_tables,
    classify_line,
    comment_style_for_path,
    parse_unified_diff_line_stats,
    summarize_line_stats,
    validate_comment_style_override,
)


class TestCommentStyleForPath:
    def test_c_style_extension(self):
        style = comment_style_for_path("src/main.c")
        assert style.line_prefixes == ("//",)
        assert style.block_start == "/*"

    def test_hash_only_extension(self):
        style = comment_style_for_path("script.py")
        assert style.line_prefixes == ("#",)
        assert style.block_start is None

    def test_special_filename_dockerfile(self):
        style = comment_style_for_path("Dockerfile")
        assert style.line_prefixes == ("#",)

    def test_special_filename_is_case_insensitive(self):
        assert comment_style_for_path("dockerfile") is comment_style_for_path("Dockerfile")

    def test_unknown_extension_returns_none(self):
        assert comment_style_for_path("data.xyz123") is None

    def test_empty_path_returns_none(self):
        assert comment_style_for_path("") is None

    def test_no_extension_no_special_filename_returns_none(self):
        assert comment_style_for_path("README") is None

    def test_path_with_directory_uses_basename(self):
        style = comment_style_for_path("a/b/c/main.rs")
        assert style is not None

    def test_custom_styles_table_overrides_default(self):
        custom = {".foo": CommentStyle(("%%",), None, None)}
        style = comment_style_for_path("thing.foo", styles=custom)
        assert style.line_prefixes == ("%%",)

    def test_custom_special_filenames_table(self):
        custom_special = {"myfile": CommentStyle(("#",), None, None)}
        style = comment_style_for_path("MyFile", special_filenames=custom_special)
        assert style.line_prefixes == ("#",)


class TestValidateCommentStyleOverride:
    def test_valid_with_line_prefixes(self):
        validate_comment_style_override(".foo", {"line_prefixes": ["%%"]})

    def test_valid_with_block_start(self):
        validate_comment_style_override(".foo", {"block_start": "<!--", "block_end": "-->"})

    def test_rejects_unknown_key(self):
        with pytest.raises(ValueError, match="unknown key"):
            validate_comment_style_override(".foo", {"bogus": True})

    def test_rejects_neither_prefixes_nor_block_start(self):
        with pytest.raises(ValueError, match="must set at least one"):
            validate_comment_style_override(".foo", {})

    def test_rejects_empty_line_prefixes_and_no_block_start(self):
        with pytest.raises(ValueError, match="must set at least one"):
            validate_comment_style_override(".foo", {"line_prefixes": []})


class TestBuildCommentStyleTables:
    def test_no_overrides_returns_built_in_tables(self):
        styles, special = build_comment_style_tables({})
        assert ".py" in styles
        assert "dockerfile" in special

    def test_extension_override_replaces_style(self):
        config = {"comment_styles": {".py": {"line_prefixes": ["%%"]}}}
        styles, _ = build_comment_style_tables(config)
        assert styles[".py"].line_prefixes == ("%%",)

    def test_new_extension_is_added(self):
        config = {"comment_styles": {".myext": {"line_prefixes": ["//"]}}}
        styles, _ = build_comment_style_tables(config)
        assert ".myext" in styles

    def test_special_filename_override(self):
        config = {"comment_styles": {"Jenkinsfile": {"line_prefixes": ["//"]}}}
        _, special = build_comment_style_tables(config)
        assert special["jenkinsfile"].line_prefixes == ("//",)

    def test_unmentioned_extensions_keep_built_in_style(self):
        config = {"comment_styles": {".myext": {"line_prefixes": ["//"]}}}
        styles, _ = build_comment_style_tables(config)
        assert styles[".c"].line_prefixes == ("//",)
        assert styles[".c"].block_start == "/*"

    def test_invalid_override_raises(self):
        config = {"comment_styles": {".bad": {}}}
        with pytest.raises(ValueError):
            build_comment_style_tables(config)

    def test_block_end_is_optional(self):
        config = {"comment_styles": {".foo": {"block_start": "<#"}}}
        styles, _ = build_comment_style_tables(config)
        assert styles[".foo"].block_end is None


class TestClassifyLine:
    def test_blank_line(self):
        cat, in_block = classify_line("   ", None, False)
        assert cat == "blank"
        assert in_block is False

    def test_no_style_is_always_source(self):
        cat, in_block = classify_line("// not actually a comment here", None, False)
        assert cat == "source"

    def test_line_prefix_match(self):
        style = CommentStyle(("//",), "/*", "*/")
        cat, in_block = classify_line("// a comment", style, False)
        assert cat == "comment"
        assert in_block is False

    def test_non_matching_line_is_source(self):
        style = CommentStyle(("//",), "/*", "*/")
        cat, in_block = classify_line("int x = 1;", style, False)
        assert cat == "source"

    def test_block_comment_open_without_close_stays_in_block(self):
        style = CommentStyle(("//",), "/*", "*/")
        cat, in_block = classify_line("/* starts a block", style, False)
        assert cat == "comment"
        assert in_block is True

    def test_block_comment_open_and_close_same_line(self):
        style = CommentStyle(("//",), "/*", "*/")
        cat, in_block = classify_line("/* inline */", style, False)
        assert cat == "comment"
        assert in_block is False

    def test_already_in_block_stays_comment_until_closed(self):
        style = CommentStyle(("//",), "/*", "*/")
        cat, in_block = classify_line("still inside the comment", style, True)
        assert cat == "comment"
        assert in_block is True

    def test_in_block_closes_on_matching_end_token(self):
        style = CommentStyle(("//",), "/*", "*/")
        cat, in_block = classify_line("end of comment */", style, True)
        assert cat == "comment"
        assert in_block is False

    def test_hash_only_style_has_no_block_comments(self):
        style = CommentStyle(("#",), None, None)
        cat, in_block = classify_line("# a comment", style, False)
        assert cat == "comment"
        assert in_block is False


class _SampleDiff:
    C_STYLE_DIFF = """diff --git a/src/main.c b/src/main.c
--- a/src/main.c
+++ b/src/main.c
@@ -1,3 +1,5 @@
 int main() {
+    // new comment
+    int x = 1;
-    int y = 2;
 }
"""

    NEW_FILE_DIFF = """diff --git a/src/new.py b/src/new.py
--- /dev/null
+++ b/src/new.py
@@ -0,0 +1,2 @@
+# a new module
+print("hi")
"""

    DELETED_FILE_DIFF = """diff --git a/src/old.py b/src/old.py
--- a/src/old.py
+++ /dev/null
@@ -1,2 +0,0 @@
-# old header
-print("bye")
"""

    TWO_FILES_DIFF = """diff --git a/a.py b/a.py
--- a/a.py
+++ b/a.py
@@ -1,1 +1,1 @@
-old
+new
diff --git a/b.py b/b.py
--- a/b.py
+++ b/b.py
@@ -1,1 +1,1 @@
-old2
+new2
"""


class TestParseUnifiedDiffLineStats:
    def test_counts_added_comment_and_source_lines(self):
        result = parse_unified_diff_line_stats(_SampleDiff.C_STYLE_DIFF)
        assert len(result) == 1
        f = result[0]
        assert f["path"] == "src/main.c"
        assert f["comment_added"] == 1
        assert f["source_added"] == 1
        assert f["source_removed"] == 1

    def test_new_file_uses_new_path_and_dev_null_old_side(self):
        result = parse_unified_diff_line_stats(_SampleDiff.NEW_FILE_DIFF)
        assert result[0]["path"] == "src/new.py"
        assert result[0]["comment_added"] == 1
        assert result[0]["source_added"] == 1

    def test_deleted_file_uses_old_path(self):
        result = parse_unified_diff_line_stats(_SampleDiff.DELETED_FILE_DIFF)
        assert result[0]["path"] == "src/old.py"
        assert result[0]["comment_removed"] == 1
        assert result[0]["source_removed"] == 1

    def test_multiple_files_each_get_their_own_entry(self):
        result = parse_unified_diff_line_stats(_SampleDiff.TWO_FILES_DIFF)
        assert len(result) == 2
        assert {f["path"] for f in result} == {"a.py", "b.py"}

    def test_empty_diff_returns_empty_list(self):
        assert parse_unified_diff_line_stats("") == []

    def test_blank_lines_counted_separately(self):
        diff = (
            "diff --git a/f.py b/f.py\n"
            "--- a/f.py\n"
            "+++ b/f.py\n"
            "@@ -1,1 +1,2 @@\n"
            "+\n"
            "+x = 1\n"
        )
        result = parse_unified_diff_line_stats(diff)
        assert result[0]["blank_added"] == 1
        assert result[0]["source_added"] == 1

    def test_no_newline_at_end_of_file_marker_ignored(self):
        diff = (
            "diff --git a/f.py b/f.py\n"
            "--- a/f.py\n"
            "+++ b/f.py\n"
            "@@ -1,1 +1,1 @@\n"
            "-x = 1\n"
            "+x = 2\n"
            "\\ No newline at end of file\n"
        )
        result = parse_unified_diff_line_stats(diff)
        assert result[0]["source_added"] == 1
        assert result[0]["source_removed"] == 1

    def test_context_lines_not_counted(self):
        diff = (
            "diff --git a/f.py b/f.py\n"
            "--- a/f.py\n"
            "+++ b/f.py\n"
            "@@ -1,2 +1,2 @@\n"
            " unchanged = 1\n"
            "-old = 2\n"
            "+new = 2\n"
        )
        result = parse_unified_diff_line_stats(diff)
        assert result[0]["source_added"] == 1
        assert result[0]["source_removed"] == 1

    def test_path_without_a_or_b_prefix_returned_unchanged(self):
        diff = (
            "diff --git a/f.py b/f.py\n"
            "--- weird-path-no-prefix\n"
            "+++ weird-path-no-prefix\n"
            "@@ -1,1 +1,1 @@\n"
            "-old\n"
            "+new\n"
        )
        result = parse_unified_diff_line_stats(diff)
        assert result[0]["path"] == "weird-path-no-prefix"

    def test_lines_before_first_diff_header_are_ignored(self):
        diff = (
            "Some preamble line\n"
            "diff --git a/f.py b/f.py\n"
            "--- a/f.py\n"
            "+++ b/f.py\n"
            "@@ -1,1 +1,1 @@\n"
            "-old\n"
            "+new\n"
        )
        result = parse_unified_diff_line_stats(diff)
        assert len(result) == 1
        assert result[0]["path"] == "f.py"

    def test_blank_raw_line_outside_hunk_is_skipped(self):
        diff = (
            "diff --git a/f.py b/f.py\n"
            "--- a/f.py\n"
            "+++ b/f.py\n"
            "\n"
            "@@ -1,1 +1,1 @@\n"
            "-old\n"
            "+new\n"
        )
        result = parse_unified_diff_line_stats(diff)
        assert result[0]["source_added"] == 1
        assert result[0]["source_removed"] == 1

    def test_custom_styles_passed_through(self):
        diff = (
            "diff --git a/f.myext b/f.myext\n"
            "--- a/f.myext\n"
            "+++ b/f.myext\n"
            "@@ -0,0 +1,1 @@\n"
            "+%% a comment\n"
        )
        styles = {".myext": CommentStyle(("%%",), None, None)}
        result = parse_unified_diff_line_stats(diff, styles=styles)
        assert result[0]["comment_added"] == 1


class TestSummarizeLineStats:
    def test_sums_across_kept_files(self):
        line_stats = [
            {"path": "a.py", "comment_added": 2, "comment_removed": 0,
             "source_added": 5, "source_removed": 1, "blank_added": 1, "blank_removed": 0},
            {"path": "b.py", "comment_added": 1, "comment_removed": 0,
             "source_added": 3, "source_removed": 0, "blank_added": 0, "blank_removed": 0},
        ]
        totals = summarize_line_stats(line_stats, [])
        assert totals["comment_added"] == 3
        assert totals["source_added"] == 8
        assert totals["blank_added"] == 1

    def test_excluded_files_are_dropped(self):
        line_stats = [
            {"path": "BUILD", "comment_added": 5, "comment_removed": 0,
             "source_added": 5, "source_removed": 0, "blank_added": 0, "blank_removed": 0},
        ]
        totals = summarize_line_stats(line_stats, ["BUILD"])
        assert totals["comment_added"] == 0
        assert totals["source_added"] == 0

    def test_empty_input_returns_zeroed_totals(self):
        totals = summarize_line_stats([], [])
        assert all(v == 0 for v in totals.values())
