# Weighted-LOC Effort Score — Design & Implementation Plan

Status: **revised design for implementation; scoring coefficients are experimental,
not calibrated effort rates**. Updated 5 November 2026 following review against the
retrospective effort-assessment model. The existing PoC counts LOC from Bitbucket;
this document specifies its proposed extension, not verified repository behavior.
Implementation proceeds against this revised plan after checking the named code
interfaces in the actual repository.

## Goal

Evolve a more nuanced model than raw `lines_added + lines_removed`, by weighting
changes according to:

1. Their **textual novelty**: new text, adapted existing text, or likely moved text.
2. Their **lexical control-flow shape**, independently of textual novelty.
3. Their **artifact type**: production code, tests, ordinary comments, Doxygen-style
   contracts/behavioral documentation, or traceability annotations.

Primary use: **retrospective effort assessment to support customer quotations**.
Future planning is secondary and will use historical calibration later.
Initial language scope: **C, C++, and Python**. Wider language coverage is allowed
only when its tokenizer/classifier behavior is explicitly supported and tested.

Ships as a new opt-in `--weighted-loc` flag, built as a sibling to
`--line-stats`/`--file-churn`, adding a **"Weighted Change Score"** column alongside
the existing Lines Added/Removed. This is additive: existing raw measurements keep
their shape and meaning. If compatibility requires an "Effort Score" display label,
the legend must state that its unit is points, not person-hours or person-days.

**Three separate outputs must not be conflated:**

- **Measured facts:** actual original/final LOC, additions/removals, artifact counts.
- **Heuristic scores:** weighted change points, with configuration and limitations.
- **Estimated effort:** person-hours produced only by an explicit calibration model.

V1 implements the first two layers. It preserves the data needed for the third;
none of the numeric weights below is a productivity rate or a billing rate.

### Agreed V1 exclusion: understanding/design

`E_understanding/design` is **not estimated**, not assumed to be zero. Excluded work
includes understanding existing behavior, investigating problems, impact analysis,
and solution design. Do not introduce hidden allowances for these activities in
implementation coefficients.

Required assessment caveat:

> This assessment excludes effort spent understanding existing behavior,
> investigating problems, analyzing impact, and designing the solution. Weighted
> change points are not recorded effort. Changes requiring substantial
> investigation or design may be significantly underestimated by a later conversion
> of these points to hours.

Other activities, such as verification execution, review, and external integration,
are unknown unless supported by separate evidence or supplied effort. Their absence
from a diff must never be interpreted as zero effort.

## Background signals already available in this codebase

The following interfaces are described by the existing plan and must be checked in
the PoC before implementation:

- `--line-stats` already fetches each PR's unified diff
  (`BitbucketClient::fetch_pr_diff`) and classifies added/removed lines as
  comment/source/blank (`comments::parse_unified_diff_line_stats`,
  `comments::styles::CommentStyleTable`). Reuse this machinery where its behavior
  meets the language/context requirements below; do not assume that every fetched
  diff is complete or that classification from isolated lines is sufficient.
- `churn_stats.rs` already computes per-file churn % against pre-PR file size and
  provides the structural model: doc-comment style and the convention that a stats
  module transforms already-fetched data. **Do not inherit a zero-for-untrackable
  convention:** unavailable/unparseable content must remain unknown or incomplete.
- `DiffstatFile.old_path` already flags renames; `ExcludeMatcher` already classifies
  test vs. production files (`filters::DEFAULT_TEST_FILE_PATTERNS`). Preserve those
  signals, with explicit exceptions for generated/vendor code and ambiguous paths.

### Original LOC and comparison identity

"Original LOC" means actual lines present **before the selected changes**. Retain
baseline source/comment/blank counts, final counts, and raw additions/removals for
the same included files and counting policy. Changed-file totals must not be
presented as whole-repository totals. New files have an original count of zero;
deleted files have a final count of zero.

