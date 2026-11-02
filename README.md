# bb_loc_report

Calculate lines-of-code (LOC) changed from **merged Bitbucket Cloud pull
requests**, for a given list of users across a given list of repositories.

This is a standard **Rust (Cargo) project** — `Cargo.toml` and `src/` live
at the repo root, so opening this folder in an IDE with rust-analyzer (or
running `cargo build`/`cargo test` from here) works out of the box with no
extra configuration. A secondary Python implementation lives in
[`python/`](./python) for environments without a Rust toolchain; see
[§ Python version](#python-version) below.

| | Location | Status |
|---|---|---|
| **Rust** (primary) | [`src/`](./src), [`Cargo.toml`](./Cargo.toml) | Feature-complete, with a 76-test suite |
| Python (secondary) | [`python/bb_loc_report/`](./python/bb_loc_report/) | Original implementation, feature-complete, kept in sync |

Both read the same `report_settings.yaml` config (at the repo root),
implement the same CLI flags, hit the same Bitbucket Cloud REST API, and
produce byte-for-byte identical table output.

See [`LINE_STATS.md`](./LINE_STATS.md) for how `--line-stats` classifies
diff lines, [`ROADMAP.md`](./ROADMAP.md) for scoped-out ideas for future
enhancements, [`REVIEW_SENTIMENT_ROADMAP.md`](./REVIEW_SENTIMENT_ROADMAP.md)
for the dedicated plan to fetch PR comments and analyze review
effectiveness/sentiment, [`DASHBOARD_DESIGN.md`](./DASHBOARD_DESIGN.md)
for the design of the on-demand, editable PR-tracking web dashboard
(`bb_loc_report dashboard`, behind the `dashboard` Cargo feature), and
[`DASHBOARD_DEPLOYMENT.md`](./DASHBOARD_DEPLOYMENT.md) for how to build,
configure, and run that dashboard in practice. For diagrams of the
**current** architecture (C4 context/container/component, a core-domain
class diagram, and a scan→report sequence diagram, kept in sync with a
pre-commit check), see
[`docs/architecture/ARCHITECTURE.md`](./docs/architecture/ARCHITECTURE.md).

---

## How it works

1. Reads a list of **workspace** + **repos** + **users** from a YAML config.
2. Resolves each user entry to a stable Bitbucket account UUID:
   - If the entry already looks like a UUID (`{xxxxxxxx-...}`), it's used
     directly — no extra API call, no scope required.
   - Otherwise it's treated as a username/nickname and resolved via
     `GET /2.0/users/{username}` (needs the `account` scope). If that 404s,
     it falls back to fetching the full workspace member list once and
     searching it by username/nickname/display name.
3. For each repo, lists **merged** pull requests (`state=MERGED`), optionally
   using a server-side BBQL `author.uuid` filter when the workspace supports
   it (probed once per repo), otherwise filtering client-side.
4. Applies an optional `since`/`until` date window against each PR's
   `updated_on` timestamp, with early-exit once results (sorted by
   `-updated_on`) fall outside the window.
5. Fetches the raw per-file diffstat for every matched PR — concurrently,
   using a worker pool — and optionally reads/writes a JSON cache keyed by
   `{workspace}/{repo}/{pr_id}` so repeat runs skip PRs already fetched.
6. Drops any changed file matching an **exclude pattern** (build-system
   files by default — see below) before computing totals, then splits the
   remaining lines into **new-file** (`status=added`) vs **modified-file**
   (anything else) counts, alongside the overall added/removed/net.
7. Emits one row per PR, a subtotal row per user+repo, and a total row per
   user, to a table, CSV, JSON, or XLSX — plus, with `--file-details`, one
   extra row per changed file nested under its PR — followed by a final
   **grand total** row summing every user's total.
8. Optionally (`--line-stats`), fetches each matched PR's full unified diff
   (a second, separate API call) and classifies every added/removed line as
   **comment**, **source**, or **blank**, using a per-file-extension
   comment-style heuristic — added on top of the PR/subtotal/total rows,
   independent of the new-file/modified-file split.

## Authentication

Both implementations read the Bitbucket API token from the **`BB_API_TOKEN`**
environment variable and send it as an HTTP Bearer token:

```
export BB_API_TOKEN=xxxxxxxxxxxxxxxxxxxx
```

Required scopes:

| Scope | Needed for |
|---|---|
| `pullrequest` (read-only) | Listing/filtering PRs and fetching diffstats — always required |
| `account` | Resolving a **username/nickname** to a UUID, and `--list-members` — not needed if every `users` entry in the config is already a UUID |

Neither tool will proceed without the token set; both exit with a clear
error. No token is ever logged or written to any output file.

## Configuration (`report_settings.yaml`)

```yaml
# Bitbucket workspace to scan
workspace: aevainc

# Explicit list of repo slugs under the workspace
repos:
  - eve

# Bitbucket users to report on. Give the value Bitbucket can resolve:
# an account UUID (preferred, e.g. "{xxxxxxxx-xxxx-...}"), or a username/nickname.
users:
  - "{2f4f6f28-07f9-4862-b589-3b768c329ff3}"
  # - "krishna addepalli"
  # - "bhargavnammi"

# Optional date filter (ISO 8601). Null disables the bound.
since: null   # e.g. "2025-01-01"
until: null   # e.g. "2025-12-31"

# Optional: glob patterns of file paths to drop from every LOC total.
# Matched against both the full path and the basename (so a bare "BUILD"
# matches "services/foo/BUILD"), fnmatch/.gitignore-style ("*" and "?"
# wildcards). Omitting this key keeps the built-in default list below.
# Setting it REPLACES the default entirely (it doesn't merge) — use
# --exclude on the CLI to add a one-off pattern on top without editing
# this file.
# exclude_patterns:
#   - BUILD
#   - BUILD.bazel
#   - "*.bzl"
#   - WORKSPACE
#   - WORKSPACE.bazel

# Optional: glob patterns of file paths to classify as "test" files (as
# opposed to "production") when splitting Lines Added/Removed into the
# Added (Test)/Removed (Test) and Added (Production)/Removed (Production)
# columns. Same matching rules and override shape as exclude_patterns
# above (full path or basename, fnmatch/.gitignore-style wildcards;
# setting this key REPLACES the built-in default list below; --test-pattern
# on the CLI always appends on top). Omitting this key keeps the built-in
# default, which covers common cross-language test-naming/test-directory
# conventions.
# test_file_patterns:
#   - "*_test.*"
#   - "*_tests.*"
#   - "test_*"
#   - "*.test.*"
#   - "*.spec.*"
#   - "*_spec.*"
#   - "*Test.java"
#   - "*Tests.java"
#   - "**/test/**"
#   - "**/tests/**"
#   - "**/__tests__/**"
#   - "**/spec/**"

# Optional: add or override --line-stats comment-style classification for
# specific extensions/filenames, on top of the built-in table (see
# LINE_STATS.md §3 for the full built-in list). A key starting with "."
# overrides/adds an extension (case-insensitive); any other key
# overrides/adds an exact special filename match (case-insensitive), the
# same way "Dockerfile"/"Makefile" are matched by default. Each entry
# fully replaces any built-in style for that key, and must set at least
# one of `line_prefixes` (non-empty) or `block_start` — otherwise it's
# rejected at startup.
# comment_styles:
#   ".myext":
#     line_prefixes: ["//"]   # optional; list of single-line comment markers
#     block_start: "/*"       # optional; block comment opening token
#     block_end: "*/"         # optional; block comment closing token (pairs with block_start)
#   "Jenkinsfile":
#     line_prefixes: ["//"]

# Optional: group changed files into named modules for a flat
# "Module Summary" section/sheet (Delivered/Closed PRs/files/lines
# added/removed/net per module, across every tracked user and repo).
# Each rule's `patterns` list
# uses the same glob matching as exclude_patterns (full path or basename);
# the first matching rule wins. A file matching no rule falls into a
# built-in "(other)" catch-all, which always sorts last in the summary,
# after every configured module. Omitting this key entirely skips building
# any module summary -- fully backward compatible.
# modules:
#   - name: Comms
#     patterns: ["src/comms/**"]
#   - name: Diagnostics
#     patterns: ["src/diag/**", "src/uds/**"]
```

- `workspace` — a single Bitbucket workspace slug.
- `repos` — repo slugs under that workspace to scan (e.g. `eve`).
- `users` — each entry is a UUID (preferred — no `account` scope needed) or a
  username/nickname (needs `account` scope to resolve). Use `--list-members`
  to look up the right UUID instead of guessing a username.
- `since` / `until` — optional ISO 8601 date bounds on PR merge date; `null`
  means unbounded. Both can be overridden per-run with `--since`/`--until`.
- `exclude_patterns` — optional list of glob patterns for file paths to
  exclude from every LOC total (PR, subtotal, total — and from
  `--file-details` rows). Defaults to
  `["BUILD", "BUILD.bazel", "*.bzl", "WORKSPACE", "WORKSPACE.bazel"]` when
  omitted. Setting this key replaces the default list; `--exclude` on the
  CLI always appends to whichever list results, so it's the right way to
  add a pattern for a single run without touching the config.
- `test_file_patterns` — optional list of glob patterns for file paths to
  classify as "test" (vs. "production") when splitting `Lines Added`/
  `Lines Removed` into the `Added (Test)`/`Removed (Test)` and
  `Added (Production)`/`Removed (Production)` columns. Independent of
  `exclude_patterns`: a different pattern list, matched the same way
  (full path or basename). Defaults to a built-in list covering common
  cross-language test-naming conventions (`*_test.*`, `test_*`,
  `*.spec.*`, `*Test.java`, etc.) and test-directory conventions
  (`**/test/**`, `**/tests/**`, `**/__tests__/**`, `**/spec/**`) when
  omitted — see `report_settings.yaml` above for the full default list.
  Setting this key replaces the default list; `--test-pattern` on the CLI
  always appends to whichever list results, same override shape as
  `exclude_patterns`/`--exclude`.
- `dest_branch_patterns` — optional list of glob patterns restricting
  matched PRs to those merged/declined into a matching destination branch
  (e.g. `main`, `release/*`). Unlike `exclude_patterns`/
  `test_file_patterns`, there's no built-in default: omitted (and no
  `--dest-branch` given either) means every destination branch is
  matched, so this is purely additive and fully backward compatible.
  `--dest-branch` on the CLI appends to this list (not an override), since
  there's no default list to replace.
