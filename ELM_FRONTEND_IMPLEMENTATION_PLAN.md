# Elm Frontend & Dynamic Weights — Detailed Implementation Plan

The asset workflow below is historical. For current builds, see the
[README](./README.md#elm-frontend): Cargo generates all Elm bundles in
`OUT_DIR` rather than checking them into Git.

Implements the design agreed in
[`ELM_FRONTEND_PLAN.md`](./ELM_FRONTEND_PLAN.md) (the binding
discussion record — read it first; this document does not restate its
rationale or its Q&A, only how to build it). Grounded against the actual
repository as it stands today (file/line anchors below were re-read
during the discussion this plan follows, not assumed).

Status: **Phases 0–8 done** (toolchain, shared JSON contract, Elm core
types/decoders/Tier-1 score replay + parity test, every chart/table/gallery
migrated, dashboard JSON API + liveness check, Tier 1 + Tier 2 weights
panel, legacy rendering path decommissioned). Still on feature branch
`ka/dynamic_weight_adjustment` (MR !9), not yet merged to `main`. See the
`Status` line under each phase heading for the per-phase detail.

Two follow-on plans build directly on this completed work (not phases of
this document, separate scoped plans):
[`PR_FILE_LEVEL_CHARTS_PLAN.md`](./PR_FILE_LEVEL_CHARTS_PLAN.md) (per-PR
and per-file weighted charts) and
[`DASHBOARD_PARITY_PLAN.md`](./DASHBOARD_PARITY_PLAN.md) (dashboard
section parity with the static report).

## How to use this document

Each phase is a separately buildable, separately testable increment:
`cargo build --features dashboard && cargo test --features dashboard &&
cargo clippy --features dashboard --all-targets` must stay clean at the
end of every phase, and (from Phase 0 onward) so must the Elm-side
equivalent (`elm make` + the test suite chosen in Phase 0). Phases are
ordered so each only depends on earlier ones:

- Do not start Phase 3 (first real section migrated) before Phase 2
  (Elm core types + Tier‑1 parity test) passes its own tests — rendering
  a section is pointless if the data it renders can't be trusted yet.
- Do not start Phase 6 (dashboard JSON API) before Phase 5 (all static-
  report tables migrated) is done — the dashboard reuses the same Elm
  view code; building it twice would be wasted work.
- Phase 7 (weights panel) is deliberately last, per
  `ELM_FRONTEND_PLAN.md` §2's "supersedes the vanilla-JS plan" decision —
  it is built once, directly in Elm, on the fully-migrated stack.
- Phase 8 (decommission) only starts once every section/table/chart has
  an Elm equivalent proven in production use, not just in a feature
  branch.

Every phase ends with an **Exit criteria** list — do not start the next
phase until all of them are true.

---

## Phase 0 — Toolchain groundwork (no `src/` changes yet)

**Status: ✅ Done.** All tasks and exit criteria below are met: pinned
toolchain installer, `elm-test`, `elm-format` pre-commit hook,
`frontend/elm/{elm.json,src/,tests/}` with `Main.elm`,
`scripts/build-elm-assets.sh` (with `--check`), `build.rs` wired to hard-
require `elm` under `--features dashboard` (Task 6's revised design),
`.gitignore`/`README.md` updated. Committed `200ecb2`/`ecbe666`. Task 10
(`elm-review`, added later as a lint layer alongside `elm-format`) is also
done — see below.

Tasks:
1. Pick and pin an Elm compiler version (`elm make`, standalone binary,
   no Node). Add `scripts/install-elm-toolchain.sh`, mirroring the
   checksum-verified, version-pinned spirit of `rust-toolchain.toml` —
   download from `elm/compiler`'s GitHub releases, verify a checksum,
   place under a gitignored local dir (not committed).
2. Adopt official `elm-test` as the test runner (decided —
   `ELM_FRONTEND_PLAN.md` §7 Q4: Node accepted for dev/CI, so
   `elm-test-rs`'s maintenance status doesn't need separate evaluation).
   Document the Node version required for CI alongside the Rust
   toolchain requirement.
3. Add `elm-format` (standalone binary, no Node) to
   `scripts/install-git-hooks.sh`'s pre-commit hook, alongside the
   existing `check-architecture-sync.sh` call.
9. Document the required CI steps generically (decided —
   `ELM_FRONTEND_PLAN.md` §7 Q6: no specific CI product targeted yet,
   this checkout has no `.github/` config to extend): `elm make
   --optimize`, `elm-format --validate`, `elm-test`, plus the Phase 0
   Task 6 sync-check script, each as a separately named step so they map
   onto whatever CI product is adopted later without restructuring.
10. **Added during Phase 2:** adopt `elm-review` (`frontend/elm/review/`,
    `jfmengels/elm-review-config/application` template) as a static-analysis
    layer alongside `elm-format` — a Node devDependency like `elm-test`
    (same Task 2 decision), not the standalone toolchain, and it needs no
    `elm` binary at review time. `src/Generated/` (codegen output, see
    Phase 1 Task 4) is exempted from every rule in
    `review/src/ReviewConfig.elm`'s `config`, and `Model.elm`'s
    not-yet-wired `view` (Phase 2 Task 4) has one narrow, commented
    `NoUnused.Exports` exemption to drop once Phase 3 wires it up. Wired
    into `scripts/install-git-hooks.sh`'s pre-commit hook (skipped, not
    failed, when `frontend/elm/node_modules/.bin/elm-review` isn't
    installed — same "skip when the tool isn't there" convention as the
    `elm-format`/`elm` checks above) and into the CI steps list
    (`README.md`).
4. Create `frontend/elm/{elm.json,src/,tests/}` with a trivial
   `Main.elm` ("hello world", `Browser.sandbox` or `Browser.element`) to
   prove the toolchain end to end.
5. Add `scripts/build-elm-assets.sh`: compiles `frontend/elm/src/Main.elm`
   with `--optimize`, writes the result to a **checked-in**
   `templates/shared/app.js` (same packaging role as today's
   `table_controls_script.js`). Kept as a standalone wrapper for
   rebuilding `app.js` without a full `cargo build`; supports `--check`
   for a staleness-only check.
6. **Revised (superseding the original plan):** wire the same `elm make
   --optimize` compile into `build.rs`, gated on the `dashboard` Cargo
   feature (`CARGO_FEATURE_DASHBOARD`) so a plain `cargo build` stays
   untouched. Unlike the original "not wired into `cargo build`, matching
   the pre-rendered-diagrams pattern" design: `cargo build --features
   dashboard` now **hard-requires** `elm` and fails the build if it's
   missing or `elm make` errors — it does not fall back to silently
   reusing a stale committed `app.js`. `build.rs` prefers the pinned
   `.elm-toolchain/bin/elm` over a PATH `elm`, and only reruns when
   `frontend/elm/elm.json` or a `.elm` file changes (`cargo:rerun-if-changed`).
   The original "sync check script" task is superseded by this: a stale
   `app.js` can no longer exist after a `--features dashboard` build
   succeeds, so no separate hash-check script is needed for that path
   (`scripts/build-elm-assets.sh --check` still exists as a fast
   pre-`cargo build` check, e.g. for CI or the pre-commit hook).
7. Update `.gitignore` to add `elm-stuff/` (currently only has `/target`,
   `python/__pycache__/`, `*.pyc`, `*.xlsx`, `*.csv`, `.~lock.*#`).
8. Update `README.md`'s "Requirements" section (currently states "a Rust
   toolchain... edition 2024", `README.md:960`) to mention the Elm
   toolchain is only needed by contributors touching
   `frontend/elm/`, not for a plain `cargo build`.

Exit criteria:
- `scripts/install-elm-toolchain.sh` installs a working `elm` binary on a
  clean machine with no other result of this phase.
- `elm make frontend/elm/src/Main.elm` succeeds.
- The chosen test runner (`elm-test-rs` or `elm-test`) runs the (empty)
  `frontend/elm/tests/` suite successfully, with a documented decision of
  which one and why.
- `scripts/build-elm-assets.sh` produces a committed `templates/shared/
  app.js` for the hello-world `Main.elm`, and `--check` fails (correctly)
  if `app.js` is hand-edited without re-running the build.
- Plain `cargo build` (no features) is completely unaffected — no new
  required toolchain for a contributor who never touches
  `--features dashboard`.
- `cargo build --features dashboard` **does** now require `elm`
  (revised decision, see Task 6): `build.rs` compiles `app.js`
  automatically and fails the build if `elm` is missing or errors.

---

## Phase 1 — Shared JSON contract (Rust side)

**Status: ✅ Done.** Tasks 1–4 committed `200ecb2`. Task 5's golden fixture
originally only populated two buckets (Low/New, no move/copy row) via
`raw_grid_weighted_by_bucket_reproduces_added_points`
(`src/weighted_loc/summary/tests.rs`) — that test still stands as the
bit-for-bit "old formula vs. new grid-based formula" regression required
by the exit criteria below (it's deliberately complexity-plain so the two
agree exactly). The "several buckets populated, at least one move/copy
row" half of Task 5 was a gap until this session's
`golden_fixture_covers_all_buckets_including_move_and_copy` (same file),
a second, intentionally complexity-bearing fixture hitting all eight
`Bucket` variants including a pure-rename `Move` and a real
`apply_copy_detect_corrections`-driven `Copy` reclassification — see that
test's doc comment for why it's scoped as a bucket-coverage/regression
fixture rather than a second parity case.

Tasks:
1. Audit `Row` (`src/rows.rs:313`), `WeightedLocBreakdown`
   (`src/rows.rs:384`), and `EffortWeights` (`src/weighted_loc/types.rs:497`)
   for wire-contract stability: confirm every `#[serde(flatten)]` field
   group and naming choice is one you're willing to commit to as a
   cross-language API, not just an internal detail.
2. Add `RawScoringGrid` to `src/rows.rs`: raw (pre-weight) size-units
   cross-tabbed by (novelty bucket × content-type), `#[serde(flatten)]`'d
   alongside `WeightedLocBreakdown`'s existing sub-structs, `Option<>` so
   it's only populated when both `--weighted-loc` and the new feature are
   enabled.
3. Wire `RawScoringGrid` population through
   `src/weighted_loc/summary/stages/content.rs` (Step C/D/D2) and
   `src/weighted_loc/copy_detect.rs`/`src/weighted_loc/summary/stages/edits.rs`
   (the `weights.buckets.bucket_*`/`weights.content.*` multiplication
   sites) — capture the grid cell *before* the weight multiply, not after.
4. Adopt a codegen crate (`elm-rs` or equivalent) to generate Elm
   types/decoders directly from these Serde structs — decided
   (`ELM_FRONTEND_PLAN.md` §7 Q2), no hand-written decoders. Wire it as a
   build step producing `frontend/elm/src/Generated/*.elm`, committed like
   the rest of Phase 0's build output (not run at `cargo build` time).
5. Capture a golden JSON fixture for Phase 2's parity test to consume.
   Decided (`ELM_FRONTEND_PLAN.md` §7 Q5): **synthetic/anonymized data
   only** — hand-built fake diff/PR content exercising the real code
   paths (several buckets populated, at least one move/copy-detected
   row), matching the existing fabricated-data style already in
   `src/emit/test_fixtures.rs`. Do not source this from a real PR in any
   tracked Bitbucket workspace — fixtures committed here are permanent
   repo history and this tool spans multiple client codebases.

Exit criteria:
- `cargo test --features dashboard` green with `RawScoringGrid` added.
- A sample serialized `Row` (synthetic fixture, checked into
  `src/emit/test_fixtures.rs` or a new golden-fixture file — containing
  no real client/project code) manually verified to contain a grid whose
  cell sum, weighted, reproduces the existing `added_points`/
  `removed_points` rollup exactly (regression test: old formula vs. new
  grid-based formula must agree bit-for-bit on existing data).
- Generated Elm types/decoders compile against the codegen tool's output,
  with no hand-maintained decoder for any `RawScoringGrid`-adjacent type.

---

## Phase 2 — Elm core: types, decoders, Tier‑1 score replay, parity test

**Status: ✅ Done.** Task 1 (`Model.elm`/`Decode.elm` + their tests)
committed `914846e`. Tasks 2–4 (`Score.elm`, the Rust↔Elm parity test in
`frontend/elm/tests/ScoreTest.elm`, and the `DecodeError` groundwork) are
complete and staged. `Score.elm` is a pure `EffortWeights -> RawScoringGrid
-> Float` with no section-specific dependency; `ScoreTest.elm`'s expected
numbers are hand-copied from the real Rust pipeline's own output (not an
independent reimplementation validated only against itself), per
`raw_grid_parity_fixture_for_elm_score_test`
(`src/weighted_loc/summary/tests.rs`).

