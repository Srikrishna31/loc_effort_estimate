# PR-level and file-level weighted charts — design & implementation plan

Status: **design record + phased plan, nothing implemented yet.** Same
split-doc spirit as `ELM_FRONTEND_PLAN.md`/`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`,
combined into one file here because the scope is narrower — a drill-down
extension of the chart gallery those documents already shipped, not a new
architecture layer. Read `ELM_FRONTEND_IMPLEMENTATION_PLAN.md` first if
you haven't — this plan assumes Phases 0-8 there are done (they are, as
of `ka/dynamic_weight_adjustment`) and builds directly on top of
`Score.elm`/`WeightedBreakdown.elm`/the Rust `weighted_loc` pipeline as
they exist today.

**Companion document:** `DASHBOARD_PARITY_PLAN.md` — independent feature
scoped in the same planning session, no sequencing dependency between the
two.

---

## 0. Scope and non-goals

**In scope:**
- A per-PR version of the existing "Weighted Change Breakdown" chart
  gallery (today aggregate-only across all merged PRs), reusing the
  existing chart-drawing code and getting live-weight recompute for free.
- A genuinely new per-file weighted breakdown, computed in the Rust
  scoring pipeline (today discarded — file identity never survives past
  block-level scoring), surfaced as the same chart style attached to
  existing `--file-details` file rows.

**Explicitly out of scope for this plan:**
- Changing `DeliveredCharts.elm`'s seven charts — those are per-user
  aggregates over `RowType.Total` rows and have no natural PR/file
  dimension; left untouched.
- Any new routing/modal UI pattern — both new chart levels attach inline
  to existing tables (expand/collapse), not a new page or dedicated PR
  detail route (see §5 Phase A for the reasoning).
- Dashboard-side wiring of these charts — that's `DASHBOARD_PARITY_PLAN.md`'s
  job once the Rust/Elm pieces built here exist; this plan's exit
  criteria only cover the static report plus whatever already shares
  `WeightedBreakdownTable.elm` with the dashboard today.

---

## 1. Decisions already made

Confirmed directly with the user; treat as the starting constraint set
for every phase below, not re-litigated without a new explicit reason.