Record the exact baseline and head commit IDs, comparison mode, source/destination
revision information needed to reproduce it, and old/new paths. For PR-introduced
changes, prefer a documented merge-base comparison. The destination immediately
before merge is a different possible baseline and must not be substituted silently.
Any extra merge-resolution work needs its own identified comparison.

A unified diff does **not** establish complete original file size or the lexical
state before every hunk. Fetch original/final file contents at the frozen revisions
where required for baseline counts or lexical context. Reuse the existing pre-PR
size mechanism only after verifying its revision and counting policy.

For raw physical lines, `final = original + added - removed` applies to consistent
file sets and line definitions. Source/comment subtotals can change through lexical
reclassification, for example when a block-comment delimiter is inserted; do not
force that identity on category counts inferred only from changed lines. Lines
with both source and comments need one documented physical-line classification;
span-level analysis may record both without double-counting physical totals.

What is **not** attempted: true semantic/AST-aware refactor detection, proof of
behavior preservation, proof of requirement satisfaction, or reconstruction of
actual hours from code alone. This model is deliberately lexical/heuristic, stated
plainly in module docs and the legend, not oversold in the ISO 26262 context.

## 1. New dependency

Add `similar = "2"` to `Cargo.toml` to diff token sequences without hand-rolling
LCS/Myers. Verify the selected version's APIs, MSRV, features, license, and dependency
policy in the actual project; record the resolved version in the lockfile.
Compatibility with this crate's `unsafe_code = "forbid"` lint does not, by itself,
prove that every dependency is implemented without unsafe code. Make that claim
only after checking the selected dependency versions and enabled features.

## 2. New core module `src/weighted_loc.rs` (+ `src/weighted_loc/complexity.rs`)

### Parsing: replace blocks, not whole hunks

Walk a PR's unified diff per file, reusing the established path-stripping
conventions, and group adjacent deletion/addition runs into **replace blocks**.
Flush on context lines, hunk headers, or file boundaries. Preserve source/destination
line locations and token-to-line/span mappings. Handle file headers, newline
markers, renames, mode-only changes, and binary markers explicitly rather than
mistaking them for source.

This granularity matters: unrelated edits elsewhere in a hunk must not contaminate
each other's similarity score. Operating on concatenated token streams correctly
handles line wrapping. Context and full file snapshots may be needed to establish
lexical state, but context lines do not themselves earn change points.

### Language-aware tokenization and content classification

- **C/C++:** preserve identifiers, operators, literals, token boundaries, meaningful
  preprocessing structure, and line continuations. Do not treat whitespace removal
  as safe if it changes tokenization. Handle multiline comments and raw strings.
- **Python:** preserve meaningful `INDENT`, `DEDENT`, and logical `NEWLINE` structure,
  strings, and continuations. Indentation changes must not disappear as formatting.
  Literal indentation inside strings is content, not code-layout whitespace.
- Ignore only whitespace known to be insignificant under the supported lexical
  rules. If the available context is insufficient, label normalization uncertain;
  do not assign a confident formatting-only result.
- Recognize Python docstrings as a separate documentation signal where their
  position can be established. A triple-quoted string is not automatically a
  docstring; uncertain cases remain explicitly classified as uncertain.
- Separate source, comment, and literal spans before keyword/operator analysis.
  A keyword occurring in a string or comment must not increase source complexity.

### Stage 1 — per-replace-block token diff (in-place edit scoring)

Run `similar`'s token-slice diff over each block's old/new token streams. Retain
**equal, inserted, and deleted tokens** and their original locations.

For replacement classification use the bidirectional edit fraction:

```text
edit_fraction = (inserted_tokens + deleted_tokens)
                / (old_token_count + new_token_count)
```

This is in [0, 1] for a nonempty pair. Empty pairs contribute no points. Pure
insertions/deletions are routed through Stage 2 before final classification.
These revised fraction semantics require a new scoring-version identifier; the
old insertion-only thresholds are not numerically equivalent.