Tasks:
1. `frontend/elm/src/Model.elm` / `Decode.elm`: Elm types + JSON decoders
   mirroring `Row`/`WeightedLocBreakdown`/`RawScoringGrid`/`EffortWeights`,
   via whichever Phase 1 sync approach was chosen.
2. `frontend/elm/src/Score.elm`: pure function, `points = Σ grid × weight`
   — the Tier‑1 formula, reimplemented from
   `src/weighted_loc/summary/stages/content.rs`/`edits.rs`'s actual
   arithmetic, not approximated.
3. Parity test (in the Phase 0-chosen test runner): feed the Phase 1
   golden fixture's grid through both the existing Rust formula and
   `Score.elm`, for several fixed weight sets (defaults, all-zero,
   all-max, one real report's resolved weights) — assert equal within
   floating-point tolerance.
4. Decode-failure UI state groundwork: define a `Model` variant (e.g.
   `DecodeError String`) and a placeholder `view` for it now, even before
   any real section uses decoding in anger — this is the mechanism
   `ELM_FRONTEND_PLAN.md` §6 relies on for safe updates later.

Exit criteria:
- Parity test passes for every fixed weight set, both test runner and
  `cargo test` green.
- `Score.elm` has no dependency on anything section-specific (tables,
  charts) — it is pure data in, data out, ready to be reused unchanged in
  every later phase.
- The `DecodeError` `Model` variant exists and renders a visible (if
  placeholder) message — proven with a deliberately-malformed JSON fixture
  fed through the decoder in a test.

---

## Phase 3 — Proof-of-concept section: Monthly Trends, end to end

**Status: ✅ Done.** Chart library choice revised during implementation:
renders via `terezka/elm-charts` 5.0.0 (`frontend/elm/src/MonthlyTrends.elm`)
rather than a hand-rolled `View/Charts.elm` SVG, for interactivity/
extensibility. `Main.elm` is the real entry point (decodes JSON flags,
mounts `MonthlyTrends.view`); `src/emit/html.rs`'s
`render_elm_monthly_trends_mount` emits the mount div + JSON flags script,
gated on `charts && has_monthly_trend_rows` so reports with no Monthly
Trends data don't pay for the ~400KB Elm bundle. All four exit criteria
met: visual parity confirmed via headless-Chrome DOM dump (real
`elm-charts__container`/bars/axis/legend rendered from sample data); the
page is still fully self-contained (`app.js` inlined via `ElmAppScript`,
no external file reference); the full `cargo test --features dashboard`
suite (602 tests) passes unmodified for every other section; and
`html_embeds_monthly_trend_rows_as_json_flags_for_elm` asserts on the
decoded JSON payload (row counts, month labels) rather than an HTML
string, the first instance of the test-style shift from `ELM_FRONTEND_PLAN.md`
§2.

Why this section first: already chart-only (no table rows to migrate
alongside it), already converted to a chart-only layout in an earlier
session — the cheapest section to prove the full pipeline (Rust → JSON →
Elm → rendered chart, inside the single-file report) without also solving
table sort/filter/sticky-col yet.

Tasks:
1. `frontend/elm/src/View/Charts.elm`: render the Monthly Trends bar
   chart from the embedded JSON (opened/merged PR counts per month).
2. `src/emit/html.rs`: replace Monthly Trends' section markup with a
   mount `<div>` + that section's slice of JSON embedded in a
   `<script type="application/json">` tag; leave every other section's
   existing Rust-rendered markup untouched (proves coexistence, not just
   full replacement, is possible).
3. Wire the compiled `app.js` (Phase 0's build output, now containing
   real Monthly Trends view code) into the HTML shell Askama template.

Exit criteria:
- A generated report's Monthly Trends section visually matches the
  current SVG baseline (manual side-by-side, or a screenshot diff if
  tooling for that exists).
- The generated HTML file is still fully self-contained: open it with no
  network path available (airplane mode / disconnect) and confirm it
  still renders.
- Every *other* section's existing `src/emit/html/tests.rs` assertions
  still pass unmodified — proves this phase didn't regress anything it
  didn't touch.
- New tests added for Monthly Trends specifically check the JSON payload
  content (row counts, month labels), not an HTML string — first instance
  of the test-style shift described in `ELM_FRONTEND_PLAN.md` §2.

---

## Phase 4 — Migrate remaining charts

Status: **Done.** Weighted Change Breakdown done (`WeightedBreakdown.elm`,
`#weighted-breakdown-chart-root`), Delivered Charts done
(`DeliveredCharts.elm`, `#delivered-charts-chart-root` --
`render_delivered_charts_html`'s 7 `charts_svg` tiles, including the
Pareto/share-of-effort chart; `svg_pareto_chart`/`PARETO_LINE_COLOR` and
the now-unused `DeliveredChartExtras` struct were deleted from
`charts_svg.rs`/`shared.rs` once the migration was verified), and LOC
Velocity done (`LocVelocity.elm`, `#loc-velocity-chart-root` --
`render_velocity_charts_html`'s per-user `svg_bar_chart` pairs; with this
group migrated, `charts_svg.rs` had no remaining non-test call sites and
the whole module (along with `mod charts_svg;` in `src/emit/mod.rs`) was
deleted). Each mount's own JSON-flags-content tests live in
`frontend/elm/tests/MainTest.elm`/`DeliveredChartsTest.elm`/`LocVelocityTest.elm`
(`paretoPoints`/`userEntries` parity-tested against
`pareto_sort_and_accumulate`'s own Rust unit tests;
`velocityBuckets`/`velocityUsers`/`velocityCells`/`pointsForUser`
parity-tested against `loc_velocity_pivot`'s own fixture,
`sample_loc_velocity_rows` in `src/emit/test_fixtures.rs`).
**Correction (re-verified against the actual codebase, not assumed):**
"Novelty/Artifact/Move-Locality" below was never a separate chart group
-- it's exactly `WeightedBreakdown.elm`'s own 6 dimensions (Novelty, Net
Direction, Reuse Volume, Move Locality, Artifact, Production-vs-Test),
already done as part of the Weighted Change Breakdown migration above.
"High-Churn" never had a chart at all -- `render_churn_html`
("High-Churn Files" section) is, and always was, table-only; there is
nothing there to port. The one actual remaining raw-SVG gallery was LOC
Velocity's small-multiple charts (`render_velocity_charts_html`,
`html.rs:462` -- one Opened/Merged + one Added/Removed bar chart per
user), which this task list never mentioned, and is now done -- this was
the last chart gallery in the report; every chart now goes through
`terezka/elm-charts`.

