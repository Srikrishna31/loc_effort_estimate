module Score exposing
    ( applyLiveWeights
    , applyShapeComplexity
    , points
    , previewFromReport
    , redistributeContent
    , traceabilityPoints
    )

{-| Tier-1 scoring: pure `points = Σ grid × weight`, reimplemented from
`src/weighted_loc/summary/stages/edits.rs`/`content.rs`'s actual bucket-
weight arithmetic -- not approximated. `raw_grid` already sums each
(bucket, content-type) cell's _raw_ substantive size-units (pre-bucket-
weight, pre-complexity: see `edits.rs`'s `block_bucket_raw_units` tally,
filled from `unit.score.size_units` directly, never `size_units *
complexity.multiplier`), so this module is one step downstream of the
pipeline, not a reimplementation of it: it only ever multiplies each raw
cell by its bucket's weight and sums.

`points`/`breakdownPoints` themselves only ever vary with
`EffortWeights.buckets` edits -- they take an already bucket-weightable
`RawScoringGrid`, not a complexity or content-type model, and know
nothing about either. Live Complexity/Content-type recompute (the
dynamic-weight-adjustment follow-up's Slice 2/3) instead happens
*upstream* of this grid, in `applyShapeComplexity`/`redistributeContent`
-- see each one's own doc comment, and `applyLiveWeights`'s, for how they
chain together and which one is an exact reconstruction versus a
documented approximation.

No dependency on anything section-specific (tables, charts) -- pure data
in, data out, per `ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 2's exit
criteria -- so it is reusable unchanged by every later phase/section that
needs a recomputed total.

-}

import Model
    exposing
        ( BucketWeights
        , ComplexityWeights
        , ContentFactors
        , EffortWeights
        , NeutralContentGrid
        , RawScoringGrid
        , RawScoringGridByShape
        , WeightedLocBreakdown
        , neutralContentGrid
        , rawScoringGrid
        , rawScoringGridByShape
        )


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


{-| Collapses `RawScoringGridByShape`'s Plain/Branch/Nested split back
down to a `RawScoringGrid` shape, scaling each (bucket, shape) cell by
that shape's own live multiplier (capped at `complexityCap`, matching
`complexity.rs:219-224`'s `base.min(complexity_cap)` exactly) before
summing the three shapes back into one cell. This is an *exact*
reconstruction, not an approximation: every unit within one (bucket,
shape) cell always carried that same shape's multiplier in the real
pipeline (`edits.rs:43`'s `size_units * bucket_weight * complexity.multiplier`,
with `block_bucket_raw_units`/`block_shape` keyed identically per block),
so summing `cell * multiplier(shape)` over shapes reproduces the
pipeline's own per-unit arithmetic bit-for-bit for any live
`ComplexityWeights`. The four content-type columns this produces
(production/test/comment/doc) are still the report's *static*
content-factor split (`RawScoringGridByShape`'s cells were filled via
`ratio.split`, the same factor-weighted split `RawScoringGrid` itself
uses) -- composing this with a live content-factor edit is
`redistributeContent`'s job, not this function's.
-}
applyShapeComplexity : ComplexityWeights -> RawScoringGridByShape -> RawScoringGrid
applyShapeComplexity w g =
    let
        plainMult : Float
        plainMult =
            min w.complexityPlain w.complexityCap

        branchMult : Float
        branchMult =
            min w.complexityBranch w.complexityCap

        nestedMult : Float
        nestedMult =
            min w.complexityNested w.complexityCap

        combine : Float -> Float -> Float -> Float
        combine plain branch nested =
            plain * plainMult + branch * branchMult + nested * nestedMult
    in
    { formattingProduction = combine g.formattingPlainProduction g.formattingBranchProduction g.formattingNestedProduction
    , formattingTest = combine g.formattingPlainTest g.formattingBranchTest g.formattingNestedTest
    , formattingComment = combine g.formattingPlainComment g.formattingBranchComment g.formattingNestedComment
    , formattingDoc = combine g.formattingPlainDoc g.formattingBranchDoc g.formattingNestedDoc
    , lowProduction = combine g.lowPlainProduction g.lowBranchProduction g.lowNestedProduction
    , lowTest = combine g.lowPlainTest g.lowBranchTest g.lowNestedTest
    , lowComment = combine g.lowPlainComment g.lowBranchComment g.lowNestedComment
    , lowDoc = combine g.lowPlainDoc g.lowBranchDoc g.lowNestedDoc
    , mediumLowProduction = combine g.mediumLowPlainProduction g.mediumLowBranchProduction g.mediumLowNestedProduction
    , mediumLowTest = combine g.mediumLowPlainTest g.mediumLowBranchTest g.mediumLowNestedTest
    , mediumLowComment = combine g.mediumLowPlainComment g.mediumLowBranchComment g.mediumLowNestedComment
    , mediumLowDoc = combine g.mediumLowPlainDoc g.mediumLowBranchDoc g.mediumLowNestedDoc
    , mediumHighProduction = combine g.mediumHighPlainProduction g.mediumHighBranchProduction g.mediumHighNestedProduction
    , mediumHighTest = combine g.mediumHighPlainTest g.mediumHighBranchTest g.mediumHighNestedTest
    , mediumHighComment = combine g.mediumHighPlainComment g.mediumHighBranchComment g.mediumHighNestedComment
    , mediumHighDoc = combine g.mediumHighPlainDoc g.mediumHighBranchDoc g.mediumHighNestedDoc
    , highProduction = combine g.highPlainProduction g.highBranchProduction g.highNestedProduction
    , highTest = combine g.highPlainTest g.highBranchTest g.highNestedTest
    , highComment = combine g.highPlainComment g.highBranchComment g.highNestedComment
    , highDoc = combine g.highPlainDoc g.highBranchDoc g.highNestedDoc
    , moveProduction = combine g.movePlainProduction g.moveBranchProduction g.moveNestedProduction
    , moveTest = combine g.movePlainTest g.moveBranchTest g.moveNestedTest
    , moveComment = combine g.movePlainComment g.moveBranchComment g.moveNestedComment
    , moveDoc = combine g.movePlainDoc g.moveBranchDoc g.moveNestedDoc
    , copyProduction = combine g.copyPlainProduction g.copyBranchProduction g.copyNestedProduction
    , copyTest = combine g.copyPlainTest g.copyBranchTest g.copyNestedTest
    , copyComment = combine g.copyPlainComment g.copyBranchComment g.copyNestedComment
    , copyDoc = combine g.copyPlainDoc g.copyBranchDoc g.copyNestedDoc
    , newProduction = combine g.newPlainProduction g.newBranchProduction g.newNestedProduction
    , newTest = combine g.newPlainTest g.newBranchTest g.newNestedTest
    , newComment = combine g.newPlainComment g.newBranchComment g.newNestedComment
    , newDoc = combine g.newPlainDoc g.newBranchDoc g.newNestedDoc
    }


{-| Re-derives one bucket's live-factored (comment, doc, code) split from
`NeutralContentGrid`'s pooled pre-factor amounts, mirroring
`ContentRatio::split`/`split_neutral`'s own formula
(`content.rs:586-612`) applied to the bucket's *aggregate* pooled
quantities rather than one block's own token counts. This is only
exact when every block pooled into this bucket cell shared the same
comment/doc/code token ratio to begin with -- `split`'s real per-block
denominator (`comment_weighted + doc_weighted + code_weighted`, using
that one block's own token counts) cannot be recovered from a
bucket-wide sum of already-divided shares, so a bucket mixing (say) a
heavily-commented file with an uncommented one only gets this formula's
*best available* reconstruction, not the pipeline's literal per-block
arithmetic. Degrades gracefully to an all-code split when the bucket's
pooled denominator is `0` (nothing to redistribute).
-}
redistributeContentCell : Float -> Float -> Float -> Float -> Float -> ( Float, Float, Float )
redistributeContentCell liveFactorComment liveFactorDoc neutralComment neutralDoc neutralCode =
    let
        total : Float
        total =
            neutralComment + neutralDoc + neutralCode

        denom : Float
        denom =
            liveFactorComment * neutralComment + liveFactorDoc * neutralDoc + neutralCode
    in
    if denom > 0 then
        let
            comment : Float
            comment =
                total * (liveFactorComment * neutralComment) / denom

            doc : Float
            doc =
                total * (liveFactorDoc * neutralDoc) / denom
        in
        ( comment, doc, total - comment - doc )

    else
        ( 0, 0, total )


{-| Re-splits one bucket's live-redistributed `code` share (see
`redistributeContentCell`) back into Production/Test using `base`'s own
existing production:test ratio for that bucket as a proxy -- the real
pipeline resolves this per block from `is_test`, which
`NeutralContentGrid`'s pooled `code` field no longer distinguishes.
Falls back to crediting it all to Production when `base` carries no
production/test evidence at all for this bucket (both `0`), rather than
dividing by zero.
-}
splitCodeByExistingRatio : Float -> Float -> Float -> ( Float, Float )
splitCodeByExistingRatio baseProduction baseTest code =
    let
        codeTotal : Float
        codeTotal =
            baseProduction + baseTest
    in
    if codeTotal > 0 then
        ( code * (baseProduction / codeTotal), code * (baseTest / codeTotal) )

    else
        ( code, 0 )


{-| Live Content-type recompute: re-derives every bucket's
Production/Test/Comment/Doc split under `liveFactors` from
`NeutralContentGrid`, using `base`'s own existing Production:Test ratio
to re-apportion each bucket's redistributed `code` share (see
`splitCodeByExistingRatio`). `base` is usually `rawScoringGrid breakdown`
(Content-type live alone) or `applyShapeComplexity`'s own output (when
Complexity and Content-type are both live at once -- threading the
complexity-adjusted grid through keeps that combination exact on its
Production/Test axis, approximate only on the Comment/Doc split
`redistributeContentCell` already documents). See this function's own
doc and `redistributeContentCell`'s for the one known approximation.
-}
redistributeContent : ContentFactors -> NeutralContentGrid -> RawScoringGrid -> RawScoringGrid
redistributeContent factors neutral base =
    let
        bucket : Float -> Float -> Float -> Float -> Float -> { production : Float, test : Float, comment : Float, doc : Float }
        bucket baseProduction baseTest neutralComment neutralDoc neutralCode =
            let
                ( comment, doc, code ) =
                    redistributeContentCell factors.factorComment factors.factorDoc neutralComment neutralDoc neutralCode

                ( production, test ) =
                    splitCodeByExistingRatio baseProduction baseTest code
            in
            { production = production, test = test, comment = comment, doc = doc }

        formatting_ =
            bucket base.formattingProduction base.formattingTest neutral.formattingNeutralComment neutral.formattingNeutralDoc neutral.formattingNeutralCode

        low_ =
            bucket base.lowProduction base.lowTest neutral.lowNeutralComment neutral.lowNeutralDoc neutral.lowNeutralCode

        mediumLow_ =
            bucket base.mediumLowProduction base.mediumLowTest neutral.mediumLowNeutralComment neutral.mediumLowNeutralDoc neutral.mediumLowNeutralCode

        mediumHigh_ =
            bucket base.mediumHighProduction base.mediumHighTest neutral.mediumHighNeutralComment neutral.mediumHighNeutralDoc neutral.mediumHighNeutralCode

        high_ =
            bucket base.highProduction base.highTest neutral.highNeutralComment neutral.highNeutralDoc neutral.highNeutralCode

        move_ =
            bucket base.moveProduction base.moveTest neutral.moveNeutralComment neutral.moveNeutralDoc neutral.moveNeutralCode

        copy_ =
            bucket base.copyProduction base.copyTest neutral.copyNeutralComment neutral.copyNeutralDoc neutral.copyNeutralCode

        new_ =
            bucket base.newProduction base.newTest neutral.newNeutralComment neutral.newNeutralDoc neutral.newNeutralCode
    in
    { formattingProduction = formatting_.production
    , formattingTest = formatting_.test
    , formattingComment = formatting_.comment
    , formattingDoc = formatting_.doc
    , lowProduction = low_.production
    , lowTest = low_.test
    , lowComment = low_.comment
    , lowDoc = low_.doc
    , mediumLowProduction = mediumLow_.production
    , mediumLowTest = mediumLow_.test
    , mediumLowComment = mediumLow_.comment
    , mediumLowDoc = mediumLow_.doc
    , mediumHighProduction = mediumHigh_.production
    , mediumHighTest = mediumHigh_.test
    , mediumHighComment = mediumHigh_.comment
    , mediumHighDoc = mediumHigh_.doc
    , highProduction = high_.production
    , highTest = high_.test
    , highComment = high_.comment
    , highDoc = high_.doc
    , moveProduction = move_.production
    , moveTest = move_.test
    , moveComment = move_.comment
    , moveDoc = move_.doc
    , copyProduction = copy_.production
    , copyTest = copy_.test
    , copyComment = copy_.comment
    , copyDoc = copy_.doc
    , newProduction = new_.production
    , newTest = new_.test
    , newComment = new_.comment
    , newDoc = new_.doc
    }


{-| The dynamic-weights panel's one entry point: recompute a PR's
bucket/content-type Pts columns (and Added Points) under `liveBuckets`,
optionally under `liveComplexity`/`liveContentFactors` too, and
Traceability Pts under `liveTraceabilityWeight`, otherwise returning
`breakdown` unchanged. Removed Points and every line-count field are
carried over as-is -- see `LiveBreakdownPoints`'s own doc comment for why
those can't live-update.

`liveComplexity`/`liveContentFactors` are `Maybe`, mirroring
`WeightsPanel.State`'s own `Nothing` = "untouched" convention, and
deliberately *not* resolved to the report's own defaults before this
function sees them: `redistributeContent`'s bucket-pooled reconstruction
is only an approximation (see its own doc), so resolving a `Nothing`
content-factor slider to the report's baked `ContentFactors` and running
it through `redistributeContent` anyway would introduce that
approximation's noise even when the user never touched the slider.
Passing `Nothing` instead skips that stage outright, so a caller whose
Complexity/Content-type sliders are both still at their initial
`Nothing` gets `applyLiveWeights`'s original bucket-weight-only behavior
back out, bit-for-bit -- same as before this slice existed.
`applyShapeComplexity` has no such caveat (it is an exact reconstruction
for *any* `ComplexityWeights`, see its own doc), so a `Just` there never
costs any precision either way; it is still `Maybe` purely so the two
sliders share one consistent calling convention.

`liveFactorProduction`/`liveFactorTest` are deliberately plain `Float`,
not `Maybe`, mirroring `liveTraceabilityWeight`'s own convention, not
`liveContentFactors`'s: unlike Comment/Doc's bucket-pooled split,
`grid`'s Production/Test cells (`raw_grid` on the wire) are never
factor-weighted in the first place (see
`src/weighted_loc/summary/stages/content.rs`'s `apply_content_split_raw`
-- it has no `factor_production`/`factor_test` multiply, unlike
`apply_content_split`'s own), so there is no approximation risk in
applying *some* factor unconditionally -- the caller must always resolve
these from `WeightsPanel.effectiveContentFactors`, never from
`WeightsPanel.liveContentFactors`'s raw `Maybe`, or an untouched slider
would wrongly drop the report's own baked `factor_production`/
`factor_test` default the moment *any* other slider (e.g. a bucket
weight) triggers a recompute. At the `1.0` default this multiply is a
no-op and `Production Pts + Test Pts + Comment Pts + Doc Pts ==
addedPoints` still holds exactly, same invariant `breakdownPoints`
always gave; away from `1.0` it deliberately does not -- see
`ALGORITHM_VERSION`'s Rust-side bump note and the report's own
Coefficients legend for the same caveat restated for a reader of the
static report.
-}
applyLiveWeights : BucketWeights -> Maybe ComplexityWeights -> Maybe ContentFactors -> Float -> Float -> Float -> WeightedLocBreakdown -> WeightedLocBreakdown
applyLiveWeights liveBuckets liveComplexity liveContentFactors liveFactorProduction liveFactorTest liveTraceabilityWeight breakdown =
    let
        complexityAdjusted : RawScoringGrid
        complexityAdjusted =
            case liveComplexity of
                Just w ->
                    applyShapeComplexity w (rawScoringGridByShape breakdown)

                Nothing ->
                    rawScoringGrid breakdown

        grid : RawScoringGrid
        grid =
            case liveContentFactors of
                Just factors ->
                    redistributeContent factors (neutralContentGrid breakdown) complexityAdjusted

                Nothing ->
                    complexityAdjusted

        p : LiveBreakdownPoints
        p =
            breakdownPoints liveBuckets grid
    in
    { breakdown
        | productionPoints = p.productionPoints * liveFactorProduction
        , testPoints = p.testPoints * liveFactorTest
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


{-| Preview weights against the scanned score, not a replacement score
reconstructed from the grid. For example, Rust's `apply_cross_pr_corrections`
adjusts recorded bucket totals without updating this grid. Replay both
sets of weights with complexity applied, and use the replay's relative
change per novelty bucket. A bucket-only edit therefore scales only its
recorded bucket. Zero-weight buckets have no scored baseline to scale;
use the replayed points directly so they can start earning points.

The content columns are a separate replay estimate: apply the change
from the report-weight replay to the scanned content totals. This does
not try to reconcile differences already present in the scanned report.

The second result is the adjusted, preview-only split (Production, Test,
Other). Allocate the live novelty score by the replayed content shares at
neutral Production/Test multipliers, then apply the current multipliers
to their shares. Other includes comments, docs and any points without
content data. Summing the split gives the adjusted total.

-}
previewFromReport :
    EffortWeights
    -> { buckets : BucketWeights, complexity : Maybe ComplexityWeights, content : ContentFactors, traceability : Float }
    -> WeightedLocBreakdown
    -> ( WeightedLocBreakdown, ( Float, Float, Float ) )
previewFromReport report live scanned =
    let
        baseline : WeightedLocBreakdown
        baseline =
            applyLiveWeights report.buckets (Just report.complexity) Nothing report.content.factorProduction report.content.factorTest report.traceability.traceabilityWeight scanned

        complexity : Maybe ComplexityWeights
        complexity =
            Just (Maybe.withDefault report.complexity live.complexity)

        novelty : WeightedLocBreakdown
        novelty =
            applyLiveWeights live.buckets complexity Nothing 1 1 live.traceability scanned

        content : WeightedLocBreakdown
        content =
            if report.content.factorComment == live.content.factorComment && report.content.factorDoc == live.content.factorDoc then
                novelty

            else
                applyLiveWeights live.buckets complexity (Just live.content) 1 1 live.traceability scanned

        bucket : (BucketWeights -> Float) -> (WeightedLocBreakdown -> Float) -> Float
        bucket weight pick =
            if weight report.buckets == 0 then
                pick novelty

            else if pick baseline > 0 then
                pick scanned * (pick novelty / pick baseline)

            else
                -- Preserve scanned work not represented in the replay grid.
                pick scanned * (weight live.buckets / weight report.buckets) + pick novelty

        buckets : WeightedLocBreakdown
        buckets =
            { scanned
                | formattingPoints = bucket .bucketFormatting .formattingPoints
                , lowPoints = bucket .bucketLow .lowPoints
                , mediumLowPoints = bucket .bucketMediumLow .mediumLowPoints
                , mediumHighPoints = bucket .bucketMediumHigh .mediumHighPoints
                , highPoints = bucket .bucketHigh .highPoints
                , movePoints = bucket .bucketMove .movePoints
                , copyPoints = bucket .bucketCopy .copyPoints
                , newPoints = bucket .bucketNew .newPoints
            }

        contentDelta : Float -> (WeightedLocBreakdown -> Float) -> Float
        contentDelta factor pick =
            max 0 (pick scanned + (factor * pick content - pick baseline))

        added : Float
        added =
            buckets.formattingPoints + buckets.lowPoints + buckets.mediumLowPoints + buckets.mediumHighPoints + buckets.highPoints + buckets.movePoints + buckets.copyPoints + buckets.newPoints

        contentTotal : Float
        contentTotal =
            content.productionPoints + content.testPoints + content.commentPoints + content.docPoints

        allocate : Float -> Float
        allocate replayed =
            if contentTotal > 0 then
                added * (replayed / contentTotal)

            else
                0

        production : Float
        production =
            allocate content.productionPoints

        test : Float
        test =
            allocate content.testPoints
    in
    ( { buckets
        | addedPoints = added
        , productionPoints =
            if live.content.factorProduction == 0 then
                0

            else
                contentDelta live.content.factorProduction .productionPoints
        , testPoints =
            if live.content.factorTest == 0 then
                0

            else
                contentDelta live.content.factorTest .testPoints
        , commentPoints = contentDelta 1 .commentPoints
        , docPoints = contentDelta 1 .docPoints
        , traceabilityPoints = max 0 (scanned.traceabilityPoints + (novelty.traceabilityPoints - baseline.traceabilityPoints))
      }
    , ( production * live.content.factorProduction
      , test * live.content.factorTest
      , max 0 (added - production - test)
      )
    )
