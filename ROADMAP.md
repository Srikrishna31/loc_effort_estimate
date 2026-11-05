# Roadmap: candidate enhancements

This is a scoping document, not a commitment — each idea below is a
candidate future feature with enough detail to estimate effort and start
an implementation plan from, but **nothing here has been built yet**. For
what the tool does today, see [`README.md`](./README.md); for how
`--line-stats` classification works today, see
[`LINE_STATS.md`](./LINE_STATS.md); for the larger, dedicated plan to
fetch PR comments and analyze review effectiveness/sentiment, see
[`REVIEW_SENTIMENT_ROADMAP.md`](./REVIEW_SENTIMENT_ROADMAP.md); for the
dedicated plan for an on-demand, editable web dashboard (live PR status/
remarks tracking, a new DB-backed runtime), see
[`DASHBOARD_DESIGN.md`](./DASHBOARD_DESIGN.md); for diagrams of the
architecture **as it exists today** (what each design sketch below is
extending), see
[`docs/architecture/ARCHITECTURE.md`](./docs/architecture/ARCHITECTURE.md)
— instead of this file.

Each entry has:
- **What** — the feature in one paragraph.
- **Why** — the motivating use case.
- **Design sketch** — how it'd plug into the existing architecture
  (`results`/`pr_details`/`Row` in Rust, the equivalent dicts in Python).
- **Effort** — rough size: 🟢 small (a few hours, single-file), 🟡 medium
  (new module/data flow, touches several files), 🔴 large (new API
  surface, cross-cutting, or needs new external data).
- **Open questions** — things to decide before/while implementing.

Items are grouped by theme, not by priority — read §9 for a suggested
order if picking a starting point.

---

## 1. Reporting depth

### 1.1 Per-repo grand totals
**What:** Alongside the existing single grand-total row (sum across all
users, all repos), add one grand-total-per-repo row — i.e. "across every
user, how much changed in `eve` vs `other-repo`".

**Why:** Today `results[uuid][repo]` is summed into `results[uuid]` (a
per-user total) and then into one global grand total. There's no row that
sums "down" across users for a single repo — useful once a config scans
more than one repo and you want to compare repo activity independent of
who touched it.

**Design sketch:** After building the existing `rows` list, do a second
pass keyed by `repo` instead of `user`: accumulate every `subtotal` row's
stats into a `HashMap<String, Stats>` keyed by repo, emit one
`RowType::RepoGrandTotal` row per repo plus the existing single
`GrandTotal` row. In the table view, these would sit in a new trailing
section ("Totals by repo") after the per-user sections and before the
final grand total.

**Effort:** 🟢 small — same shape as the existing grand-total code
(`build_rows` in Rust, the grand-total block in Python's `run()`
equivalent), just keyed differently.

**Open questions:** Does it replace or supplement the existing subtotal
rows in CSV/JSON (a new `row_type` is additive and backward compatible —
recommended), and should it be gated behind a flag (e.g.
`--repo-totals`) or always included like the grand total is today?

---

### 1.2 Time-bucketed trends (weekly/monthly velocity) — 🟡 Dashboard implemented, CLI `--bucket` flag not started
**What:** Break each user's LOC totals into buckets by PR merge date
(ISO week or calendar month), so the report shows "lines changed per
week" rather than one flat since/until window.

**Why:** A single aggregate hides whether someone's output is steady or
bursty, and makes it easy to spot a sprint/release crunch or a long dry
spell.

**Design sketch (CLI, not yet built):** This is a different output shape,
not just an extra row — it's naturally a matrix (user × time-bucket).
Simplest version: add a `--bucket {week,month}` flag; when set, replace
(or supplement) the per-user `TOTAL` row with N per-bucket rows, each
scoped to PRs whose `merged_on` falls in that bucket. Bucketing itself is
a pure function over already-fetched PR data (no new API calls) —
`merged_on` is already on every `PrDetail`/`pr` dict. The bucket key can
be computed with `chrono`'s ISO week support (Rust) /
`datetime.isocalendar()` (Python).

**Effort (CLI):** 🟡 medium — no new API calls, but changes row-building
logic non-trivially and needs new output formatting in all four emitters
(table/CSV/JSON/xlsx), plus decisions about how `--file-details` and
`--line-stats` rows nest under bucketed rows.