- `comment_styles` — optional map of extension (`.myext`) or special
  filename (`Jenkinsfile`) to a comment style, used only by `--line-stats`.
  Merges on top of the built-in table (see [`LINE_STATS.md`](./LINE_STATS.md#3-the-comment-style-table-whats-configurable-whats-not)
  for the built-in list and full details): unmentioned extensions keep
  their built-in style, a mentioned one is fully replaced. Each entry
  needs at least one of `line_prefixes` or `block_start`.
- `modules` — optional list of `{name, patterns}` rules grouping changed
  files into named modules for a flat "Module Summary" section/sheet
  (table/Markdown/HTML/XLSX) with Delivered/Closed PR/file/lines figures
  per module (no separate "Worked On" total — it would always be exactly
  Delivered + Closed), and matching `module_*` columns (CSV/JSON).
  `patterns` uses the same glob
  matching as `exclude_patterns` (full path or basename); rules are
  checked in order, first match wins, and an unmatched file falls into a
  built-in `"(other)"` catch-all, which always sorts last in the summary
  regardless of config order or when it was first encountered. No
  built-in default: omitting this key entirely means no module rows are
  built and no module section/sheet appears anywhere, so it's fully
  backward compatible. When `modules` is configured, the Module Summary
  is built and rendered **by default**; pass `--no-module-summary` on the
  CLI to skip it for a given run. Every configured module always appears
  in the summary, even one that matched zero files in the scanned data:
  such a module is pre-seeded as a trailing row (after every module with
  real activity, in config order, before the final `GRAND TOTAL`) with
  `N/A` in place of every numeric field and highlighted in red (a
  `[NO ACTIVITY]` tag in the plain-text table output, which has no color
  concept) — this makes a misconfigured or genuinely untouched module
  rule visible instead of silently vanishing from the report. The
  `GRAND TOTAL` row sums only modules with real activity, so a
  no-activity row never skews it.

Don't know a user's UUID? Run `--list-members` (see below) to search the
workspace member list by name and copy the UUID into the config.

## CLI reference

Both implementations accept the same flags:

| Flag | Description |
|---|---|
| `--config PATH` | Path to the YAML config (default: `report_settings.yaml`) |
| `--since DATE` | ISO date, overrides `since` from config |
| `--until DATE` | ISO date, overrides `until` from config |
| `--outfile PATH` | Write output to this file; its extension picks the format (`.csv`, `.json`, `.xlsx`, `.md`/`.markdown`, `.html`/`.htm`, `.txt`). With no `--outfile`, the plain table format is printed to stdout. An unsupported or missing extension is an error. |
| `--cache PATH` | Path to a JSON file used to cache diffstats across runs |
| `--list-members` | List workspace members (`display_name` + `username` + `uuid`) and exit, instead of generating a report |
| `--filter TEXT` | With `--list-members`, only show members whose display name or username contains this substring (case-insensitive) |
| `--exclude PATTERN` | Glob pattern of file paths to drop from LOC totals; repeatable, appended on top of `exclude_patterns` from config |
| `--test-pattern PATTERN` | Glob pattern of file paths to classify as test files; repeatable, appended on top of `test_file_patterns` from config |
| `--dest-branch PATTERN` | Glob pattern restricting matched PRs to those merged/declined into a matching destination branch (e.g. `main`, `release/*`); repeatable, appended on top of `dest_branch_patterns` from config. No default: with neither given, every destination branch is matched |
| `--file-details` | Include one row per changed file (path, status, lines added/removed) under each PR |
| `--line-stats` | Additionally classify added/removed lines as comment/source/blank (heuristic, per-file-extension) by fetching each PR's full diff; slower than the default diffstat-only totals (one extra API call per PR) |
| `--charts` | With an `.xlsx` or `.html` `--outfile`, add charts covering the Delivered summary (see below); off by default |
| `--no-module-summary` | Skip the "Module Summary" section/sheet even when `modules` is configured. The module summary is built and rendered **by default** whenever `modules` is present; this is the opt-out for a single run |
| `--no-open-prs` | Skip fetching/rendering the "Open/WIP PRs" section/sheet. Open PRs are scanned and rendered **by default**; this is the opt-out for a single run (e.g. to save the extra API calls when only merged/closed history is wanted) |
| `--quiet` | Suppress progress/status output on stderr (fatal errors and warnings are still shown); the report itself (stdout, or `--outfile`) is unaffected either way. Mutually exclusive with `--verbose` |
| `--verbose` | Show extra detail on stderr beyond the default progress output (currently: per-PR fetch timing). Mutually exclusive with `--quiet` |

The output format is no longer chosen with a separate flag: it's deciphered
from `--outfile`'s extension, so `--outfile report.csv` writes CSV,
`--outfile report.xlsx` writes an Excel workbook, and so on. Omitting
`--outfile` prints the plain table format to stdout. Passing an extension
this tool doesn't know how to write (e.g. `.yaml`) or a path with no
extension at all is an error — it's reported immediately (before any
Bitbucket API calls) rather than silently falling back to some default
format.

