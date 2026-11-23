module Score exposing (applyLiveWeights, points, traceabilityPoints)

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

import Model exposing (BucketWeights, EffortWeights, RawScoringGrid, WeightedLocBreakdown, rawScoringGrid)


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


{-| The subset of a `WeightedLocBreakdown` that is genuinely a pure
function of `(raw_grid, bucket weights)` -- see this module's own doc
comment on the Tier-1/Tier-2 split. Every other field on
`WeightedLocBreakdown` (Removed Points, the moved/copied/touched line
counts) is priced by scoring stages that run *before* the bucket-weight
multiply ever happens, or never go through `raw_grid` at all, so
`applyLiveWeights` leaves them untouched. Traceability Pts used to be in
that same "untouched" set too, but it gets its own live recompute now --
see `traceabilityPoints` and `applyLiveWeights`'s own trailing field
update -- since its raw occurrence counts (unlike complexity/content-type)
are on the wire (`WeightedLocBreakdown.traceabilityAddedRemovedCount`/
`.traceabilityRelocatedCount`), so it never needed `raw_grid` to live-update
in the first place.
-}
type alias LiveBreakdownPoints =
    { productionPoints : Float
    , testPoints : Float
    , commentPoints : Float
    , docPoints : Float
    , formattingPoints : Float
    , lowPoints : Float
    , mediumLowPoints : Float
    , mediumHighPoints : Float
    , highPoints : Float
    , movePoints : Float
    , copyPoints : Float
    , newPoints : Float
    , addedPoints : Float
    }


