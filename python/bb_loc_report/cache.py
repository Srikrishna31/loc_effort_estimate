"""On-disk JSON cache for PR diffstats and (optionally) --line-stats
results, keyed by "workspace/repo/pr_id".
"""
import json
import os


def load_cache(path: str | None) -> dict:
    if path and os.path.exists(path):
        with open(path) as f:
            return json.load(f)
    return {}


def save_cache(path: str | None, cache: dict):
    if path:
        with open(path, "w") as f:
            json.dump(cache, f)


def cached_files(cache: dict, cache_key: str) -> list[dict] | None:
    """Return the raw per-file diffstat entries for `cache_key` if present
    in the current (v2) cache format, else None so the caller treats it as
    a cache miss and re-fetches. This makes the cache forward-compatible
    with older `{key: [added, removed]}` entries: they're simply ignored
    and that one PR is re-fetched once, instead of crashing or silently
    returning stale/wrong totals.
    """
    entry = cache.get(cache_key)
    if isinstance(entry, dict) and entry.get("v") == 2:
        return entry.get("files", [])
    return None


def store_cache_files(cache: dict, cache_key: str, files: list[dict]):
    cache[cache_key] = {"v": 2, "files": files}


def cached_line_stats(cache: dict, cache_key: str) -> list[dict] | None:
    """Return the cached per-file comment/source/blank line stats for
    `cache_key`, or None on a cache miss (key absent, or present without a
    `line_stats` entry yet — e.g. written by a run that didn't use
    --line-stats).
    """
    entry = cache.get(cache_key)
    if isinstance(entry, dict) and entry.get("v") == 2 and "line_stats" in entry:
        return entry["line_stats"]
    return None


def store_cache_line_stats(cache: dict, cache_key: str, line_stats: list[dict]):
    """Attach line_stats to an existing v2 cache entry for `cache_key`,
    creating a bare one first if diffstat hasn't been cached for it yet.
    """
    entry = cache.setdefault(cache_key, {"v": 2, "files": []})
    entry["line_stats"] = line_stats