**Critical correction:** zero inserted tokens is not proof of no change. For
example, `return enabled && healthy;` becoming `return enabled;` contains a deleted
condition and must have a nonzero edit score even though all new tokens are equal
to old tokens. Consumed old spans retain their deletion contribution in the
replacement score; do not discard it or score it again as an independent deletion.

Formatting-only requires equality of the relevant normalized token streams and
adequate language context. A literal or Python statement-grouping change is not
formatting. Preserve token edit fractions for explanation; do not label them
intrinsic difficulty or actual effort.

### Stage 2 — whole-PR move detection (on leftovers only)

- Match leftover pure insert/delete spans across the entire PR, including across
  files. Never include a token already consumed by Stage 1 in another match.
- Start with normalized exact-match candidates. Use bounded approximate matching
  for substantial spans; token-length buckets and fingerprints are prefilters.
  A first-token mismatch must not be an unconditional rejection, since an adapted
  identifier can legitimately change the first token.
- A proposed approximate threshold is `edit_fraction <= 0.3`, using the same
  bidirectional definition as Stage 1. This threshold is experimental.
- Require a configurable minimum informative span size. Trial defaults: at least
  10 substantive tokens and at least 3 distinct substantive token values; structural
  Python indentation/newline tokens do not satisfy these minima. Short/common
  snippets such as `return false;` must not independently establish a move.
- Matching is **one-to-one**: each old token span can discount at most one new span.
  Use deterministic candidate ordering/tie-breaking and retain match evidence.
  Additional copies are not free moves. Ambiguous candidates receive no move
  discount and retain a warning/confidence label.
- Only the confidently matched reused portion receives the move weight. Inserted
  and deleted portions within an adapted move are scored as one residual edit,
  with no repeated accounting of reused tokens. New wrappers, parameters, return
  plumbing, or other surrounding implementation remain chargeable change units.
- Keep labels separate: `exact_move`, `likely_adapted_move`, and `unmatched`.
  Neither textual match proves a semantic refactoring or behavior preservation.
- Enforce finite candidate/token-work budgets and deterministic fallbacks. Choose
  documented defaults using the PoC's large/repetitive-diff benchmarks, rather than
  assuming that prefilters establish a worst-case bound. Exact-match indexing also
  needs documented resource limits. When a budget is reached, leave remaining
  content unmatched and mark matching limited; do not silently present the result
  as fully classified. Budget values are resource-policy settings, not effort rates.

Diff-only matching cannot discover a copy from an unchanged file. Report that
limitation; repository-wide clone detection is outside V1.

### Discrete bucket weights (experimental defaults)

| Category | Criterion | Weight |
|---|---|---|
| Formatting / lexical no-op | normalized streams equal with sufficient context | 0.0 |
| Low token change | replacement: 0 < edit_fraction <= 0.2 | 0.15 |
| Medium-low token change | replacement: 0.2 < edit_fraction <= 0.5 | 0.4 |
| Medium-high token change | replacement: 0.5 < edit_fraction <= 0.8 | 0.7 |
| High token change | replacement: edit_fraction > 0.8 | 1.0 |
| Exact / likely adapted move | confidently matched reused portion only | 0.2 |
| New text | unmatched insertion | 1.0 |

Names describe observable text changes, not effort difficulty. A one-token change
may alter a safety condition, type, unit, or contract. Such examples must appear
in the legend/limitations. Pure deletions use the separate weight below.

### Scoring size and resistance to layout changes

Raw physical LOC remains the primary factual size report. Scoring must not multiply
one block's weight by every newly wrapped physical line, since that changes points
without changing the substantive edit.

For a deterministic V1 scoring unit, use normalized token-based line equivalents:

```text
size_units = max(old_scored_tokens, new_scored_tokens) / tokens_per_unit
```

