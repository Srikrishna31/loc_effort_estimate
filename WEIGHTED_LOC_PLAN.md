# Weighted-LOC Effort Score — Design & Implementation Plan

Status: **agreed design, not yet implemented**. This document is the record of
that agreement; implementation proceeds in a later session against this plan.

## Goal

Evolve a more nuanced model for counting LOC effort than raw
`lines_added + lines_removed`, by weighting diff lines according to:

1. How *novel* a changed line actually is (brand-new logic vs. a trivial
   tweak vs. code that was merely moved/refactored elsewhere), and
2. How *intrinsically complex* the line is (a plain statement vs. a
   branching/nested conditional), independent of novelty.

Ships as a new opt-in `--weighted-loc` flag, built as a sibling to
`--line-stats`/`--file-churn`, adding an **"Effort Score"** column alongside
the existing Lines Added/Removed — purely additive; nothing existing changes
shape or meaning.

## Background signals already available in this codebase

- `--line-stats` already fetches each PR's full unified diff
  (`BitbucketClient::fetch_pr_diff`) and classifies every added/removed line
  as comment/source/blank (`comments::parse_unified_diff_line_stats`,
  `comments::styles::CommentStyleTable`). The weighted-LOC engine reuses this
  same diff fetch and the same per-language classification machinery rather
  than re-deriving it.
- `churn_stats.rs` already computes per-file churn % against pre-PR file
  size and is the structural model (doc-comment style, "stats module only
  transforms already-fetched data" convention, zero-for-untrackable rule) a
  new stats module should follow.
- `DiffstatFile.old_path` already flags renames; `ExcludeMatcher` already
  classifies test vs. production files
  (`filters::DEFAULT_TEST_FILE_PATTERNS`).

What is **not** attempted: true semantic/AST-aware refactor detection (e.g.
via tree-sitter). This model is deliberately lexical/heuristic, the same
honesty standard `churn_stats.rs` already documents for its own heuristics —
stated plainly in module docs and in the legend, not oversold given the
ISO 26262 context this tool operates in.

## 1. New dependency

Add `similar = "2"` to `Cargo.toml` — a pure-safe-Rust Myers diff crate
(compatible with this crate's `unsafe_code = "forbid"` lint) — to diff token
sequences without hand-rolling LCS/Myers.

## 2. New core module `src/weighted_loc.rs` (+ `src/weighted_loc/complexity.rs`)

### Parsing: replace blocks, not whole hunks

Walk a PR's unified diff per file (reusing the same path-stripping
conventions as `comments::parse_unified_diff_line_stats`) and group lines
into **replace blocks**: a contiguous run of `-` lines immediately followed
by a contiguous run of `+` lines, flushed on a context line, a new hunk
header, or a file boundary.

This granularity — not the whole hunk — matters: unrelated edits elsewhere
in the same hunk must not contaminate each other's similarity score, and
operating on the *concatenated token stream* of a block (not line-by-line
pairing) correctly handles line-wrap/reflow (e.g. a long call wrapped across
3 lines for a line-length limit scores as near-zero effort, not a rewrite).

### Stage 1 — per-replace-block token diff (in-place edit scoring)

- Tokenize each line (split on identifier/operator/punctuation boundaries).
- Run `similar`'s token-slice diff over the whole block's old/new
  concatenated token streams.
- Attribute each added line a `changed_fraction` (0.0–1.0): fraction of its
  tokens that are "insert" rather than "equal" in that diff.

### Stage 2 — whole-PR move detection (on leftovers only)

- Whatever Stage 1 couldn't explain as "equal" within its own block (pure
  insert/delete spans) gets nearest-neighbor matched against every other
  leftover span in the **entire PR** (any file, any block) — not just the
  same file — since "refactor into a new function" typically means code
  disappears from one file and reappears in another.
- A cheap prefilter (token-length bucket + first token) bounds the match
  cost; this only runs on the remainder Stage 1 already couldn't resolve.