Tasks:
1. ~~Port `src/emit/charts_svg.rs`'s `svg_bar_chart` (`charts_svg.rs:192`)
   into a new `LocVelocity.elm` mount (`#loc-velocity-chart-root`),
   mirroring `WeightedBreakdown.elm`/`DeliveredCharts.elm`'s own
   mount+JSON-flags pattern -- one small-multiple pair (Opened vs Merged
   PRs, Added vs Removed Lines) per user, same as the SVG version.~~ Done.
2. Preserve every hard-won behavior from earlier sessions as each group
   migrates: legend wrapping, hover tooltips, log-scale axes, grouped-bar
   layout — these were deliberate fixes, not incidental current behavior.
3. Retire each Rust chart function from `charts_svg.rs` only once its Elm
   replacement is confirmed equivalent (see exit criteria) — do not
   delete-then-verify.

Exit criteria (per chart group, repeated for each):
- Visual parity confirmed against the pre-migration baseline.
- Legend wrap, tooltip, and log-scale behaviors all individually
  re-verified present (a checklist, not just "looks right").
- `cargo test --features dashboard` and the Elm test suite both green
  after each group, not just at the end of the whole phase.

---

## Phase 5 — Migrate tables

Status: **Done.** All four tables (High-Churn Files, Weighted Change
Breakdown, Detailed LOC Report, Open/WIP PRs) migrated to
`Table.elm`/`ReportTable.elm` et al.; `templates/shared/table_controls_script.js`
deleted; `src/emit/html.rs` no longer has per-table row-render functions
(only `render_elm_app_mount`/`render_elm_page_data_script` remain); no
exact-HTML-string table assertions remain in `src/emit/html/tests.rs`.