Use only the disjoint content assigned to this change unit; a moved portion and its
residual edit are separate units. For pure additions/deletions, the absent side has
zero tokens. Trial `tokens_per_unit = 10.0` is an **arbitrary point-scale convention**,
not a claim that a source line contains ten tokens or that ten tokens take any
particular time. It replaces per-physical-line scoring to improve reflow stability.
Documentation uses word/punctuation tokens with layout-only markup normalized;
source uses the language-aware tokens above. Meaningful structural changes, such
as Python indentation that changes statement grouping, must retain a nonzero size
contribution. Insignificant layout tokens do not contribute. Define this policy
explicitly so normalization cannot erase a behavioral indentation change.

This changes score units relative to the original proposal. Preserve raw LOC and
token totals, version the convention, and never combine scores from different
scoring versions without recalculation. It does not eliminate all dependence on
block segmentation or lexical representation; those remain V1 limitations.

### Complexity multiplier (experimental defaults, orthogonal axis)

| Lexical control-flow shape | Multiplier |
|---|---|
| No identified control-flow complexity | x1.0 |
| Single identified branch/loop construct | x1.3 |
| Compound Boolean condition or supported nested control flow | x1.6 |

Use a new `ComplexityStyleTable` (in `weighted_loc/complexity.rs`) mirroring the
comment-style extension-family approach, but independently configured and tested.
Initial validated coverage is C/C++ and Python. Include each language's constructs
and operators; do not reuse C's `&&`/`||` rules as Python's `and`/`or` rules.

Assess a change unit, using relevant old/new context, rather than assigning greater
complexity merely because a token appears on a particular physical line. Use the
maximum supported old/new shape level so removing a condition does not erase its
old-side shape signal. Parentheses alone are not evidence of nested control flow.
If surrounding nesting cannot be established, retain an unknown-nesting warning
and use only observed constructs. No parser-based semantic guarantee is claimed.

For source/test units:

```text
unit_score = size_units * bucket_weight * complexity_multiplier
             * content_factor * test_factor
```

The shape multiplier is bounded at 1.6. With default factors, points per size unit
are therefore bounded at 1.6; configured factors may change the effective bound,
which must be reported. This is a shape heuristic, not a complete implementation-
complexity measure: ownership, templates, concurrency, and dependencies can remain
invisible. An optional explicit source annotation/reviewer flag may record such
limitations without inventing understanding/design hours.

### Content-type factor: documentation and traceability are first-class

Reuse `comments::classify_line` (promote to `pub(crate)` where appropriate) for
compatible physical-line reporting. Extend it or add span-level metadata where
required; do not let line-only classification erase mixed source/comment content,
Doxygen contracts, multiline context, or Python documentation signals.

| Artifact category | V1 scoring treatment |
|---|---|
| Production source | factor 1.0; source-shape rules apply |
| Test source | factor 1.0 by default; reported separately |
| Ordinary explanatory comments | separate score; provisional factor 1.0 |
| Doxygen contracts / behavior documentation / recognized docstrings | separate documentation score; provisional factor 1.0 |
| Traceability annotations | separate annotation-change count/score, below |
| Blank/layout-only content | factor 0.0 |
| Known generated/vendor content | report excluded counts; score only under an explicit inclusion policy |

**Remove the blanket comment factor of 0.3.** Default 1.0 factors for documentation
are neutral, uncalibrated point conventions; they do not assert equal hours per
code/documentation unit. Never apply code control-flow multipliers to prose.

Documentation classification must distinguish substantive text, layout reformatting,
and identifiable generated skeletons. Do not infer human/AI authorship from a diff.
Doxygen markers can be normalized for reflow detection, but parameter names,
contracts, units, constraints, failure behavior, and meaningful tag values remain
content. A short changed contract is not automatically a trivial task.

Traceability uses configured tag patterns, for example project-defined requirement
IDs, rather than treating every Doxygen tag as a requirement link. Retain:

- Annotation occurrences added, removed, or updated, with path/location and old/new
  target values; also report unique targets separately.
- A paired tag-target replacement counts as one annotation update, not two unrelated
  actions. Repeated links at different locations are separate occurrences.