### Examples

```bash
# Default table report to stdout
bb_loc_report --config report_settings.yaml

# CSV report, filtered to a custom date range
bb_loc_report --config report_settings.yaml --since 2025-01-01 --until 2025-12-31 --outfile report.csv

# JSON report
bb_loc_report --config report_settings.yaml --outfile report.json

# Excel report (bold header row, shaded subtotal/total rows)
bb_loc_report --config report_settings.yaml --outfile report.xlsx

# Speed up repeat runs by caching diffstats
bb_loc_report --config report_settings.yaml --cache diffstat_cache.json

# Find a user's UUID to put in the config
bb_loc_report --config report_settings.yaml --list-members --filter bhargav

# Show which files changed in each PR, and exclude an extra generated pattern
bb_loc_report --config report_settings.yaml --file-details --exclude "*.generated.go"

# Break each PR/subtotal/total down into comment/source/blank line counts
bb_loc_report --config report_settings.yaml --line-stats

# Excel report with charts on the Delivered sheet
bb_loc_report --config report_settings.yaml --outfile report.xlsx --charts

# Markdown report (e.g. for a wiki page or PR description)
bb_loc_report --config report_settings.yaml --outfile report.md

# Standalone styled HTML report
bb_loc_report --config report_settings.yaml --outfile report.html
```

### Sample table output