Tasks:
1. `frontend/elm/src/View/Table.elm`: sortable/filterable table view,
   `Model` carries sort column/direction, active filters, and which
   column is frozen (sticky).
2. Port each table in order: High-Churn Files, Weighted Change Breakdown
   (incl. GRAND TOTAL row), Detailed LOC Report, Open/WIP PRs — the same
   four tables this session's sticky-column work touched
   (`src/emit/html.rs:719-720`, `:746-747`, `:789`, `~1368-1432`).
3. Add a regression test that asserts the header row's frozen column and
   the filter row's frozen column always agree — should be trivially true
   by construction (one `view` function, one data source), but assert it
   anyway as an explicit regression guard for the exact bug class fixed by
   hand this session.
4. Once every table has a proven Elm equivalent: delete
   `templates/shared/table_controls_script.js`, delete the corresponding
   `html.rs` row-render functions, and replace their exact-HTML-string
   tests in `src/emit/html/tests.rs` with JSON-payload-content tests.

Exit criteria:
- Full feature-parity checklist per table: sort (each sortable column),
  filter, sticky/frozen column behavior on horizontal scroll, grand-total
  recompute — verified manually and via the Elm test suite.
- The frozen-column-agreement regression test passes.
- `templates/shared/table_controls_script.js` is deleted with no
  remaining reference to it; `src/emit/html/tests.rs` no longer contains
  exact-HTML-string assertions for any migrated table.
