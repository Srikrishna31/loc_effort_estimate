# Ideation: deriving Production/Test Pts from Added − Removed Points

(Ideation only — nothing implemented, no files changed.)

Yes, architecturally possible — but it means picking a side in a real tension the current
design deliberately avoided. Here's the shape of it.

## The core tension

Today you have two *independent* measurements of the same lines:

- **Added/Removed Points** = `bucket_weight(novelty) × size_units × complexity` — "how much
  did this change, structurally?"
- **Production/Test Pts** = `content_factor(category) × line_units` — "what kind of content is
  this?", flat weight, no bucket/complexity discount (`legend.rs:399`: "independent axis...
  Does not sum to Added minus Removed").

You can have **either**:

- (a) Production/Test/Comment/Doc as genuinely independent, separately-tunable weights
  (today's design), where they can *never* reliably sum to Added − Removed unless every
  `factor_*` happens to equal 1.0 in aggregate, or
- (b) Production/Test/Comment/Doc as a strict **partition** of Added − Removed, where
  `factor_*` stops being an absolute discount and becomes a relative split-weight instead.

You can't have both at once — that's the real design decision buried in the question.

## Concrete approaches, if you go with (b)

**1. Full merge** — fold `content_factor` directly into the Added/Removed formula itself:
`points = bucket_weight × content_factor × size_units × complexity`. Production Pts/Test Pts
become literal sub-totals of Added Points by construction (same way the 7 bucket columns
already sum back to Added Points exactly, per `legend.rs:403`). Cleanest mental model, but it
means Added Points itself changes any time someone tunes `factor_test`/`factor_comment` —
today those two knobs are deliberately isolated from each other for exactly that reason.

**2. Post-hoc proportional allocation** — keep computing Added/Removed as today
(bucket-only), then allocate each change-unit's already-computed points across categories *in
proportion to* that unit's raw content-type mix (e.g. a unit that's 80% production lines by raw
token count gets 80% of its bucket-weighted points attributed to Production Pts).
`factor_production`/`factor_test` would then act as relative weighting inside the split, not an
absolute multiplier. Guarantees the sum, keeps bucket scoring untouched.

**3. Keep both, add a third reconciled column** — leave the two existing axes exactly as-is
(lowest risk, no redefinition of existing columns), and add something like "Production Share of
Effort" as a clearly new, explicitly-derived column (`Added − Removed` rescaled by each
category's raw share) purely as a cross-check, without touching what Production Pts/Test Pts
mean today.

## Why this actually matters for the original concern

Right now, a **moved** file's production/test code is scored at full
`factor_production`/`factor_test` (1.0 default) on the content-type axis, even though the
*same* content is deliberately discounted to `bucket_move` (now 0.1) on the effort axis. So
"moved code is low effort" is only true in Added Points today — Production/Test Pts still
treat it as full-price production/test content. If Production/Test Pts are derived from
Added − Removed (options 1 or 2), moved content automatically inherits the `bucket_move`
discount on *both* axes — which sounds like the actual goal, rather than just "is it possible
mathematically."

## Ripple effects worth flagging before deciding

- Comment/Doc/Traceability need the same treatment, not just Production/Test, or you get a
  partial reconciliation that still doesn't sum.
- Does Removed Points get split by category too? That risks a category "netting negative"
  (e.g. a PR that deletes more test code than it adds), which may read oddly in a "Pts" column.
- This reverses an explicit, documented design choice (`legend.rs`'s "independent axis"
  language) — worth confirming that's intentional and not just fixing the moved-content
  inconsistency specifically.
- A formula change here is scoring-semantics, so it'd need an `ALGORITHM_VERSION` bump and
  legend rewrite, same as Step D2 did.

## Resolved direction (still ideation — not implemented)

Landed on a simpler variant of option 2 above, plus explicit decisions on the two open
questions. Still no files changed; this is the agreed design to implement later.

**Production/Test Pts**: no new weight table at all. Route each `ChangeUnit`/block's
*already-computed* bucket-weighted points (`size_units × bucket_weight × complexity` — exactly
what feeds `added_points` today) directly into `by_artifact.production` or `by_artifact.test`,
keyed by the block's own `is_test_path` (file-level, already computed at every Step A-D2 call
site today). No independent `factor_production`/`factor_test` multiplier, no proportional
cross-line math — `Production Pts + Test Pts` (plus whatever Comment/Doc carve-out below)
equals Added Points by construction. This also means a **moved** production/test file inherits
`bucket_move` on this axis too, instead of being full-priced here while discounted on Added
Points — the original inconsistency that prompted this whole thread.

**Comment/Doc — Option (b)**: keep per-line classification exactly as today
(`classify_c_style_span`/`content_factor`'s own line-level weight), and carve each block's
comment/doc share out *first* (same mechanism as today, same `factor_comment`/`factor_doc`
knobs), before routing the block's *remaining* (non-comment/non-doc) bucket-weighted points to
Production or Test by file. Preserves today's "how much of this PR is comments vs code"
visibility; avoids double-counting a comment line as both Comment Pts and Production/Test Pts.

**Removed Points — Option A: leave unsplit.** Stays exactly as today: one undifferentiated
scalar, no bucket breakdown, no content-type breakdown — consistent with the existing,
deliberate design statement in `legend.rs:461-462` ("never split by bucket or content-type").
Rationale: `removed_points` already covers a narrow, specific scope (content deleted with zero
reuse/move match anywhere in the PR, via `score_unmatched_pure_span`'s `SpanOrigin::Old` arm,
`summary.rs:854-858`) — a mixed edit's "before" text is never counted here at all, it's priced
once into Added Points via its edit_fraction bucket. Splitting it would be new territory, not
an extension of an existing pattern, and risks reading as a net-delta metric (option C,
rejected) rather than "effort added," breaking the report's existing convention of never
netting Added against Removed.

### Still open before implementation
- Whether to also update the doc/legend wording that currently calls Production/Test/Comment/
  Doc "an independent axis... does not sum to Added minus Removed" (`legend.rs:399`), since
  under this design Production/Test (and the carved Comment/Doc) *do* sum back to Added Points.
- `ALGORITHM_VERSION` bump + regression tests proving the new invariant
  (`Production Pts + Test Pts + Comment Pts + Doc Pts == Added Points`, modulo float epsilon)
  and proving a moved production/test file now shows discounted Production/Test Pts.