**Implemented (dashboard side, 2026-10-30 session):** The user × bucket
matrix, built entirely in `src/dashboard/` rather than via a CLI flag —
mirrors §1.2.1's "dashboard never reuses CLI rendering code" precedent
(`store.rs`'s module doc comment), so this is a separate implementation
from the CLI design sketch above, not a port of it:
- `src/dashboard/store.rs`: `Bucket` enum (`Week`/`Month`), `LocTrendRow`,
  `loc_trends(pool, workspace, bucket)` — sums `lines_added`/
  `lines_removed` per user per bucket from `pr_state = 'merged'` rows,
  bucketed by `updated_on` (this schema's merge-time proxy, same as
  `monthly_trends`). `Month` buckets via "YYYY-MM" string slicing (same
  convention as `monthly_trends`); `Week` buckets via a real ISO 8601
  week key ("YYYY-Www") computed with `chrono` (ISO week-based year, not
  naive string slicing, so year-boundary weeks like 2026-W53/2027-W01
  resolve correctly).
- `src/dashboard/server.rs`: `GET /api/trends/loc?bucket=week|month`
  (JSON, defaults to `month` on an absent/unrecognized param) and a pivot
  table panel (buckets as columns, one row per user) on `GET /trends`,
  with a `?bucket=` toggle link, alongside §1.2.1's monthly PR chart.
- `src/dashboard/xlsx_export.rs`: `GET /api/trends/loc.xlsx?bucket=...`
  — the same data as a downloadable pivot-shaped workbook (buckets as two
  numeric columns each, Added/Removed, rather than extra rows), linked
  from the `/trends` page.
- Tests: `dashboard::store::tests::loc_trends_*` (zero-fill matrix,
  workspace scoping, ISO week bucketing, merged-only filter),
  `dashboard::server::tests::api_trends_loc_*`/`trends_html_renders_the_loc_*`,
  `dashboard::xlsx_export::tests::*`.

**Not done:** The CLI `--bucket` flag itself (table/CSV/JSON/xlsx
emitters) is not implemented — only the dashboard has time-bucketed LOC
data today. `--file-details`/`--line-stats` nesting under bucketed rows
is therefore still an open design question for whenever the CLI side is
picked up.

**Open questions (resolved for the dashboard):** zero-activity buckets
*do* appear (zero-filled across the full observed bucket range × every
user who ever had a merged PR in the workspace — matches the `TOTAL`-row
and `monthly_trends` zero-fill convention). XLSX uses buckets as columns
(pivot-table style), per explicit user confirmation — implemented as
described above. Both answers are specific to the dashboard's `loc_trends`
API, not yet decided for a hypothetical CLI `--bucket` flag's own
table/CSV/JSON/xlsx output.

---

### 1.2.1 Monthly merged/opened PR counts (global trend, not per-user) — ✅ implemented (CLI + dashboard)
**What:** A narrower, global-not-per-user variant of §1.2, specifically
for *counts* rather than LOC: how many PRs were opened and how many were
merged in each calendar month, across all tracked users — "PRs
opened/month" and "PRs merged/month" as two time series, not a user ×
bucket matrix. Feeds both the CLI report (new section, all four
emitters) and a new dashboard chart panel (`DASHBOARD_DESIGN.md` §10
phase 9), from the same underlying bucketing logic.

**Implemented as (final shape, deviates from the design sketch below in
one respect — see "Design sketch" for what changed):**
- `src/monthly_stats.rs::build_monthly_trend_rows` — exactly the design
  sketch's bucketing: `created_on` (opened, including still-open PRs) and
  `merged_on`/`updated_on` (merged), zero-filled across the `--since`/
  `--until` window or the observed data range. No `closed_count` (the
  design sketch's three-series idea was narrowed to the two the "What"
  above actually asks for).
- Rendering ended up **chart-only**, not the sketch's "new MONTHLY TRENDS
  section in table/markdown": CSV and table/markdown drop
  `RowType::MonthlyTrend` rows entirely (`emit::csv::render_csv`,
  `table_never_renders_monthly_trends_section`/
  `markdown_never_renders_monthly_trends_section`); JSON keeps them
  (`"row_type": "monthly_trend"`); HTML/XLSX get the grouped-bar-chart
  the sketch called for, but folded into the existing Delivered sheet's
  chart stack/gallery rather than a dedicated sheet or section
  (`xlsx_charts::write_monthly_trends_chart`,
  `html_folds_monthly_trends_chart_into_the_one_charts_gallery`).
- Dashboard side (2026-10-30 session, does **not** reuse any of the
  above — see `store.rs`'s module doc comment on why): `src/dashboard/
  store.rs::monthly_trends` (own query, own zero-fill), `GET /api/trends/
  monthly` (JSON) + `GET /trends` (hand-rolled HTML/CSS bar chart, no
  `charts_svg`/client-side JS), linked from the board page.

**Why:** Confirmed with the user (2026-10-30 session): CLI + dashboard,
true "opened" semantics (the PR's actual creation month, not its last-
activity month).

**The one real gap:** this tool has never read a PR's `created_on` field
(Bitbucket Cloud returns it on every PR-list response, alongside
`updated_on`, which is the only timestamp read today and is used — per
existing `scan.rs` comments — as a merge-time *proxy*, not a true merge
date). `created_on` must be added end to end before any bucketing can
happen:
- `src/pr_state.rs`: `MatchedPr` gains `created_on: String`.
- `src/scan.rs`: both `match_prs_in_repo` and `match_open_prs_in_repo`
  parse `pr.get("created_on")` (same response payload already fetched —
  no new API call).
- `src/stats.rs`: `PrDetail` gains `created_on: String`, carried through
  `apply_diffstat`.
- `src/rows.rs`/`row_builders.rs`: `Row` gains `created_on: Option<String>`
  (`Some` on `Pr`/`OpenPr` rows, `None` elsewhere) — same "extra optional
  field" shape as the `Module` row fields, so every existing `Row {}`
  literal across the emitters/test fixtures needs the new field added.

**Design sketch (bucketing/rendering):** New `src/monthly_stats.rs`,
mirroring `module_stats.rs`'s shape (pure post-processing over
already-built `pr_details`, no new scan pass): bucket key is
`created_on[..7]` ("YYYY-MM", plain string slicing, no new date-math
dependency). From the merged/closed `pr_details`, count by bucket →
`opened_count` (keyed by `created_on`) and `merged_count`/`closed_count`
(keyed by `merged_on`, i.e. today's `updated_on` proxy). From the open
`pr_details`, count by `created_on` bucket too, so a PR opened in month N
and still open today still counts toward month N's `opened_count`. Emit
as a new `RowType::MonthlyTrend` row (month + three counts), the same
"extra fields on the shared `Row`" convention `Module` rows use, so CSV/
JSON pick it up for free. Table/markdown get a new "MONTHLY TRENDS"
section; HTML/XLSX get a new **grouped bar chart** (months on the X axis
in chronological order, opened/merged/closed as separate series) — this
needs a new chart primitive, since the existing Pareto chart
(`svg_pareto_chart`, sorted-by-value + cumulative line) doesn't fit a
chronological multi-series shape.

**Effort:** 🟡 medium — small, additive schema change (`created_on`) but
touches every renderer (same "every `Row {}` literal" sweep as other
`Row`-field additions in this codebase) plus one new chart primitive.

**Open questions (resolved):** zero-activity months within the since/
until window do still appear as explicit zero rows (matches the zero-PR
`TOTAL` row convention elsewhere) — implemented as recommended, in both
the CLI's `build_monthly_trend_rows` and the dashboard's `monthly_trends`.

---

### 1.3 Review/PR turnaround metrics
**What:** For each PR, in addition to LOC, report the gap between
`created_on` and `updated_on`/merge time (Bitbucket's PR list/detail
response already includes `created_on`; currently only `updated_on` is
read and used as the merge timestamp proxy).

**Why:** Time-to-merge is a common process health metric (ASPICE
traceability reviews often ask "how long did review take"), and it's
nearly free to add since the data is already in the API response that's
fetched today for every matched PR — it just isn't read.

**Design sketch:** Add a `created_on` field to the data already captured
per PR (today only `id`/`title`/`merged_on`/`author` are kept from the
PR-list response), compute `merged_on - created_on` as a duration, and add
it as a column (`review_duration_hours` or similar) on `pr` rows only
(not meaningful at subtotal/total level in isolation — would need an
average, not a sum).

**Effort:** 🟢 small — the field is already present in the API response
Bitbucket returns; this is "stop discarding a field" + one subtraction +
one new column, no new API calls.

**Open questions:** At subtotal/total level, show average/median turnaround
or omit it entirely (sums of durations aren't meaningful)? Average and
median both need the full list of per-PR durations kept in memory per
subtotal/total, not just a running sum — slightly more bookkeeping than
the existing additive `Stats` bucket pattern.

---

### 1.4 Churn rate (lines added then later removed)
**What:** Track, across a user's PRs over time, how much of what they add
in one PR gets deleted again in a later PR — a proxy for "rework" as
opposed to net-new contribution.

**Why:** Raw added/removed LOC treats a line added and then deleted in a
later PR as two separate, unrelated events; churn specifically flags that
pattern, which is useful context when LOC is being used (even informally)
as a productivity signal.

**Design sketch:** Requires correlating file content across PRs, not just
per-PR diffstat — e.g. track each file's line hashes/content as of each
merge and diff consecutive snapshots, or (cheaper but much less accurate)
approximate churn as "lines removed in file X within N days of being
added in file X by the same author". A precise version needs either
walking actual git history (not just Bitbucket's per-PR diff API) or
fetching full file content at each PR's merge commit — meaningfully more
API surface and likely a new dependency (a git-log-reading approach, or
Bitbucket's `/src` endpoint at each commit).

**Effort:** 🔴 large — new data model, new API calls per file per PR
(potentially O(files × PRs)), and a materially fuzzier definition of
"churn" than everything else the tool computes today.

**Open questions:** Is an approximate signal (e.g. "lines removed from a
file the same author touched in the last 30 days") good enough, or does
it need to be exact? Exact requires either shelling out to `git` against a
local clone (a new operational requirement — the tool is currently API-only,
no clone needed) or many more API calls.

---

### 1.5 Average PR size per user — ✅ implemented
**What:** Add an average-lines-per-PR column, derived from existing
fields, as a reviewer-workload signal.

**Why:** Flags reviewers' workload — a user with the same total LOC as
another but spread across 3x as many PRs has very different review
overhead, and very large PRs (low PR count, high LOC) are harder to review
well regardless of language/domain.

Implemented as `Avg Delivered Lines/PR` on the Delivered (Merged) Summary
table/sheet only (`delivered_lines_added / delivered_prs`, guarding
divide-by-zero, per user and for the GRAND TOTAL row) — merged-only,
consistent with this sheet's other merged-only columns, and avoiding
double-booking the same signal onto both the headline (merged+closed)
report and this summary. Deliberately **not** added to the main report
table/CSV/JSON (a headline `Avg Lines/PR` was initially implemented there
too, then removed as redundant). Also charted — a new "Average Delivered
Lines per PR by User" column chart, included alongside the existing
charts under the single `--charts` flag (XLSX Delivered sheet and HTML
inline-SVG charts), rather than a new flag:
- Rust: derived in `delivered_summary_rows()` (`src/emit/shared.rs`) and
  `write_delivered_sheet()` (`src/emit/xlsx/mod.rs`); rendered in
  `markdown.rs`, `html.rs`, `xlsx/mod.rs`; charted in
  `src/emit/xlsx_charts.rs` and `src/emit/html.rs`.
- Python: derived in `delivered_summary_rows()` (`emit/shared.py`) and
  `_write_delivered_sheet()` (`emit/xlsx.py`); rendered in `markdown.py`,
  `html.py`, `xlsx.py`; charted in `_write_delivered_charts()` (`xlsx.py`)
  and `_render_delivered_charts_html()` (`html.py`).

Median was left out of scope (not requested; would need the per-PR list
retained past subtotal/total aggregation).

---

### 1.6 Module-wise summary of changes — ✅ implemented
**What:** An optional flat per-module LOC summary (not a module×user
matrix): one row per configured module, with Delivered (merged-only) and
Closed (declined-only) PR/file/lines added/removed/net totals across every
tracked user and repo — the same delivered/closed convention already used
by subtotal/total/grand_total rows. No separate "Worked On" column group
(it would always be exactly Delivered + Closed, so it was dropped as
redundant/confusing per user feedback); the built-in `"(other)"`
catch-all module always sorts last, after every configured module,
regardless of config order or when it was first encountered.

**Why:** A reviewer or lead often wants "how much changed in Comms vs.
Diagnostics this period" as a single glance, without reading every user's
file-level breakdown and mentally re-bucketing it by path.

Implemented as config-driven glob mapping, reusing the existing
exclude-matcher glob machinery (same convention as `exclude_patterns`/
`comment_styles`): an optional `modules:` config key is a list of
`{name, patterns}` rules, checked first-match-wins against each changed
file's path. A file matching no rule falls into a built-in `"(other)"`
catch-all bucket, which always renders last regardless of config order or
when it was first encountered while scanning — it's a leftover bucket,
not a configured module, so it reads better trailing the real ones.
Entirely opt-in: omitting `modules:` means no module rows are built and
no "Module Summary" section/sheet is emitted anywhere — fully backward
compatible. When `modules:` is present, the summary is built and rendered
**on by default**; a `--no-module-summary` CLI flag opts back out for a
single run without touching the config. A new additive `"module"`
row-type (like `subtotal`/`total`) flows through every renderer: table
gets a trailing "MODULE SUMMARY" block after the GRAND TOTAL/legend, with
a `delivered (merged): ...`/`closed: ...` line per module (mirroring the
subtotal/total delivered/closed sub-lines, no combined "worked on" line);
Markdown/HTML get a "## Module Summary"/`<h2>Module Summary</h2>` section
right after Delivered (Merged) Summary, ahead of Report (and its own
`### Legend` sub-section) with `Delivered`/
`Closed` columns only (no "Worked On" group — it would always be exactly
their sum); CSV/JSON carry
`module`/`module_prs`/`module_file_count` (combined delivered+closed
totals) plus 12 new `module_delivered_*`/`module_closed_*` columns/keys on
module rows (blank elsewhere) — a flat data dump, unlike the human-facing
renderers, so it keeps the combined figures for anyone who wants to derive
them downstream; XLSX gets a dedicated "Module Summary" sheet (right after
"Delivered", ahead of "LOC Report") with Delivered/Closed columns only.
Module rows are excluded from the main per-user report table/sheet in
every renderer, since they carry no user/repo/PR identity.
- Rust: `ModuleRule` (`src/config.rs`); `OTHER_MODULE`, `ModuleMatcher`,
  `build_module_matchers`, `classify_module` (`src/filters.rs`);
  `RowType::Module` + 15 `Row` fields, i.e. the original 3 totals plus 12
  new `module_delivered_*`/`module_closed_*` fields (`src/rows.rs`);
  `module_row` (`src/row_builders.rs`); delivered/closed aggregation and
  `"(other)"`-last reordering in `src/module_stats.rs`; wired in
  `src/main.rs`; rendered in every `src/emit/*` module.
- Python: `OTHER_MODULE`, `build_module_matchers`, `classify_module`
  (`python/bb_loc_report/filters.py`); `module_row`
  (`python/bb_loc_report/row_builders.py`); aggregation in
  `python/bb_loc_report/module_stats.py`; wired in
  `python/bb_loc_report/__init__.py`; rendered in every
  `python/bb_loc_report/emit/*.py` module (CSV inline in `emit/__init__.py`,
  since Python has no separate `emit/csv.py`).

**Follow-up — zero-activity modules are pre-seeded, not dropped:** a
configured module that matched zero files anywhere in the scanned data
used to simply not appear in the Module Summary (easy to mistake for "no
changes happened there" when it was really a stale/misconfigured glob
pattern). `build_module_rows` now appends a placeholder row for every
configured module name not already present among the real rows, in
config order, trailing every real module row (including `"(other)"`) but
still before the final `GRAND TOTAL`. Every numeric field on that row is
`None`/`null` (not `0`), rendered as the literal text `N/A` by every
renderer except CSV/JSON (which keep the natural blank/null, consistent
with how every other `Option`/`None` field already renders there) and
highlighted: a red CSS class in HTML, a red inline `<span>` around the
module name in Markdown (GFM allows raw HTML in a table cell; there's no
plain-Markdown color syntax), a red font/fill in XLSX, and a trailing
`[NO ACTIVITY]` tag in the plain-text table output (which has no color
concept). The `GRAND TOTAL` row sums only modules with real activity, so
a no-activity row's `None` fields can't corrupt it.
- Rust: `Row::module_no_activity` (`src/rows.rs`); `module_row_no_activity`
  (`src/row_builders.rs`); pre-seeding loop in `build_module_rows`
  (`src/module_stats.rs`); `ModuleSummaryEntry` (replacing a plain tuple)
  and `module_cell_i64`/`module_cell_u64`/`module_row_style_class`
  (`src/emit/shared.rs`); red styling/N/A rendering in every
  `src/emit/*.rs` renderer.
- Python: `module_no_activity` field on every row dict
  (`python/bb_loc_report/row_builders.py`); same pre-seeding loop in
  `python/bb_loc_report/module_stats.py`; `module_summary_rows` now
  returns dicts (not tuples) plus `module_cell`/`module_row_style_class`
  (`python/bb_loc_report/emit/shared.py`); red styling/N/A rendering in
  every `python/bb_loc_report/emit/*.py` renderer; `emit/__init__.py`'s CSV
  `DictWriter` uses `extrasaction="ignore"` since row dicts now carry this
  internal-only field that isn't one of CSV's fixed output columns.

### 1.7 Per-table legends (not one combined legend) — ✅ implemented
**What:** Split the single combined `Legend` (documenting every column
across every table) into three separate legends — one each for the
Delivered (Merged) Summary, the main Report, and the optional Module
Summary — each listing only that table's own columns, placed immediately
after that table rather than batched at the end of the document/workbook.

**Why:** A combined legend mixed Report-only columns (`Row types`, `PR
Link`, `S.No`, ...) with Delivered-only columns (`Avg Delivered Lines/PR`,
...) and Module-only columns (`N/A row (no activity)`, ...) in one long
list disconnected from the table it described, making it hard to tell
which rows applied to which table, especially in XLSX where it lived on
its own far-away sheet.

Implemented as three column-set functions (`report_legend_columns()`,
`delivered_legend_columns()`, `module_legend_columns()`) replacing the one
combined `legend_columns()`, each paired with a line/section builder.
Headers disambiguate table identity: the Report legend keeps the
original bare `Legend:` header (backward-compatible with existing table
output), Delivered gets `Legend (Delivered/Closed Summary):`, Module gets
`Legend (Module Summary):`. Document/section order in Markdown/HTML/XLSX
is Delivered + its legend → (if present) Module Summary + its legend →
Report + its legend — Module Summary, when present, sits right after
Delivered and ahead of Report rather than trailing at the end (see §1.8).
The plain-text table renderer is structurally different (no leading
Delivered Summary section — see §1.6) and keeps Report's legend + a blank
line + Delivered's legend right after the single combined GRAND TOTAL
block, with Module's legend (if present) trailing after the separate
module GRAND TOTAL block at the very end; that ordering is unaffected by
§1.8.
- **table**: Report's legend + a blank line + Delivered's legend both
  push right after the GRAND TOTAL block; Module's legend pushes after
  the module GRAND TOTAL block.
- **Markdown**: a `### Legend` sub-heading (nested under each table's own
  `##` section) + two-column table, once per table.
- **HTML**: an `<h3>Legend</h3>` sub-heading (nested under each table's
  own `<h2>`) + two-column `<table>`, once per table; `h1, h2` CSS
  selector extended to `h1, h2, h3`.
- **XLSX**: no more standalone `Legend` sheet. Each of the three sheets
  (`Delivered`, `Module Summary`, `LOC Report`) carries its own legend
  block (bold "Legend" title + `Column`/`Meaning` table) written a few
  rows below and well to the right of that sheet's own data columns
  *and* any native charts, via a shared write-block helper, so it can
  never visually collide with or have its width clobbered by the table.
- CSV/JSON have no legend in either language and remain untouched —
  confirmed out of scope.
- Rust: `src/emit/legend.rs` (rewritten), `src/emit/table.rs`,
  `src/emit/markdown.rs` (`md_legend_section`), `src/emit/html.rs`
  (`html_legend_section`), `src/emit/xlsx/mod.rs`
  (`write_xlsx_legend_block`, replacing `write_legend_sheet`).
- Python: `python/bb_loc_report/emit/legend.py` (rewritten),
  `emit/table.py`, `emit/markdown.py` (`_md_legend_section`),
  `emit/html.py` (`_html_legend_section`), `emit/xlsx.py`
  (`_write_xlsx_legend_block`, replacing the standalone `"Legend"` sheet).

### 1.8 Module Summary moved right after Delivered Summary — ✅ implemented
**What:** Reordered the optional Module Summary section/sheet so it sits
right after the Delivered (Merged) Summary, ahead of the main Report,
instead of trailing at the very end of the document/workbook.

**Why:** Delivered and Module Summary are both compact, summary-level
views ("what shipped, by person" / "what shipped, by module"); grouping
them together ahead of the much longer row-level Report table lets a
reader take in both summaries before scrolling/paging into the detail.

This only touches Markdown, HTML, and XLSX — each previously rendered
Delivered + its legend → Report + its legend → (if present) Module
Summary + its legend, and now renders Delivered + its legend → (if
present) Module Summary + its legend → Report + its legend. Each table's
own legend moved as a unit with its table (never detached). The plain-text
table renderer is unaffected: it has no leading Delivered Summary section
to begin with (delivered/closed figures live inline on the combined
GRAND TOTAL line), so its existing "MODULE SUMMARY" block, positioned
after the GRAND TOTAL/legend, already satisfied "right after the
delivered figures" and needed no change. CSV/JSON are flat per-row dumps
with no section concept, so neither needed any change either.
- Rust: `src/emit/markdown.rs` (moved the `module_rows` block above the
  `## Report` block), `src/emit/html.rs` (same, moved above the `<h2>Report</h2>`
  block, after the optional Delivered charts), `src/emit/xlsx/mod.rs`
  (moved the `write_module_summary_sheet` call to right after
  `write_delivered_sheet`, before the `"LOC Report"` sheet is created).
  Updated ordering assertions in `src/emit/markdown.rs`,
  `src/emit/html.rs`, and `src/emit/xlsx/tests.rs` (including a new
  `xlsx_module_summary_sheet_comes_right_after_delivered` test).
- Python: `python/bb_loc_report/emit/markdown.py`,
  `python/bb_loc_report/emit/html.py`, `python/bb_loc_report/emit/xlsx.py`
  — identical reorder. Updated ordering assertions in
  `python/tests/test_emit_markdown.py`, `test_emit_html.py`, and
  `test_emit_xlsx.py`.

### 1.9 Open/WIP PRs table — ✅ implemented
**What:** A second table, structurally identical in depth to the main
Report table (full diffstat, per-user/repo grouping, subtotal/total/
grand-total rows), scoped to pull requests still in Bitbucket's `OPEN`
state instead of merged/closed ones — "what's currently in flight", not
just "what's already shipped".

**Why:** The existing report only ever looked at merged/closed PRs
(`state=MERGED`/`DECLINED`); there was no visibility into
work-in-progress, which is often exactly what a reviewer or lead wants
alongside the completed-work numbers (e.g. "who's actively working on
what right now").

Implemented as a parallel scan pass and a fifth table, always rendered
last (after the main Report and its legend): on by default, opt-out via
`--no-open-prs` for a single run (no config key — this is a per-run
toggle, not a project-level setting, since a open-PR scan is cheap and
generally always wanted). Five new additive row types mirror the
existing `pr`/`file`/`subtotal`/`total`/`grand_total` ones:
`open_pr`/`open_file`/`open_subtotal`/`open_total`/`open_grand_total`.
Since an open PR is neither merged nor closed, there's no
delivered/closed split to carry on its rows or its own legend (the
`Delivered (Merged) ...`/`Closed ...`/`PRs` summary columns Report's
legend documents don't apply) — otherwise the column layout, full
diffstat depth, and new/modified + test/production splits are identical
to Report's. `--file-details`/`--line-stats` apply to open PRs exactly as
they do to Report's. A zero-open-PR user still gets a `TOTAL = 0 open
PR(s)` row, same zero-activity convention as Report. XLSX sheet name is
`"Open-WIP PRs"` (Excel disallows `/` in a sheet name), always the last
sheet in the workbook, only created when at least one open PR was
scanned.
- Rust: `RowType::OpenPr/OpenFile/OpenSubtotal/OpenTotal/OpenGrandTotal`
  (`src/rows.rs`); `scan_all_open_repos` (`src/scan.rs`); `open_rows.rs`
  (`build_open_rows`, mirroring `build_rows`); `--no-open-prs`
  (`src/cli.rs`); wired behind `!args.no_open_prs` (`src/main.rs`);
  rendered in every `src/emit/*` module plus `src/emit/legend.rs`
  (`open_prs_legend_columns`/`open_prs_legend`).
- Python: `new_open_results()`/`new_open_pr_rows()` (`stats.py`);
  `open_pr_row()`/`open_file_row()`/`open_summary_row()`
  (`row_builders.py`); `open_rows.py` (`build_open_rows`); `scan_repo_open`
  (`scan.py`); `--no-open-prs` (`cli.py`); wired behind `if not
  args.no_open_prs:` (`__init__.py`); rendered in every
  `python/bb_loc_report/emit/*.py` module plus `emit/legend.py`
  (`open_prs_legend_columns`/`open_prs_legend`). CSV/JSON needed no
  changes in either language — both are fully generic over the row
  dict/struct's `row_type` field.

**Design decisions made during implementation** (confirmed with the
user, not left as open questions): full diffstat depth matching Report
rather than a lighter PR-list-only view; subtotal/total rows included,
mirroring Report's; opt-out (on by default) rather than opt-in, since the
extra API cost is one more `state=OPEN` PR-list call per repo plus
diffstats for whatever's actually open (usually a small set).

---

## 2. Line classification (`--line-stats`) extensions

### 2.1 Config-driven comment-style table — ✅ implemented
**What:** Let `report_settings.yaml` add or override extension → comment
style mappings, instead of requiring a source edit.

Implemented as an optional `comment_styles:` config section, merged on
top of the built-in table at startup (config entries fully replace a
built-in style for the same extension/filename; new extensions/filenames
are added). See [`LINE_STATS.md` §3](./LINE_STATS.md#3-the-comment-style-table-whats-configurable-whats-not)
for the config shape and both implementations:
- Rust: `comments::CommentStyleTable`/`CommentStyleOverride`
  (`src/comments/styles.rs`), `Config.comment_styles` (`src/config.rs`).
- Python: `build_comment_style_tables()` / `validate_comment_style_override()`
  (`python/bb_loc_report/comments.py`).

An override with neither `line_prefixes` (non-empty) nor `block_start`
is rejected at config-load time as invalid, in both implementations.

---

### 2.2 Test-file detection (separate test vs. production LOC) — ✅ implemented
**What:** Classify files matching a configurable test-path pattern (e.g.
`*_test.*`, `test_*.py`, `**/tests/**`) as "test" files, and report
test-LOC vs. production-LOC as separate totals, orthogonal to the existing
new/modified split and the `--line-stats` comment/source/blank split.

**Why:** "Production code changed" and "test code changed" are tracked
differently in most process frameworks (including ASPICE unit-test
traceability); lumping them together under one added/removed total hides
whether a PR's size came from new tests or new features.

Implemented exactly per the design sketch: no new diff fetch, since it
only needs the file **path** already present in the default diffstat
response. A `test_file_patterns` config list (same override shape as
`exclude_patterns`: config replaces the built-in default when given,
`--test-pattern` on the CLI always appends) resolves to a pattern list fed
into a second, independent `ExcludeMatcher` instance (the glob-matching
machinery is reused verbatim — same struct, same `matches()` body, just a
differently-named public method and a different pattern list). `added`/
`removed` are split into `added_test`/`added_production` (and
`removed_test`/`removed_production`) at the same point
`summarize_diffstat` already splits new-vs-modified, over the same
post-exclude `kept` file list — the two splits are computed independently
side by side, not nested or cross-tabulated. Merged-only (not computed for
closed PRs), same as the new/modified split; `None`/blank on file-detail
rows.

**Open questions resolved:** A file matching both an exclude pattern and a
test pattern is excluded entirely (dropped from `kept` before either split
runs) — consistent with existing exclude-pattern behavior, not special-cased.
The built-in default pattern list is `*_test.*`, `*_tests.*`, `test_*`,
`*.test.*`, `*.spec.*`, `*_spec.*`, `*Test.java`, `*Tests.java`,
`**/test/**`, `**/tests/**`, `**/__tests__/**`, `**/spec/**` — a
deliberately broad, cross-language default covering common per-file
naming conventions plus common test-directory conventions. The new
columns (`Added (Test)`/`Removed (Test)`/`Added (Production)`/`Removed
(Production)`) were placed on the **main report table only** (table/CSV/
JSON/Markdown/HTML/XLSX `LOC Report` sheet), right after `Added (Modified
Files)`/`Removed (Modified Files)` and before the `--line-stats` columns
— not duplicated onto the Delivered (Merged) Summary table/sheet, which
stays as-is.

Later extended with a **Delivered-summary feeder pair and chart**: two
new merged-only columns, `Test Lines Added`/`Production Lines Added`
(summed from the per-PR `added_test`/`added_production` split over
merged PRs only, mirroring how the existing `New Lines Added`/`Modified
Lines Added` feeder columns are themselves merged-only aggregates), were
added to the Delivered (Merged) Summary table/sheet purely to drive a new
6th chart, **"Test vs Production Lines Added by User"** (stacked column,
same visual style as the existing "New vs Modified Lines Added by User"
chart), on both the XLSX Delivered sheet and the HTML charts section.
Markdown gets the 2 new summary columns (same as every other
Delivered-summary column) but no chart, consistent with Markdown's
existing no-chart-support design.

- Rust: `DEFAULT_TEST_FILE_PATTERNS`/`resolve_test_file_patterns`/
  `ExcludeMatcher::is_test_file` (`src/filters.rs`);
  `Config.test_file_patterns` (`src/config.rs`); `--test-pattern`
  (`src/cli.rs`); `DiffstatSummary`'s 4 new fields and the second matcher
  argument to `summarize_diffstat` (`src/summarize.rs`); `PrDetail`/`Stats`
  fold-in (`src/stats.rs`); `Row`'s 4 new fields (`src/rows.rs`,
  `src/row_builders.rs`); matcher threaded through `fetch_diffstats`/
  `scan_repo`/`main` (`src/fetch.rs`, `src/scan.rs`, `src/main.rs`);
  rendered in `src/emit/shared.rs` (headers/cells), `src/emit/csv.rs`,
  `src/emit/table.rs` (`push_test_split()`), `src/emit/legend.rs`,
  `src/emit/xlsx/mod.rs` (LOC Report sheet only). Delivered-summary
  feeder columns and 6th chart: `delivered_summary_headers()`/
  `delivered_summary_rows()` (`src/emit/shared.rs`), Delivered sheet cells
  and widths (`src/emit/xlsx/mod.rs`), new `Chart` in
  `write_delivered_charts()` (`src/emit/xlsx_charts.rs`), matching inline
  SVG chart (`src/emit/html.rs`), column rendering in
  `src/emit/markdown.rs`.
- Python: `DEFAULT_TEST_FILE_PATTERNS`/`resolve_test_file_patterns`/
  `is_test_file()` (`filters.py`); `test_file_patterns` read directly off
  the generic YAML config dict; `--test-pattern`
  (`cli.py`); `summarize_diffstat`'s 4 new dict keys and second
  `test_patterns` argument (`fetch.py`); bucket fold-in
  (`row_builders.py`'s `new_bucket()`/`accumulate()`); row-dict builders'
  4 new keys (`row_builders.py`); matcher patterns threaded through
  `scan.py`/`__init__.py`; rendered in `emit/shared.py`, `emit/__init__.py`
  (CSV), `emit/table.py` (`_push_test_split()`), `emit/legend.py`,
  `emit/xlsx.py` (LOC Report sheet only; Delivered sheet untouched).
  Delivered-summary feeder columns and 6th chart: `delivered_summary_headers()`/
  `delivered_summary_rows()` (`emit/shared.py`), Delivered sheet cells and
  widths plus new `BarChart` in `_write_delivered_charts()`
  (`emit/xlsx.py`), matching inline SVG chart (`emit/html.py`), column
  rendering in `emit/markdown.py`.

---

### 2.3 Generated-file heuristic beyond exact excludes
**What:** Detect generated files by sniffing for a header marker (e.g. a
"DO NOT EDIT", "Code generated by", `@generated` token on one of the
first few lines) rather than relying solely on exact filename/glob
excludes.

**Why:** Generated code (protobuf stubs, codegen output, lockfiles) is
often not match-able by a stable glob pattern (e.g. arbitrary output
filenames from a codegen tool), but almost universally carries a
machine-readable marker comment at the top of the file.

**Design sketch:** Requires looking at **file content**, which
diffstat-only runs never fetch — this would need to either (a) only run
when `--line-stats` is already fetching full diffs (cheapest: inspect the
first few `+` lines already being parsed) or (b) fetch file content
separately, a new API call class entirely. Option (a) is far cheaper and
reuses data already in memory for `--line-stats` runs; it wouldn't work
for runs without `--line-stats`.

**Effort:** 🟡 medium if folded into the `--line-stats` diff parse (just
another per-file boolean flag set while scanning the first N added
lines); 🔴 large if it needs to work independently of `--line-stats`
(new API surface).

**Open questions:** What marker set to check for, and is a false negative
(a generated file not recognized as such) an acceptable failure mode
(yes, same philosophy as the comment-style table defaulting to "source"
for unknown extensions)?

---

## 3. Filtering / scoping

### 3.1 Per-repo exclude patterns
**What:** Allow `exclude_patterns` to be specified per-repo in config,
not just once globally.

**Why:** Different repos in the same workspace may have different build
systems/generated-file conventions (e.g. one repo uses Bazel `BUILD`
files, another uses CMake and has a different generated-file naming
scheme) — today one exclude list applies to every repo in the scan.

**Design sketch:** Change `repos:` from a flat list of strings to support
either a string (use global `exclude_patterns`) or a mapping
`{name: ..., exclude_patterns: [...]}` for a per-repo override, falling
back to the global list when absent. `resolve_exclude_patterns`
(Python)/`filters::resolve` (Rust) would need to accept a per-repo
override list and only fall back to global+CLI when none is given. The
`ExcludeMatcher` would then need to be constructed once per repo inside
the scan loop rather than once globally.

**Effort:** 🟢 small — config shape change is the main complexity;
matcher construction already happens in a way that could be moved inside
the per-repo loop without much disruption.

**Open questions:** Should `--exclude` (CLI) still apply on top of
*every* repo's resolved list, or only the global one? (Recommend: on top
of every repo's list, for consistency with "CLI always wins".)

---

### 3.2 Include-only patterns (allowlist)
**What:** A `--include PATTERN` (and/or `include_patterns` config key) that
restricts LOC totals to files matching the pattern, inverse of
`--exclude`.

**Why:** Scoping a report to just one module/path (e.g. "only count
changes under `src/comms/`") is currently impossible without either a
very broad exclude list or external post-processing of CSV output.

**Design sketch:** Extend `ExcludeMatcher` (or add a sibling
`IncludeMatcher`) with an optional allowlist glob set; a file is kept only
if (not excluded) AND (no include patterns given, or matches at least one
include pattern). Same match semantics (full path + basename) as the
existing exclude matcher, so it's a natural sibling rather than a new
mechanism.

**Effort:** 🟢 small — same `globset`/`fnmatch` machinery as excludes,
just inverted logic, no new data flow.

**Open questions:** Precedence when a pattern matches both an include and
an exclude list (recommend: exclude wins, since excludes are meant to be
"always drop these regardless of scope").

---

### 3.3 Destination-branch filter — ✅ implemented
**What:** Restrict matched PRs to those merged into a specific destination
branch (e.g. only `main`/`master`, or `release/*`), instead of all merged
PRs regardless of target branch.

**Why:** A workspace that uses long-lived release branches may merge the
same work into multiple branches (forward-ports, backports); counting
every merge inflates LOC for work that's really one logical change
merged multiple times. Scoping to "merged into main only" (or "into this
specific release branch only") gives a cleaner signal.

Implemented exactly per the design sketch: no new API call, since
Bitbucket's PR-list response already includes `destination.branch.name`.
A `dest_branch_patterns` config list (additive, not override-and-replace,
since there's no built-in default list) plus a repeatable `--dest-branch`
CLI flag resolve to a pattern list fed into the same `ExcludeMatcher`
glob machinery used for `exclude_patterns`/`test_file_patterns` (a
`matches_branch` alias, matching the `is_test_file` pattern). The filter
is applied client-side alongside the existing `state=MERGED`/`DECLINED`
check when deciding whether a PR is "matched". Unset (both config and
CLI) means no filter — fully backward compatible.
- Rust: `filters::resolve_dest_branch_patterns`/`ExcludeMatcher::matches_branch`
  (`src/filters.rs`), `Config.dest_branch_patterns` (`src/config.rs`),
  applied in `match_prs_in_repo` (`src/scan.rs`).
- Python: `filters.resolve_dest_branch_patterns`/`filters.matches_branch`
  (`python/bb_loc_report/filters.py`), applied in `_match_prs_in_repo`
  (`python/bb_loc_report/scan.py`).

---

## 4. Operational / usability

### 4.1 `--quiet` / `--verbose` flags — ✅ implemented
**What:** Control how much progress gets written to stderr — currently
a fixed amount (per-repo "Scanning..." lines, a live-updating fetch
progress counter, and a final "Total time" line) with no way to suppress
or expand it.

**Why:** In CI logs, the live-updating progress line (`\r`-based,
designed for a TTY) is noisy when captured to a non-interactive log file;
conversely, debugging a slow run benefits from more detail (e.g. per-PR
fetch timing) than is shown today.

Implemented exactly per the design sketch, plus a `status()` helper
alongside `progress()`/`progress_done()` for one-off informational lines
(as opposed to the repeated progress counter) that also respects
`--quiet`: fatal errors and author-resolution warnings are printed
directly instead, so `--quiet` never hides those. `--verbose` adds
per-PR fetch timing (diffstat and, with `--line-stats`, diff fetch) via
a new `verbose()` helper. `--quiet`/`--verbose` are mutually exclusive
CLI flags in both implementations.
- Rust: process-wide verbosity flag (`progress::set_verbosity`/`status`/
  `verbose`, `src/progress.rs`), set once in `main.rs` from the parsed
  `Args`; `--quiet`/`--verbose` as `conflicts_with` clap flags
  (`src/cli.rs`).
- Python: module-level verbosity flag (`progress.set_verbosity`/`status`/
  `verbose`, `python/bb_loc_report/progress.py`), set once in `main()`;
  `--quiet`/`--verbose` as an argparse mutually exclusive group
  (`python/bb_loc_report/cli.py`).

---

### 4.2 Parallel repo scanning — 🟡 Rust implemented, Python not started
**What:** Scan multiple repos concurrently (previously, `scan_repo` was
called in a sequential loop over `config.repos`; concurrency only existed
*within* a single repo's diffstat/diff fetches).

**Why:** A config with several repos pays each repo's full scan time
serially; the per-repo ThreadPool already caps concurrent HTTP work, so
running repos in parallel (with a shared, slightly larger worker-pool
budget, or one pool per repo as now) would meaningfully cut wall-clock
time for multi-repo configs.

**Implementation (Rust):** New `--repo-concurrency N` flag (`src/cli.rs`),
default `1` — fully sequential, byte-for-byte identical to the old
behavior (including "stop at the first repo that errors"). Above 1,
`scan::run_repo_scans` (shared by `scan_all_repos`/`scan_all_open_repos`)
batches `repos` into chunks of `repo_concurrency` and runs each chunk's
repos on their own `std::thread::scope` thread:
- Diffstat/diff fetches across *every* repo, concurrent or not, share one
  `threadpool::ThreadPool` sized by `fetch::MAX_WORKERS` (built once in
  `main.rs`/`dashboard::refresh.rs` and passed down) — this is the
  "global shared pool" answer to this section's old open question: raising
  `--repo-concurrency` widens how many repos may be in flight without
  multiplying total concurrent Bitbucket requests.
- `cache` entries are namespaced `workspace/repo/pr_id`, so each thread
  gets a clone of just its own repo's slice and the result merges back
  with a plain `extend` — no lock needed.
- `results`/`pr_details` (keyed `uuid -> repo -> ..`) and
  `uuid_to_name`/`raw_uuid_idents` can genuinely be touched by two repos
  in a batch sharing a contributor; each thread works off a snapshot taken
  before the batch starts and only what it actually changed is folded back
  after `thread::scope` joins (see `scan::merge_user_resolution`), so two
  repos resolving the same uuid is a harmless no-op race rather than a
  data race.
- `cache` is still flushed once per repo (now once per repo *after its
  batch finishes*, in `repos`' original order) — same contract as 4.3.
- One real, documented behavior change above `repo_concurrency == 1`:
  every repo in a batch has already run by the time an error surfaces (no
  "stop before starting the next repo" mid-batch), so an error now only
  guarantees the *next* batch doesn't start, not every later repo within
  the same batch.
- Tests: `scan::tests::repo_concurrency_above_one_merges_every_repos_results_and_cache`
  (two repos sharing a contributor, concurrency 2) plus the existing
  `scan_all_repos_flushes_cache_after_each_repo_even_when_a_later_repo_fails`
  (concurrency 1, unchanged serial path).

**Not done:** Python (`python/bb_loc_report/scan.py`) is still the
original sequential loop — per the project's Python/Rust parity
convention (§8), this item isn't complete until Python gets the same
`--repo-concurrency` flag and an equivalent concurrent-scan test.

**Open questions (resolved for Rust):** total worker count is capped
globally via one shared pool, not multiplied per repo — see
"Implementation" above.

---

### 4.3 Retry/resume on partial failure — ✅ implemented
**What:** If a run fails partway through (network error, Ctrl-C), persist
enough state to resume from where it left off on the next run, beyond
what the existing `--cache` file already provides.

**Why:** `--cache` already makes re-runs fast (completed PRs' diffstats/
line-stats are skipped on the next run), so a naive re-run already
"resumes" at the PR level for free. The gap was coarser: `save_cache`
was called exactly **once, at the very end of the whole multi-repo scan**
(confirmed by reading `run()`/`main()` directly, not once per repo as an
earlier draft of this note guessed), so a crash or Ctrl-C partway through
a multi-repo scan lost *every* repo's cached diffstats/line-stats, even
ones that had already completed successfully — despite the in-memory
cache already being fully populated for those repos.

**Implementation:** The cache is now flushed to disk immediately after
*every* repo's scan, success or failure, instead of only once at the end.
- Rust: the per-repo loop was extracted into `scan::scan_all_repos()`
  (`src/scan.rs`), which calls a `flush_cache` callback after each repo
  (including the one that fails) before propagating that repo's error.
  `main.rs`'s `run()` now calls `scan_all_repos(..., |cache|
  cache::save_cache(args.cache.as_deref(), cache))`. Regression test:
  `scan::tests::scan_all_repos_flushes_cache_after_each_repo_even_when_a_later_repo_fails`.
- Python: `main()`'s per-repo loop in `python/bb_loc_report/__init__.py`
  wraps each `scan_repo(...)` call in `try/finally`, calling `save_cache`
  in the `finally` block. Regression test:
  `tests/test_main_integration.py::TestMainEndToEnd::test_cache_flushed_per_repo_survives_a_later_repo_crashing`.

A crash is still just "re-run the same command" — no new checkpoint file
or resume-state tracking was added; the existing `--cache` file is now
simply kept up to date as the run progresses instead of only at the end.

**Effort:** 🟢 small — turned out to be exactly the "tighten existing
cache-flush frequency" case the design sketch called out, not a new
checkpoint-file design.

---

### 4.4 `--check-config` validation mode
**What:** A mode that loads and validates the YAML config, resolves every
configured user to a UUID (one API call each, same as a real run), and
confirms every configured repo exists and is reachable — all without
fetching any PRs or diffstats.

**Why:** For a large config (many users/repos), finding out a username
typo or invalid repo slug only after a multi-minute PR scan has already
run is wasteful; a fast pre-flight check catches config mistakes in
seconds.

**Design sketch:** A new CLI flag that runs the existing user-resolution
step (`resolve_user`/`build_member_index` machinery, already present and
reused as-is) and an existence check per repo (e.g.
`GET /2.0/repositories/{workspace}/{repo}` with a cheap `fields=` filter)
then prints a pass/fail summary and exits — reusing almost all existing
code, just stopping before the PR-list/diffstat stage.

**Effort:** 🟢 small — composes existing functions in a new short-circuit
code path; the only new API call is the repo-existence check.

**Open questions:** Exit code convention for "config invalid" vs. "config
valid" (useful if wired into a CI pre-check step).

---

## 5. Output / integration

### 5.1 Markdown output format — ✅ implemented
**What:** A Markdown output mode (selected via a `.md`/`.markdown`
`--outfile`) producing a GitHub/Bitbucket-flavored Markdown table, suitable
for pasting into a wiki page or PR description.

**Why:** The existing `table` format is plain-text/monospace and not
renderable as a table outside a code block; `csv`/`json` need external
tooling to view; `markdown` sits in between — human-readable and
renderable directly in most wikis/PR description fields.

Implemented as `OutputFormat::Markdown` (Rust) / `"markdown"` (Python),
selected automatically from a `.md`/`.markdown` `--outfile` extension.
Renders the Delivered Summary table first, then one Markdown table per
user for the main report (PR/file/subtotal/total rows) — same section
order as HTML/XLSX. Each table carries its own `### Legend` sub-section
right below it (see §1.7). Reuses the same `Row`
data/`delivered_summary_rows()` as every other emitter; no new data
model.
- Rust: `src/emit/markdown.rs`.
- Python: `python/bb_loc_report/emit/markdown.py`.

---

### 5.2 Per-user XLSX sheet
**What:** Instead of one flat worksheet with every user's rows
interleaved (current `write_xlsx` behavior, one "LOC Report" sheet), write
one worksheet per user within the same workbook.

**Why:** Easier to review/filter/sort one person's activity without
scrolling past or filtering out everyone else's rows; also makes
per-sheet printing/export for 1:1 review conversations straightforward.

**Design sketch:** Group `rows` by `user` before writing (already
naturally grouped, since `build_rows` iterates per-user already);
`workbook.add_worksheet()` once per user instead of once globally, same
column layout per sheet. The grand-total row doesn't belong to any one
user — could go on its own final "Summary" sheet, or as a sheet named
literally "GRAND TOTAL" with just that one row.

**Effort:** 🟢 small-to-🟡 medium — `rust_xlsxwriter`/`openpyxl` both
support multiple sheets per workbook natively; the main work is
restructuring the write loop to group by user first, and deciding sheet
naming/ordering (Bitbucket display names may contain characters invalid
in sheet names — needs sanitizing).

**Open questions:** Sheet-name sanitization rules (Excel sheet names
can't contain `: / \ ? * [ ]` and are capped at 31 characters) — some
display names will collide or need truncation/escaping.

---

### 5.3 Charts in XLSX — ✅ implemented
**What:** Add a simple bar chart (lines added per user, or per repo) to
the XLSX output, using `rust_xlsxwriter`'s or `openpyxl`'s chart APIs.

**Why:** A visual summary sheet is often what gets shared further (e.g.
screenshotted into a slide) even when the row-level detail is what's
actually used for reference.

Implemented somewhat differently from the original design sketch: rather
than a dedicated standalone "Summary" sheet, charts are attached directly
to the existing Delivered (Merged) Summary sheet/table (one row per user
already lives there) and gated behind the existing `--charts` flag
(off by default, since charts increase output size) rather than always
included. Seven charts total today, built up across this item, 1.5/2.2,
and the "total effort" addition below: Delivered Lines Added/Removed by
User, Merged vs Closed PRs by User, Share of Total Delivered Effort by
User, New vs Modified Lines Added by User, Average Delivered Lines per PR
by User, Test vs Production Lines Added by User, and Share of Total
Effort (Merged + Closed) by User. Both the XLSX Delivered sheet (native
chart objects) and the HTML report (inline SVG, hand-rolled equivalents)
get all seven; Markdown has no chart support by design.
- Rust: `src/emit/xlsx_charts.rs` (XLSX), `src/emit/html.rs` (SVG).
- Python: `_write_delivered_charts()` (`emit/xlsx.py`),
  `_render_delivered_charts_html()` (`emit/html.py`).

**Follow-up — "Share of Total Effort (Merged + Closed) by User" chart:**
requested directly ("a chart which shows total effort done for a user,
including merged and closed PRs"), modeled on the pre-existing "Share of
Total Delivered Effort by User" pie chart but scoped to each user's
headline `lines_total_change` (merged + closed combined, the same figure
already carried on each `Total` row alongside the merged-only
`delivered_lines_total_change`) instead of the merged-only subset. No new
aggregation pass was needed — `delivered_summary_rows()` already iterates
the right `Total` rows; it was extended with one more chart-only field
(mirroring how `lines_added_new`/`lines_added_modified` are already
carried through for the New-vs-Modified chart), surfaced in XLSX as a
third hidden trailing column (`Total Change (Merged + Closed)`, after
`New Lines Added`/`Modified Lines Added`).
- Rust: `delivered_summary_rows()` (`src/emit/shared.rs`),
  `write_delivered_sheet()` (`src/emit/xlsx/mod.rs`),
  `write_delivered_charts()` (`src/emit/xlsx_charts.rs`),
  `render_delivered_charts_html()` (`src/emit/html.rs`).
- Python: identical mirror in `emit/shared.py`, `emit/xlsx.py`,
  `emit/html.py`.

---

### 5.4 Slack/Teams webhook summary
**What:** After a run completes, optionally POST a short summary (e.g.
the grand-total line, or a compact per-user summary) to a configured
webhook URL.

**Why:** For a scheduled/cron run, having the summary pushed to a
channel automatically is more useful than requiring someone to go open a
file.

**Design sketch:** Add a `webhook_url` config key (or `--webhook` CLI
flag) and, after the report is emitted, format a short plaintext/JSON
payload (Slack and Teams both accept a simple `{"text": "..."}` shape via
incoming webhooks) and POST it — reusing the existing HTTP client. This
is a new, separate network call unrelated to Bitbucket's API, so it's
additive and fully optional.

**Effort:** 🟢 small — one HTTP POST using the already-present HTTP
client (`requests`/`reqwest`), gated behind an optional config key so it's
a no-op when unset.

**Open questions:** Should failures to post the webhook (e.g. network
error) fail the whole run, or just log a warning and continue (recommend
the latter — the report itself already succeeded by this point)? Avoid
ever logging/echoing the webhook URL itself if it might contain a secret
token embedded in the path (common for Slack incoming webhooks).

---

## 6. Security / compliance

### 6.1 MISRA/coding-standard violation count per PR
**What:** If a static analysis report (e.g. a MISRA checker's JSON/XML
output, or a generic SARIF file) is available for a given commit/PR,
cross-reference flagged lines against the PR's changed-line ranges and
report a per-PR/per-user violation count alongside LOC.

**Why:** Ties a process/compliance metric (MISRA findings) directly to
the person/PR that introduced them, which is more actionable than a
standalone static-analysis report disconnected from authorship.

**Design sketch:** This requires a **new external input** — the tool has
no access to a static analysis tool's output today, and running one
itself is out of scope (that's a separate CI step's job). Realistic
design: accept a `--sarif-report PATH` (SARIF is the most standardized
format many static analyzers, including several MISRA checkers, can
emit) pointing to a report already generated by CI for the same commit
range, parse its `(file, line)` findings, and intersect them with each
PR's changed-line ranges (available from the same unified diff
`--line-stats` already fetches, so this would naturally be built as an
extension of that fetch path rather than a wholly separate one).

**Effort:** 🔴 large — new input format to parse (SARIF has a real
schema to support correctly), a new correlation step (matching finding
line numbers against diff hunk line ranges, which needs hunk `@@` header
line-number tracking that `--line-stats`'s current parser doesn't
retain today — it only tracks content, not line numbers), and inherently
depends on an external report being available and for the same commit the
PR tool is inspecting (a real operational coordination requirement, not
just a code change).

**Open questions:** Is SARIF the right format to standardize on, or
does whatever MISRA tooling is actually in use at KPIT output something
more specific that'd be easier to target directly? This needs a real
answer from whoever owns the static-analysis pipeline before scoping
further — recommend validating the input format availability before
investing in the parser.

---

### 6.2 Safety-relevant file flag
**What:** Tag PRs that touch files under a configured "safety-critical"
path (e.g. `src/braking/**`, `src/comms/safe/**`) with a visible flag in
the report (bold row, extra column, or a dedicated section), independent
of LOC size.

**Why:** A one-line change to a safety-critical module may warrant more
review attention than a 500-line change to a test file; today the report
treats both identically by LOC volume alone. Surfacing "this PR touched a
safety-relevant path" gives reviewers/auditors a cheap signal to
prioritize by.

**Design sketch:** Much cheaper than it sounds, and very similar in
shape to the already-implemented exclude/test-file pattern matching
(§2.2, §3.1): add a `safety_critical_patterns` config list (same
glob-matching as excludes), checked against each PR's changed file paths
(available from the diffstat already fetched by default — no
`--line-stats` or new API call needed), and set a boolean `is_safety_critical`
on `pr` rows. Table view could prefix such PRs with a marker (e.g. `[SAFETY]`),
XLSX could use a distinct fill color, CSV/JSON just gets a new boolean column.

**Effort:** 🟢 small — reuses the exact glob-matching infrastructure
already built for `exclude_patterns`, applied as a presence check instead
of a filter; no new API surface.

**Open questions:** Is a PR "safety-critical" if *any* changed file
matches (recommended, errs toward over-flagging rather than under-), or
only if the *majority* of changed lines are in matching files? Binary
flag is simpler and safer to start with.

---

## 7. Summary table (effort at a glance)

| # | Feature | Effort | New API calls? | New dependency? |
|---|---|---|---|---|
| 1.1 | Per-repo grand totals | 🟢 | No | No |
| 1.2 | Time-bucketed trends (LOC velocity) | 🟡 Dashboard done, CLI flag not started | No | No |
| 1.2.1 | Monthly opened/merged PR counts | ✅ implemented (CLI + dashboard) | No | No |
| 1.3 | PR review turnaround | 🟢 | No | No |
| 1.4 | Churn rate | 🔴 | Yes (per-file history) | Maybe (git access) |
| 1.5 | Average PR size | 🟢 | No | No |
| 2.1 | Config-driven comment styles | 🟡 | No | No |
| 2.2 | Test-file detection | ✅ implemented | No | No |
| 2.3 | Generated-file heuristic | 🟡/🔴 | Maybe | No |
| 3.1 | Per-repo exclude patterns | 🟢 | No | No |
| 3.2 | Include-only patterns | 🟢 | No | No |
| 3.3 | Destination-branch filter | 🟢 | No | No |
| 4.1 | `--quiet`/`--verbose` | 🟢 | No | No |
| 4.2 | Parallel repo scanning | 🟡 Rust done, Python not started | No | No |
| 4.3 | Retry/resume | ✅ implemented | No | No |
| 4.4 | `--check-config` | 🟢 | Yes (cheap, pre-flight) | No |
| 5.1 | Markdown output | ✅ implemented | No | No |
| 5.2 | Per-user XLSX sheets | 🟢/🟡 | No | No |
| 5.3 | XLSX charts | ✅ implemented (as part of 1.5/2.2) | No | No |
| 5.4 | Webhook summary | 🟢 | Yes (non-Bitbucket) | No |
| 6.1 | MISRA/SARIF correlation | 🔴 | No (external input) | Yes (SARIF parser) |
| 6.2 | Safety-critical file flag | 🟢 | No | No |

---

## 8. Cross-cutting notes

- **Backward compatibility:** every item above is additive — new CLI
  flags/config keys that default to off, new optional columns that are
  `None`/empty unless enabled, new `row_type` values that existing
  consumers of CSV/JSON output simply won't have seen before and can
  ignore. None require breaking an existing output shape, matching the
  precedent already set by `--file-details`, `--line-stats`, and the
  grand-total row.
- **Python/Rust parity:** per the project's existing convention (see
  README), any item picked up should land in both implementations before
  being considered complete, with equivalent test coverage in each
  (`cargo test` + Rust's `mockito`-based HTTP tests; Python currently has
  no formal test suite checked into the repo — worth noting as a gap
  independent of any single feature above).
- **Cache format stability:** several items (1.3, 2.2, 3.1, 6.2) read
  fields already present in data the tool fetches but currently discards
  — these are the cheapest wins precisely because they need no new cache
  schema version. Items needing genuinely new cached data (2.1's per-repo
  styles, if cached; 1.4's churn, if historical snapshots are cached)
  would need a cache format version bump, following the same `v1`→`v2`
  precedent already established for the diffstat cache.

## 9. Suggested starting order

Done so far: 1.2.1, 1.5, 2.1, 2.2, 3.3, 4.1, 4.3, 5.1, 5.3 (✅ above); 1.2
and 4.2 are partially done (dashboard/Rust side respectively — see their
sections). Of what remains, by effort-to-value:

1. **6.2 Safety-critical file flag** and **1.3 PR review turnaround** —
   both 🟢, reuse existing infrastructure almost entirely (glob matcher,
   or a field already fetched and currently discarded), no new API calls.
2. **1.1 Per-repo grand totals** and **4.4 `--check-config`** — 🟢,
   independent of each other, good "fill-in" work alongside anything else.
3. **3.1/3.2 per-repo exclude / include-only patterns** — 🟢, same
   glob-matcher pattern reused again.
4. **5.2 Per-user XLSX sheets** — 🟢/🟡, worth validating the real pain
   point (see its open questions) before committing to a design.
5. Everything else, scoped in more detail once there's a concrete need
   driving it (especially 1.2's CLI `--bucket` flag, 1.4, 2.3, 4.2's
   Python half, 5.4, and 6.1, which are 🟡/🔴 or need external data/
   tooling decisions made before design can really start).