- A good match (changed_fraction ≤ 0.3 at the match) ⇒ **Moved/Refactored**,
  not new. No good match anywhere ⇒ **New**.

### Discrete bucket weights (agreed defaults)

| Category | Criterion | Weight |
|---|---|---|
| No-op / formatting | in-place changed_fraction ≈ 0 | 0.0 |
| Trivial edit | in-place changed_fraction ≤ 0.2 | 0.15 |
| Minor edit | in-place changed_fraction ≤ 0.5 | 0.4 |
| Moderate edit | in-place changed_fraction ≤ 0.8 | 0.7 |
| Rewrite | in-place changed_fraction > 0.8 | 1.0 |
| Moved / Refactored | unmatched in-place, matched elsewhere in the PR | 0.2 |
| New | unmatched anywhere | 1.0 |

### Complexity multiplier (agreed defaults, orthogonal axis)

| Line shape | Multiplier |
|---|---|
| Plain statement, no control-flow keyword, ≤1 operator | ×1.0 |
| Single branch/loop construct (`if/else/for/while/case`) | ×1.3 |
| Compound condition (multiple `&&`/`\|\|`/nested brackets) or nested control flow | ×1.6 |

Via a new `ComplexityStyleTable` (in `weighted_loc/complexity.rs`) mirroring
`CommentStyleTable::built_in()`'s extension-family grouping, covering the
same language set (reuse the comment-style language set, per user decision)
— kept as its own self-contained table rather than literally sharing
`CommentStyleTable`, so the two concerns stay independently
testable/configurable (same "mirror, don't force-share" precedent as
`churn_legend` mirroring `loc_velocity_legend`).

`effort_line = bucket_weight × complexity_multiplier`, capped (e.g. at 1.6)
so a rewritten, deeply nested conditional doesn't blow out the scale
relative to everything else.

### Content-type factor

Reuse `comments::classify_line` (promoted from private to `pub(crate)`, no
behavior change) rather than re-deriving comment/blank/source
classification:

- comment line → ×0.3
- blank line → ×0.0
- source line → ×1.0

### Removed lines

Leftover (unmatched) **removed** lines — i.e. genuine deletions/cleanup, not
consumed by Stage 1/2 as the "old" side of an edit or a move — score at a
configurable `removed_line_weight` (proposed default **0.3**) × complexity ×
content-type. Removed lines that *were* matched away by Stage 1/2 are not
separately scored (avoids double-counting the same change on both sides).

### Test vs. production

Reuse the existing `test_file_patterns`/`ExcludeMatcher` classification.
`test_weight_factor` defaults to **1.0** (no behavioral difference from
production code by default), but is configurable.

### Configuration surface

All numeric knobs live in one `EffortWeights` struct with a `Default`
matching every value above, overridable via a new optional
`effort_weights:` section in `config.rs` (same override pattern as
`comment_styles:` — partial, field-by-field override, validated at load).

Public entry point:

```rust
pub(crate) fn score_pr_diff(
    diff_text: &str,
    comment_styles: &CommentStyleTable,
    complexity_styles: &ComplexityStyleTable,
    test_matcher: &ExcludeMatcher,
    weights: &EffortWeights,
) -> WeightedLocSummary // { effort_added: f64, effort_removed: f64 }
```

## 3. Wiring (mirrors `--line-stats` exactly, file by file)

- `stats.rs`: `PrDetail.weighted_loc: Option<WeightedLocSummary>`;
  `Stats.effort_added/effort_removed: f64` running totals; new
  `apply_weighted_loc(...)` mirroring `apply_line_stats` exactly; folded
  into `accumulate`.
- `fetch.rs`: new `fetch_weighted_loc(...)` mirroring `fetch_line_stats`
  exactly — fetches `client.fetch_pr_diff` (same endpoint `--line-stats`
  already uses), runs `weighted_loc::score_pr_diff` instead of
  `parse_unified_diff_line_stats`.