- A confidently moved unchanged annotation is recorded as relocated, not a newly
  established requirement relationship. Ambiguous relocation remains explicit.
- Trial score: 1.0 point per added/removed/updated occurrence, configurable and
  uncalibrated. Relocation can use the move factor. This point unit is distinct
  from source/documentation size units and must retain its own breakdown/rate.
- Presence and syntactic validity are not verified semantic traceability. Record
  `present`, `target_resolved`, or `relationship_verified` only when supporting
  evidence exists; V1 diff analysis normally establishes presence only.

Traceability spans are excluded from ordinary/documentation token scores so a tag
is not charged twice. A mixed documentation block may contain independently
scored narrative and traceability annotations. Requirement interpretation and
relationship-analysis time remain within the agreed understanding/design exclusion;
annotation authoring and separately evidenced checking remain distinguishable.

### Removed lines

Leftover unmatched removals receive configurable `removed_line_weight`, trial
default **0.3**, applied to the removed content's size units and supported shape/
content factors. Despite the legacy field name, this is a weight on normalized
removed-content units, not an additional raw-line charge. Explain this in config
docs, or introduce a clearer alias such as `removed_content_weight`.

Deletions consumed by replacements/adapted moves contribute to their bidirectional
edit score and are not separately counted. A large cleanup does not prove easy
work; the default is experimental and excludes investigation/design as agreed.
Traceability deletion counts use the annotation rules rather than this factor.

### Test vs. production

Reuse the existing `test_file_patterns`/`ExcludeMatcher` classification, with visible
classification overrides. `test_weight_factor` defaults to **1.0** and remains
configurable. Preserve production and test totals independently even when combined
for display. Path matching is a heuristic; ambiguous or mixed-use files may need
an explicit override. Generated/vendor detection is independent of test detection.

### Configuration surface

All numeric knobs live in `EffortWeights`, overridable via optional `effort_weights:`
in `config.rs`, using partial field-by-field overrides and load-time validation.
Keep the original novelty/shape/default deletion/test values as experimental,
with the revised bidirectional fraction and documentation rules above.

Include `tokens_per_unit`, artifact factors, traceability action weights, move
threshold/minimum span settings, and matching budgets. Defaults must be documented
and included in serialized provenance. Validate finite nonnegative weights,
positive normalizers/budgets, fractions in [0, 1], and ordered thresholds. A zero
weight is an explicit exclusion, never a fallback for unavailable data.

Keep language styles, traceability tag patterns, exclusions, and counting policies
separately configurable and fingerprint them together with weights. Record the
model identifier, for example `weighted_change_v1`, and algorithm revision. Any
change in score semantics requires versioning/invalidation.

### Public entry point and explainability

The original diff-only signature is insufficient for provenance, lexical context,
and original-file validation. Adapt the repository's concrete types along these
lines; the structs below are an interface sketch, not existing code:

```rust
pub(crate) fn score_pr_diff(
    input: &DiffAnalysisInput, // diff, frozen revisions, completeness, optional snapshots
    comment_styles: &CommentStyleTable,
    complexity_styles: &ComplexityStyleTable,
    test_matcher: &ExcludeMatcher,
    weights: &EffortWeights,
) -> Result<WeightedLocSummary, WeightedLocError>;
```

`DiffAnalysisInput` is assembled by fetch/orchestration code. The scorer never
fetches over the network. Missing optional context may yield a partial result;
malformed required input must not become a successful zero score.

`WeightedLocSummary` retains more than two totals:

- Compatibility rollups for added/modified and independently removed content,
  with edited/moved old-side contributions included exactly once.
- Category/artifact score breakdowns and raw physical/token/annotation counts.
- Per-change evidence: paths, locations, category, size, token fraction, weights,
  shape signal, and move pair/confidence where applicable.
- Original/final count scope and availability; unknown baseline is not zero.
- Input completeness, classification/matching limitations, excluded counts, and
  unsupported/unscored content. Distinguish partial input from bounded matching:
  unmatched fallback can cover all content while its classifications are limited.
