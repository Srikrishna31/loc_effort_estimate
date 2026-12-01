# Architecture

`bb_loc_report` turns Bitbucket Cloud pull requests into standalone reports
and, with the Rust `dashboard` feature, a web dashboard. These diagrams show
what runs today. See the [roadmap](../../ROADMAP.md) for proposed work.

## System overview: what does the tool produce?

![Bitbucket Cloud data feeds standalone reports and the web dashboard through bb_loc_report.](diagrams/svg/system-overview.svg)
[Mermaid source](diagrams/system-overview.mmd)

The CLI and dashboard use `report_settings.yaml` to scope work to a
workspace, repositories and users. Rust is the primary implementation. The
[Python CLI](../../README.md#python-version) mirrors the core report flow,
but does not run the dashboard.

## Report generation: how does a CLI run become a report?

![The CLI loads settings, scans merged and closed PRs, optionally scans open PRs, assembles rows and writes the report.](diagrams/svg/sequence-scan-report.svg)
[Mermaid source](diagrams/sequence-scan-report.mmd)

`src/main.rs` loads config, resolves users and uses `src/scan.rs` to list and
match PRs. Merged and closed PRs feed the completed-work sections. A separate
open-PR pass, skipped with `--no-open-prs`, adds work in progress without
changing those sections. Row builders in `src/` assemble PR detail and
summaries; `src/emit/` writes the chosen format to a file or stdout.

For HTML, both viewers are self-contained and read the same base
`#page-data` payload. The default modern viewer uses `ReportApp.elm`;
`--html-ui legacy` selects `Main.elm`. Modern reports with weighted scoring
and file detail can include scored line ranges. `--embed-source` also embeds
changed lines and diff context after checking the diff fingerprint. The
modern What-if panel previews weight changes using the embedded scores;
it does not fetch diffs or change the generated report. See the
[modern HTML implementation record](../../MODERN_HTML_UI_PLAN.md).

### Weighted scoring: when can the CLI revise a PR's score?

![The CLI gets per-PR scores, optionally detects moves across PRs and then copies from untouched code, and uses the resulting scores in the report.](diagrams/svg/weighted-scoring.svg)
[Mermaid source](diagrams/weighted-scoring.mmd)

With `--weighted-loc`, the Rust CLI reuses compatible scores for merged
and closed PRs or computes them from the diff and pre-PR snapshots. The
open-PR report pass does not compute weighted scores.

Both follow-up passes are optional and require `--weighted-loc`. After all
repositories finish, `--cross-pr-move-detect` looks for moves between PRs.
`--copy-detect` looks for copies from untouched code, skipping spans the
move pass already matched. The CLI applies each pass's corrections to the
in-memory scores before building rows, not to the cached per-PR scores.
See the [weighted scoring design](../../WEIGHTED_LOC_PLAN_UPDATED.md).

## Cache reuse: when does a scan need fresh data?

![For a merged or closed PR, reuse a cache hit; otherwise fetch or recompute the missing data and checkpoint it.](diagrams/svg/cache-reuse.svg)
[Mermaid source](diagrams/cache-reuse.mmd)

The cache does not replace listing PRs in Bitbucket. Open PR details are
fetched fresh. For merged and closed PRs, diffstats, line stats and weighted
scores can hit or miss independently. Scan-time filters are reapplied to
cached diffstats, and weighted results must still match the scoring
configuration and algorithm version.

Rust checkpoints changed entries to SQLite's `scan_cache` table after each
repository. The CLI defaults to `<config filename>.cache.sqlite`; a
`dashboard`-enabled CLI can share the cache by pointing `--dashboard-db`
at the same database that the server opens with `--db`. Python keeps a
separate JSON cache. See [cache behavior and legacy import](../../CACHE.md).

## Dashboard: how does it read, edit and refresh PRs?

![The browser UI reads and edits through the dashboard server; a manual refresh job updates PR rows in SQLite.](diagrams/svg/dashboard.svg)
[Mermaid source](diagrams/dashboard.mmd)

The Axum server in `src/dashboard/server.rs` serves the Elm UI and API.
Reads combine scanned PR rows with overrides. Edits such as status and
remarks are saved separately from scanned rows, so a refresh preserves them.

A manual refresh runs the shared Rust scanner in the background and publishes
the updated PR rows and read-only report snapshot in a single SQLite
transaction. The CLI can also publish to the same database with
`--dashboard-db`. Report, Trends, and the LOC trends XLSX export read stored
data without starting a scan. See the
[deployment guide](../../DASHBOARD_DEPLOYMENT.md) for setup and operation.

Opening a scored file can request the PR's diff line metadata on demand.
The dashboard checks the diff fingerprint against the published scan and
stores coordinates and token counts, not source text, in
`report_diff_cache`. The report computes file and line What-if previews
in the browser from those inputs without rescoring or fetching again.

### Dashboard rescoring: what does Apply do to an existing PR?

![Applying weights reuses matching cached inputs or fetches them from Bitbucket, then recalculates and saves the PR score.](diagrams/svg/dashboard-rescore.svg)
[Mermaid source](diagrams/dashboard-rescore.mmd)

Unlike the standalone HTML preview, dashboard **Apply** sends one rescore
request per loaded PR. The server reuses cached diff text and pre-PR
snapshots only when the cache entry's commit hashes match the PR row.
On a miss, it fetches those inputs from Bitbucket and caches them after
successful scoring. Changing weights does not invalidate the raw inputs
in `raw_hunk_cache`, which is separate from `scan_cache`. A rescore updates
the PR's weighted score without a workspace refresh or changes to the
saved status, remarks, or report snapshot.

**Save as defaults** is a separate action: it updates the YAML and records
an audit entry, but does not rescore any PRs.

## Rendering

The `.mmd` files in `diagrams/` are the sources of truth. After changing one,
regenerate its checked-in SVG with
[Mermaid CLI](https://github.com/mermaid-js/mermaid-cli) via `npx`:

```bash
scripts/render-diagrams.sh
scripts/render-diagrams.sh --check
```

The renderer uses SVG text rather than embedded HTML labels so the images
work in Markdown previews without Mermaid support. Do not edit the SVGs by
hand.

## Keeping this in sync

[`diagram-manifest.json`](diagram-manifest.json) lists the source files each
diagram documents. [`scripts/check-architecture-sync.sh`](../../scripts/check-architecture-sync.sh)
compares their contents (normalizing CRLF to LF) with the recorded review
hash. A mismatch means the diagram needs review, not necessarily a change.

```bash
scripts/check-architecture-sync.sh          # check whether a review is due
scripts/check-architecture-sync.sh --update  # record the review after comparing with code
```

When the check reports a stale diagram, compare it with the listed files.
If the architecture changed, edit the `.mmd` and re-render the SVG before
recording the review. If the diagram still matches, update only the hash.
When adding a diagram, add its source files to the manifest and run `--update`.

Run `scripts/install-git-hooks.sh` once per clone to make the sync check a
local pre-commit gate. The hook is opt-in and does not verify the diagrams'
meaning or run the renderer.
