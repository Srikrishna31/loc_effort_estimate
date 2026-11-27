# Dashboard section parity with the static report — design & implementation plan

Status: **historical design record.** History now shows the weighted breakdown
and delivered and module summaries; Trends includes the shared LOC Velocity
view. The hosted report has its own full viewer and includes High-churn files
when the dashboard was started with `--file-churn`. The original module-summary
decision below predates report snapshots: History reads published module rows
when available and only fetches live diffstats for legacy databases with no
snapshot.

**Companion document:** `PR_FILE_LEVEL_CHARTS_PLAN.md` — independent
feature scoped in the same planning session, no sequencing dependency
between the two.

---

## 0. Scope and non-goals

**In scope:** bring the dashboard (`DashboardMain.elm`, served by
`src/dashboard/server.rs`) to section-for-section visual parity with the
static report (`Main.elm`) — Module Summary, High-Churn Files, Weighted
Change Breakdown (table + charts + Coefficients legend), full LOC
Velocity small-multiple gallery, KPI strip, Delivered Summary, Full PR
Report Table, Table of Contents — reusing the exact same Elm view
modules the report already uses, fetching whatever data each section
needs on demand rather than requiring it all persisted up front.

**This explicitly reverses a documented decision.** `DASHBOARD_DESIGN.md:331-345`
scoped the dashboard's `GET /` to the `DashboardPrRow` JSON shape only,
never the full `Vec<Row>` report shape, from Phase 1 onward. That
boundary is enforced structurally at the sync layer today: `sync.rs:26-28`
only ever persists `Pr`/`OpenPr` rows; `refresh.rs:50-55`'s own comment
states plainly that `File`/`Module`/`Subtotal` rows are discarded
"since `sync::rows_to_pr_records` keeps [none of them] anyway, so
there's no point paying for them here." `ELM_FRONTEND_PLAN.md:243` and
`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`'s own prior framing both treat the
dashboard's narrower scope as **by design, not a gap to fix**. This plan
is the new, explicit reason to revisit that call — it does not pretend
the earlier decision was a mistake, it supersedes it for the sections
listed above.

**Explicitly out of scope for this plan:**
- Inline PATCH editing, scan/refresh, and liveness-check behavior the
  dashboard already has — untouched, this plan is additive to those.
- Persisting new derived aggregates in SQLite — the user's explicit
  decision (§1) is lazy/on-request compute; if a specific section proves
  too slow to recompute per request, that is a new, separate decision to
  revisit later (§5's hybrid-cache option exists for exactly that, not
  pre-built here).
- File-level weighted charts in the dashboard — depends on
  `PR_FILE_LEVEL_CHARTS_PLAN.md` landing in the Rust pipeline first; once
  that exists, wiring it into the dashboard is a small follow-up to this
  plan's shared-adapter layer (§4), not a separate architecture.

---

## 1. Decisions already made

Confirmed directly with the user; treat as the starting constraint set
for every phase below.

| Decision | Choice | Why |
|---|---|---|
| Missing-section data strategy | **Lazy, compute-on-request** — new endpoints recompute from whatever's already stored/cached, nothing new persisted in SQLite | Matches the user's own framing ("offline needs more data to work independently, online can fetch whatever is needed at runtime"); no schema migration, no eager-compute cost paid by syncs that never get viewed |
| Elm code reuse | **Share the same view modules** (`WeightedBreakdownTable`, `ModuleSummaryTable`, `Churn`, `LocVelocityTable`, `DeliveredSummaryTable`, `ReportTable`, `KpiStrip`, `Toc`) between `Main.elm` and `DashboardMain.elm` | One place to fix bugs/styling, guaranteed visual parity by construction, not by discipline |
| Weighted Change Breakdown / Coefficients on Board (open PRs) | **History-only for Phase 1** — Board keeps its existing Tier-1 Weights panel, no scan-pipeline change | Phase 0 found `scan_all_open_repos` hardcodes `WeightedLocConfig::disabled()` (`src/scan.rs:644-648`); `weighted_loc_json` is structurally NULL for every open PR row, not just unfetched. Extending scoring to open PRs is a bigger Rust change plus recurring extra Bitbucket cost — deferred, not rejected |
| Module Summary data source | **Live re-fetch per request** — no new SQLite table | Phase 0 found no per-file table in any migration and `sync.rs`/`refresh.rs` never persist `DiffstatFile`s (§3 audit). Re-fetching from Bitbucket per dashboard request keeps the schema untouched at the cost of per-request latency/API calls |
| High-Churn Files | **Deferred — on-demand per-PR button later, not part of this round** | Needs `pre_pr_lines` via `fetch_churn_file_content`, the same bulk per-file-content fetch that rate-limited a live `--file-churn` CLI run this session (~1700 requests, 3 consecutive failures). A blanket per-refresh version of that is not acceptable; a future user-triggered single-PR action is the agreed path, out of scope for this plan's Phase 1/2 |