```
Krishna Addepalli
=================
  [eve]
    PR          Merged       Added    Removed       Net  Title
    PR #101      2026-09-10   +60      -4        net      56 total 64   (new +50/-0, mod +10/-4)  Fix sensor fusion race condition
        test +15/-1, production +45/-3
        https://bitbucket.org/aevainc/eve/pull-requests/101
    PR #98       2026-08-02   +30      -5        net      25 total 35   (new +0/-0, mod +30/-5)  Add unit tests
        test +30/-5, production +0/-0
        https://bitbucket.org/aevainc/eve/pull-requests/98
    PR #95       2026-07-20   +5       -2        net       3 total 7    (new +0/-0, mod +5/-2)  [closed] Try alternate retry strategy
        https://bitbucket.org/aevainc/eve/pull-requests/95
    subtotal: 3 PR(s) (merged + closed), +95 -11 net 84 total 106  (new +50/-0, mod +45/-11)
      test +45/-6, production +45/-3
      delivered (merged): 2 PR(s), +90 -9 net 81 total 99
      closed: 1 PR(s), +5 -2 net 3 total 7
  TOTAL across repos: 3 PR(s) (merged + closed), +95 -11 net 84 total 106  (new +50/-0, mod +45/-11)
    test +45/-6, production +45/-3
    delivered (merged): 2 PR(s), +90 -9 net 81 total 99
    closed: 1 PR(s), +5 -2 net 3 total 7

Bhargav Nammi
=============
  TOTAL across repos: 0 PR(s) (merged + closed), +0 -0 net 0 total 0  (new +0/-0, mod +0/-0)
    test +0/-0, production +0/-0
    delivered (merged): 0 PR(s), +0 -0 net 0 total 0
    closed: 0 PR(s), +0 -0 net 0 total 0

GRAND TOTAL: 3 PR(s) (merged + closed), +95 -11 net 84 total 106  (new +50/-0, mod +45/-11)
  test +45/-6, production +45/-3
  delivered (merged): 2 PR(s), +90 -9 net 81 total 99
  closed: 1 PR(s), +5 -2 net 3 total 7

Legend:
Row types: a PR row is one matched pull request; a File row (only with --file-details) is one file changed within the PR above it; subtotal sums a user's PRs within one repo (omitted when the user only has activity in a single repo, since it would then be identical to their TOTAL row); TOTAL sums a user across all repos; GRAND TOTAL sums every user.
S.No: Markdown/HTML/XLSX only: a per-user serial number, restarting at 1 for each new user and incrementing on PR rows only -- File/subtotal/total/grand_total rows leave this blank, since they aren't a PR entry in their own right.
User: the PR/file author, or "GRAND TOTAL" on the final row.
PR #: the Bitbucket pull request ID (PR rows only).
Title / File: the PR title (PR rows) or the changed file's path (File rows). On PR rows (Markdown/HTML/XLSX only), this cell is itself a hyperlink straight through to the PR on Bitbucket -- there is no separate "PR #"/"PR Link" column.
File Status: how the file changed: added, modified, removed, etc. (File rows only). Markdown/HTML/XLSX omit this column entirely when the report has no File rows (--file-details wasn't used), rather than showing it blank on every row.
Merged On: the date the PR merged, YYYY-MM-DD (PR rows only; blank for closed PRs, which never merged).
PR State: "merged" or "closed" (declined) (PR/File rows only).
PRs: pull request count. On the Delivered (Merged) Summary table/sheet only -- the main report table (Markdown/HTML/XLSX) dropped this column since every row there is already one PR/file/summary entry; the table/CSV/JSON views still carry it on subtotal/total/grand_total rows (total effort: merged + closed combined).
Repo: the repository slug, or "TOTAL" on a user's across-repo row. Trails the main report table in Markdown/HTML/XLSX (CSV/JSON/table keep it right after User).
Lines Added / Lines Removed: lines added/removed by this row. On summary rows, total effort (merged + closed) combined.
Lines Net: Lines Added minus Lines Removed.
Total Change: Lines Added plus Lines Removed — diff volume regardless of direction.
Added (New Files) / Removed (New Files): the subset of Lines Added/Removed that came from brand-new files. Merged-only; blank unless computed.
Added (Modified Files) / Removed (Modified Files): the subset from edits to pre-existing files. New + Modified always sum back to Lines Added/Removed. Merged-only; blank unless computed.
Added (Test) / Removed (Test): the subset of Lines Added/Removed in files matching a test-file pattern (see --test-pattern). Merged-only; blank unless computed.
Added (Production) / Removed (Production): the subset from files not matching a test-file pattern. Test + Production always sum back to Lines Added/Removed. Merged-only; blank unless computed.
Comment/Source/Blank Lines Added/Removed: --line-stats line classification (independent counters, not nested under New/Modified). Merged-only; blank unless --line-stats is used.
Delivered (Merged) PRs/Lines Added/Removed/Net/Total Change: the merged-only subset of the headline PRs/Lines columns: code that actually shipped. Only populated on subtotal/total/grand_total rows (CSV/JSON/table only — XLSX has a separate Delivered sheet instead of these columns on the LOC Report sheet).
Avg Delivered Lines/PR: average Delivered Lines Added per PR, per user (Delivered Lines Added ÷ Delivered PRs) — flags reviewer workload, since the same total delivered LOC spread across fewer, larger PRs is harder to review. On the Delivered (Merged) Summary table/sheet only.
Closed PRs/Lines Added/Removed/Net/Total Change: the closed-only subset of the headline PRs/Lines columns: PRs raised but declined. Only populated on subtotal/total/grand_total rows (CSV/JSON/table only — omitted from the XLSX LOC Report sheet). Delivered + Closed always sums back to the headline.
PR Link: Bitbucket's web URL for the PR (PR rows only).

OPEN/WIP PRS
============

Krishna Addepalli
=================
  [eve]
    PR          Updated      Added    Removed       Net  Title
    PR #202      2026-10-01   +30      -2        net      28 total 32   (new +25/-0, mod +5/-2)  WIP: refactor telemetry pipeline
        https://bitbucket.org/aevainc/eve/pull-requests/202
  TOTAL across repos: 1 open PR(s), +30 -2 net 28 total 32  (new +25/-0, mod +5/-2)

GRAND TOTAL: 1 open PR(s), +30 -2 net 28 total 32  (new +25/-0, mod +5/-2)

Legend (Open/WIP PRs):
  Row types: an open_pr row is one still-open (not merged, not closed) pull request; an open_file row (only with --file-details) is one file changed within the PR above it; open_subtotal sums a user's open PRs within one repo (omitted when the user only has open-PR activity in a single repo); open_total sums a user's open PRs across all repos; open_grand_total sums every user's open PRs.
  ...
```

A user resolved from the config but with zero matching merged/closed PRs in
the window still gets a `TOTAL = 0` row, so the report always accounts for
every configured user. The same is true of the Open/WIP PRs table: a user
with zero matching open PRs still gets a `TOTAL = 0 open PR(s)` row there.

### Merged vs. closed vs. delivered: column semantics

Every PR the configured users authored in the date window is included,
whether it ended up **merged** or **closed** (Bitbucket's `DECLINED` state —
a PR raised but never merged). Declined work still cost real effort, so it
counts:

- **Headline columns** (`prs`, `lines_added`, `lines_removed`, `lines_net`,
  `lines_total_change` — i.e. `PRs`/`Lines Added`/`Lines Removed`/`Lines
  Net`/`Total Change` in CSV/XLSX, and the first number after `subtotal:`/
  `TOTAL across repos:`/`GRAND TOTAL:` in the table) are **total effort**:
  merged + closed combined. This is the headline total you should read when
  asking "how much did this person work on."
- **`delivered_*`** (`Delivered (Merged) ...` in CSV/JSON, the `delivered
  (merged): ...` line in the table) is the **merged-only** subset — what
  actually shipped. In XLSX, these columns aren't duplicated onto the main
  `LOC Report` sheet; see the separate **Delivered** sheet below instead.
- **`closed_*`** (`Closed ...` in CSV/JSON, the `closed: ...` line in the
  table) is the **closed-only** subset — PRs raised but declined. Also
  omitted from the XLSX `LOC Report` sheet for the same reason.
- `delivered_*` + `closed_*` always sums back to the headline.
- Individual `pr` rows are tagged `[closed]` in the table view (and carry
  `pr_state: "closed"` in CSV/JSON) when they didn't merge; within a repo,
  merged PRs are listed before closed ones, each group newest-first.
