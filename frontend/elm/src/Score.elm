module Score exposing (points)

{-| Tier-1 scoring: pure `points = Σ grid × weight`, reimplemented from
`src/weighted_loc/summary/stages/edits.rs`/`content.rs`'s actual bucket-
weight arithmetic -- not approximated. `raw_grid` already sums each
(bucket, content-type) cell's _raw_ substantive size-units (pre-bucket-
weight, pre-complexity: see `edits.rs`'s `block_bucket_raw_units` tally,
filled from `unit.score.size_units` directly, never `size_units *
complexity.multiplier`), so this module is one step downstream of the
pipeline, not a reimplementation of it: it only ever multiplies each raw
cell by its bucket's weight and sums.

This means `points` only ever varies with `EffortWeights.buckets` edits
-- never with a complexity-model change -- matching the Tier-1/Tier-2
weight split already decided for the dashboard's weight-editing panel
(Tier-1 = instantly recomputable client-side from `raw_grid` alone;
Tier-2 = anything that would also need to revisit complexity multipliers,
out of this module's scope entirely). It therefore only reproduces the
real pipeline's `added_points` bit-for-bit when every scored unit's
complexity multiplier was `1.0` to begin with -- see
`raw_grid_weighted_by_bucket_reproduces_added_points`
(`src/weighted_loc/summary/tests.rs`) for the Rust-side proof of exactly
that caveat.

No dependency on anything section-specific (tables, charts) -- pure data
in, data out, per `ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 2's exit
criteria -- so it is reusable unchanged by every later phase/section that
needs a recomputed total.

-}

import Model exposing (BucketWeights, EffortWeights, RawScoringGrid)


points : EffortWeights -> RawScoringGrid -> Float
points weights grid =
    let
        b : BucketWeights
        b =
            weights.buckets

        cell : Float -> Float -> Float -> Float -> Float -> Float
        cell production test comment doc weight =
            (production + test + comment + doc) * weight
    in
    cell grid.formattingProduction grid.formattingTest grid.formattingComment grid.formattingDoc b.bucketFormatting
        + cell grid.lowProduction grid.lowTest grid.lowComment grid.lowDoc b.bucketLow
        + cell grid.mediumLowProduction grid.mediumLowTest grid.mediumLowComment grid.mediumLowDoc b.bucketMediumLow
        + cell grid.mediumHighProduction grid.mediumHighTest grid.mediumHighComment grid.mediumHighDoc b.bucketMediumHigh
        + cell grid.highProduction grid.highTest grid.highComment grid.highDoc b.bucketHigh
        + cell grid.moveProduction grid.moveTest grid.moveComment grid.moveDoc b.bucketMove
        + cell grid.copyProduction grid.copyTest grid.copyComment grid.copyDoc b.bucketCopy
        + cell grid.newProduction grid.newTest grid.newComment grid.newDoc b.bucketNew