If a specific section's on-request recompute proves too slow in
practice once real data volumes are measured, revisit with the
request-time cache option sketched in §5 — do not silently start
persisting aggregates without coming back to this decision explicitly,
since it's the opposite of what was agreed.

---

## 2. Gap inventory

Confirmed by direct reading of `Main.elm` (section list + `viewApp`
order) against `DashboardMain.elm` (current Board/History/Trends pages)
and `server.rs` (current route table):

| Report section | Elm module | In dashboard today? | Why not |
|---|---|---|---|
| Theme toggle | `ThemeToggle` | Yes | — |
| KPI strip | `KpiStrip` | No | Not imported in `DashboardMain.elm`; Board page has its own inline stats instead |
| Table of Contents | `Toc` | No | Not imported |
| Delivered (Merged) Summary | `DeliveredSummaryTable` | No | Not imported; dashboard's `GET /` is open PRs only |
| Module Summary | `ModuleSummaryTable` | No | Not imported; `sync.rs` never persists `Module` rows (§0) |
| LOC Velocity (per-user small multiples) | `LocVelocityTable`/`LocVelocity` | Partial | Dashboard's Trends page shows one trend line (`viewLocTrends`/`LocTrendRow`), not the per-user small-multiple gallery |
| High-Churn Files | `Churn` | No | Not imported; churn stats never computed/stored by the dashboard pipeline at all |
| Weighted Change Breakdown (table + charts) | `WeightedBreakdownTable`/`WeightedBreakdown` | No (but see §3) | Not imported — but the Tier-1 Weights panel already works on the Board page, implying per-PR `weightedLoc` data is already fetched; needs confirmation, not assumed |
| Coefficients legend | `Coefficients` | No | Not imported (depends on the same data as the row above) |
| Full PR Report Table | `ReportTable` | Partial | Board/History already cover this PR-by-PR, with a narrower column set and PATCH-editable fields the report doesn't have |
| Open PRs | `OpenPrsTable` | Yes (as Board) | — |

**What the dashboard has that the report doesn't** (unaffected by this
plan): inline PATCH editing, `POST /api/scan` + status polling,
`GET /api/version` liveness polling, the History page itself, and the
monthly opened/merged trend chart.

---

## 3. Phase 0 — Data audit (do this before committing to any endpoint design)

This is the one step that decides how big each later phase actually is —
do not skip or guess at it.

Tasks:
1. Read `src/dashboard/store.rs`'s schema and the Rust `DashboardPrRow`
   type (plus its Elm decoder in `DashboardMain.elm`) field-by-field
   against `Row`'s fields. Specifically confirm: does `DashboardPrRow`
   already carry `weightedLoc` (it must, for the existing Tier-1 Weights
   panel to work on the Board page at all) for **both** open PRs (Board)
   and merged/closed PRs (History)? If yes, the Weighted Change
   Breakdown section (table + charts + Coefficients) may need **no new
   backend endpoint at all** — just the §4 adapter plus calling the
   existing view functions on data already being fetched by
   `GET /api/prs`.
2. For each of Module Summary, High-Churn Files, LOC Velocity small
   multiples, KPI strip, Delivered Summary, Full PR Table, confirm
   whether the dashboard retains enough raw per-PR detail (file paths,
   per-file diffstats) anywhere reachable at request time — e.g. in
   `src/dashboard/raw_hunk_cache.rs`, or in whatever `DashboardPrRow`
   itself already carries — to recompute that section's pure Rust
   function (`module_stats::build_module_rows`, `churn_stats.rs`, etc.)
   without a fresh Bitbucket fetch.
3. Record, per section, one of three outcomes: **(a) Elm-only adapter**
   (data already present, no backend change), **(b) new lazy endpoint,
   cheap** (data already stored somewhere reachable, just needs a new
   route calling an existing pure function), or **(c) new lazy endpoint,
   needs more stored detail first** (the file-level diff data itself
   isn't retained anywhere today, so `sync.rs`/`refresh.rs` need to start
   keeping more — the most invasive outcome, flag loudly if any section
   lands here since it pushes back toward "eager" territory for that
   slice specifically).

