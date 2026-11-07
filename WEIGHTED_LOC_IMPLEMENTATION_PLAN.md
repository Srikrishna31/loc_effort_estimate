# Weighted-LOC Effort Score — Detailed Implementation Plan

Implements the design agreed in `WEIGHTED_LOC_PLAN_UPDATED.md` (the binding
spec — read it first; this document does not restate its rationale, only
how to build it). Grounded against the actual repository as it stands today
(file/line anchors below were re-read this session, not assumed).

Status: **plan only, nothing implemented.** Numeric defaults throughout are
the design doc's experimental coefficients, not re-derived here.

## How to use this document

Each phase is a separately buildable, separately testable increment: `cargo
build --all-features && cargo test --all-features && cargo clippy
--all-features --all-targets` must stay clean at the end of every phase, not
just at the end of the whole feature. Phases are ordered so each only
depends on earlier ones. Do not start wiring (Phase 10) before the scoring
core (Phases 2–8) has its own unit tests passing — the design doc's test
list is large specifically so correctness is established before anything
touches `Stats`/rows/emitters.

## Phase 0 — Groundwork and verification

Tasks:
1. Add `similar = "2"` to `Cargo.toml:6-22`'s `[dependencies]` block (next
   to `globset`, alphabetical). Run `cargo build` once to resolve/lock it;
   check `cargo tree` for any transitive `unsafe` crate the
   `unsafe_code = "forbid"` lint (`Cargo.toml:31`) wouldn't itself catch
   (that lint only covers this crate's own code). Record the resolved
   version and licence in a short note in this repo (e.g. a comment in
   `weighted_loc/mod.rs`'s module doc), not a new file.
2. Inspect `src/bitbucket/mod.rs` and `prs.rs:128` (`fetch_pr_diff`) to
   confirm which Bitbucket edition/base URL this tool talks to (Cloud vs
   Data Center) and what comparison semantics the `.../diff` endpoint
   actually uses today (direct vs merge-base/`topic`). Pin this in the
   connector (a doc comment plus, if Cloud, an explicit `topic=true`
   query param already present or added) rather than asserting it in the
   scoring module. This decides what "frozen comparison identity" Phase 9
   can actually record.
3. Introduce the version/model identifiers now, before any scoring code
   exists, so nothing is ever written un-versioned:
   ```rust
   // weighted_loc/version.rs
   pub(crate) const MODEL_ID: &str = "weighted_change_v1";
   pub(crate) const ALGORITHM_VERSION: u32 = 1;
   ```
   Bump `ALGORITHM_VERSION` any time Phase 2–8 scoring semantics change
   after this lands; `Phase 10`'s cache key depends on it.

Exit criteria: `similar` builds cleanly under existing lints; Bitbucket
comparison semantics documented; version constants exist and are imported
nowhere yet (dead_code allowed temporarily, or gate behind `#[allow(dead_code)]`
until Phase 1 starts consuming them).

## Phase 1 — Core types and config surface (no scoring behavior yet)

New module tree:
```
src/weighted_loc/
  mod.rs            // public entry point, re-exports
  version.rs         // Phase 0
  types.rs          // EffortWeights, DiffAnalysisInput, WeightedLocSummary, WeightedLocError
```
(submodules for tokenize/classify/diff_blocks/edit_score/move_detect/
complexity/traceability/summary are added in their own phases below, so
each PR-sized increment only adds the files it needs).

`types.rs` — define now, fill in behavior later:

```rust
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct EffortWeights {
    // Stage 1 bucket weights (design doc §"Discrete bucket weights")
    pub bucket_formatting: f64,      // 0.0
    pub bucket_low: f64,             // 0.15
    pub bucket_medium_low: f64,      // 0.4
    pub bucket_medium_high: f64,     // 0.7
    pub bucket_high: f64,            // 1.0
    pub bucket_move: f64,            // 0.2
    pub bucket_new: f64,             // 1.0
    // thresholds (edit_fraction upper bounds for low/medium_low/medium_high)
    pub threshold_low: f64,          // 0.2
    pub threshold_medium_low: f64,   // 0.5
    pub threshold_medium_high: f64,  // 0.8
    // Stage 2 move detection
    pub move_match_threshold: f64,   // 0.3
    pub move_min_tokens: usize,      // 10
    pub move_min_distinct_tokens: usize, // 3
    pub move_candidate_budget: u64,  // matching work-unit cap, Phase 5
    // Stage 3 complexity
    pub complexity_plain: f64,       // 1.0
    pub complexity_branch: f64,      // 1.3
    pub complexity_nested: f64,      // 1.6
    pub complexity_cap: f64,         // 1.6
    // size unit
    pub tokens_per_unit: f64,        // 10.0
    // content-type factors
    pub factor_production: f64,      // 1.0
    pub factor_test: f64,            // 1.0 (test_weight_factor)
    pub factor_comment: f64,         // 1.0 (NOT 0.3 -- design doc explicitly removes the old blanket 0.3)
    pub factor_doc: f64,             // 1.0 (doxygen/docstring)
    pub factor_blank: f64,           // 0.0
    pub removed_content_weight: f64, // 0.3 (legacy-named removed_line_weight in older notes)
    // traceability
    pub traceability_weight: f64,    // 1.0 per occurrence
    pub traceability_tag_patterns: Vec<String>, // user-configured, no built-in default
}
impl Default for EffortWeights { /* all values above */ }
impl EffortWeights {
    pub fn validate(&self) -> Result<(), String> { /* finite, >=0, fractions in [0,1], thresholds ordered, tokens_per_unit>0, move_candidate_budget>0 */ }
}
```

Config wiring (`config.rs:8-50`, same shape as `comment_styles` at
`config.rs:37-38` and its `validate()` call-site at `config.rs:65-69`):
```rust
#[serde(default)]
pub effort_weights: Option<EffortWeightsOverride>, // partial override, merged onto EffortWeights::default()
```
`EffortWeightsOverride` mirrors `CommentStyleOverride` (`comments/styles.rs:43-50`):
every field `Option<T>`, `#[serde(deny_unknown_fields)]`, a `validate()` that
checks only the fields actually set, and an `apply_to(EffortWeights) ->
EffortWeights` merge function. Call `validate()` from `load_config`
(`config.rs:65-69`) the same way `comment_styles` entries are validated today.

`DiffAnalysisInput` (consumed in Phase 4+, assembled in Phase 10):
```rust
pub(crate) struct DiffAnalysisInput {
    pub diff_text: String,
    pub workspace: String,
    pub repo: String,
    pub pr_id: u64,
    pub source_commit_hash: String,
    pub dest_commit_hash: String,       // == MatchedPr::dest_commit_hash, stats.rs:21
    pub comparison_mode: ComparisonMode, // DirectDiff | MergeBase
    pub original_snapshots: HashMap<String, Option<String>>, // path -> full file content, Phase 9
    pub completeness: InputCompleteness, // truncated/paginated/fetch-failed flags
}
pub(crate) enum ComparisonMode { DirectDiff, MergeBase }
```

`WeightedLocSummary`/`WeightedLocError` (consumed by `stats.rs` in Phase 10):
sketch the full field list from the design doc's "Public entry point and
explainability" section now, even though most fields stay unused until
their producing phase lands (`#[allow(dead_code)]` is fine short-term, but
prefer building summary incrementally field group by field group alongside
Phases 4-8 so nothing sits unused for long).

CLI (`cli.rs`, next to the existing boolean flags — check for a sibling
`--file-churn` flag definition and copy its exact attribute shape):
```rust
/// opt-in: fetch each matched PR's diff and compute a lexical/heuristic
/// "Weighted Change Score" (see WEIGHTED_LOC_PLAN_UPDATED.md) -- NOT a
/// calibrated effort-hours estimate.
#[arg(long)]
pub weighted_loc: bool,
```

Tests this phase: `EffortWeights::default().validate()` passes;
out-of-range override values rejected with field name in the error message
(mirrors `comment_styles.{key}: ...` message shape at `config.rs:67`);
config round-trip with/without `effort_weights:` section; CLI flag parses
true/false/absent.

Exit criteria: new module compiles, zero behavior change to existing
commands, new config section optional and backward compatible (existing
`report_settings.yaml` files with no `effort_weights:` key still load).

## Phase 2 — Tokenization and content classification

Files: `weighted_loc/tokenize.rs`, `weighted_loc/classify.rs`.

### Tokenizer

One function per supported language family, dispatched by the same
extension-family grouping `CommentStyleTable::built_in()` already uses
(`comments/styles.rs:88-106`) — do not invent a second extension table;
`ComplexityStyleTable` (Phase 6) reuses the identical grouping logic,
refactor the extension-to-family lookup into a small shared helper if it
turns out to be copy-pasted three times.

```rust
pub(crate) enum Lang { C, Python, Other }
pub(crate) fn lang_for_path(path: &str) -> Lang;
pub(crate) fn tokenize(line_or_block: &str, lang: Lang) -> Vec<Token>;
pub(crate) struct Token { pub text: String, pub kind: TokenKind, pub line_offset: usize }
pub(crate) enum TokenKind { Identifier, Keyword, Operator, Literal, Punctuation, Structural /* Python INDENT/DEDENT/NEWLINE */ }
```

C/C++: split on identifier runs (`[A-Za-z_][A-Za-z0-9_]*`), numeric
literals (including suffixes like `u`/`UL`/`f` as part of the literal
token, so `uint32`→`uint32_t` is a single-identifier-token change, not two
tokens becoming three), string/char literals (including raw strings
`R"(...)"`, consumed whole as one literal token so content inside never
leaks into control-flow keyword matching), `//` and `/* */` comments
excluded from the *source* token stream entirely (classified separately —
see below), operators greedily matched longest-first (`<<=` before `<<`
before `<`), preprocessor lines (`#if`/`#define`/...) kept as a distinct
`Structural`-ish marker token so they don't get misread as C statements,
and a trailing `\` line-continuation treated as "this line and the next
are one logical unit" (join before tokenizing, do not emit a token for the
backslash itself).

Python: identifiers/keywords/operators same general shape; `and`/`or`/`not`
are plain keyword tokens, *not* mapped onto C's `&&`/`||`/`!` — Phase 6
must look them up in a Python-specific operator set. Indentation handling
is the hard part and is explicitly **approximate** (documented limitation,
not a real Python lexer): track each physical line's leading-whitespace
width; emit a synthetic `Structural` `INDENT`/`DEDENT` token when width
increases/decreases versus the previous *logical* line (a continuation
line inside unbalanced brackets or a backslash-continued line does not
count as a new logical line and must not emit spurious tokens). Triple-
quoted strings are consumed whole as one literal token, including any
indentation-looking whitespace inside them (never reinterpreted as
layout).

### Content classification (per physical line / span)

Extend, don't replace, `comments::classify_line` (`comments/mod.rs:35-68`):
promote it to `pub(crate)` (it's already effectively `fn` private to the
crate module, just needs the visibility keyword and an export in
`comments/mod.rs`) and reuse its `LineKind`/in-block-comment state machine
as the base. Layer on top, in `classify.rs`:

- `DocComment` detection: a C/C++ comment span is additionally tagged
  `is_doxygen: bool` when it starts with `/**`, `/*!`, or a line-prefix
  run of `///`/`//!`, or contains a recognized tag (`@param`, `@brief`,
  `@return`, `\param`, ...). Plain `//`/`/* */` comments stay
  `Comment { is_doxygen: false }`.
- Python docstring detection: a triple-quoted string literal is tagged
  `DocString { confidence: Confirmed | Uncertain }` — `Confirmed` only
  when it is lexically the first statement of a module/class/function
  body (requires the Phase-2 Python tokenizer's logical-line/INDENT
  tracking to know "first statement of a block"); every other
  triple-quoted string is `Uncertain` and scored as ordinary string
  content, never silently promoted to documentation.
- Keyword-in-string/comment exclusion falls out for free here: Phase 6's
  complexity scan only looks at spans tagged `Source`, never `Comment`/
  `DocComment`/`DocString`/literal-token spans.

Tests (from the design doc's test list, implement these literally):
type-suffix single-identifier-token diff; raw/multiline string handling;
preprocessor/line-continuation; hunk starting mid-multiline-comment with
insufficient context → explicit "uncertain" result, not a guess; mixed
source+comment on one physical line gets one documented physical-line
classification while span-level data keeps both; Doxygen block tagged
separately from plain comments; confirmed vs uncertain Python docstring;
keyword inside a string/comment never counted as source.

## Phase 3 — Replace-block diff parser

File: `weighted_loc/diff_blocks.rs`.

Walk `diff_text` reusing the exact per-file/hunk boundary and path-
stripping conventions already in `parse_unified_diff_line_stats`
(`comments/mod.rs:95-136`, in particular `strip_diff_path_prefix` at
`comments/mod.rs:74-83` — reuse that function directly, don't reimplement
it). Within one file's hunks, instead of per-line classification, group
adjacent `-`-run then `+`-run pairs into:

```rust
pub(crate) struct ReplaceBlock {
    pub file_path: String,
    pub old_range: (u32, u32), // 1-based inclusive line numbers in the old file, from the @@ header
    pub new_range: (u32, u32),
    pub old_text: String,      // concatenated old-side lines, newline-joined
    pub new_text: String,
    pub needs_context: bool,   // true if the block starts without enough preceding context to know in-comment/in-string state confidently
}
```

Flush the current block on: a context line (` ` prefix), a new `@@` hunk
header, or a `diff --git`/file-boundary line — matching the existing
flush-on-`diff --git` pattern at `comments/mod.rs:116-126`. Explicitly
branch on, rather than fall through into "source": `\ No newline at end of
file` markers, `rename from`/`rename to`/`old mode`/`new mode` header
lines (content-free rename, zero blocks, let Stage 1/2 see nothing to
score), `Binary files ... differ` (skip the whole file, record it in
`WeightedLocSummary`'s excluded-counts rather than silently dropping it),
and `--- /dev/null` / `+++ /dev/null` (new-file / deleted-file — produces
a block with an empty old/new side respectively, which Phase 4 must route
straight to Stage 2 as a pure insertion/deletion rather than attempting an
edit_fraction on an empty pair).

Tests: multi-hunk single file keeps blocks independent (an edit in hunk 1
must not contaminate hunk 2's token diff — this is the core reason blocks,
not whole hunks, are the unit); reflow-only hunk (same tokens, rewrapped
line count) produces one block whose `old_text`/`new_text` differ only in
newline positions; binary file recorded as excluded, not scored; rename-
only header produces zero blocks; new file → one block, empty `old_text`;
deleted file → one block, empty `new_text`; hunk opening mid multi-line
comment sets `needs_context: true`.

## Phase 4 — Stage 1: in-place edit scoring

File: `weighted_loc/edit_score.rs`.

```rust
pub(crate) struct ChangeUnit {
    pub category: Bucket,           // Formatting | Low | MediumLow | MediumHigh | High | pending-for-stage-2
    pub edit_fraction: f64,
    pub size_units: f64,
    pub old_tokens_consumed: Vec<TokenId>, // so Stage 2 never reuses them
    pub new_tokens_leftover: Vec<TokenId>, // pure-insert remainder, if any, for Stage 2
    pub old_tokens_leftover: Vec<TokenId>, // pure-delete remainder, if any, for Stage 2
}
```

Per `ReplaceBlock`: tokenize `old_text`/`new_text` with Phase 2's
tokenizer, run `similar::capture_diff_slices` (Myers) over the two token
slices, walk the resulting `DiffOp`s to get `inserted_tokens`,
`deleted_tokens`, `equal_tokens` counts *and* which concrete tokens they
are (needed for the "critical correction" case and for Stage 2 leftovers).

```text
edit_fraction = (inserted_tokens + deleted_tokens) / (old_token_count + new_token_count)
```
guard `old_token_count + new_token_count == 0` (shouldn't happen for a
non-empty block, but defensive) by routing to "no content, skip".

Empty-pair routing: if `old_text` is empty (pure addition) or `new_text`
is empty (pure deletion), do **not** compute `edit_fraction` here at all —
emit the whole new/old token run as a `new_tokens_leftover`/
`old_tokens_leftover` and let Phase 5 decide New vs Moved. This is the
"pure insertions/deletions are routed through Stage 2 before final
classification" rule.

Critical correction (`return enabled && healthy;` → `return enabled;`):
when `inserted_tokens == 0 but deleted_tokens > 0` inside a non-empty-pair
replace block, the block is **not** formatting-only. Verify this falls out
automatically from the `edit_fraction` formula (deleted_tokens contributes
to the numerator regardless of inserted_tokens — it does), and add the
literal test case from the design doc to pin it down. Mark the deleted
tokens as `old_tokens_consumed` here (already attributed to this
replacement), not emitted as a leftover, so Stage 2 can never double-count
them as an independent deletion.

Formatting-only: compare *normalized* token streams for equality (strip
only whitespace-run tokens / insignificant structural tokens per Phase
2's rules) **and** require `!needs_context` from Phase 3. If
`needs_context` is true, do not claim formatting-only even if the raw
comparison looks equal — label the block's normalization outcome
"uncertain" in its evidence rather than asserting zero change.

Bucket thresholds (straight lookup against `EffortWeights`'
`threshold_low`/`threshold_medium_low`/`threshold_medium_high`):
```text
edit_fraction == 0.0                      -> Formatting (0.0)
0.0 < edit_fraction <= threshold_low        -> Low (0.15)
<= threshold_medium_low                     -> MediumLow (0.4)
<= threshold_medium_high                    -> MediumHigh (0.7)
> threshold_medium_high                     -> High (1.0)
```

Size units:
```text
size_units = max(old_scored_tokens, new_scored_tokens) / tokens_per_unit
```
where `*_scored_tokens` excludes tokens Phase 2 marked purely
layout/insignificant, but **retains** a Python INDENT/DEDENT token when it
represents a real statement-grouping change (not a reflow) — this is the
one place a `Structural` token contributes to size; plumb a
`significant: bool` flag onto `Structural` tokens in Phase 2 rather than
re-deriving it here.

Tests: every bucket boundary (`edit_fraction` exactly at 0.2/0.5/0.8);
reflow invariance (two blocks with identical tokens, different line
wrapping, same `size_units` and same bucket); the boolean-deletion
critical-correction case; Python indentation-changes-grouping case keeps
nonzero `size_units`; empty-pair blocks produce no `ChangeUnit` directly
(pure leftovers only).

## Phase 5 — Stage 2: whole-PR move detection

File: `weighted_loc/move_detect.rs`.

Input: every block's `old_tokens_leftover`/`new_tokens_leftover` from
Phase 4, across **every file in the PR**, collected into one flat list of
`LeftoverSpan { origin: OldOrNew, file_path, tokens: Vec<Token>, block_id }`.

Pipeline:
1. **Minimum span filter**: drop (mark `unmatched`, not silently discarded
   — keep in the summary's excluded/too-small bucket) any span with fewer
   than `move_min_tokens` substantive tokens or fewer than
   `move_min_distinct_tokens` distinct substantive token *values*;
   `Structural` Python tokens never count toward either minimum.
2. **Exact-match index**: hash each remaining old-side span's normalized
   token sequence; look up new-side spans with the same hash first (O(n)
   candidate generation) — label a hit here `exact_move` directly,
   `edit_fraction = 0.0` by construction.
3. **Approximate candidates**: for spans without an exact hit, bucket by
   `(token_count_bucket, fingerprint)` — fingerprint = e.g. a small
   rolling hash over the first/last few substantive tokens, explicitly
   **not** a first-token-only key (design doc forbids rejecting purely on
   first-token mismatch, since an adapted identifier can legitimately
   change the first token). Within a bucket, run `similar` over the token
   slices of each old/new candidate pair, compute the same bidirectional
   `edit_fraction` as Stage 1, accept only `<= move_match_threshold`
   (0.3 default).
4. **One-to-one assignment**: process candidate matches in a deterministic
   order (best `edit_fraction` first; tie-break by `(file_path,
   old_range)` lexical order — document this explicitly as a **greedy**
   assignment, not a globally-optimal bipartite matching, and record that
   as a named V1 limitation). Once an old or new span is consumed by a
   match, remove it from further candidacy. Ambiguous ties (same
   `edit_fraction` to multiple candidates after tie-break would still be
   ambiguous — shouldn't happen given a total order, but guard it) get no
   discount and a `confidence: Ambiguous` warning instead of a forced
   pick.
5. **Budget enforcement**: cap total candidate-pair comparisons at
   `move_candidate_budget`. On exhaustion, stop matching, mark every
   still-unresolved leftover span `matching_limited: true` in the
   evidence, and do **not** present the run as fully classified — this
   must surface in `WeightedLocSummary.limitations`, not just in logs.
6. Classify the remainder: a matched span (exact or approximate) ⇒ its
   *reused* portion scores `bucket_move` (0.2); any genuinely unmatched
   residual within an adapted match (new wrapper code, parameter changes)
   becomes its own `ChangeUnit` at the normal edit-fraction bucket, not
   re-labelled as moved. A span with no acceptable match anywhere ⇒ `New`
   (bucket weight 1.0) if it was a new-side leftover, or scored via
   `removed_content_weight` (Phase 7) if it was an old-side leftover.

Tests (verbatim from the design doc's list): cross-file exact move;
adapted move with residual edit scored once, not twice; repeated-copy
(same snippet appears 3+ times) does not let one old span discount more
than one new span; short/common snippet (`return false;`) never
establishes a move on its own; a changed first token still matches via
fingerprinting; budget-exhaustion leaves content unmatched with a visible
`matching_limited` flag, not silently falls back to "fully resolved".
Add a benchmark-style test (`#[ignore]`-gated or a `benches/` entry) over a
large synthetic repetitive diff to catch pathological O(n²) blowups before
they reach real PRs.

## Phase 6 — Stage 3: complexity multiplier

File: `weighted_loc/complexity.rs`.

```rust
pub(crate) struct ComplexityStyleTable { /* mirrors CommentStyleTable's extension/family lookup, comments/styles.rs:80-106 */ }
impl ComplexityStyleTable {
    pub(crate) fn built_in() -> Self; // C/C++ family + Python only, per V1 language scope
    pub(crate) fn shape_for_path(&self, path: &str) -> Option<&LanguageComplexityRules>;
}
pub(crate) struct LanguageComplexityRules {
    pub branch_keywords: Vec<String>,   // if/else/for/while/switch/case/do (C); if/elif/else/for/while/try/except/with/match/case (Python)
    pub bool_operators: Vec<String>,    // &&, ||, !, ?: (C); and, or, not (Python) -- never shared between families
}
```

For each `ChangeUnit` (and each move/new/deletion unit from Phases 4/5/7),
look at the *union* of old-side and new-side tokens already classified
`Source` by Phase 2 (never `Comment`/`DocComment`/`DocString`/literal
spans), and compute a shape level:
- `Plain` (×1.0): no family `branch_keywords` token present, at most one
  `bool_operators` token.
- `Branch` (×1.3): exactly one `branch_keywords` construct present, no
  evidence of nesting.
- `Nested` (×1.6): either a compound boolean condition (2+
  `bool_operators` tokens in one construct) or supported nested control
  flow — evidence is a brace/paren depth delta (C) or indentation-depth
  delta (Python) between the construct's token and the block's own
  baseline depth, *not* parenthesis-presence alone (explicitly forbidden
  by the design doc: "Parentheses alone are not evidence of nested
  control flow").

Use the **maximum** of old-side and new-side shape level (so deleting a
condition, e.g. the `return enabled && healthy;` → `return enabled;`
case, still reports `Nested`/`Branch` from the old side rather than
collapsing to `Plain` because the new side is simpler). When the
surrounding nesting context is unavailable (block's `needs_context` is
true, or the construct sits at the very edge of the diff hunk with no
enclosing-brace evidence either direction), cap at the highest level with
*direct* token evidence and attach `nesting_confidence: Unknown` to the
unit's evidence — never silently assume `Nested`.

`unit_score = size_units * bucket_weight * complexity_multiplier *
content_factor * test_factor`, with `complexity_multiplier` capped at
`EffortWeights.complexity_cap` (1.6 default) — apply the cap once here,
not again downstream.

Tests: keyword-in-string/comment has zero effect (reuses Phase 2's span
tags); C `&&`/`||` vs Python `and`/`or` never cross-recognized; bare
parentheses without a branch/loop keyword stay `Plain`; old-side shape
retained after the construct is deleted; insufficient context →
`nesting_confidence: Unknown`, capped at observed level only; an
unsupported-language file (not C/C++/Python) gets `complexity_multiplier =
1.0` and an explicit "unsupported language" tag, not a guessed value.

## Phase 7 — Content-type and artifact scoring (docs/traceability)

Files: `weighted_loc/classify.rs` (extend Phase 2's output), new
`weighted_loc/traceability.rs`.

Content-factor lookup table, straight from the design doc:

| Span classification | Factor field |
|---|---|
| `Source` (production) | `factor_production` (1.0) |
| `Source` in a test-matched path | `factor_test` (1.0, `ExcludeMatcher::is_test_file`, `filters.rs:127-129`) |
| `Comment { is_doxygen: false }` | `factor_comment` (1.0 — **not** 0.3) |
| `Comment { is_doxygen: true }` / `DocString { Confirmed }` | `factor_doc` (1.0), scored as its own documentation category, separate rollup from `factor_comment` |
| `DocString { Uncertain }` | treated as ordinary string content inside `Source`, not `factor_doc` |
| `Blank` | `factor_blank` (0.0) |
| Generated/vendor path (`ExcludeMatcher::is_excluded`, `filters.rs:118-120`, reusing the existing `exclude_patterns`/`--exclude` mechanism — **no new config**) | excluded from scoring entirely; counted separately in `WeightedLocSummary.excluded_counts` |

Test/production classification stays independent of generated/vendor
exclusion (design doc: "Generated/vendor detection is independent of test
detection") — apply exclusion first (drop the file from scoring, keep a
count), then classify what's left as test vs. production, never the
reverse order.

`traceability.rs`: config-driven tag patterns (`EffortWeights
.traceability_tag_patterns`, plain substring/regex list — pick regex via
the `regex` crate only if truly needed; a prefix/glob match via the
existing `globset` dependency is preferred if it covers real patterns like
`REQ-\d+`, to avoid adding a new dependency just for this). Scan `DocComment`/
comment spans for tag occurrences; for each occurrence record
`(path, line, tag, target_value, action: Added|Removed|Updated|Relocated)`.
- A paired old-tag-removed + new-tag-added **at the same
  logical annotation site** (same block, adjacent) = one `Updated`
  occurrence, not two.
- The same tag text appearing at two different locations in the diff =
  two separate occurrences (never merged).
- An annotation that Stage 2 (Phase 5) confidently move-matched with an
  **unchanged** target value = `Relocated`, scored via `bucket_move`
  (0.2), not as a fresh `Added`.
- Traceability spans are carved out of the surrounding comment's ordinary
  `factor_comment`/`factor_doc` score before that comment is scored, so a
  tag line is never charged under both systems — subtract the tag span's
  tokens from the comment's size_units.
- Score: `traceability_weight` (1.0 default) per occurrence (`Added`/
  `Removed`/`Updated`); `Relocated` uses the move weight instead.
- Record `presence` as the only evidence tier produced in V1 (never claim
  `target_resolved`/`relationship_verified` without separate supporting
  evidence this codebase doesn't have).

Tests: doxygen contract content is a visible, separate, non-trivial score
(not folded into/hidden by ordinary comment scoring); a short changed
`@brief` is not automatically near-zero just because it's short — same
bucket-weight mechanics as code; traceability update counts once, not
twice; relocation vs. new distinguished; generated/vendor files excluded
and counted, never silently scored or silently dropped without a count.

## Phase 8 — Aggregation, provenance, summary assembly

File: `weighted_loc/summary.rs`, finalizing `types.rs`'s
`WeightedLocSummary`/`WeightedLocError` from Phase 1's sketch.

```rust
pub(crate) fn score_pr_diff(
    input: &DiffAnalysisInput,
    comment_styles: &CommentStyleTable,
    complexity_styles: &ComplexityStyleTable,
    test_matcher: &ExcludeMatcher,
    exclude_matcher: &ExcludeMatcher,
    weights: &EffortWeights,
) -> Result<WeightedLocSummary, WeightedLocError> {
    // 1. parse replace blocks (Phase 3) per non-excluded file
    // 2. Stage 1 per block (Phase 4)
    // 3. Stage 2 across all leftovers (Phase 5)
    // 4. Stage 3 complexity (Phase 6) applied to every ChangeUnit incl. move/new/removed units
    // 5. content-type/traceability (Phase 7)
    // 6. fold everything into WeightedLocSummary, compute fingerprints
}
```

Pure, synchronous, no I/O — `DiffAnalysisInput` already carries everything
needed (diff text + any original snapshots Phase 9 fetched). Malformed
*required* input (e.g. diff text that doesn't parse as a unified diff at
all) returns `Err(WeightedLocError::...)`; the caller (Phase 10's
`fetch_weighted_loc`) decides whether that PR's `weighted_loc` field stays
`None` with a recorded reason — it must never become a silent `Some(score:
0)`.

`WeightedLocSummary` fields (names illustrative, finalize during
implementation): `added_points: f64`, `removed_points: f64` (compatibility
rollups), `by_category: HashMap<Bucket, CategoryTotals>`, `by_artifact:
ArtifactTotals { production, test, comment, doc, traceability }`,
`raw_counts: RawCounts { original_lines, final_lines, added, removed }`
(scope: changed files only — label explicitly, never conflated with repo
totals per the design doc), `evidence: Vec<ChangeEvidence>` (path,
location, category, size, edit_fraction, weights applied, shape,
move-pair-and-confidence), `baseline_scope: BaselineScope` (which files
have a known original count vs unknown — unknown is not zero),
`completeness: InputCompleteness`, `limitations: Vec<String>` (human-
readable, e.g. "matching limited: candidate budget exceeded for 3 files"),
`comparison: ComparisonIdentity` (commit hashes, mode), `model_id: &'static
str`, `algorithm_version: u32`, `config_fingerprint: u64`.

Conservation invariant (the core correctness property to test): every
token in every file's diff is accounted for exactly once as: unchanged
context (never scored), part of exactly one `ChangeUnit` (replacement,
move, new, or removed), excluded (generated/vendor/binary, counted), or
dropped by a documented min-span/budget rule (counted as
`matching_limited`/too-small, never silently vanished). Write one test
that walks a nontrivial synthetic diff and asserts token-count
reconciliation across `evidence` sums to the diff's raw added/removed
counts.

Round only at the final display step (emitters, Phase 11) — keep full
`f64` precision through every internal aggregation.

## Phase 9 — Original/final baseline counts and snapshot fetch

Reuse the existing pre-PR raw-content mechanism
(`fetch::fetch_churn_file_content`, `fetch.rs:208-287`, already fetches a
file's pre-PR line count via `DiffstatFile::pre_pr_lines` using
`old_path` for renames) as the template, but note it currently only
returns a *count*, not full content — Phase 9 needs actual file text when
Stage 1/2 needs lexical context beyond the diff hunk (e.g.
`needs_context: true` blocks, or computing true original comment/source/
blank baselines). Add a parallel fetch (reusing the same underlying
Bitbucket raw-content endpoint `fetch_churn_file_content` already calls)
that, **only when `--weighted-loc` requests full baseline counts or a
block flagged `needs_context`**, retrieves the full old-side and/or
new-side file text and stores it in `DiffAnalysisInput.original_snapshots`.

Decide and document explicitly (this is a real open question, not a
mechanical detail — flag it to the user before Phase 9 starts if the
Phase-0 Bitbucket-edition check doesn't resolve it cleanly):
- Comparison baseline = PR's merge-base (preferred, design doc's stated
  preference) vs. destination-branch-tip-at-scan-time
  (`MatchedPr::dest_commit_hash`, already used elsewhere, e.g.
  `stats.rs:18-21`) — these differ whenever the destination branch moved
  after the PR merged. Using `dest_commit_hash` is simpler (it's already
  fetched) but is **not** the merge-base; using true merge-base requires
  an extra API call per PR (commits endpoint) that today's codebase
  doesn't make anywhere.
- New file ⇒ original count 0 (snapshot fetch short-circuited, mirrors
  `churn_stats.rs:47-51`'s `Some(0)` pattern for a 404/new file). Deleted
  file ⇒ final count 0, same idea, flipped.

Tests: renamed-file snapshot lookup via `old_path` (same convention as
`churn_stats`); new-file zero-baseline; deleted-file zero-final; a block
needing context successfully resolves its in-comment/in-string state once
the snapshot is available, and stays `uncertain` (never guesses) when the
snapshot fetch itself failed.

## Phase 10 — Wiring: stats / fetch / cache / cli / scan / rows / row_builders

Mirrors `--line-stats`'s existing wiring exactly; every touch point below
has a direct existing analog.

- **`stats.rs`**: add `pub(crate) weighted_loc: Option<WeightedLocSummary>`
  to `PrDetail` (next to `line_stats` at `stats.rs:34-37`); add
  compatibility rollup fields to `Stats` (next to the `comment_added`/
  `source_added`/`blank_added` block at `stats.rs:53-58`) — name them
  `weighted_points_added`/`weighted_points_removed` (points, not lines —
  keep the unit distinction in the name itself so a future reader isn't
  misled the way the original `effort_added`/`effort_removed` naming in
  the first-draft plan would have been) plus `weighted_loc_prs_covered:
  u64` / `weighted_loc_prs_attempted: u64` for partial-coverage
  disclosure. Add `apply_weighted_loc(...)` mirroring `apply_diffstat`'s
  shape (`stats.rs:96-122`) exactly (same `stats_bucket_for` borrow at
  `stats.rs:88-94`, folded into the same `accumulate` call site
  `fetch_diffstats`/`fetch_line_stats` already use).
- **`fetch.rs`**: add `fetch_weighted_loc(...)` mirroring
  `fetch_line_stats`'s signature shape (`fetch.rs:104-113` onward) and its
  cache-first/thread-pool-rest pattern (same shape as
  `fetch_diffstats` at `fetch.rs:36-97`) — reuses the **same**
  `client.fetch_pr_diff` call `fetch_line_stats` already makes; if both
  `--line-stats` and `--weighted-loc` are requested in one run, v1
  accepts a double-fetch of the same diff (explicit, documented
  trade-off per the design doc) rather than threading shared state
  through two independently-opt-in features. Resolve comparison identity
  (Phase 9), call `weighted_loc::score_pr_diff`, and on `Err(..)` store
  `PrDetail.weighted_loc = None` plus a per-PR reason logged via
  `progress`/`verbose` (`fetch.rs` already imports these at
  `fetch.rs:11`) — never silently coerce an error into a zero score.
- **`cache.rs`**: add a `weighted_loc: Option<WeightedLocCacheEntry>`
  field to `CacheEntry::V2` (next to `line_stats` at `cache.rs:23-30`),
  where `WeightedLocCacheEntry { summary: WeightedLocSummary,
  config_fingerprint: u64, algorithm_version: u32 }`. New helpers
  `cached_weighted_loc`/`store_cache_weighted_loc` mirror
  `cached_line_stats`/`store_cache_line_stats` (`cache.rs:83-119`)
  structurally, **but** `cached_weighted_loc` additionally compares the
  stored `config_fingerprint`/`algorithm_version` against the current
  run's and returns `None` (cache miss, re-score) on any mismatch — this
  is new cache-invalidation behavior that `files`/`line_stats` entries
  don't have today (those only ever change via explicit `--exclude`/
  pattern changes, re-filtered on every load; a weighted-loc score can
  change from a config edit *or* an algorithm version bump, so key
  presence alone is insufficient). Document this divergence in the
  `CacheEntry` doc comment (`cache.rs:9-19`) when adding the field.
- **`cli.rs`**: `--weighted-loc` (Phase 1, already added). Optionally add
  `--weighted-loc-detail <path>`: when set, write each covered PR's full
  `evidence`/breakdown as JSON to `<path>` (serde_json, already a
  dependency) — the per-change evidence list is too large for table/csv
  columns and doesn't belong jammed into the main report.
- **`main.rs`/`scan.rs`**: thread `weighted_loc: bool` through exactly
  where `--file-churn`'s equivalent flag already flows into the
  merged/closed scan call (search for how that boolean reaches
  `fetch_churn_file_content`'s call site and mirror it one-for-one).
  Hard-code `false`/skip entirely on the Open/WIP PR scan path and in
  `dashboard/refresh.rs`, matching `file_churn`'s existing scope rule —
  do not even thread the flag there, to make "never computed for
  open/dashboard" structurally obvious rather than relying on a runtime
  check.
- **`rows.rs`**: add `pub weighted_points_added: Option<f64>`,
  `pub weighted_points_removed: Option<f64>`, `pub weighted_loc_status:
  Option<String>` ("ok" / "partial" / "unavailable") to `Row` (next to
  `churn_pct` at `rows.rs:257-261`), each doc-commented with "unit is
  points, not physical lines" explicitly in the field doc, the same way
  `churn_pct`'s doc comment explains its own derivation.
- **`row_builders.rs`**: thread the three new fields through **every**
  `Row { ... }` literal in the file (currently 7 struct-literal sites per
  the earlier grep: `row_builders.rs:75,163,279,368,465,544,621,706` —
  re-grep at implementation time since line numbers will have shifted).
  `pr_row` (`row_builders.rs:8-78`) populates all three from
  `pr.weighted_loc`/`Stats`; every other builder (`file_row`, `module`,
  `monthly_trend`, `loc_velocity`, `churn_file`, `open_*`) sets all three
  to `None` — purely mechanical, same pattern the original `pre_pr_lines`/
  `churn_pct` addition already established across this exact file.

Tests this phase: cache fingerprint mismatch forces re-score (not a
silent stale hit); every `Row` literal still compiles with the three new
fields (compiler enforces completeness, no behavior test needed beyond
existing suite passing); CLI flag parsing; open/dashboard paths never
populate `weighted_loc` (assert `None`/absent in their existing tests).

## Phase 11 — Emitters and legend

Touch `emit/table.rs`, `emit/markdown.rs`, `emit/html.rs`,
`emit/xlsx/mod.rs`, `emit/csv.rs`, `emit/legend.rs` — same conditional-
column pattern `churn_pct`/the `--line-stats` columns already use (see
`emit/table.rs:352-361`, `emit/markdown.rs:111-123`,
`emit/html.rs:447-460`, `emit/xlsx/mod.rs:726`, `emit/csv.rs:73,166,186`
for the exact per-emitter shape to mirror field-for-field).

- Table/markdown/html/xlsx: new "Weighted Change Score" column(s) on
  Pr/Subtotal/Total/GrandTotal rows, gated on
  `weighted_points_added.is_some()`. When `weighted_loc_status ==
  "unavailable"`, render the existing `N/A`-style placeholder these
  emitters already use for other optional fields (check `emit/shared.rs`
  for the shared `opt_*` formatting helpers, e.g. the pattern at
  `emit/shared.rs:559` for `pre_pr_lines`'s own None-handling) rather than
  `0`.
  - csv (`emit/csv.rs:73,166,186`): add the compatibility rollup columns
    only to the fixed header list; evidence/breakdown detail is not a csv
    concern — it goes through `--weighted-loc-detail`'s separate JSON
    export (Phase 10).
  - xlsx: give the category/artifact breakdown its own sheet (mirror
    however the High-Churn Files sheet is set up in `emit/xlsx/mod.rs`),
    not just extra columns on the main sheet, since the breakdown has
    more dimensions than a flat row can hold.
  - html: wrap the breakdown in the same collapsible `<details>` pattern
    already used for the High-Churn Files section.
- `emit/legend.rs`: add a mandatory block (always shown whenever
  `--weighted-loc` is set) carrying, verbatim or near-verbatim:
  - the design doc's required assessment caveat ("This assessment
    excludes effort spent understanding existing behavior..." — copy the
    exact wording from `WEIGHTED_LOC_PLAN_UPDATED.md` lines 47-53),
  - "points, not person-hours or person-days" unit clarification,
  - "lexical/heuristic scoring, not semantic/AST analysis" statement,
  - the experimental-coefficients disclaimer,
  - `model_id`/`algorithm_version` for provenance.

Tests: per-emitter column presence when flag set / absence when not;
`N/A`/status rendering for an unavailable score; xlsx sheet structure
smoke test (reuse whatever test harness churn's xlsx sheet already has);
legend text contains the required caveat strings verbatim (a simple
`assert!(legend.contains(...))` per required phrase is enough — this is
a compliance/documentation requirement, not a behavior to over-engineer).

## Phase 12 — Full verification gate

Run every test named across Phases 2–11 (they total to the design doc's
"Core scoring and conservation tests" + "Completeness, reproducibility,
and integration tests" lists in full — treat those two lists as the
acceptance checklist, not a subset to sample from), then:

```bash
cargo build --all-features
cargo test --all-features
cargo clippy --all-features --all-targets
```

All three clean, matching every prior feature's verification gate in this
codebase.

## Phase 13 — Calibration pilot (process, not code; out of this plan's scope)

Select 15–20 merged PRs per the design doc's mix (small edits, new
functionality, refactor/move, deletion-heavy, documentation-only,
traceability-only), run with `--weighted-loc --weighted-loc-detail
pilot.json`, inspect classification manually before fitting any rate.
Tracked as a follow-up activity; no additional source changes are implied
by this phase.

## Open questions to resolve before or during implementation

These are genuine decisions the design doc leaves to implementation time,
not items to silently pick without flagging:

1. **Comparison baseline** (Phase 9): true PR merge-base vs. the already-
   available `dest_commit_hash`. Needs the Phase 0 Bitbucket-edition check
   and, likely, a direct question to the user given it trades off an
   extra API call per PR against baseline accuracy.
2. **Move-matching algorithm** (Phase 5): greedy one-to-one vs. a true
   optimal bipartite matching (e.g. Hungarian algorithm) if greedy proves
   too eager/wrong in practice during the calibration pilot — ship greedy
   first, revisit only if Phase 13 surfaces real mismatches.
3. **Traceability tag pattern config schema**: substring/glob (via
   existing `globset`) vs. full regex (new `regex` dependency) — default
   to globset-based unless a concrete pilot PR needs true regex.
4. **`--weighted-loc-detail` JSON shape**: not specified by the design
   doc beyond "retained evidence" — finalize the schema during Phase 10,
   informed by what Phase 13's manual inspection actually needs to see.
5. **Column header wording**: design doc explicitly allows "Weighted
   Change Score" or, for compatibility, "Effort Score" with a unit
   caveat in the legend — confirm with the user before Phase 11 if not
   already settled by then.