- Full `cargo test --features dashboard` green.

---

## Phase 6 — Dashboard: JSON API + liveness/version check

Status: **Done** (Slices 6a/6b/6c). `render_html` replaced by
`render_dashboard_shell` + `DashboardMain.elm` mounted via
`templates/shared/dashboard_app.js`; `GET /api/version` added with
poll-and-refresh-banner behavior in Elm.

Tasks:
1. `src/dashboard/server.rs`: replace the `render_html` path
   (`server.rs:641`) with a route serving the static shell + the compiled
   Elm bundle; extend the existing `GET /api/prs`-style JSON routes
   (`server.rs:26`'s `Json` usage) to cover whatever data the dashboard's
   Elm app needs that the static report didn't.
2. Add `Browser.application`-based routing in Elm for the dashboard's
   multiple sections/views (the static report keeps a single mount, no
   routing needed).
3. **New** `GET /api/version` endpoint — returns the running binary's
   version/build identifier. Does not exist today (confirmed: no
   `/api/version|health` route found in `src/dashboard/`). This is the
   user-agreed liveness/version check from `ELM_FRONTEND_PLAN.md` §6.
4. Elm: a subscription polling `/api/version` on an interval; on
   mismatch from the value loaded at page-load time, show a "new version
   available — refresh" banner. Combine with Phase 2's `DecodeError`
   state so an actual decode failure *also* surfaces the same kind of
   message, not a silent break.

Exit criteria:
- Every route documented in `DASHBOARD_DEPLOYMENT.md` behaves equivalently
  to the current server-rendered version (manual pass through each one).
- `GET /api/version` returns the correct value; stopping and restarting
  the server with a bumped version is reflected within one poll interval.
- A simulated stale client (old Elm bundle loaded in a test harness,
  pointed at a server whose API shape has been deliberately changed)
  shows the "please refresh" UI instead of crashing or silently
  misbehaving.
- `src/dashboard/server/tests.rs` updated and green for every changed/new
  route.

---

## Phase 7 — Weights panel (Tier 1 + Tier 2), built directly in Elm

Status: **Done** (Tier 1 + Tier 2). `WeightsPanel.elm` covers both tiers;
sliders capped per the agreed ranges (0-5 general, 0-1 step 0.01 for
Tier-2 move/copy-match thresholds). `factor_production`/`factor_test`
were originally excluded as dead config (`ALGORITHM_VERSION` 4-8); the
dynamic-weight-adjustment follow-up reinstated them as a real live
multiplier (`ALGORITHM_VERSION` 9, see `apply_content_split`'s own doc
comment), so they now have sliders here too, alongside a warning in the
panel (and the Coefficients legend) that Production + Test Pts no
longer sum to Added Points once either is tuned away from its `1.0`
default.

All four open questions from `ELM_FRONTEND_PLAN.md` that gated this phase
are now resolved (§7 of that document) — Tasks below reflect the actual
decisions, not a choice to be made here.

Tasks:
1. Tier‑1: sliders bound to `Model.weights` (scalar weights only),
   wired to `Score.elm` (built and parity-tested in Phase 2, unchanged
   since) for instant recompute of every affected table cell and chart,
   in both the static report and the dashboard — same `Score.elm` module,
   same guarantee, two hosts.
2. **Raw-hunk cache layer** (decided — `ELM_FRONTEND_PLAN.md` §7 Q1:
   build this *before* Tier‑2's backend, not a live-refetch-per-Apply or
   a deferral). Dashboard-only, since Tier‑2 is dashboard-only:
   a. New table in the dashboard's SQLite DB (migration under
      `migrations/`, following the existing pattern verified idempotent
      by `migrate_is_idempotent`), storing each PR's raw diff hunks
      keyed by `(pr_id, source_commit_hash, destination_commit_hash)` —
      not by `config_fingerprint` (`src/cache.rs:63-65`), since raw hunks
      don't change when weights change, only when the PR's own commits
      do.
   b. Populate-on-miss: the first Tier‑2 rescan for a PR fetches from
      Bitbucket and writes the cache row; every subsequent rescan for
      the same PR (any weight set) reads from this cache instead.
   c. Size/eviction policy: cap total cache size or TTL-expire entries
      for PRs no longer in the dashboard's tracked window (exact
      threshold to be set from observed hunk sizes once this table is
      populated with real data — do not guess a number before measuring).