Exit criteria:
- A filled-in version of the §2 gap table with a confirmed (a)/(b)/(c)
  outcome and file:line evidence for every missing section — no "probably"s
  left before Phase 1 starts.

**Done. Results:**

| Report section | Outcome | Evidence | Notes |
|---|---|---|---|
| KPI strip | (b) cheap endpoint | `store.rs:385` already has `lines_added`/`lines_removed`/`pr_state`/`scanned_at` per PR | New SQL aggregate, no new columns |
| Table of Contents | (a) Elm-only | TOC is a pure view concern driven by which sections are mounted | No backend involvement at all |
| Delivered (Merged) Summary | (b) cheap endpoint | Same `prs` table columns as KPI strip support `DeliveredSummaryTable`'s groupBy-user aggregate | New SQL query only |
| Module Summary | (c) → **resolved: live re-fetch per request** | `module_stats.rs:75-84` needs per-file path+lines; `sync.rs:26-57`/`refresh.rs:126-129` confirm this is never persisted; no per-file table in any migration | User decision: re-fetch from Bitbucket per request rather than add a SQLite table |
| LOC Velocity small multiples | (b) cheap endpoint | `store.rs`'s existing `loc_trends` already aggregates by user+bucket; likely reusable as-is for the small-multiple gallery, same data shape as the existing trends endpoint | Mostly an Elm-side adapter/view-mounting gap |
| High-Churn Files | (c) → **resolved: deferred** | `churn_stats.rs` needs `pre_pr_lines`, which requires the same bulk per-file-content fetch that rate-limited a live `--file-churn` CLI run this session | Out of scope for Phase 1/2; revisit as an on-demand per-PR action later |
| Weighted Change Breakdown + Coefficients | (a) for History; blocked for Board → **resolved: History-only for Phase 1** | `store.rs:395` returns non-NULL `weighted_loc_json` for merged/closed PRs; `scan.rs:644-648` hardcodes it disabled for open PRs, so Board's copy is structurally always NULL, not just unfetched | Original plan assumption ("Tier-1 Weights panel implies Board already has weightedLoc") was wrong — panel renders but operates on `Nothing` |
| Full PR Report Table | (a)/(b), column expansion only | `store.rs:395` already returns everything `DashboardPrRow` needs for the non-file-level columns | File-level sub-rows would be (c) (needs `PR_FILE_LEVEL_CHARTS_PLAN.md` wiring per §0 non-goals) — not attempted here |

---

## 4. Shared-view adapter layer (Elm)

Regardless of what Phase 0 finds per section, the reuse mechanism is the
same:

1. Define converters from dashboard API response types
   (`DashboardPrRow`, and whatever new section-specific responses Phase 0
   requires) into the same `Row`-shaped records `Main.elm`'s view
   functions already consume — filling any field `Row` has that the
   dashboard genuinely has no equivalent for with a sensible default
   (`Nothing`/empty), not a fabricated value.
2. Each new section is fetched lazily per page/tab — mirrors the
   existing `Loading`/`LoadFailed`/`Loaded` three-state pattern already
   used throughout `DashboardMain.elm` (e.g. `DashboardMain.elm:1413-1427`
   for the existing trends fetch) — not eagerly on initial page load.
3. Call the exact same view function the report uses
   (`WeightedBreakdownTable.view`, `ModuleSummaryTable.view`, `Churn.view`,
   etc.) on the adapted data — no dashboard-specific fork of any of
   these modules, per the decision in §1.

---

## 5. Phased implementation plan

Phase 0 (§3) must complete first; Phases below assume its (a)/(b)/(c)
classification per section is known. Each phase independently
mergeable/testable, same convention as every other plan doc in this
repo.

### Phase 1 — Weighted Change Breakdown + Coefficients (History-only, per §1 decision)

Tasks:
1. Build the `DashboardPrRow -> Row` adapter (§4) for whatever subset of
   fields this section needs. **Done** — `DashboardMain.toReportRow`.
2. ~~Mount on both Board and History~~ — superseded by §1's decision:
   Board stays out of scope (`scan.rs:644-648` structurally disables
   `weightedLoc` for open PRs, so every row would show "N/A" regardless);
   mount on **History only**. Reuses data already fetched by
   `GET /api/prs` (`DashboardPrScanStats.weightedLoc`) — no new endpoint.