- Frozen comparison identity, scoring/config fingerprints, tokenizer versions,
  and applicable caveats. Any displayed combined score remains reconstructible
  from its component totals.

Round only for display, after deterministic accumulation. Do not imply statistical
confidence from a move-match confidence label.

### Later conversion to effort (separate from V1 points)

A future calibration layer may compute:

```text
E_artifacts = sum(rate[group] * score[group])
E_assessed = E_artifacts + E_additional_verification
             + E_review + E_external_integration
```

Groups retain language and artifact distinctions where data supports them; rates
have units of person-hours per defined point unit. Traceability uses its own rate.
Implementation, test authoring, documentation authoring, and annotation changes
must have explicit boundaries. Additional verification means execution/result
assessment or other work not already counted as test implementation. Avoid
counting the same review/rework or integration changes twice.

Require explicit rates and matching historical evidence before displaying hours.
Use effort records for the included scope; do not fit implementation rates to total
hours that include excluded understanding/design. If only total hours exist, mark
that calibration mismatch rather than hiding it in coefficients. PR elapsed time,
commit timestamps, and CI runtime do not establish active person-hours.

With no calibration/evidence, output points and unknown additional activities.
Keep estimated hours separate from recorded actual effort, commercial rates, and
customer pricing. For later forecasts, report ranges and assumptions rather than
presenting an unvalidated point estimate as reliable actual effort.

## 3. Wiring (mirrors `--line-stats` exactly, file by file)

Preserve the existing architecture and naming where verified in the repository;
update the planned fields below to use the richer summary and completeness model.

- `stats.rs`: `PrDetail.weighted_loc: Option<WeightedLocSummary>`; retain
  `Stats.effort_added/effort_removed` compatibility rollups plus artifact/category
  totals and coverage/limitation counts. Add `apply_weighted_loc(...)`, folded into
  `accumulate`. Do not mix models/configurations or silently drop missing PRs.
- `fetch.rs`: new `fetch_weighted_loc(...)` following `fetch_line_stats`; fetch
  the diff, freeze/record the comparison identity, check completeness, and obtain
  any required original/final snapshots or already-available baseline metadata.
  Pass fetched data into `score_pr_diff`. The stats module performs no I/O.
- `cache.rs`: add weighted-summary cache helpers. Cache the computed summary and
  evidence, not just its rollup. Key by repository/PR identity, resolved comparison
  commits/mode, diff or snapshot content identity, algorithm/tokenizer version, and
  full effective config fingerprint. Invalidate when any relevant input changes;
  a PR number alone is not a stable cache key. Preserve partial-result status.
- `cli.rs`: add `--weighted-loc`, parsed/tested like sibling flags. Optional detailed
  export may expose retained evidence without introducing a new ranked dashboard.
- `main.rs`/`scan.rs`: thread `weighted_loc: bool` through existing scan phases.
  Delivered-change totals include **merged** PRs. If closed/declined PRs are scanned,
  keep their scores in explicitly separate non-delivered-work totals; never infer
  that their effort was zero or include them silently in delivered quotations.
- `dashboard/refresh.rs` and Open/WIP PR scan path: **never** compute this in V1,
  following the existing `file_churn` scope rule. Future WIP support is separate.
- `rows.rs`: keep optional `Row.effort_lines_added` and
  `Row.effort_lines_removed` compatibility fields if needed, documenting that
  their units are points, not physical lines. Attach/refer to breakdown and
  completeness metadata. Prefer clearer new names where compatibility permits.
- `row_builders.rs`: thread fields through all `Row { ... }` literals. `pr_row`
  and summary rows use available scores/status. Existing file/module/monthly/
  velocity/churn/open rows remain `None` unless explicitly supported. Partial
  aggregate rows show included/missing PR counts and coverage; they are not
  indistinguishable from complete totals.