- `cache.rs`: new `cached_weighted_loc`/`store_cache_weighted_loc` helpers,
  mirroring the line-stats cache pattern (cache the computed summary, not
  the raw diff text).
- `cli.rs`: new `--weighted-loc` boolean flag (mirrors `--line-stats`/
  `--file-churn`), parsed/tested the same way.
- `main.rs`/`scan.rs`: thread `weighted_loc: bool` through exactly where
  `file_churn` already is — a scan phase gated by the flag, merged+closed
  scan only.
- `dashboard/refresh.rs` and the Open/WIP PR scan path: **never** compute
  this, same carried-over rule as `file_churn` (hardcoded `false`/skipped).
- `rows.rs`: `Row.effort_lines_added: Option<f64>`,
  `Row.effort_lines_removed: Option<f64>`, doc-commented like
  `comment_lines_added`.
- `row_builders.rs`: thread the two new fields through every `Row{...}`
  literal (`pr_row`, `file_row` → `None`, `summary_row` from merged `Stats`
  gated by a `weighted_loc: bool` parameter alongside the existing
  `line_stats: bool`, `module_row`/`monthly_trend_row`/`loc_velocity_row`/
  `churn_file_row`/`open_*_row` → `None`) — mechanical, same shape as the
  prior `pre_pr_lines`/`churn_pct` field additions.
- Every emitter (`table.rs`, `markdown.rs`, `html.rs`, `xlsx/mod.rs`,
  `csv.rs`) + `legend.rs`: new "Effort Score" column on
  Pr/Subtotal/Total/GrandTotal rows, shown only when
  `effort_lines_added.is_some()` — same conditional-column pattern already
  used for the comment/source/blank `--line-stats` columns.

## 4. Scope boundaries (explicit, not silently assumed)

- v1 ships the **headline rollup only** (per-PR/subtotal/total/grand_total
  effort score). No new ranked per-file breakdown section in this pass — a
  future "High-Complexity Files" ranked list (mirroring High-Churn Files) is
  a natural follow-on, not committed here.
- Double-fetching the same PR diff when both `--line-stats` and
  `--weighted-loc` are set in the same run is an accepted v1 cost (matches
  existing precedent of independent fetch phases, e.g. `--file-churn`'s own
  separate fetch despite diffstat already carrying some fields). Sharing the
  already-fetched diff text between the two flags is a later optimization,
  not blocking v1.
- Bitbucket's PR diff endpoint returns the final squashed diff only, not
  intermediate commits — code written then deleted mid-PR (WIP churn) is
  invisible to this model. Stated as an explicit, known limitation, not
  silently ignored.
- This remains lexical/heuristic scoring, not semantic/AST analysis.
- Two numeric defaults proposed without a further confirmation round
  (correctable at implementation-review time if wrong):
  `removed_line_weight = 0.3`, `test_weight_factor = 1.0`.

## 5. Tests & verification

Unit tests in `weighted_loc.rs`/`complexity.rs` covering:

- A trivial type-suffix edit (e.g. `uint32` → `uint32_t`) scores low.
- A fully rewritten line scores high (near 1.0 × complexity).
- Line-wrap/reflow (same content split across more lines) scores
  near-zero, not a rewrite.
- A cross-file extract-method move scores as Moved, not New.
- A pure-formatting-only hunk (e.g. reindentation with identical tokens)
  scores 0.
- Blank/comment lines score low regardless of novelty.
- A line with branching/boolean-operator content scores higher than an
  equivalent flat statement, independent of novelty.
- A pure deletion (unmatched removed line) scores at `removed_line_weight`.

Plus mechanical wiring tests following this codebase's existing
conventions: CLI flag parsing (`cli.rs`), config override loading
(`config.rs`), row-builder field threading (`row_builders.rs`), and each
emitter's new column presence/absence (table/markdown/html/xlsx/csv).

Finish with the same verification gate used for every prior feature in this
codebase: `cargo build --all-features`, `cargo test --all-features`,
`cargo clippy --all-features --all-targets` — all clean before considering
the feature done.