- The new-file/modified-file split (`(new +A/-B, mod +C/-D)`) and the
  `--line-stats` comment/source/blank breakdown describe **delivered code
  only** — they are not computed for closed PRs, since there's no shipped
  code to classify.

Each table (Delivered (Merged) Summary, the optional Module
Summary, the main Report, and Open/WIP PRs) carries its **own** `Column`/`Meaning` legend
documenting only that table's columns, placed immediately after it — not
one combined legend covering every column from every table. In the table
view this is a `Legend:`/`Legend (Delivered/Closed Summary):`/`Legend
(Module Summary):`/`Legend (Open/WIP PRs):` block right after each table's grand total; in
Markdown/HTML it's a `### Legend`/`<h3>Legend</h3>` sub-section nested
under each table's own heading. XLSX has no standalone `Legend` sheet —
each sheet (`Delivered`, `Module Summary`, `LOC Report`, `Open-WIP PRs`)
carries its own legend block a few rows below and well to the right of
its own table (and any charts), so it never collides with the data. The
`Open-WIP PRs` sheet (named that way since Excel disallows `/` in sheet
names) only exists when open PRs were fetched (on by default; skip with
`--no-open-prs`) and at least one open PR matched — it's always the
**last** sheet in the workbook, after `LOC Report`.

XLSX output also includes a **Delivered** sheet — it's the **first sheet**
in the workbook, with the optional **Module Summary** sheet (when present)
right after it, ahead of `LOC Report` — with one row per
user: `Delivered PRs`, then `Production Lines Added`/`Test Lines Added`
(Production first), then the merged-only (`delivered_*`)
added/removed/net/total-change figures, `Avg Delivered Lines/PR`, and
`Closed PRs`, plus a single grand-total row underneath, so "what each
person actually shipped" is readable at a glance without wading through
the merged+closed headline, per-repo subtotals, or file-detail rows on the
main `LOC Report` sheet. `New Lines Added`/`Modified Lines Added`/`Total
Change (Merged + Closed)` are not shown as visible columns (the "New vs
Modified Lines Added by User" and "Share of Total Effort (Merged +
Closed) by User" charts below made that data easy to misread as part of
the merged-only headline numbers); their values are still present as
three **hidden** trailing columns so the charts keep working.

Passing `--charts` additionally adds seven charts to the Delivered sheet
(all excluding the GRAND TOTAL row so a per-user bar/slice isn't dwarfed
by the sum of everyone) — useful when the summary gets shared onward
(e.g. screenshotted into a slide) and the row-level detail isn't what's
needed:

- **Delivered Lines Added vs Removed by User** — clustered column, one
  pair of bars per user.
- **Merged vs Closed PRs by User** — clustered column, PR counts split by
  outcome.
- **Share of Total Delivered Effort by User** — pie chart of each user's
  share of `Delivered Total Change`, with percentage labels.
- **New vs Modified Lines Added by User** — stacked column, how much of
  each person's added lines came from brand-new files vs edits.
- **Average Delivered Lines per PR by User** — column chart of
  `Avg Delivered Lines/PR`, a reviewer-workload signal (same total LOC
  spread across fewer, larger PRs is harder to review).
- **Test vs Production Lines Added by User** — stacked column, how much
  of each person's delivered added lines landed in test files vs
  production files (see `--test-pattern`).
- **Share of Total Effort (Merged + Closed) by User** — pie chart of each
  user's share of the headline `lines_total_change` (merged **and**
  closed PRs combined, not just what shipped), with percentage labels —
  deliberately the one chart on this sheet that is *not* scoped to
  `delivered_*`, so it reads "everything this person worked on" rather
  than "everything this person shipped".

Charts are off by default since they increase file size and generation
time; without `--charts`, the Delivered sheet is data-only.

An `.html` `--outfile` renders the same seven charts as inline SVG (no JS, no
external resources, so the HTML report stays a single self-contained
file) when `--charts` is passed — same titles, same data (GRAND TOTAL
excluded), visually matching the XLSX versions (same accent colors).
A `.md`/`.markdown` `--outfile` has no chart support, since plain Markdown
tables have no native way to embed a chart.

### Markdown and HTML output

A `.md`/`.markdown` `--outfile` and an `.html`/`.htm` `--outfile` both
mirror the XLSX workbook's structure as sections in a single document,
rather than one flat table or one table per user. **Delivered Summary
leads**, with the optional **Module Summary** right after it, ahead of
**Report** — matching the XLSX workbook's sheet order:

1. **Delivered (Merged) Summary** — one row per user's merged-only totals
   plus a GRAND TOTAL row, matching the XLSX **Delivered** sheet's visible
   columns: `User`, `Delivered PRs`, `Production Lines Added`, `Test Lines
   Added`, then the Delivered Lines Added/Removed/Net/Total Change
   figures, `Avg Delivered Lines/PR`, `Closed PRs` — no `New Lines Added`/
   `Modified Lines Added`/`Total Change (Merged + Closed)` columns
   (Markdown/HTML have no hidden-column
   concept, so those three are simply left off the display here; the XLSX
   sheet alone keeps them as hidden chart-source columns). HTML
   additionally gets the same seven charts as XLSX, right after this table,
   when `--charts` is passed (see above); Markdown never does.
2. **Module Summary** (only when `modules` is configured and at least one
   module row results) — one row per configured module plus a GRAND TOTAL
   row, matching the XLSX **Module Summary** sheet's columns; see below.
3. **Report** — the main PR/file/subtotal/total/grand-total table (same 25
   columns as the XLSX `LOC Report` sheet, including the `Comment/Source/
   Blank Lines` columns when `--line-stats` is used; no `Delivered
   (Merged)`/`Closed`/`PRs` columns — `PRs` is the Delivered (Merged)
   Summary's instead; see above). `S.No` leads the table (a per-user
   serial number, PR rows only) and `Repo` trails it. Immediately followed
   by its own `### Legend`/`<h3>Legend</h3>` sub-section.