- Every emitter (`table.rs`, `markdown.rs`, `html.rs`, `xlsx/mod.rs`, `csv.rs`)
  and `legend.rs`: add "Weighted Change Score" on supported PR/Subtotal/Total/
  GrandTotal rows when requested, using the existing conditional-column pattern.
  A requested but unavailable score displays `N/A` plus status, not 0 or a hidden
  failure. Provide artifact/category breakdowns in a detail/export representation;
  document points, experimental defaults, exclusions, and comparison/model identity.
  All reports must carry the understanding/design caveat and prevent points from
  being interpreted as calibrated hours.

## 4. Scope boundaries (explicit, not silently assumed)

- V1 ships the headline rollup with enough category/artifact detail and retained
  change evidence to explain it. A ranked "High-Complexity Files" section remains
  future work; retaining underlying evidence is required now.
- Double-fetching a PR diff for `--line-stats` and `--weighted-loc` is acceptable
  as an initial performance trade-off **only if both results use the same frozen
  revisions/comparison and pass completeness checks**. Sharing a fetched diff is
  a later optimization, not permission to compare different snapshots.
- An aggregate PR diff omits intermediate code written and subsequently removed.
  This is a property of the chosen comparison, not evidence of a squash merge or
  a claim that Bitbucket exposes no commit history. History-based WIP/rework
  analysis is outside V1; even retained commits do not reveal all actual work.
- Verify the concrete Bitbucket edition/version and endpoint behavior. Cloud's PR
  diff redirects to a repository comparison; its `topic` option distinguishes
  merge-base and direct comparisons. Data Center has different APIs and limits.
  Pin comparison semantics in the connector; do not make a blanket "final squashed
  diff only" claim. GitHub support can later adapt to the same common input model.
- Check pagination, truncation/size limits, response failures, binary files,
  generated/vendor exclusions, unsupported languages, and missing snapshots.
  Report incomplete coverage. A partial score is not a complete quotation basis.
- This remains lexical scoring, not AST/semantic analysis. Matching discounts are
  tentative evidence of textual reuse; low token change does not prove easy work.
  Copies from unchanged files, broad dependency effects, and semantic behavior
  preservation are outside automatic V1 inference.
- Original/final full-file counts and diff change counts are separate facts.
  Changed-file scope is not repository scope. Normalized score units do not replace
  original physical/source/comment LOC counts.
- Understanding/design remains excluded. Requirements work, diagnosis, design
  alternatives, external test work, and offline review cannot be reconstructed
  from diff size; record unsupported activities as unknown.
- Doxygen documentation and traceability-only PRs are meaningful scored artifacts.
  Tag presence does not verify the correctness of a requirement relationship.
- All numeric weights, thresholds, token normalizers, and matching minima/budgets
  are provisional implementation defaults. `removed_line_weight = 0.3`, move
  weight 0.2, and `test_weight_factor = 1.0` are not empirical effort findings.
  Coefficients can change through review/calibration with explicit versioning.

## 5. Tests & verification

### Core scoring and conservation tests

Unit tests in `weighted_loc.rs`/`complexity.rs` and relevant language modules:

- A type-suffix edit (`uint32` -> `uint32_t`) has a low token-change category;
  its test must not claim this proves low actual effort.
- A fully replaced statement has high token change; a pure addition is new.
- `return enabled && healthy;` -> `return enabled;` scores nonzero and records
  old-side token deletion exactly once. The same holds for removed arguments,
  error checks, and negations within a replacement.
- Pure formatting/reflow with identical relevant normalized tokens scores zero;
  a substantive edit presented with different harmless line wrapping has the same
  normalized score and unchanged category, subject to defined token boundaries.
- A Python indentation change altering statement grouping is not formatting-only.
- Tokenization preserves literal changes, C/C++ preprocessing/continuations,
  raw/multiline strings, and meaningful Python logical-line boundaries.
