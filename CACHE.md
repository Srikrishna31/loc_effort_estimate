# Automatic CLI cache

This document explains what the CLI cache stores, when a
run treats a stored entry as a hit versus a miss, and what happens to the
file across repeated runs — including partial failures. It's a companion
to the main [README](./README.md), not a replacement — read that first for
the overall CLI/output format.

The on-disk JSON shape and key format are identical between the Rust
(`src/cache.rs`, primary) and Python (`python/bb_loc_report/cache.py`,
secondary) implementations. The one deliberate divergence is
**`weighted_loc` caching, which is Rust-only** (`--weighted-loc` doesn't
exist in the Python implementation) — called out explicitly in §3.

---

## 1. What gets cached, and the key format

Both CLIs automatically write beside the resolved configuration file. For
`--config configs/team.yml`, Rust uses `configs/team.yml.cache.sqlite` and
Python uses `configs/team.yml.python.cache.json`. Neither `--cache` nor
`--no-cache` is accepted. The database directory must be writable. On the
automatic Rust path, if the workspace has no SQLite entries yet, the CLI
imports that workspace from the sibling `team.yml.cache.json` if present.
This leaves the old file untouched. Earlier custom cache paths are not
discovered automatically.

The Rust CLI and dashboard use the same SQLite migrations and `scan_cache`
table. With a dashboard-enabled build, pass `--dashboard-db dashboard.sqlite`
to the CLI to cache scans and sync report rows in that database. Run the
dashboard with `--db dashboard.sqlite` to reuse the same scan entries. The
table stores derived scan results, separate from the dashboard's PR rows,
user overrides, and `raw_hunk_cache` used for per-PR rescoring.

The CLI persists results for **merged and closed PRs**. It fetches open PR
details fresh each run: an old open diff should not be used after new commits
or after the PR merges. The cache does not replace the authenticated Bitbucket
PR listing.

The Python file is a flat JSON object; SQLite stores each Rust entry
individually by workspace and key, with the same versioned payload shape:

```json
{
  "myworkspace/myrepo/4821": { "v": 2, "files": [...], "line_stats": [...] },
  "myworkspace/myrepo/4822": { "v": 2, "files": [...] },
  "myworkspace/otherrepo/17": { "v": 2, "files": [...], "weighted_loc": {...} }
}
```

- **Key**: `"{workspace}/{repo}/{pr_id}"`, one entry per pull request
  (`src/fetch.rs:53,85,122,163,308,428,510`). Two repos (or two
  workspaces) never collide because the full path is part of the key.
- **Value**: a `CacheEntry::V2` record (`src/cache.rs:32-42`) holding up
  to three independent payloads for that one PR:
  - `files` — the raw, **unfiltered** per-file diffstat (path, status,
    lines added/removed). Always present once a PR has been fetched at
    all.
  - `line_stats` — per-file comment/source/blank classification, present
    only once a run has used `--line-stats` for that PR.
  - `weighted_loc` *(Rust only)* — the `--weighted-loc` scoring summary,
    boxed, alongside the config fingerprint/algorithm version it was
    computed against (see §3). Present only once a run has used
    `--weighted-loc` for that PR.
- **`Legacy(i64, i64)`** — the old v1 shape (`[added, removed]`) written
  by much older versions of this tool. Encountering one is always treated
  as a cache miss, never an error, so an old cache file upgrades itself
  to v2 one PR at a time instead of needing to be deleted or migrated
  (`src/cache.rs:26-29`, `cached_files` at `src/cache.rs:81-90`).

Storing the **raw** per-file diffstat rather than a pre-summed total is
deliberate: it means changing `--exclude`/`exclude_patterns` or
`--test-pattern`/`test_file_patterns` between runs never needs a cache
wipe. Filtering and summarizing always happen fresh *after* the cache
read, on every run, hit or miss — so these flags never go stale
(`src/cache.rs:10-13`).

## 2. Hit/miss rules per payload

Each of the three payloads has its own independent freshness rule:

| Payload | Reader | Treated as a miss when... |
|---|---|---|
| `files` | `cached_files` | Key absent, or entry is `Legacy` |
| `line_stats` | `cached_line_stats` | Key absent, entry is `Legacy`, **or** `line_stats` is absent from an otherwise-valid v2 entry (e.g. written by a run that didn't pass `--line-stats`) |
| `weighted_loc` *(Rust only)* | `cached_weighted_loc` | Key absent, entry is `Legacy`, `weighted_loc` absent, **or** its stored `config_fingerprint`/`algorithm_version` doesn't match the current run's (§3) |

A miss for one payload never invalidates the others on the same entry:
`store_cache_files`/`store_cache_line_stats`/`store_cache_weighted_loc`
all preserve whatever the other two fields already held before writing
their own (`src/cache.rs:92-109, 128-152, 181-208`). So a PR can be, say,
diffstat-cached from an old run, line-stats-missing because that run
never used `--line-stats`, and get only its `line_stats` filled in on the
next run — the already-cached `files` entry is reused as-is, not
re-fetched.

Practical consequence: turning on a new flag (`--line-stats`, or Rust's
`--weighted-loc`) for the first time against an existing cache file only
pays the extra API cost for that *new* data; the diffstat fetch it would
otherwise have needed is skipped.

## 3. Why `weighted_loc` needs a fingerprint, not just presence (Rust only)

`files` and `line_stats` are **raw** data — re-derived/re-summarized on
every load — so they can never go stale from a config change. A
`--weighted-loc` score is different: it's the *output* of scoring raw
data against the current `effort_weights`/category config, so a config
edit (or a future bump of the scoring algorithm itself) can make a stored
score wrong for the current run while still being present in the cache.

To catch that, every `WeightedLocCacheEntry` carries the
`config_fingerprint` and `algorithm_version` it was computed under
(`src/cache.rs:44-57`). `cached_weighted_loc` (`src/cache.rs:159-176`)
only returns the cached summary if **both** match the current run's
values; any mismatch — a changed weight, a changed category rule, or an
`ALGORITHM_VERSION` bump — is silently treated as a cache miss and
recomputed, never served as a stale score. No manual cache wipe is ever
required after a config change.

## 4. When the file is written — and when it's deleted

**Flush timing:** Rust commits changed cache entries to SQLite
**after every repo finishes scanning, success or
failure** — not just once at the end of the whole multi-repo run
(`run_repo_scans` in `src/scan.rs`). Concurrent scans checkpoint each
finished repo without waiting for slower repos in the same batch.
Rust reuses PR data only when the cached source and destination commits
match the current comparison; older entries without that identity are
re-fetched. The Python implementation does the equivalent flushing with a
`try/finally` around each repo's scan in its main loop. So if a run is
interrupted (Ctrl-C, a crash, or a repo that exhausts its retries),
every repo that had already completed before that point is safely on
disk, and only the repo(s) not yet reached need to be re-fetched.

**Replacement:** Rust checkpoints are transactions that upsert changed keys
without replacing the entire cache. If two scans change the same key, the last
committed value wins. Python replaces its entire JSON checkpoint after successful
serialization; avoid simultaneous Python runs on the same config.

To force a fresh Rust fetch, move the standalone `.cache.sqlite` and (if
present) its legacy `.cache.json` aside while the app is idle. **Do not
remove a shared dashboard database to clear its cache**; it can contain
user overrides and other application data.

## 5. What "resume" does and doesn't mean here

A crash or a hard failure partway through a multi-repo scan is handled
by **re-running the exact same command** — there is no separate
checkpoint/resume-state file, and no flag that continues "from repo N".
What actually makes the re-run fast/resumed is the cache described
above:

- Every repo that finished before the failure has its PRs already
  cached, so the re-run's diffstat/line-stats/weighted-loc fetches for
  those PRs are all cache hits — effectively free.
- The repo that failed (and any repos after it, in the serial/default
  `--repo-concurrency` path) still need to run for real. If it was a
  transient failure (the kind the retry/backoff logic in
  `src/bitbucket/retry.rs` already handles — 429, 5xx, and connection
  timeouts, each retried up to 5 times with exponential backoff), the
  re-run typically succeeds past the point where it failed last time.
- One current limitation: a repo that **still** exhausts all retries on
  the re-run aborts the whole run again, with **no report file written
  that run** — only the cache gets updated. There's no "skip this repo
  and still emit a report for everything else" mode today; see
  `ROADMAP.md` §4.3 for the design note on this trade-off.

## 6. Quick reference

```bash
# First run: nothing cached yet, fetches everything
bb_loc_report --config report_settings.yaml

# Re-run after a crash/interruption: repos already flushed are cache
# hits; only the interrupted repo (and anything after it) re-fetches
bb_loc_report --config report_settings.yaml

# Turning on a new flag reuses the diffstat already cached, only
# fetches the new per-PR data this flag needs
bb_loc_report --config report_settings.yaml --line-stats

# Share cache and report rows with a dashboard-enabled build
bb_loc_report --config report_settings.yaml --dashboard-db dashboard.sqlite
bb_loc_report dashboard --config report_settings.yaml --db dashboard.sqlite
```

| Question | Answer |
|---|---|
| Deleted automatically on success? | No — never, by any code path |
| Deleted automatically on failure? | No — it's exactly how a retry/resume works |
| Invalidated by `--exclude`/`--test-pattern` changes? | No — raw data is re-filtered on every load |
| Invalidated by adding `--line-stats`/`--weighted-loc` later? | No — only the new payload is a miss; `files` is still reused |
| Invalidated by an `effort_weights`/config edit (Rust `--weighted-loc`)? | Yes, for that payload only — `config_fingerprint` mismatch forces recompute |
| Shared safely across workspaces/repos in one file? | Yes — key includes workspace, repo, and PR id |
</content>
</invoke>
