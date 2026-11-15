# Data Structure Decomposition — Findings & Implementation Plan

Status: **findings agreed, implementation not yet started**. This document is
the record of the audit and the proposed plan; work proceeds in a later
session, struct by struct, with explicit go-ahead before each one.

## Goal

Audit the codebase for large, flat data structures that bundle multiple
unrelated concerns into one struct, and break them into smaller, composable
sub-structures — without changing external behavior (wire format, CLI
surface, DB schema) unless explicitly noted.

## Why this matters here

The repeated anti-pattern found across the codebase is a single struct used
as a universal "bag of optional fields" for several logically distinct row
or config types (e.g. one `Row` struct with ~130 possible field slots across
`RowType::Pr`, `::Module`, `::MonthlyTrend`, `::LocVelocity`, `::ChurnFile`,
of which any single instance populates roughly 10–20%). This makes it hard to
tell, from the type alone, which fields are meaningful together, and it
pushes validation/construction logic to rely on convention (`Option::None`)
rather than the type system.

## Methodology

Five parallel read-only reviews covered every `.rs` file under `src/`
(excluding `*tests.rs`/fixtures), grouped by subsystem:

1. `weighted_loc/*` — scoring engine (types, diff blocks, move detection,
   edit scoring, complexity, classify, traceability, summary pipeline).
2. `emit/*` — CSV/HTML/Markdown/XLSX/legend/chart renderers.
3. Ingestion layer — `cache.rs`, `config.rs`, `fetch.rs`, `scan.rs`,
   `pr_state.rs`, `resolve_users.rs`, `filters.rs`, `bitbucket/*`.
4. Reporting layer — `rows.rs`, `row_builders.rs`, `build_rows.rs`,
   `module_stats.rs`, `churn_stats.rs`, `loc_velocity_stats.rs`,
   `monthly_stats.rs`, `open_rows.rs`, `stats.rs`, `summarize.rs`, `cli.rs`.
5. `dashboard/*` + `comments/*` — server/store state, comment-style line
   stats.

Candidates were filtered to structs with roughly 8+ fields, or fewer fields
where the grouping was unusually messy (mixed config/runtime-state, or
verbatim-duplicated field sets across two structs).

## Findings

### Tier 1 — biggest payoff

#### 1. `Row` — `src/rows.rs:82` — ~55–68 fields (field count varies by
build feature flags across the three independent scans; this is the single
largest struct in the codebase)

The universal output row for every `RowType` — PR rows, file-detail rows,
subtotal/grand-total rows, Module rows, MonthlyTrend rows, LocVelocity rows,
ChurnFile rows, weighted-loc rows. The vast majority of fields are
`Option<T>` and are `None` for every row type except the one or two they
belong to — effectively a discriminated union implemented as a flat struct.

Suggested split:

| Sub-struct | Fields |
|---|---|
| `PrIdentity` | `row_type`, `user`, `repo`, `pr_id`, `title`, `created_on`, `merged_on`, `pr_state`, `pr_url`, `prs` |
| `LineCounts` | `lines_added/removed/net/total_change`, `lines_added/removed_new`, `lines_added/removed_modified`, `lines_added/removed_test`, `lines_added/removed_production`, `comment/source/blank_lines_added/removed` |
| `SummaryTotals` | `delivered_prs/added/removed/net/total_change`, `closed_prs/added/removed/net/total_change` |
| `RowPayload` (enum, one variant per `RowType`) | `File { file_path, file_status }` · `Module { module, module_prs, module_file_count, module_delivered_*, module_closed_*, module_no_activity }` · `MonthlyTrend { month, monthly_opened_prs, monthly_merged_prs }` · `LocVelocity { bucket, bucket_lines_added/removed, bucket_prs_opened/merged }` · `Churn { pre_pr_lines, churn_pct }` · `WeightedLoc { weighted_points_added/removed, weighted_loc_status, weighted_loc_breakdown }` |