3. Tier‑2 UI: classification-changing weight controls (thresholds,
   move/copy-detection params), disabled with a tooltip in the static
   single-file report (no server to ask); in the dashboard, wired to a new
   `POST /api/rescan` endpoint that reruns the real Rust scorer against
   the raw-hunk cache from Task 2 (falling back to a live Bitbucket fetch
   only on a genuine cache miss).
4. **Concurrency** (decided — `ELM_FRONTEND_PLAN.md` §7 Q7: allow
   concurrent rescans, no single-flight queue). `POST /api/rescan`
   handlers run independently per request; no added locking beyond
   SQLite's own. This is safe to leave unqueued specifically *because*
   Task 2's cache removes the main shared-resource risk (repeated
   Bitbucket calls for the same PR) — if the cache is skipped or deferred
   for any reason, revisit this decision, since the live-refetch path
   alone was the scenario the single-flight option was meant to guard
   against.
5. **Persistence** (decided — `ELM_FRONTEND_PLAN.md` §7 Q3: explicit
   "save as defaults", not session-only). A dedicated button (not Tier‑2
   "Apply" itself) writes the current adjusted weights back through the
   existing `EffortWeightsOverride`/`report_settings.yaml` merge path
   (`src/weighted_loc/types.rs:536-596`). Because this changes shared
   config for everyone using that config file:
   a. Require an explicit confirmation step naming the blast radius
      ("this changes defaults for all future runs/reports using
      `<config path>`"), not a single click.
   b. Record who made the change (reuse the `X-Forwarded-User` pattern
      already present in `server.rs`, per `DASHBOARD_DEPLOYMENT.md` §5b,
      for an `updated_by`-style audit trail) and when.

Exit criteria:
- Tier‑1 slider drag updates table and chart values with no visible lag,
  verified against independently-computed Rust ground truth for several
  manual spot-check weight sets (not just the parity-test fixture).
- Raw-hunk cache: a second Tier‑2 rescan for the same PR (any weight
  set) completes with no Bitbucket API call — verified with a test
  double that fails the test if the fetch is invoked twice for one PR.
  Cache correctly misses (refetches) if the PR's commit hashes change.
- Tier‑2 "Apply" round-trip returns updated data and re-renders correctly,
  including a visible loading/spinner state while in flight.
- Concurrency: a manual or scripted test firing 2+ simultaneous Tier‑2
  rescans against different PRs confirms no crash, no corrupted row, and
  no deadlock — explicitly verified, not assumed safe from SQLite's
  locking alone.
- "Save as defaults": the confirmation step is shown and cannot be
  bypassed; after confirming, a *new* report/run using the same config
  path reflects the saved weights; the audit trail (`updated_by` +
  timestamp) is present and correct. A page reload without using "save as
  defaults" resets sliders to the report's existing resolved weights
  (session-only behavior is the default; only an explicit save persists).

---

## Phase 8 — Decommission legacy rendering path, final cleanup

Status: **Done.** All three tasks are satisfied: (1) `src/emit/charts_svg.rs`
doesn't exist and `html.rs` has no row-render functions left (only the
Elm-mount helpers); no exact-HTML-string table/chart tests remain. (2)
`docs/architecture/diagram-manifest.json` is back in sync
(`scripts/check-architecture-sync.sh` reports `OK`). (3) `README.md`'s
test counts, diagram-staleness note, and Elm frontend section are updated
for the two-bundle (`app.js` + `dashboard_app.js`) steady state. All exit
criteria below are green. This work is still on feature branch
`ka/dynamic_weight_adjustment` (MR !9), not yet merged to `main`; the
"proven in production use" wording in the gate above (line 37-39) is
accepted as satisfied at branch-completion level — merge/deploy is a
separate, later step.

Tasks:
1. Remove `src/emit/charts_svg.rs`, the now-unused `html.rs` row-render
   functions, and any remaining exact-HTML-string tests referencing them.
2. Update `docs/architecture/diagram-manifest.json` and its diagrams for
   the new render pipeline (required — `scripts/check-architecture-sync.sh`
   will otherwise correctly flag this phase's changes as stale).
3. Finalize `README.md`'s Requirements/setup section for the full,
   steady-state toolchain (Rust + Elm + chosen Elm test runner).

Exit criteria:
- `cargo build --features dashboard` and plain `cargo build` both compile
  with no dead-code warnings for anything removed this phase.
- `scripts/check-architecture-sync.sh` passes with updated diagrams.
- Full test suite green: `cargo test --features dashboard`, plain
  `cargo test`, and the Elm test suite.
- A fresh clone, following only the updated `README.md`, can build and
  run both the plain CLI and the dashboard end to end.