4. **Open/WIP PRs** (on by default; skip with `--no-open-prs`) — a
   separate table, structurally identical to Report (same per-user/repo
   grouping, full diffstat depth, subtotal/total/grand-total rows), but
   scoped to PRs still in Bitbucket's `OPEN` state instead of
   merged/closed ones. Always the **last** section, after Report's own
   legend. There is no merged-vs-closed split here (an open PR is neither
   yet), so its own legend drops the `Delivered (Merged)`/`Closed`/`PRs`
   columns that Report's legend documents on subtotal/total/grand_total
   rows, and its header reads `Legend (Open/WIP PRs):` (table view) /
   its own `### Legend`/`<h3>Legend</h3>` sub-section (Markdown/HTML) to
   disambiguate it from Report's.

Each table's `Column`/`Meaning` legend (see above) is nested right under
that table's own section heading rather than collected into one combined
section at the end — Delivered Summary's legend before the optional
Module Summary, Module Summary's (when present) before Report, Report's
before Open/WIP PRs, Open/WIP PRs' trailing everything.

Markdown output is plain GitHub/Bitbucket-flavored tables (`| cell | cell
|`), with literal `|` characters in cell values backslash-escaped so they
don't split a cell, and the `Title / File` cell itself rendered as a
`[title](url)` link on PR rows (no separate `PR Link` column). HTML
output is a standalone, self-contained document (inline `<style>`, no
external stylesheet or JS) styled to match the XLSX color scheme: the
header row shaded light grey, subtotal/total/grand-total rows shaded and
bolded with the same blue tones as XLSX (progressively darker for
subtotal → total → grand total), file-detail rows shaded light grey, and
the `Title / File` cell on PR rows rendered as a blue underlined `<a>`
tag — the same `#DCE6F1`/`#B8CCE4`/`#8EA9DB`/`#F2F2F2`/`#0563C1` colors
used by the XLSX writer.

Both formats write to stdout by default (same as `table`/`csv`/`json`);
`--outfile` is optional for them, unlike a `.xlsx` extension (there's no
sensible way to write a binary XLSX workbook to stdout) — see "Notes &
limitations" below.

The report always ends with one **grand total** row — the sum of every
user's `TOTAL` row (PRs, lines added/removed/net/total-change, new/modified
split, and the `--line-stats` columns when enabled). It's a `row_type:
"grand_total"` row in CSV/JSON, the last line in the table view (`GRAND
TOTAL: ...`), and the last, most-saturated-blue row in XLSX.

Every `pr` row carries a `pr_url` — Bitbucket Cloud's web URL for the PR
(`https://bitbucket.org/{workspace}/{repo}/pull-requests/{pr_id}`), built
directly from the workspace/repo/PR-id rather than fetched from the API
(Bitbucket Cloud's URL scheme is stable, so no extra API call is needed).
It's shown as an indented line under the PR in the table view, as a `pr_url`
column in CSV/JSON, and (Markdown/HTML/XLSX) as a hyperlink on the
`Title / File` cell itself — there is no separate `PR Link` column in
any of those three formats.

`(new +A/-B, mod +C/-D)` splits each PR/subtotal/total's added/removed lines
by whether they came from a brand-new file (`new`) or an edit to an existing
file (`mod`); `--file-details` additionally inserts an indented line per
changed file under each PR row, e.g.:

```
    PR #101      2026-09-10   +60      -4        net      56  (new +50/-0, mod +10/-4)  Fix sensor fusion race condition
        added      +50    -0       src/new_file.py
        modified   +10    -4       src/existing.py
```

Files matching an exclude pattern never appear in `--file-details` output
and never contribute to any total, subtotal, or PR-level count.

`test +A/-B, production +C/-D` independently splits the same PR/subtotal/
total's added/removed lines by whether the file's path matches a
test-file pattern (`test_file_patterns` in config, or `--test-pattern` on
the CLI — see the config walkthrough above for the built-in default
list). This is a second, orthogonal classifier over the same kept file
list — it is not nested under the new-file/modified-file split above, so
`test + production` and `new + mod` are two independent ways of summing
back to the same `Lines Added`/`Lines Removed` total, not a 2×2 cross-
tabulation. It appears as its own indented line under each PR, subtotal,
total, and grand-total row in the table view, and as four extra columns
in CSV/JSON (`lines_added_test`, `lines_removed_test`,
`lines_added_production`, `lines_removed_production`) and XLSX (`Added
(Test)`, `Removed (Test)`, `Added (Production)`, `Removed (Production)`,
inserted right after the `Added (Modified Files)`/`Removed (Modified
Files)` columns). Like the new/modified split, it's merged-only (not
computed for closed PRs) and never appears on file-detail rows.

See [`LINE_STATS.md`](./LINE_STATS.md) for a full write-up of the
classification algorithm (the comment-style table, in-block-comment state
tracking, what's configurable vs. hard-coded, and known heuristic
limitations). Short version:

`--line-stats` fetches each matched PR's full unified diff (a second,
separate, optional API call — the diffstat fetch used for the default
totals is unaffected) and classifies every **added** and **removed** line
as `comment`, `source`, or `blank`, using a per-file-extension heuristic
(line-comment prefixes plus open/close block-comment token tracking,
independently on the old side and new side of the diff). These six counters
are independent totals — they are not nested under the new-file/
modified-file split, and there is no attempt to pair an adjacent
removed+added line as a single "changed" line. They appear as an extra
indented line under each PR, subtotal, and total row in the table view:

```
    PR #101      2026-09-10   +60      -4        net      56  (new +50/-0, mod +10/-4)  Fix sensor fusion race condition
        lines: comment +8/-1, source +45/-3, blank +7/-0
        https://bitbucket.org/aevainc/eve/pull-requests/101
```

and as six extra columns in CSV/JSON (`comment_lines_added`,
`comment_lines_removed`, `source_lines_added`, `source_lines_removed`,
`blank_lines_added`, `blank_lines_removed`) and XLSX (`Comment Lines
Added`, `Comment Lines Removed`, `Source Lines Added`, `Source Lines
Removed`, `Blank Lines Added`, `Blank Lines Removed`, inserted before the
`PR Link` column). Without `--line-stats`, these fields are `null`/empty
everywhere, and file-detail rows never carry them (line classification is
only computed at the PR/subtotal/total level, not per file).

---

## Rust version (primary)

**Requirements:** a Rust toolchain (`cargo`/`rustc`), edition 2024.

```bash
cd bb_loc_report
cargo build --release

export BB_API_TOKEN=xxxxxxxxxxxxxxxxxxxx
./target/release/bb_loc_report --config report_settings.yaml
```

