import json

from bb_loc_report.cache import (
    cached_files,
    cached_line_stats,
    load_cache,
    save_cache,
    store_cache_files,
    store_cache_line_stats,
)


class TestLoadSaveCache:
    def test_load_cache_none_path_returns_empty_dict(self):
        assert load_cache(None) == {}

    def test_load_cache_missing_file_returns_empty_dict(self, tmp_path):
        assert load_cache(str(tmp_path / "missing.json")) == {}

    def test_save_then_load_round_trips(self, tmp_path):
        p = tmp_path / "cache.json"
        cache = {"ws/repo/1": {"v": 2, "files": [{"path": "a.py"}]}}
        save_cache(str(p), cache)
        assert json.loads(p.read_text()) == cache
        assert load_cache(str(p)) == cache

    def test_save_cache_none_path_is_a_noop(self, tmp_path):
        # Just confirm it doesn't raise, and no file materializes anywhere
        # obvious.
        save_cache(None, {"a": 1})


class TestCachedFiles:
    def test_v2_entry_returns_files(self):
        cache = {"k": {"v": 2, "files": [{"path": "a.py"}]}}
        assert cached_files(cache, "k") == [{"path": "a.py"}]

    def test_missing_key_returns_none(self):
        assert cached_files({}, "k") is None

    def test_old_format_entry_treated_as_miss(self):
        # Old cache shape: {"key": [added, removed]} -- not a dict, so this
        # must be a transparent cache miss rather than crashing.
        cache = {"k": [10, 2]}
        assert cached_files(cache, "k") is None

    def test_dict_without_v2_marker_treated_as_miss(self):
        cache = {"k": {"some": "other-shape"}}
        assert cached_files(cache, "k") is None

    def test_v2_entry_with_missing_files_key_returns_empty_list(self):
        cache = {"k": {"v": 2}}
        assert cached_files(cache, "k") == []


class TestStoreCacheFiles:
    def test_stores_v2_shape(self):
        cache = {}
        store_cache_files(cache, "k", [{"path": "a.py"}])
        assert cache == {"k": {"v": 2, "files": [{"path": "a.py"}]}}

    def test_overwrites_existing_entry(self):
        cache = {"k": {"v": 2, "files": ["old"]}}
        store_cache_files(cache, "k", ["new"])
        assert cache["k"]["files"] == ["new"]


class TestCachedLineStats:
    def test_missing_key_returns_none(self):
        assert cached_line_stats({}, "k") is None

    def test_v2_entry_without_line_stats_is_a_miss(self):
        cache = {"k": {"v": 2, "files": []}}
        assert cached_line_stats(cache, "k") is None

    def test_v2_entry_with_line_stats_returns_it(self):
        cache = {"k": {"v": 2, "files": [], "line_stats": [{"path": "a.py"}]}}
        assert cached_line_stats(cache, "k") == [{"path": "a.py"}]

    def test_old_format_entry_treated_as_miss(self):
        assert cached_line_stats({"k": [10, 2]}, "k") is None


class TestStoreCacheLineStats:
    def test_adds_to_existing_v2_entry(self):
        cache = {"k": {"v": 2, "files": [{"path": "a.py"}]}}
        store_cache_line_stats(cache, "k", [{"path": "a.py", "comment_added": 1}])
        assert cache["k"]["line_stats"] == [{"path": "a.py", "comment_added": 1}]
        assert cache["k"]["files"] == [{"path": "a.py"}]

    def test_creates_bare_entry_when_diffstat_not_yet_cached(self):
        cache = {}
        store_cache_line_stats(cache, "k", [{"path": "a.py"}])
        assert cache["k"]["v"] == 2
        assert cache["k"]["files"] == []
        assert cache["k"]["line_stats"] == [{"path": "a.py"}]
