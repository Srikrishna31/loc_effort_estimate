"""On-disk JSON cache for PR diffstats and (optionally) --line-stats
results, keyed by "workspace/repo/pr_id".
"""
import json
import os
from pathlib import Path
from tempfile import NamedTemporaryFile


def path_for_config(config: str) -> Path:
    path = Path(config).resolve(strict=True)
    return path.with_name(path.name + ".python.cache.json")


def load_cache(path: Path) -> dict:
    try:
        with path.open(encoding="utf-8") as f:
            cache = json.load(f)
    except FileNotFoundError:
        return {}
    except ValueError as e:
        raise ValueError(f"Reading cache '{path}' (move it aside to rebuild): {e}") from e
    if not isinstance(cache, dict):
        raise ValueError(f"Reading cache '{path}' (move it aside to rebuild): expected an object")
    return cache


def save_cache(path: Path, cache: dict):
    temp_path = None
    try:
        with NamedTemporaryFile(
            mode="w", encoding="utf-8", dir=path.parent, prefix=path.name + ".", suffix=".tmp", delete=False
        ) as f:
            temp_path = Path(f.name)
            json.dump(cache, f)
        os.replace(temp_path, path)
    finally:
        if temp_path is not None:
            temp_path.unlink(missing_ok=True)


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