Result shape: `Row { identity: PrIdentity, counts: LineCounts, summary: Option<SummaryTotals>, payload: Option<RowPayload> }`. This is the highest-value change — it eliminates 50+ structurally-`None` fields per row instance — but it is also the one every emitter (CSV/HTML/Markdown/XLSX) and `row_builders.rs`/`build_rows.rs` read from, so it should land *after* its upstream feeders (#2, #6 below) are already split, to avoid re-touching the same call sites twice.

#### 2. `EffortWeights` (`weighted_loc/types.rs:22`) and `EffortWeightsOverride` (`weighted_loc/types.rs:217`) — 27 fields each

Flat config for every tunable weight across all 3 scoring stages plus
content-type factors and traceability. The source already has `// Stage 1` /
`// Stage 2` / `// Stage 3` / `// Content-type factors` / `// Traceability`
comment dividers — a de-facto schema for the split below.

| Sub-struct | Fields |
|---|---|
| `BucketWeights` | `bucket_formatting`, `bucket_low`, `bucket_medium_low`, `bucket_medium_high`, `bucket_high`, `bucket_move`, `bucket_new` |
| `EditThresholds` | `threshold_low`, `threshold_medium_low`, `threshold_medium_high` |
| `MoveDetectParams` | `move_match_threshold`, `move_min_tokens`, `move_min_distinct_tokens`, `move_candidate_budget` |
| `ComplexityWeights` | `complexity_plain`, `complexity_branch`, `complexity_nested`, `complexity_cap`, `tokens_per_unit` |
| `ContentFactors` | `factor_production`, `factor_test`, `factor_comment`, `factor_doc`, `factor_blank`, `removed_content_weight` |
| `TraceabilityConfig` | `traceability_weight`, `traceability_tag_patterns` |

`EffortWeights` becomes a thin aggregate of these 6 sub-structs; `validate()` splits cleanly across the same boundaries. `EffortWeightsOverride` mirrors the split (one `Option<SubStruct>` per group, or full sub-structs with per-field `Option`s inside); `apply_to`'s 27-field unwrap-or chain becomes ~6 short calls.

#### 3. `Args` (CLI) — `src/cli.rs:98` — ~22 fields (24 counting dashboard-feature-gated ones)

Flat `clap::Parser` struct mixing connection/config flags, date filters,
output flags, opt-in feature toggles, and verbosity.

| Sub-struct (`#[command(flatten)]`) | Fields |
|---|---|
| `ConnectionArgs` | `config`, `cache`, `repo_concurrency` |
| `FilterArgs` | `since`, `until`, `exclude`, `test_pattern`, `dest_branch` |
| `OutputArgs` | `outfile`, `charts`, `bucket` |
| `FeatureFlags` | `file_details`, `line_stats`, `file_churn`, `weighted_loc`, `weighted_loc_detail`, `no_module_summary`, `no_open_prs` |
| `DiscoveryArgs` | `list_members`, `filter` |
| `VerbosityArgs` | `quiet`, `verbose` |

Clap supports `#[command(flatten)]` on sub-structs natively — this is a zero
CLI-surface-visible-change refactor (same flags, same help text, same
parsing), purely internal.

### Tier 2 — clear, contained wins

#### 4. `WeightedLocSummary` — `weighted_loc/types.rs:549` — ~14–15 fields
Mixes scoring result, raw counts/operational metadata, and provenance.
Split: `ScoringResult` (`added_points`, `removed_points`, `by_category`,
`by_artifact`) · `ScoringProvenance` (`comparison`, `algorithm_version`,
`config_fingerprint`, `evidence`) · `ScoringMetadata` (`raw_counts`,
`moved_lines`, `pr_touched_lines`, `baseline_scope`, `completeness`,
`excluded_counts`, `limitations`).

#### 5. `WeightedLocBreakdown` — `src/rows.rs:307` — 17 fields
Two independent taxonomies (novelty buckets vs. artifact categories) fused
flat, with the rollup duplicated as the first two fields. Split:
`WlbRollup` (`added_points`, `removed_points`) · `NoveltyBucketPoints`
(`formatting/low/medium_low/medium_high/high/move/new_points`) ·
`ArtifactPoints` (`production/test/comment/doc/traceability_points`) ·
`MoveStats` (`moved_lines`, `pr_touched_lines`). Mirrors the two maps already
typed separately inside `WeightedLocSummary` (#4) — do this split in lockstep
with #4.

#### 6. `Stats` — `src/stats.rs:45` — 19 fields
Per-user/repo running totals, written to by three independent
`apply_diffstat`/`apply_line_stats`/`apply_weighted_loc` functions. Split:
`RawLineCounts` (diffstat counters) · `LineStatsCounts` (comment/source/blank
added/removed) · `WeightedLocTotals` (`weighted_points_added/removed`). Each
`apply_*` function then writes to exactly one sub-struct.

#### 7. `PrDetail` — `src/stats.rs:12` — 17 fields
Identity/metadata fused with diff counts and two already-optional scoring
payloads. Split: `PrMeta` (`id`, `title`, `merged_on`, `created_on`, `state`,
`dest_commit_hash`, `url`) · `PrDiffCounts` (the 10 added/removed/new/
modified/test/production counters + `files`); keep `line_stats`/
`weighted_loc` as-is (already `Option<_>`).

#### 8. `DiffstatSummary` — `src/summarize.rs:12` — 10–11 fields
Module doc already states "the new-vs-modified split and the test-vs-
production split are orthogonal classifiers" — practically names the split
itself. `DiffstatTotals` (`added`, `removed`) · `NewVsModifiedSplit` ·
`TestVsProductionSplit` · keep `files` at the top level.

#### 9. `DashboardPrRow` (`dashboard/store.rs:64`, 17 fields) + `PrRecord` (`dashboard/store.rs:26`, 10 fields)
Read model and write model duplicate ~9 of the same field names. Shared
`PrIdentity` (`workspace`/`repo`, `pr_id`, `user_name`, `title`, `pr_url`) +
`PrLifecycle` (`created_on`, `pr_state`, `updated_on`) embedded in both;
`DashboardPrRow` additionally carries `PrLocStats` and `PrOverlay`
(`status_text`, `status_color`, `remarks`, `override_updated_by`,
`override_updated_at`); `PrRecord` additionally carries `PrScanMeta`
(`lines_added`, `lines_removed`, `scanned_at`).

#### 10. `Config` — `src/config.rs:10` — 11 fields
Mirrors the `Args` split (#3) so the YAML config path and CLI path agree:
`ScopeConfig` (`workspace`, `repos`, `users`, `since`, `until`) ·
`FilterConfig` (`exclude_patterns`, `test_file_patterns`,
`dest_branch_patterns`) · `OutputConfig` (`comment_styles`, `modules`,
`effort_weights`).

#### 11. `LineStatsFile` (`comments/mod.rs:15`) + `LineStatsSummary` (`comments/mod.rs:206`)
Pure dedup: both declare the same 6 i64 counters
(comment/source/blank added/removed) verbatim. Extract one `LineCounts`
struct; `LineStatsFile` becomes `{ path, counts: LineCounts }`;
`LineStatsSummary` becomes an alias/newtype of `LineCounts`. Zero behavior
change, immediately reusable inside `Stats` (#6) too.

#### 12. `ModuleSummaryEntry` — `src/emit/shared.rs:324` — 11 fields
Parallel `delivered_*`/`closed_*` 4-field groups fused with metadata. Split:
`ModuleMeta` (`module`, `no_activity`) · `ModuleDeliveredStats` ·
`ModuleClosedStats`. The untyped 9-tuple grand-total accumulator in
`module_summary_rows` (line ~369, index arithmetic `grand.0 += …` through
`grand.8`) should become two typed accumulators in the same pass.

#### 13. `delivered_summary_rows` anonymous 13-tuple — `src/emit/shared.rs:491`
Lint-suppressed (`#[allow(clippy::type_complexity)]`), destructured
positionally at every call site. Split into `DeliveredSummaryEntry`
(the 8 visible-column fields incl. `avg_per_pr`) + `DeliveredChartExtras`
(3 chart-only fields: `new_lines_added`, `modified_lines_added`,
`total_effort_change`). Removes the lint suppression entirely.

### Tier 3 — smaller / pipeline-internal, opportunistic

| Struct | Location | Fields | Split |
|---|---|---|---|
| `ScoringAccumulator` | `summary/stages/mod.rs:156` | 9 | `ScoreTotals` / `ArtifactAccumulator` / `MoveAndDiagAccumulator` |
| `PreparedBlocks` | `summary/stages/mod.rs:36` | 7 | `ParsedInput` / `Stage1Blocks` / `Stage2Spans` — maps 1:1 to pipeline Steps 3/4/5 |
| `ChangeUnit` | `edit_score.rs:29` | 6 | `BlockScore` (semantic result) / `LeftoverIndexes` (Stage 2 input) — boundary already named in doc comments |
| `AppState` | `dashboard/server.rs:46` | 6 | `DbContext` (`pool`, `workspace`) / `ScanContext` (`config`, `client`, `scan`) / `SecurityConfig` (`api_token`) |
| `ScanStatus` | `dashboard/refresh.rs:172` | 6 | `ScanRunState` (`running`, `started_at`) / `ScanLastResult` (`finished_at`, `last_result`, `last_pr_count`, `last_error`) |
| `MatchedPr` | `pr_state.rs:46` | 7 | `PrMeta` (identity/timeline) / `CommitRefs` (hashes used only by churn/weighted-loc fetch) |
| `WeightedLocDetailRecord` | `weighted_loc_detail.rs:17` | 7 | Not a split — reuse `PrMeta` from #7 by reference instead of re-declaring 6 identity fields |
| `CoefficientsTable` | `emit/legend.rs:531` | 4 (untyped `Vec<Vec<String>>` rows) | Add a `CoefficientRow` newtype or explicit per-table row structs for column-count safety |

### Explicitly reviewed and skipped (already coherent)
`ComplexityResult` (complexity.rs:152), `ChangeEvidence` (types.rs:489),
`ScoredBlock` (edit_score.rs:74), `TagMatch`/`TraceabilityOccurrence`
(traceability.rs:80/138) — all below threshold with tightly-coupled,
same-concern fields. `src/emit/xlsx/mod.rs` (84 KB) defines **zero**
structs — it's procedural `rust_xlsxwriter` construction code, not a
decomposition candidate itself (though it is the heaviest consumer of
`Row`/`WeightedLocBreakdown`/`ModuleSummaryEntry`, so it has the most call
sites to update once those move).

## Implementation plan

Each struct is its own change: split definition, update all constructors and
field accesses, keep `serde`/`sqlx::FromRow`/`clap` derives working (via
`#[serde(flatten)]` / embedding / `#[command(flatten)]` as appropriate), run
`cargo build` + full `cargo test` + `cargo clippy -- -D warnings` +
`rustfmt --check` on touched files, then stop for review before the next
struct. No `git add -A`; explicit file lists only; no commit without
go-ahead, matching this repo's established working agreement.

Proposed order (dependency-ordered — each step's output feeds the next, so
earlier steps avoid re-touching call sites that a later step would also
touch):

1. **`EffortWeights` / `EffortWeightsOverride`** (#2) — self-contained within
   `weighted_loc/types.rs`, no external callers beyond config loading and the
   scoring stages; good first change to validate the approach.
2. **`WeightedLocSummary`** (#4) → **`WeightedLocBreakdown`** (#5) — do
   together since they mirror each other's two maps.
3. **`Stats`** (#6) → **`PrDetail`** (#7) — evolve together in `stats.rs`.
4. **`DiffstatSummary`** (#8) — self-contained in `summarize.rs`.
5. **`LineStatsFile`/`LineStatsSummary`** dedup (#11) — pure mechanical,
   low risk, can be slotted in anywhere.
6. **`Row`** (#1) — the biggest and most pervasive; do this once its
   feeders (steps 2–5) are already split, so `row_builders.rs`/`build_rows.rs`
   are updated once, not twice.
7. **`ModuleSummaryEntry`** (#12) → **`delivered_summary_rows` tuple** (#13)
   — emit-layer cleanup, naturally follows once `Row` has settled.
8. **`Args`** (#3) → **`Config`** (#10) — do together so CLI and YAML config
   carry matching logical groupings.
9. **`DashboardPrRow`/`PrRecord`** (#9) — dashboard feature, independent of
   the above; can be done in parallel with steps 1–8 if preferred.
10. **Tier 3 items** — opportunistic, pick off individually as encountered;
    no required order between them.

## Risks / cross-cutting concerns to watch per step

- **Serialization shape**: splitting a struct with `#[serde(flatten)]` on
  sub-structs preserves today's flat JSON/CSV/XLSX column shape; verify with
  existing golden-file/snapshot tests (`emit/*/tests.rs`,
  `emit/test_fixtures.rs`) before and after each step.
- **`sqlx::FromRow`** (`dashboard/store.rs`): embedding sub-structs under a
  derive may require manual `FromRow` impls instead of the derive macro,
  since `sqlx`'s derive doesn't flatten nested structs for row-mapping by
  default — confirm before step 9.
- **`clap` flatten** (`cli.rs`): verify `--help` output and arg parsing are
  byte-identical before/after via existing CLI tests, if any, or a manual
  `--help` diff.
- **Rustfmt drift**: this repo has a known no-pinned-rustfmt-version drift
  issue (see prior session); keep each step's diff scoped to intentional
  changes only, same discipline as the tokenizer refactor.

## Open questions for user sign-off

1. Confirm the proposed order above, or reprioritize (e.g. tackle `Row`
   first despite being the largest, since it's the most-cited pain point).
2. For `EffortWeightsOverride`/`Args`/`Config`: confirm whether nested
   `Option<SubStruct>` (one flag for "did the user override this whole
   group") or per-field `Option`s inside full sub-structs (today's
   granularity, preserved) is preferred.
3. Confirm whether JSON/YAML/CSV output shape must stay byte-identical
   (implying `#[serde(flatten)]` everywhere) or whether this is a chance to
   also nest the *output* shape (a breaking change for any downstream
   consumer of `bb_loc_report.json`/dashboard API).