Or run directly without a separate build step:

```bash
cargo run --release -- --config report_settings.yaml --outfile report.csv
```

Opening the repo root in an IDE (VS Code + rust-analyzer, RustRover, etc.)
picks up `Cargo.toml` automatically — no workspace file or extra config
needed.

### Project layout (`src/`)

| File | Responsibility |
|---|---|
| `main.rs` | Orchestration: user resolution, per-repo PR scan, concurrent diffstat fetch, filtering/summarizing, row assembly |
| `cli.rs` | Command-line argument parsing (`clap`) |
| `config.rs` | YAML config loading (`serde_yaml`) |
| `bitbucket.rs` | `BitbucketClient` — auth, retry/backoff on 429/5xx, pagination, user resolution, member index, raw per-file diffstat fetch, BBQL author-filter probe |
| `filters.rs` | `exclude_patterns`/`test_file_patterns` resolution (config + `--exclude`/`--test-pattern`) and glob-based path/basename matching (`globset`) |
| `summarize.rs` | Applies the exclude matcher to a PR's raw diffstat files and computes added/removed totals split by new-file vs modified-file, and independently by test-file vs production-file |
| `comments.rs` | `--line-stats` support: per-extension comment-style table, unified-diff line classification (comment/source/blank), and exclude-aware summarization |
| `rows.rs` | Shared `Row`/`RowType` model (PR / file / subtotal / total / grand_total / module / open_pr / open_file / open_subtotal / open_total / open_grand_total) |
| `open_rows.rs` | Builds the separate "Open/WIP PRs" table's rows from `scan_all_open_repos`'s results, mirroring `build_rows.rs`'s structure |
| `emit.rs` | Output renderers: table, CSV, JSON, Markdown, HTML, XLSX (`rust_xlsxwriter`) |
| `dateutil.rs` | Timestamp parsing and `since`/`until` window checks |
| `cache.rs` | JSON diffstat cache load/save, versioned (`v2`) raw-per-file format with legacy-entry fallback |
| `progress.rs` | TTY-aware stderr progress line, duration formatting |
| `list_members.rs` | `--list-members` mode |

### Key dependencies (`Cargo.toml`)

`reqwest` (blocking HTTP), `serde`/`serde_json`/`serde_yaml`, `chrono`,
`clap`, `anyhow`, `urlencoding`, `csv`, `rust_xlsxwriter`, `threadpool`,
`indexmap`, `globset` (exclude-pattern matching). Dev-only: `mockito` (HTTP
mocking for tests).

### Testing

```bash
cargo test                   # unit + mocked-HTTP integration tests
cargo clippy --all-targets   # lints
```

The test suite (177 tests) covers every module:

- **`bitbucket.rs`** — against a local `mockito` mock server: Bearer
  auth/Accept headers, identifier URL-encoding, 404 → client-error
  classification, pagination across `next` links, early termination mid-page
  (asserts a further page is never requested), 429 and 5xx retry/backoff,
  member-index construction (keyed by username/nickname/display name) and
  its 4xx → empty-map fallback, the BBQL author-query support probe
  (true/false), and raw diffstat-entry normalization (path/status/lines,
  including `null` fields on binary files).
- **`filters.rs`** — default-vs-config-vs-CLI exclude-pattern resolution,
  bare-pattern matching against nested paths and basenames, full-path glob
  patterns; the same default-vs-config-vs-CLI resolution and matching
  coverage independently for `test_file_patterns`/`--test-pattern`.
- **`summarize.rs`** — new-file vs modified-file LOC split, test-file vs
  production-file LOC split, exclusion applied before totals, empty input.
- **`config.rs`** — full and minimal valid YAML, missing file, malformed
  YAML, `exclude_patterns` present/absent, `test_file_patterns`
  present/absent.
- **`cache.rs`** — no path, nonexistent path, no-op save, save/load
  round-trip of raw per-file entries, legacy v1 `[added, removed]` entries
  treated as a cache miss rather than an error, and `line_stats`
  storage/retrieval round-tripping independently of diffstat entries.
- **`comments.rs`** — per-extension classification (C-style line/block
  comments, Python `#` comments, blanks), unrecognized extensions always
  counted as source, exclude-pattern filtering before summarization.
- **`progress.rs`** — `format_duration` across the seconds/minutes/hours
  boundaries.
- **`cli.rs`** — default values, all long flags, `--list-members`/`--filter`,
  repeated `--exclude` + `--file-details`, repeated `--test-pattern`,
  `resolve_output_format`'s extension → format mapping (every known
  extension, case-insensitively, plus the no-`--outfile`/unknown-extension/
  no-extension error paths).
- **`emit.rs`** — table rendering (new/modified annotations, indented file
  rows, the trailing grand-total line), CSV header + row count (including
  `file` and `grand_total` rows), JSON round-trip, Markdown/HTML structure
  (all three mirrored sections, pipe/HTML escaping), HTML charts
  present/absent per `--charts` and excluding GRAND TOTAL from chart data,
  the pie chart's degenerate single-slice (100% share) fallback to a plain
  circle, and a real XLSX file write validated by its ZIP magic bytes,
  sheet contents, and chart XML.

No live Bitbucket network calls are made by the test suite; only `bitbucket.rs`'s
tests talk to HTTP, and they talk to a local mock server.

### Lints, formatting & security