| Decision | Choice | Why |
|---|---|---|
| When to compute per-file weighted breakdowns | **Always**, for every merged PR, unconditionally in the Rust pipeline | Simplest mental model — file-level charts just always work wherever a file row exists; accepted tradeoff: JSON payload grows per PR (see §4) |
| Backward compatibility of the new field | `#[serde(default)]`, additive only, no forced rescan | Keeps old cache entries decodable without an `ALGORITHM_VERSION` bump; they simply show no per-file breakdown until naturally rescanned (flagged as an open call in §5 Phase B2 if you'd rather force a backfill instead) |
| Per-PR chart scale | Linear, not the aggregate gallery's log scale | A single PR's segments don't span the same orders of magnitude as a whole-report rollup; not a technical constraint (the library handles either), just the better default for one PR |
| Per-PR/file chart placement | Inline expand/collapse in the existing table rows | No new route, no modal — matches how `WeightedBreakdownTable.elm` already works, zero new navigation pattern to build or test |

---

## 2. What the existing architecture already gives us

No rework needed for any of the following — confirmed by direct code
reading, not assumed:

- **Chart library**: `terezka/elm-charts` v5.0.0 (`frontend/elm/elm.json:18`),
  already in use by both `WeightedBreakdown.elm` and `DeliveredCharts.elm`.
  No hand-rolled SVG anywhere in the current chart code.
- **Live-weight recompute already flows into the chart gallery.**
  `WeightedBreakdown.view` takes a `List Row` and derives segments from
  `.weightedLoc >> Maybe.andThen .breakdown` (`WeightedBreakdown.elm:131`);
  `WeightedBreakdownTable.elm:519` calls it with `merged`, which is
  derived from `scoredRows` — the output of `applyLiveWeightsToRows` /
  `Score.applyLiveWeights` (`WeightedBreakdownTable.elm:424-434`). A
  per-PR chart reusing this same code path requires zero new live-weight
  plumbing.
- **Per-PR data is already present client-side.** Every `Pr` row's
  `weightedLoc.breakdown` already carries every field
  `WeightedBreakdown.segmentsFor` needs (bucket points, content-type
  points) — nothing new to decode for the PR-level half of this feature.
- **The library doesn't require aggregation.** `data = [toSlots segments]`
  (`WeightedBreakdown.elm:542`) is already a one-element list even for the
  current whole-report gallery — a single-PR chart is not fighting the
  library's shape, just changing what feeds it.
- **File identity survives all the way to block-level scoring, just not
  past it.** `ReplaceBlock.file_path` (`diff_blocks.rs:25`) is threaded
  into `ChangeEvidence.path` at every scoring call site:
  `score_mixed_blocks` (`edits.rs:57-65`), `score_pure_block_spans`
  (`edits.rs`, Step B), and `score_content_type_and_traceability`'s
  per-block loop (`content.rs:60`). The data to build a per-file
  breakdown exists at exactly the right place in the pipeline already;
  it is just never written anywhere keyed by file.
- **`--file-details` file rows already exist as the natural UI anchor.**
  `RowType::File`/`OpenFile` (`rows.rs:16-17, 41-43`), built by
  `row_builders::file_row` (`row_builders.rs:375-413`), gated behind
  `--file-details` (`build_rows.rs:96-98`). `RowType::ChurnFile`
  (`rows.rs:82-83`) reuses the same builder.

---

## 3. What's genuinely new

| Gap | Why it doesn't exist today |
|---|---|
| A per-file weighted accumulator in the scoring pipeline | `ScoringAccumulator`'s `ArtifactAccumulator` (`stages/mod.rs:225-246`) holds `raw_grid`/`raw_grid_by_shape`/`neutral_content_grid`, all `HashMap<Bucket, _>` — keyed by bucket only, no file axis. `ScoringResult.raw_grid` (`types.rs:1498`) is the PR-level total; file identity is discarded by the time scoring finishes. |
| A serialized per-file breakdown on `Row` | Two near-misses exist but neither is usable as-is: `block_content_ratios: Vec<RawContentRatio>` (`types.rs:1362-1373`) carries `file_path` but only fractions (for copy-detect correction), not point totals, and is crate-internal; `ScoringProvenance.evidence: Vec<ChangeEvidence>` (`types.rs:1518`, entry shape at `types.rs:1422-1433`) carries `path`/`bucket`/`size_units`/`complexity_multiplier` — everything needed to reconstruct per-file points — but is also crate-internal provenance, never serialized to `Row`. |
| `weighted_loc` populated on file rows | `row_builders::file_row` hardcodes `weighted_loc: None` (`row_builders.rs:411`); `ChurnFile` rows inherit the same `None` (`row_builders.rs:442`). |
| A per-PR single-bin chart view | `WeightedBreakdown.viewChart`'s bin label is hardcoded `always "Merged PRs"` (`WeightedBreakdown.elm:652`); no per-row variant exists. |

---

## 4. Data model additions (Rust)

```rust
// New, alongside the existing PR-level WeightedLocBreakdown.
#[derive(Serialize, Deserialize, Default)]
pub struct PerFileBreakdown {
    pub path: String,
    #[serde(flatten)]
    pub breakdown: WeightedLocBreakdown,
}

// On ScoringResult / WeightedLocSummary / WeightedLocInfo:
#[serde(default)]
pub per_file: Vec<PerFileBreakdown>,
```

`ScoringAccumulator` gains a parallel `per_file: HashMap<String,
ArtifactAccumulatorLite>` (`stages/mod.rs`, near the existing
`ArtifactAccumulator` field) populated at the same call sites that
currently only write the PR-level maps — `block.file_path` is already in
local scope at every one of them (§2). Steps D/D2 (pure-rename scoring,
which score a whole file as one block) map trivially to one file entry
each.

---

## 5. Phased implementation plan

Each phase independently mergeable/testable, leaving every earlier
phase's tests green — matching this repo's existing small-PR convention.

### Phase A — Per-PR charts (Elm-only)

Tasks:
1. Generalize `WeightedBreakdown.segmentsFor`/`viewChart` to accept a
   single `Row` (or its `breakdown`) instead of the aggregate list;
   replace the hardcoded `always "Merged PRs"` bin label
   (`WeightedBreakdown.elm:652`) with a PR identifier (e.g. `"PR #1234"`).
2. Switch the per-PR variant to linear scale (decided, §1) rather than
   reusing `plottedValue`'s log-scale path (`WeightedBreakdown.elm:241-246`)
   unchanged.
3. Add an expand/collapse affordance per row in `WeightedBreakdownTable.elm`
   that mounts the per-PR chart using `scoredRows`' already-live-reweighted
   data (`WeightedBreakdownTable.elm:424-434`) — no new `Msg`/data flow
   needed beyond the expand/collapse toggle itself.

Exit criteria:
- Expanding any PR row in the Weighted Change Breakdown table renders the
  same six-chart family as the aggregate gallery, scoped to that one PR.
- Dragging any Tier-1 weight slider updates an expanded PR chart with no
  visible lag, same guarantee as the existing aggregate gallery.
- `elm-test` covers `segmentsFor`'s single-row code path with at least
  one fixture per chart kind (six charts × fixture, or a shared fixture
  reused across all six — whichever keeps the suite readable).

### Phase B — Per-file weighted scoring (Rust pipeline)

Tasks:
1. Add `ScoringAccumulator.per_file` (§4) and wire it at every call site
   identified in §2/§3 (`edits.rs::score_mixed_blocks`,
   `edits.rs::score_pure_block_spans`, `content.rs::score_content_type_and_traceability`,
   plus Steps D/D2's whole-file rename scoring).
2. Propagate `per_file: Vec<PerFileBreakdown>` through `ScoringResult` →
   `WeightedLocSummary` → `WeightedLocInfo` → `Row.weighted_loc`,
   `#[serde(default)]` throughout (decided, §1).
3. New regression test (same flavor as
   `production_test_factor_away_from_default_breaks_the_sum_to_added_points_invariant`
   in `src/weighted_loc/summary/tests.rs`): assert every PR's `per_file`
   breakdowns sum back to that PR's own `WeightedLocBreakdown` totals,
   bit-for-bit.
4. **Open call to confirm before merging this phase:** since old cached
   `WeightedLocCacheEntry`s won't carry `per_file` until naturally
   rescanned (decided as acceptable in §1), decide whether that's fine
   indefinitely or whether a one-time forced rescan (via an
   `ALGORITHM_VERSION` bump, same mechanism as the Production/Test
   factor change) is wanted instead. Default assumption going into
   implementation: leave it as a lazy backfill, no version bump — flag
   here if that's wrong.

Exit criteria:
- `cargo test` green, including the new sum-reconciliation regression
  test, for PRs touching 1 file, many files, and a pure-rename-only PR
  (Steps D/D2 path).
- A synthetic fixture (same "no real client/project code" rule as every
  other golden fixture in this repo, per `ELM_FRONTEND_IMPLEMENTATION_PLAN.md`
  Phase 1 Task 5) demonstrates `per_file` entries whose summed points
  match the existing PR-level total exactly.
- JSON payload size growth measured on at least one real report (size
  before/after, not guessed) and called out in the PR description, so
  reviewers can judge whether the "always compute" tradeoff (§1) is
  acceptable in practice, not just in theory.

### Phase C — Wire per-file breakdown into the UI

Tasks:
1. Confirm which Elm module actually renders `RowType::File` rows today
   (not pinned down during scoping — first task of this phase, not a
   design decision).
2. Decode `per_file`/`PerFileBreakdown` (generated via the existing
   `elm-rs` codegen path, no hand-written decoder — same convention as
   every other wire type) and attach it to `Row.weightedLoc` wherever
   that module already reads bucket/content-type points.
3. Populate `row_builders::file_row`'s previously-hardcoded
   `weighted_loc: None` (`row_builders.rs:411`) by looking up the
   matching entry from the parent PR's `per_file` list; same for
   `ChurnFile` rows (`row_builders.rs:442`) if churn's existing UI wants
   it too (confirm with the user before extending scope here — churn
   wasn't part of the original ask).
4. Attach Phase A's per-PR chart component to each file row (same
   component, fed one file's breakdown instead of one PR's) — gated
   behind `--file-details` by construction, since that's the only place
   file rows exist at all.

Exit criteria:
- A `--file-details` report shows a weighted chart per file row,
  matching the per-PR chart's visual style.
- Live-weight slider drags update file-level charts exactly like PR-level
  ones (same `scoredRows`-derived pipeline, no separate recompute path).
- Full `cargo test`/`cargo test --features dashboard`/`elm-test` suite
  green; `docs/architecture/diagram-manifest.json` re-checked via
  `scripts/check-architecture-sync.sh` if the pipeline diagram needs an
  update for the new per-file accumulator step.