3. N/A — Phase 0 confirmed History's `weightedLoc` is already persisted
   (`store.rs:395`), so no recompute/new endpoint was needed.
4. **Done** — `WeightedBreakdownTable.elm` no longer owns its own
   `WeightsPanel.State`; `view`/`update` now take the caller's panel
   state as a plain argument (`State`'s own doc comment). `Main.elm`
   keeps a local panel just for this section (unchanged static-report
   behavior); `DashboardMain.elm`'s History page passes its existing
   `model.weightsPanel`/`model.weights` — the same values already
   driving the main table's Added/Removed Pts columns via
   `scoredRowsFor` — so one slider move rescales both at once, never two
   independent panels. Apply/Save weight controls, previously inside
   `viewWeightsPanel`'s own `<details>`, now render directly below this
   section's mount on History (`viewHistoryWeightedBreakdown`); Board is
   untouched (`viewWeightsPanel` still renders there as before).

Exit criteria:
- Dashboard's History page shows the same Weighted Change Breakdown
  table/chart gallery/Coefficients legend as the static report,
  including live Tier-1 weight slider recompute (reusing `Score.elm`,
  already shared). **Met** — verified via `elm make`/`elm-test`
  (82/82 passing) on both `Main.elm` and `DashboardMain.elm`.
- No new SQLite columns added. **Met** — no schema change.
- Known gap, not blocking: the mount's Legend/"How to read this table"
  text is empty (`[]`) for now — the dashboard has no server-side flag
  carrying `legend.rs`'s `weighted_breakdown`/orientation content yet
  (`Main.elm` gets it from `#page-data`; the dashboard has no such
  payload). Both `Legend.view`/`Notices.bulletSection` degrade to
  rendering nothing for an empty list, so this is a silent, documented
  omission, not a bug — revisit if/when the dashboard grows an
  equivalent static-content flag.

### Phase 2 — Module Summary, High-Churn Files (likely (b) or (c), confirm in Phase 0)

Tasks:
1. New lazy endpoints (e.g. `GET /api/module-summary`,
   `GET /api/churn`), each calling the existing pure Rust functions
   (`module_stats::build_module_rows`, `churn_stats.rs`'s equivalent)
   against whatever Phase 0 confirmed is reachable at request time.
2. If Phase 0 found outcome (c) for either (file-level diff detail not
   retained anywhere), stop and bring the storage-expansion question
   back to the user explicitly before implementing — that's a bigger,
   different decision than "lazy vs eager" as scoped in §1.
3. Elm: adapter + reuse `ModuleSummaryTable.view`/`Churn.view` unchanged,
   fetched lazily when the user navigates to a new dashboard tab/section
   for these (or added inline on an existing page — exact placement is a
   low-stakes UI call, not pre-decided here).

Exit criteria:
- Both sections render identically to the report's versions, data
  freshness matching the dashboard's last successful sync (not stale
  beyond that).
- Confirmed via a measured request latency on a realistic PR count — if
  recompute-on-every-request is noticeably slow, that's the trigger to
  revisit the hybrid-cache option from the original scoping discussion
  (cache the computed result, invalidate on next sync) rather than
  silently living with a slow page.

### Phase 3 — LOC Velocity small multiples, KPI strip, Delivered Summary, Full PR Table, ToC

Tasks: same shape as Phase 2 — per-section lazy endpoint only where
Phase 0 says data isn't already available, Elm adapter + shared view
otherwise. Grouped together here because each is expected to be a
smaller lift than Phase 2's two sections (per Phase 0's classification),
not because they're assumed trivial without having actually audited them.

Exit criteria:
- Every section from the §2 gap table renders in the dashboard,
  identical in appearance to the static report's version of the same
  section (manual side-by-side, or a screenshot diff if tooling for that
  exists by then).
- Full test suite green: `cargo test --features dashboard`, `elm-test`,
  both Elm bundles (`app.js`/`dashboard_app.js`) compile.
- `docs/architecture/diagram-manifest.json` re-checked via
  `scripts/check-architecture-sync.sh` — the dashboard's data-flow
  diagram almost certainly needs updating once it fetches report-shaped
  sections lazily, not just `DashboardPrRow`s.
- `DASHBOARD_DESIGN.md` updated to record this supersession explicitly
  (a short note, not a rewrite) so a future reader doesn't find §0's
  original "dashboard renders less, by design" framing and assume this
  plan never happened.