| File | Purpose |
|---|---|
| `rustfmt.toml` | Formatting rules (100-col width, Unix line endings, import/module reordering) |
| `clippy.toml` | Project-wide clippy thresholds (raised `too-many-arguments`/`type-complexity`/`cognitive-complexity` ceilings to fit this codebase's legitimately wide signatures, e.g. `scan_repo`) |
| `Cargo.toml` `[lints]` | `unsafe_code = "forbid"`; `clippy::all` on `warn`; `unwrap_used`/`expect_used`/`panic`/`todo`/`unimplemented`/`dbg_macro` on `warn` outside test modules (each `mod tests` opts back in via `#![allow(...)]`, since `.unwrap()` on known-good fixtures is normal/expected there) |
| `rust-toolchain.toml` | Pins `stable` + `rustfmt`/`clippy` components, so a fresh `rustup`-managed checkout gets the right toolchain automatically |
| `.cargo/audit.toml` | `cargo audit` config (`cargo install cargo-audit` once, then `cargo audit`) — currently ignores one documented advisory (`RUSTSEC-2024-0449`, `unsafe-libyaml` unmaintained, transitive via `serde_yaml`, no fix available yet) and denies unsound/yanked dependencies |

```bash
cargo fmt --check         # formatting
cargo clippy --all-targets  # lints (clean; 0 warnings as of this writing)
cargo audit               # dependency vulnerability/maintenance scan
```

An IDE with rust-analyzer picks up `rustfmt.toml`/`clippy.toml`/the `[lints]`
table automatically — format-on-save and inline clippy diagnostics match
what `cargo fmt`/`cargo clippy` report on the command line.

---

## Python version (secondary)

A Python port lives in the [`python/bb_loc_report/`](./python/bb_loc_report/)
package, kept functionally identical to the Rust version (same config, same
CLI flags, same output) and split along the same module boundaries. Use it
where a Rust toolchain isn't available.

**Requirements:** Python ≥ 3.10.

```bash
cd bb_loc_report/python
pip install -r <(python3 -c "import tomllib,sys; d=tomllib.load(open('pyproject.toml','rb')); print('\n'.join(d['project']['dependencies']))")
# or simply:
pip install requests PyYAML
pip install openpyxl   # only needed for an .xlsx --outfile

export BB_API_TOKEN=xxxxxxxxxxxxxxxxxxxx
python3 -m bb_loc_report --config ../report_settings.yaml
```

Or install it (editable install picks up the `bb-loc-report` console script):

```bash
pip install -e .
bb-loc-report --config ../report_settings.yaml
```

### Project layout (`bb_loc_report/`)

| File | Responsibility |
|---|---|
| `__init__.py` | Orchestration (`main()`): user resolution, per-repo PR scan, cache load/save, row assembly, emit |
| `__main__.py` | Enables `python3 -m bb_loc_report` |
| `cli.py` | Command-line argument parsing (`argparse`) |
| `config.py` | YAML config loading (`PyYAML`) |
| `bitbucket.py` | `BitbucketClient` — auth, retry/backoff on 429/5xx, pagination, user resolution, member index, BBQL author-filter probe |
| `fetch.py` | Raw per-file diffstat fetch, PR-diff fetch for `--line-stats`, diffstat summarization (new-file vs modified-file split, and test-file vs production-file split) |
| `filters.py` | `exclude_patterns`/`test_file_patterns` resolution (config + `--exclude`/`--test-pattern`) and glob-based path/basename matching |
| `comments.py` | `--line-stats` support: per-extension comment-style table, unified-diff line classification (comment/source/blank), and exclude-aware summarization |
| `row_builders.py` | Row-dict builders (PR / file / subtotal / total / grand_total / module / open_pr / open_file / open_subtotal / open_total / open_grand_total) and the running-totals bucket helpers |
| `stats.py` | Per-user/repo running-totals bucket factories |
| `resolve_users.py` | Username/nickname → UUID resolution, with a case-insensitive member-index fallback |
| `scan.py` | Per-repo PR listing + matching, concurrent diffstat/diff fetch orchestration (`ThreadPoolExecutor`) |
| `build_rows.py` | Turns the per-user/repo totals into the final flat row list, including zero-PR users and the grand total |
| `open_rows.py` | Builds the separate "Open/WIP PRs" table's rows from `scan_repo_open`'s results, mirroring `build_rows.py`'s structure |
| `cache.py` | JSON diffstat cache load/save, raw-per-file format, `line_stats` round-tripping |
| `dateutil_.py` | Timestamp parsing and `since`/`until` window checks |
| `progress.py` | TTY-aware stderr progress line, duration formatting |
| `list_members.py` | `--list-members` mode |
| `emit/` | Output renderers: `table.py`, `markdown.py`, `html.py` (+ `charts_svg.py`), `xlsx.py` (`openpyxl`), sharing layout/legend data from `shared.py`/`legend.py`; CSV/JSON stay inline in `emit/__init__.py` |

Dependencies (`python/pyproject.toml`):
- `requests` — HTTP client
- `PyYAML` — config parsing
- `openpyxl` (optional) — only required for an `.xlsx` `--outfile`

---

## Notes & limitations

- The main Report table only ever scans **merged** and **closed**
  pull requests (`state=MERGED`/`DECLINED`); open/WIP PRs
  (`state=OPEN`) are scanned separately into their own table (on by
  default — see `--no-open-prs`).
- `since`/`until` filter by PR **merge date** (`updated_on`), not creation
  date.
- Binary files report `null` for `lines_added`/`lines_removed` in Bitbucket's
  diffstat API; both implementations treat that as `0`.
- Rate limiting (HTTP 429) and transient server errors (5xx) are retried
  with exponential backoff (and `Retry-After` is honored when Bitbucket sends
  it) — up to 5 attempts before giving up.
- An `.xlsx` `--outfile` obviously can't be skipped in favor of stdout in
  either implementation (there's no sensible way to write a binary XLSX
  workbook to stdout) — but since the format comes from `--outfile`'s
  extension, this isn't a special case to remember: omit `--outfile` and
  you get the table format, give it a `.xlsx` path and you get Excel.
- The diffstat cache stores the **raw, unfiltered per-file diffstat
  entries** per PR (`{"workspace/repo/pr_id": {"v": 2, "files": [...]}}`),
  not a pre-summed total — so changing `exclude_patterns`/`--exclude`
  between runs never requires deleting the cache; filtering and the
  new/modified split are recomputed from the cached raw entries on every
  run. This is a breaking format change from the older
  `{"workspace/repo/pr_id": [added, removed]}` shape: an old-format cache
  file is still readable, but entries written in that shape are treated as
  a cache miss and transparently re-fetched (and rewritten in the new
  format) rather than erroring. The cache format is identical between the
  Python and Rust versions, so a cache produced by one can be reused by the
  other.
- Exclusion patterns are plain glob/fnmatch syntax (`*`, `?`, `[...]`), not
  regex, and are matched against both the file's full path and its
  basename — so `BUILD` excludes `BUILD` anywhere in the tree without
  needing `**/BUILD`.
- "New" vs "modified" is based on the file's diffstat `status` as reported
  by Bitbucket (`added` → new; anything else, including `removed`/
  `renamed`, is counted as modified) — it is not a line-level diff
  classification.