- Source/comment classification handles a hunk beginning inside a multiline
  comment/string, mixed source/comment lines, Doxygen blocks, and recognized versus
  uncertain Python docstrings. Missing lexical context remains explicit.
- A cross-file exact move receives the move weight; adapted moves score reused
  portions plus residual edits and new wrappers without double counting.
- A single old span cannot discount multiple new copies. Common short snippets,
  tied candidates, changed first tokens, and deterministic tie-breaking are tested.
- Complexity keywords in comments/strings have no effect. Python and C/C++ Boolean
  constructs are recognized correctly. Nesting without sufficient context remains
  unknown; parentheses alone do not imply nested control flow.
- Pure deletions use the configured removal factor and supported old-side shape.
- Ordinary comments and Doxygen contracts have separate visible scores. Blank and
  formatting-only content scores zero; substantive comments are not automatically
  low-scoring simply because they are comments.
- Traceability additions/removals/updates/relocations follow occurrence rules;
  narrative and tag content are not charged twice. Presence is not reported as a
  verified requirement relationship without evidence.
- Test/production classification, generated/vendor exclusions, and explicit
  overrides remain visible and conserve raw included/excluded counts.
- Every eligible token/span is accounted for once as unchanged context, part of a
  scored unit, excluded, or explicitly unscored. Replacements, moves, and leftovers
  cannot consume the same contribution twice. Rollups reproduce detail totals.

### Completeness, reproducibility, and integration tests

- Original counts come from the recorded baseline, including renamed/new/deleted
  files. Scope labels and raw physical-line reconciliation are correct; lexical
  category changes are not forced into invalid reconciliation equations.
- Binary, truncated, malformed, failed, unsupported, or missing inputs do not
  become successful zero effort. Partial aggregates disclose missing coverage.
- Matching budgets terminate predictably; bounded fallback retains all content
  while disclosing limited matching. Benchmark repetitive/generated-looking diffs
  and large PRs to detect pathological matching cost.
- Same frozen inputs/config produce identical classification and totals. A weight,
  comparison, tokenizer, exclusion, or algorithm change invalidates the cache.
- Merged and declined/closed non-merged PR scores remain separate. Open/WIP paths
  do not invoke weighted analysis in V1.
- CLI flag parsing, config partial overrides/validation, row threading, and all
  emitters cover the new columns, unavailable states, details, units, and caveats.
- No output displays estimated hours without explicit calibration. Test-authoring
  scores and additional verification hours are not counted twice.

### Calibration pilot (after measurement implementation)

Select approximately 15-20 varied merged PRs spanning C/C++ and Python, small edits,
new functionality, refactoring/movement, deletion-heavy work, documentation, and
traceability-only changes. Inspect classification before fitting rates. Include
counterexamples such as a difficult one-line fix and a large mechanical move.

Use recorded active person-hours for the included scope where available; label
retrospective recollection separately. Keep additional PRs aside for independent
validation. This pilot exercises the model; its size alone does not establish
predictive reliability. If scope-matched hours are unavailable, publish weighted
scores as experimental and defer conversion to quotation hours.

Finish with the repository's existing verification gate, after confirming these
commands apply to the actual PoC:

```bash
cargo build --all-features
cargo test --all-features
cargo clippy --all-features --all-targets
```

These checks validate implementation behavior, not empirical effort accuracy.

### Reference notes

- Bitbucket Cloud PR diff and comparison semantics:
  https://developer.atlassian.com/cloud/bitbucket/rest/api-group-pullrequests/
  and https://developer.atlassian.com/cloud/bitbucket/rest/api-group-commits/
- Bitbucket Cloud original/final file contents by revision:
  https://developer.atlassian.com/cloud/bitbucket/rest/api-group-source/
- Python lexical analysis, indentation, and logical lines:
  https://docs.python.org/3/reference/lexical_analysis.html

Reference APIs must be checked against the deployed edition/version during
implementation. Numeric scoring defaults in this plan are proposed conventions,
not values supplied or validated by these references.