{-| Same `cell`-style arithmetic as `points`, just keeping each addend
(per-bucket total, and per-content-type total across buckets) instead of
collapsing straight to a grand total -- `WeightedLocBreakdown`'s
Production/Test/Comment/Doc Pts are a *content-type* split of the same
already-bucket-weighted points `points` sums as bucket totals, not an
independent weight axis (see `src/weighted_loc/summary/stages/content.rs`:
each block routes its own share of already-bucket-weighted
`block_added_points`, the ratio is fixed by `content_ratio` at
report-generation time, not re-derivable from `raw_grid` alone -- only
*which* bucket a given content-typed cell belongs to can still move with
a live bucket-weight edit, which is exactly what summing each
content-type's cells across all eight buckets captures). `addedPoints`
necessarily equals `points weights grid` for the same `weights.buckets` --
`ScoreTest.elm` checks this invariant directly.
-}
breakdownPoints : BucketWeights -> RawScoringGrid -> LiveBreakdownPoints
breakdownPoints b grid =
    let
        formattingPoints : Float
        formattingPoints =
            (grid.formattingProduction + grid.formattingTest + grid.formattingComment + grid.formattingDoc) * b.bucketFormatting

        lowPoints : Float
        lowPoints =
            (grid.lowProduction + grid.lowTest + grid.lowComment + grid.lowDoc) * b.bucketLow

        mediumLowPoints : Float
        mediumLowPoints =
            (grid.mediumLowProduction + grid.mediumLowTest + grid.mediumLowComment + grid.mediumLowDoc) * b.bucketMediumLow

        mediumHighPoints : Float
        mediumHighPoints =
            (grid.mediumHighProduction + grid.mediumHighTest + grid.mediumHighComment + grid.mediumHighDoc) * b.bucketMediumHigh

        highPoints : Float
        highPoints =
            (grid.highProduction + grid.highTest + grid.highComment + grid.highDoc) * b.bucketHigh

        movePoints : Float
        movePoints =
            (grid.moveProduction + grid.moveTest + grid.moveComment + grid.moveDoc) * b.bucketMove

        copyPoints : Float
        copyPoints =
            (grid.copyProduction + grid.copyTest + grid.copyComment + grid.copyDoc) * b.bucketCopy

        newPoints : Float
        newPoints =
            (grid.newProduction + grid.newTest + grid.newComment + grid.newDoc) * b.bucketNew

        productionPoints : Float
        productionPoints =
            grid.formattingProduction
                * b.bucketFormatting
                + grid.lowProduction
                * b.bucketLow
                + grid.mediumLowProduction
                * b.bucketMediumLow
                + grid.mediumHighProduction
                * b.bucketMediumHigh
                + grid.highProduction
                * b.bucketHigh
                + grid.moveProduction
                * b.bucketMove
                + grid.copyProduction
                * b.bucketCopy
                + grid.newProduction
                * b.bucketNew

        testPoints : Float
        testPoints =
            grid.formattingTest
                * b.bucketFormatting
                + grid.lowTest
                * b.bucketLow
                + grid.mediumLowTest
                * b.bucketMediumLow
                + grid.mediumHighTest
                * b.bucketMediumHigh
                + grid.highTest
                * b.bucketHigh
                + grid.moveTest
                * b.bucketMove
                + grid.copyTest
                * b.bucketCopy
                + grid.newTest
                * b.bucketNew

        commentPoints : Float
        commentPoints =
            grid.formattingComment
                * b.bucketFormatting
                + grid.lowComment
                * b.bucketLow
                + grid.mediumLowComment
                * b.bucketMediumLow
                + grid.mediumHighComment
                * b.bucketMediumHigh
                + grid.highComment
                * b.bucketHigh
                + grid.moveComment
                * b.bucketMove
                + grid.copyComment
                * b.bucketCopy
                + grid.newComment
                * b.bucketNew

        docPoints : Float
        docPoints =
            grid.formattingDoc
                * b.bucketFormatting
                + grid.lowDoc
                * b.bucketLow
                + grid.mediumLowDoc
                * b.bucketMediumLow
                + grid.mediumHighDoc
                * b.bucketMediumHigh
                + grid.highDoc
                * b.bucketHigh
                + grid.moveDoc
                * b.bucketMove
                + grid.copyDoc
                * b.bucketCopy
                + grid.newDoc
                * b.bucketNew
    in
    { productionPoints = productionPoints
    , testPoints = testPoints
    , commentPoints = commentPoints
    , docPoints = docPoints
    , formattingPoints = formattingPoints
    , lowPoints = lowPoints
    , mediumLowPoints = mediumLowPoints
    , mediumHighPoints = mediumHighPoints
    , highPoints = highPoints
    , movePoints = movePoints
    , copyPoints = copyPoints
    , newPoints = newPoints
    , addedPoints =
        formattingPoints + lowPoints + mediumLowPoints + mediumHighPoints + highPoints + movePoints + copyPoints + newPoints
    }


{-| Traceability Pts under a live `traceabilityWeight`/`bucketMove`:
`addedRemovedCount` tagged occurrences (Added/Updated/Removed, see
`weighted_loc::ArtifactTotals`'s own doc) each score at the live
Traceability slider's weight; `relocatedCount` occurrences instead score
at the live Move bucket weight, mirroring
`score_content_type_and_traceability`'s own split
(`src/weighted_loc/summary/stages/content.rs`) exactly -- just replayed
against whatever weight is live right now instead of the one baked in at
report-generation time.
-}
traceabilityPoints : Float -> Float -> Float -> Float -> Float
traceabilityPoints addedRemovedCount relocatedCount liveTraceabilityWeight liveBucketMove =
    addedRemovedCount * liveTraceabilityWeight + relocatedCount * liveBucketMove


{-| The dynamic-weights panel's one entry point: recompute a PR's
bucket/content-type Pts columns (and Added Points) under `liveBuckets`,
and Traceability Pts under `liveTraceabilityWeight`, otherwise returning
`breakdown` unchanged. Removed Points and every line-count field are
carried over as-is -- see `LiveBreakdownPoints`'s own doc comment for why
those can't live-update.
-}
applyLiveWeights : BucketWeights -> Float -> WeightedLocBreakdown -> WeightedLocBreakdown
applyLiveWeights liveBuckets liveTraceabilityWeight breakdown =
    let
        p : LiveBreakdownPoints
        p =
            breakdownPoints liveBuckets (rawScoringGrid breakdown)
    in
    { breakdown
        | productionPoints = p.productionPoints
        , testPoints = p.testPoints
        , commentPoints = p.commentPoints
        , docPoints = p.docPoints
        , formattingPoints = p.formattingPoints
        , lowPoints = p.lowPoints
        , mediumLowPoints = p.mediumLowPoints
        , mediumHighPoints = p.mediumHighPoints
        , highPoints = p.highPoints
        , movePoints = p.movePoints
        , copyPoints = p.copyPoints
        , newPoints = p.newPoints
        , addedPoints = p.addedPoints
        , traceabilityPoints =
            traceabilityPoints
                breakdown.traceabilityAddedRemovedCount
                breakdown.traceabilityRelocatedCount
                liveTraceabilityWeight
                liveBuckets.bucketMove
    }
