module ScoreTest exposing
    ( applyLiveWeightsProductionTestFactorSuite
    , applyLiveWeightsSuite
    , applyShapeComplexitySuite
    , baseWeights
    , liveComplexityAndContentChainSuite
    , previewFromReportSuite
    , redistributeContentSuite
    , suite
    )

{-| `ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 2 task 3's parity test,
Elm side. The fixture below -- one fixed `RawScoringGrid` plus four
`EffortWeights` variants and their expected `points` -- is hand-copied
from `src/weighted_loc/summary/tests.rs`'s
`raw_grid_parity_fixture_for_elm_score_test`, itself the same synthetic
diff as `raw_grid_weighted_by_bucket_reproduces_added_points`
(complexity-plain, so the grid-reproduction formula holds bit-for-bit)
scored once for real by the actual Rust pipeline under each weight set.
So this is a genuine cross-language check: the expected numbers below
came from the real `score_pr_diff` output, not from reimplementing the
arithmetic independently on both sides. If the Rust fixture or its
raw\_grid numbers ever change, update both files together.
-}

import Expect
import Generated.Types exposing (WeightedLocBreakdown)
import Model
    exposing
        ( BucketWeights
        , ComplexityWeights
        , ContentFactors
        , EffortWeights
        , NeutralContentGrid
        , RawScoringGrid
        , RawScoringGridByShape
        )
import Score
import Test exposing (Test, describe, test)


{-| Only `Low.production = 0.5` and `New.production = 1.6` are non-zero
-- the fixture's diff only ever touches those two (bucket, content-type)
cells; every other cell is `0.0`, same "zero-filled, never missing"
convention `rows::RawScoringGrid` documents.
-}
grid : RawScoringGrid
grid =
    { formattingProduction = 0
    , formattingTest = 0
    , formattingComment = 0
    , formattingDoc = 0
    , lowProduction = 0.5
    , lowTest = 0
    , lowComment = 0
    , lowDoc = 0
    , mediumLowProduction = 0
    , mediumLowTest = 0
    , mediumLowComment = 0
    , mediumLowDoc = 0
    , mediumHighProduction = 0
    , mediumHighTest = 0
    , mediumHighComment = 0
    , mediumHighDoc = 0
    , highProduction = 0
    , highTest = 0
    , highComment = 0
    , highDoc = 0
    , moveProduction = 0
    , moveTest = 0
    , moveComment = 0
    , moveDoc = 0
    , copyProduction = 0
    , copyTest = 0
    , copyComment = 0
    , copyDoc = 0
    , newProduction = 1.6
    , newTest = 0
    , newComment = 0
    , newDoc = 0
    }


{-| Every sub-struct except `buckets` stays at `EffortWeights::default()`
(`src/weighted_loc/types.rs`) across all four variants below -- `Score.points`
only ever reads `.buckets` (see `Score.elm`'s own doc on the Tier-1/Tier-2
split), so these other fields don't affect the result, but a full literal
is still required since Elm records have no `..Default::default()`
equivalent without one to spread from.
-}
baseWeights : EffortWeights
baseWeights =
    { buckets =
        { bucketFormatting = 0.0
        , bucketLow = 0.15
        , bucketMediumLow = 0.4
        , bucketMediumHigh = 0.7
        , bucketHigh = 1.0
        , bucketMove = 0.1
        , bucketCopy = 0.125
        , bucketNew = 1.0
        , thresholdLow = 0.2
        , thresholdMediumLow = 0.5
        , thresholdMediumHigh = 0.8
        }
    , moveDetect =
        { moveMatchThreshold = 0.3
        , moveMinTokens = 10
        , moveMinDistinctTokens = 3
        , moveCandidateBudget = 50000
        }
    , crossPrMove =
        { crossPrMoveMatchThreshold = 0.3
        , crossPrMoveMinTokens = 10
        , crossPrMoveMinDistinctTokens = 3
        , crossPrMoveCandidateBudget = 50000
        , crossPrMoveMaxDays = 180
        }
    , copyDetect =
        { copyDetectShingleSize = 8
        , copyDetectMinhashCount = 128
        , copyDetectLshBands = 32
        , copyDetectLshRows = 4
        , copyDetectMinTokens = 40
        , copyDetectMatchThreshold = 0.5
        , copyDetectMaxTreeFiles = 20000
        }
    , complexity =
        { complexityPlain = 1.0
        , complexityBranch = 1.3
        , complexityNested = 1.6
        , complexityCap = 1.6
        , tokensPerUnit = 10.0
        }
    , content =
        { factorProduction = 1.0
        , factorTest = 1.0
        , factorComment = 1.0
        , factorDoc = 1.0
        , factorBlank = 0.0
        , removedContentWeight = 0.3
        }
    , traceability =
        { traceabilityWeight = 1.0
        , polyspaceJustificationWeight = 1.0
        , ctcJustificationWeight = 1.0
        , traceabilityTagPatterns = []
        }
    }


previewFromReportSuite : Test
previewFromReportSuite =
    let
        buckets : BucketWeights
        buckets =
            baseWeights.buckets

        fixture : WeightedLocBreakdown
        fixture =
            { liveWeightsFixtureBreakdown
                | addedPoints = 200
                , formattingPoints = 0
                , lowPoints = 0
                , mediumLowPoints = 0
                , mediumHighPoints = 0
                , highPoints = 50
                , movePoints = 0
                , copyPoints = 0
                , newPoints = 150
            }

        preview : BucketWeights -> ContentFactors -> ( WeightedLocBreakdown, ( Float, Float, Float ) )
        preview edited content =
            Score.previewFromReport baseWeights
                { buckets = edited, complexity = Nothing, content = content, traceability = baseWeights.traceability.traceabilityWeight }
                fixture

        factors : ContentFactors
        factors =
            baseWeights.content
    in
    describe "What-if preview against the scanned baseline"
        [ test "increasing a zero-weight bucket adds complexity-adjusted points without replacing other scanned scores" <|
            \_ ->
                let
                    first : WeightedLocBreakdown
                    first =
                        Tuple.first (preview { buckets | bucketFormatting = 0.25 } factors)

                    second : WeightedLocBreakdown
                    second =
                        Tuple.first (preview { buckets | bucketFormatting = 0.5 } factors)
                in
                Expect.all
                    [ \_ -> Expect.within (Expect.Absolute 1.0e-9) 227.3 first.addedPoints
                    , \_ -> Expect.within (Expect.Absolute 1.0e-9) 254.6 second.addedPoints
                    , \_ -> Expect.within (Expect.Absolute 1.0e-9) 54.6 second.formattingPoints
                    , \_ -> Expect.equal ( 50, 150 ) ( second.highPoints, second.newPoints )
                    ]
                    ()
        , test "editing a previously scored bucket scales the recorded bucket even when the grid disagrees" <|
            \_ ->
                let
                    next : WeightedLocBreakdown
                    next =
                        Tuple.first (preview { buckets | bucketNew = 0.5 } factors)
                in
                Expect.equal ( 125, 75, 50 ) ( next.addedPoints, next.newPoints, next.highPoints )
        , test "Test applies only the delta from its estimated share of the live novelty total" <|
            \_ ->
                -- The fixture has one quarter of its shaped grid in each content type.
                [ preview buckets factors
                , preview buckets { factors | factorTest = 2 }
                , preview buckets { factors | factorTest = 0 }
                , preview { buckets | bucketNew = 0.5 } { factors | factorTest = 2 }
                ]
                    |> List.map (Tuple.mapFirst .addedPoints)
                    |> Expect.equal
                        [ ( 200, ( 50, 50, 100 ) )
                        , ( 200, ( 50, 100, 100 ) )
                        , ( 200, ( 50, 0, 100 ) )
                        , ( 125, ( 31.25, 62.5, 62.5 ) )
                        ]
        , test "Production and Test adjustments compose without changing recorded novelty or removed points" <|
            \_ ->
                let
                    ( breakdown, adjusted ) =
                        preview buckets { factors | factorProduction = 2, factorTest = 0.5 }
                in
                Expect.equal ( 200, ( 100, 25, 100 ), fixture.removedPoints )
                    ( breakdown.addedPoints, adjusted, breakdown.removedPoints )
        , test "points without replayable content remain in Other" <|
            \_ ->
                let
                    complexity : ComplexityWeights
                    complexity =
                        baseWeights.complexity

                    cappedReport : EffortWeights
                    cappedReport =
                        { baseWeights | complexity = { complexity | complexityCap = 0 } }
                in
                Score.previewFromReport cappedReport
                    { buckets = buckets, complexity = Nothing, content = { factors | factorTest = 2 }, traceability = cappedReport.traceability.traceabilityWeight }
                    fixture
                    |> Tuple.second
                    |> Expect.equal ( 0, 0, 200 )
        ]


suite : Test
suite =
    describe "Score.points parity (Rust `raw_grid_parity_fixture_for_elm_score_test`)"
        [ test "defaults: bucket_low=0.15, bucket_new=1.0" <|
            \_ ->
                let
                    b : BucketWeights
                    b =
                        baseWeights.buckets

                    weights : EffortWeights
                    weights =
                        { baseWeights | buckets = { b | bucketLow = 0.15, bucketNew = 1.0 } }
                in
                Expect.within (Expect.Absolute 1.0e-9) 1.675 (Score.points weights grid)
        , test "all-zero: every bucket weight 0.0" <|
            \_ ->
                let
                    b : BucketWeights
                    b =
                        baseWeights.buckets

                    weights : EffortWeights
                    weights =
                        { baseWeights
                            | buckets =
                                { b
                                    | bucketFormatting = 0.0
                                    , bucketLow = 0.0
                                    , bucketMediumLow = 0.0
                                    , bucketMediumHigh = 0.0
                                    , bucketHigh = 0.0
                                    , bucketMove = 0.0
                                    , bucketCopy = 0.0
                                    , bucketNew = 0.0
                                }
                        }
                in
                Expect.within (Expect.Absolute 1.0e-9) 0.0 (Score.points weights grid)
        , test "all-max: every bucket weight 1.0" <|
            \_ ->
                let
                    b : BucketWeights
                    b =
                        baseWeights.buckets

                    weights : EffortWeights
                    weights =
                        { baseWeights
                            | buckets =
                                { b
                                    | bucketFormatting = 1.0
                                    , bucketLow = 1.0
                                    , bucketMediumLow = 1.0
                                    , bucketMediumHigh = 1.0
                                    , bucketHigh = 1.0
                                    , bucketMove = 1.0
                                    , bucketCopy = 1.0
                                    , bucketNew = 1.0
                                }
                        }
                in
                Expect.within (Expect.Absolute 1.0e-9) 2.1 (Score.points weights grid)
        , test "custom: bucket_low=0.2, bucket_new=0.9" <|
            \_ ->
                let
                    b : BucketWeights
                    b =
                        baseWeights.buckets

                    weights : EffortWeights
                    weights =
                        { baseWeights | buckets = { b | bucketLow = 0.2, bucketNew = 0.9 } }
                in
                Expect.within (Expect.Absolute 1.0e-9) 1.54 (Score.points weights grid)
        ]


{-| `applyLiveWeights`'s own fixture: every bucket carries the same four
content-type cells (`production = 1, test = 10, comment = 100, doc =
1000`), so each bucket's weight is the only thing distinguishing one
bucket's point total from another's, and each content-type's cross-bucket
sum stays easy to hand-check too. Every non-grid field (Removed Pts, the
four line counts) is a distinct sentinel so an accidental overwrite fails
loudly, same "distinct value per field" convention as
`ModelTest.sampleBreakdown`. `traceabilityAddedRemovedCount = 2` and
`traceabilityRelocatedCount = 3` are deliberately small, easy-to-hand-check
numbers (not sentinels) since `applyLiveWeightsSuite` now exercises the
live Traceability-Pts recompute those two feed.

The Slice 2/3 by-shape (96) and neutral-content (24) fields below are all
set to `7`/`9` respectively -- deliberately nonzero and distinct from
every other field here -- so the tests below that call `applyLiveWeights`
with `Nothing Nothing` (untouched Complexity/Content-type sliders) prove
these populated raw fields genuinely get ignored (exact passthrough),
not just "zero in, zero out" by coincidence.
-}
liveWeightsFixtureBreakdown : WeightedLocBreakdown
liveWeightsFixtureBreakdown =
    { addedPoints = -1
    , removedPoints = 42.5
    , formattingPoints = -1
    , lowPoints = -1
    , mediumLowPoints = -1
    , mediumHighPoints = -1
    , highPoints = -1
    , movePoints = -1
    , copyPoints = -1
    , newPoints = -1
    , productionPoints = -1
    , testPoints = -1
    , commentPoints = -1
    , docPoints = -1
    , traceabilityPoints = -1
    , traceabilityAddedRemovedCount = 2
    , traceabilityRelocatedCount = 3
    , formattingProduction = 1
    , formattingTest = 10
    , formattingComment = 100
    , formattingDoc = 1000
    , lowProduction = 1
    , lowTest = 10
    , lowComment = 100
    , lowDoc = 1000
    , mediumLowProduction = 1
    , mediumLowTest = 10
    , mediumLowComment = 100
    , mediumLowDoc = 1000
    , mediumHighProduction = 1
    , mediumHighTest = 10
    , mediumHighComment = 100
    , mediumHighDoc = 1000
    , highProduction = 1
    , highTest = 10
    , highComment = 100
    , highDoc = 1000
    , moveProduction = 1
    , moveTest = 10
    , moveComment = 100
    , moveDoc = 1000
    , copyProduction = 1
    , copyTest = 10
    , copyComment = 100
    , copyDoc = 1000
    , newProduction = 1
    , newTest = 10
    , newComment = 100
    , newDoc = 1000
    , formattingPlainProduction = 7
    , formattingPlainTest = 7
    , formattingPlainComment = 7
    , formattingPlainDoc = 7
    , formattingBranchProduction = 7
    , formattingBranchTest = 7
    , formattingBranchComment = 7
    , formattingBranchDoc = 7
    , formattingNestedProduction = 7
    , formattingNestedTest = 7
    , formattingNestedComment = 7
    , formattingNestedDoc = 7
    , lowPlainProduction = 7
    , lowPlainTest = 7
    , lowPlainComment = 7
    , lowPlainDoc = 7
    , lowBranchProduction = 7
    , lowBranchTest = 7
    , lowBranchComment = 7
    , lowBranchDoc = 7
    , lowNestedProduction = 7
    , lowNestedTest = 7
    , lowNestedComment = 7
    , lowNestedDoc = 7
    , mediumLowPlainProduction = 7
    , mediumLowPlainTest = 7
    , mediumLowPlainComment = 7
    , mediumLowPlainDoc = 7
    , mediumLowBranchProduction = 7
    , mediumLowBranchTest = 7
    , mediumLowBranchComment = 7
    , mediumLowBranchDoc = 7
    , mediumLowNestedProduction = 7
    , mediumLowNestedTest = 7
    , mediumLowNestedComment = 7
    , mediumLowNestedDoc = 7
    , mediumHighPlainProduction = 7
    , mediumHighPlainTest = 7
    , mediumHighPlainComment = 7
    , mediumHighPlainDoc = 7
    , mediumHighBranchProduction = 7
    , mediumHighBranchTest = 7
    , mediumHighBranchComment = 7
    , mediumHighBranchDoc = 7
    , mediumHighNestedProduction = 7
    , mediumHighNestedTest = 7
    , mediumHighNestedComment = 7
    , mediumHighNestedDoc = 7
    , highPlainProduction = 7
    , highPlainTest = 7
    , highPlainComment = 7
    , highPlainDoc = 7
    , highBranchProduction = 7
    , highBranchTest = 7
    , highBranchComment = 7
    , highBranchDoc = 7
    , highNestedProduction = 7
    , highNestedTest = 7
    , highNestedComment = 7
    , highNestedDoc = 7
    , movePlainProduction = 7
    , movePlainTest = 7
    , movePlainComment = 7
    , movePlainDoc = 7
    , moveBranchProduction = 7
    , moveBranchTest = 7
    , moveBranchComment = 7
    , moveBranchDoc = 7
    , moveNestedProduction = 7
    , moveNestedTest = 7
    , moveNestedComment = 7
    , moveNestedDoc = 7
    , copyPlainProduction = 7
    , copyPlainTest = 7
    , copyPlainComment = 7
    , copyPlainDoc = 7
    , copyBranchProduction = 7
    , copyBranchTest = 7
    , copyBranchComment = 7
    , copyBranchDoc = 7
    , copyNestedProduction = 7
    , copyNestedTest = 7
    , copyNestedComment = 7
    , copyNestedDoc = 7
    , newPlainProduction = 7
    , newPlainTest = 7
    , newPlainComment = 7
    , newPlainDoc = 7
    , newBranchProduction = 7
    , newBranchTest = 7
    , newBranchComment = 7
    , newBranchDoc = 7
    , newNestedProduction = 7
    , newNestedTest = 7
    , newNestedComment = 7
    , newNestedDoc = 7
    , formattingNeutralComment = 9
    , formattingNeutralDoc = 9
    , formattingNeutralCode = 9
    , lowNeutralComment = 9
    , lowNeutralDoc = 9
    , lowNeutralCode = 9
    , mediumLowNeutralComment = 9
    , mediumLowNeutralDoc = 9
    , mediumLowNeutralCode = 9
    , mediumHighNeutralComment = 9
    , mediumHighNeutralDoc = 9
    , mediumHighNeutralCode = 9
    , highNeutralComment = 9
    , highNeutralDoc = 9
    , highNeutralCode = 9
    , moveNeutralComment = 9
    , moveNeutralDoc = 9
    , moveNeutralCode = 9
    , copyNeutralComment = 9
    , copyNeutralDoc = 9
    , copyNeutralCode = 9
    , newNeutralComment = 9
    , newNeutralDoc = 9
    , newNeutralCode = 9
    , movedLines = 11
    , movedLinesCrossPr = 12
    , copiedLines = 13
    , prTouchedLines = 14
    }


liveWeightsFixtureBuckets : BucketWeights
liveWeightsFixtureBuckets =
    { bucketFormatting = 1
    , bucketLow = 2
    , bucketMediumLow = 3
    , bucketMediumHigh = 4
    , bucketHigh = 5
    , bucketMove = 6
    , bucketCopy = 7
    , bucketNew = 8
    , thresholdLow = 0.2
    , thresholdMediumLow = 0.5
    , thresholdMediumHigh = 0.8
    }


{-| Deliberately distinct from every `liveWeightsFixtureBuckets` field
(including its own `bucketMove = 6`) so a mix-up between the Traceability
slider's live weight and the live Move bucket weight fails loudly in
`traceabilityPoints`'s `addedRemovedCount * liveTraceabilityWeight +
relocatedCount * liveBucketMove` formula.
-}
liveTraceabilityWeightFixture : Float
liveTraceabilityWeightFixture =
    10


applyLiveWeightsSuite : Test
applyLiveWeightsSuite =
    describe "Score.applyLiveWeights"
        [ test "per-bucket Pts columns scale by that bucket's own weight" <|
            \_ ->
                let
                    result : WeightedLocBreakdown
                    result =
                        Score.applyLiveWeights liveWeightsFixtureBuckets Nothing Nothing 1.0 1.0 liveTraceabilityWeightFixture liveWeightsFixtureBreakdown
                in
                Expect.all
                    [ .formattingPoints >> Expect.within (Expect.Absolute 1.0e-9) 1111
                    , .lowPoints >> Expect.within (Expect.Absolute 1.0e-9) 2222
                    , .mediumLowPoints >> Expect.within (Expect.Absolute 1.0e-9) 3333
                    , .mediumHighPoints >> Expect.within (Expect.Absolute 1.0e-9) 4444
                    , .highPoints >> Expect.within (Expect.Absolute 1.0e-9) 5555
                    , .movePoints >> Expect.within (Expect.Absolute 1.0e-9) 6666
                    , .copyPoints >> Expect.within (Expect.Absolute 1.0e-9) 7777
                    , .newPoints >> Expect.within (Expect.Absolute 1.0e-9) 8888
                    ]
                    result
        , test "per-content-type Pts columns sum that content's cell across all eight buckets" <|
            \_ ->
                let
                    result : WeightedLocBreakdown
                    result =
                        Score.applyLiveWeights liveWeightsFixtureBuckets Nothing Nothing 1.0 1.0 liveTraceabilityWeightFixture liveWeightsFixtureBreakdown
                in
                Expect.all
                    [ .productionPoints >> Expect.within (Expect.Absolute 1.0e-9) 36
                    , .testPoints >> Expect.within (Expect.Absolute 1.0e-9) 360
                    , .commentPoints >> Expect.within (Expect.Absolute 1.0e-9) 3600
                    , .docPoints >> Expect.within (Expect.Absolute 1.0e-9) 36000
                    ]
                    result
        , test "Added Points equals both the bucket-total sum and the content-type-total sum" <|
            \_ ->
                let
                    result : WeightedLocBreakdown
                    result =
                        Score.applyLiveWeights liveWeightsFixtureBuckets Nothing Nothing 1.0 1.0 liveTraceabilityWeightFixture liveWeightsFixtureBreakdown
                in
                Expect.within (Expect.Absolute 1.0e-9) 39996 result.addedPoints
        , test "Added Points matches Score.points for the same (grid, bucket weights)" <|
            \_ ->
                let
                    weights : EffortWeights
                    weights =
                        { baseWeights | buckets = liveWeightsFixtureBuckets }

                    result : WeightedLocBreakdown
                    result =
                        Score.applyLiveWeights liveWeightsFixtureBuckets Nothing Nothing 1.0 1.0 liveTraceabilityWeightFixture liveWeightsFixtureBreakdown
                in
                Expect.within (Expect.Absolute 1.0e-9)
                    (Score.points weights (Model.rawScoringGrid liveWeightsFixtureBreakdown))
                    result.addedPoints
        , test "Traceability Pts recomputes under the live Traceability weight and live Move bucket weight" <|
            \_ ->
                let
                    result : WeightedLocBreakdown
                    result =
                        Score.applyLiveWeights liveWeightsFixtureBuckets Nothing Nothing 1.0 1.0 liveTraceabilityWeightFixture liveWeightsFixtureBreakdown
                in
                -- traceabilityAddedRemovedCount (2) * liveTraceabilityWeightFixture (10)
                --   + traceabilityRelocatedCount (3) * liveWeightsFixtureBuckets.bucketMove (6)
                --   = 20 + 18 = 38
                Expect.within (Expect.Absolute 1.0e-9) 38 result.traceabilityPoints
        , test "Removed Points and every line count pass through unchanged" <|
            \_ ->
                let
                    result : WeightedLocBreakdown
                    result =
                        Score.applyLiveWeights liveWeightsFixtureBuckets Nothing Nothing 1.0 1.0 liveTraceabilityWeightFixture liveWeightsFixtureBreakdown
                in
                Expect.all
                    [ .removedPoints >> Expect.within (Expect.Absolute 1.0e-9) 42.5
                    , .movedLines >> Expect.equal 11
                    , .movedLinesCrossPr >> Expect.equal 12
                    , .copiedLines >> Expect.equal 13
                    , .prTouchedLines >> Expect.equal 14
                    ]
                    result
        ]


{-| `ALGORITHM_VERSION` 9's reinstated live multiplier (see
`apply_content_split`'s own Rust-side doc comment and
`WeightsPanel.elm`'s module doc comment): at the shared `1.0` default
`applyLiveWeights` still reproduces `applyLiveWeightsSuite`'s own
"Added Points equals both the bucket-total sum and the content-type-total
sum" invariant exactly, same as before this slice existed; away from
`1.0` it deliberately does not, which is this whole feature's point, not
a regression.
-}
applyLiveWeightsProductionTestFactorSuite : Test
applyLiveWeightsProductionTestFactorSuite =
    describe "Score.applyLiveWeights (factorProduction/factorTest live multiplier)"
        [ test "at the 1.0/1.0 default, Production + Test + Comment + Doc Pts still sum to Added Points exactly" <|
            \_ ->
                let
                    result : WeightedLocBreakdown
                    result =
                        Score.applyLiveWeights liveWeightsFixtureBuckets Nothing Nothing 1.0 1.0 liveTraceabilityWeightFixture liveWeightsFixtureBreakdown
                in
                Expect.within (Expect.Absolute 1.0e-9)
                    result.addedPoints
                    (result.productionPoints + result.testPoints + result.commentPoints + result.docPoints)
        , test "away from 1.0, Production/Test Pts scale by the live factor and no longer sum to Added Points" <|
            \_ ->
                let
                    result : WeightedLocBreakdown
                    result =
                        Score.applyLiveWeights liveWeightsFixtureBuckets Nothing Nothing 2.0 0.5 liveTraceabilityWeightFixture liveWeightsFixtureBreakdown
                in
                Expect.all
                    [ .productionPoints >> Expect.within (Expect.Absolute 1.0e-9) 72
                    , .testPoints >> Expect.within (Expect.Absolute 1.0e-9) 180
                    , .addedPoints >> Expect.within (Expect.Absolute 1.0e-9) 39996
                    , \r -> Expect.notWithin (Expect.Absolute 1.0e-9) r.addedPoints (r.productionPoints + r.testPoints + r.commentPoints + r.docPoints)
                    ]
                    result
        ]


{-| `Score.applyShapeComplexity`'s own fixture: an all-zero
`RawScoringGridByShape` except two cells, each split differently across
Plain/Branch/Nested so the test actually exercises per-shape scaling (not
just "sum the three and done"): `low`'s production cell (`2`/`3`/`4`) and
`high`'s comment cell (`10`/`0`/`20`, Branch deliberately `0` to prove a
zero shape-cell doesn't wrongly zero out the whole combine). `complexityCap
= 1.2` sits strictly between `complexityBranch` (`1.5`) and
`complexityNested` (`2.0`), so both the cap binding (Branch, Nested) and
not binding (Plain) get exercised in the same fixture, matching
`complexity.rs:219-224`'s `base.min(complexity_cap)`.
-}
shapeGridAllZero : RawScoringGridByShape
shapeGridAllZero =
    { formattingPlainProduction = 0, formattingPlainTest = 0, formattingPlainComment = 0, formattingPlainDoc = 0
    , formattingBranchProduction = 0, formattingBranchTest = 0, formattingBranchComment = 0, formattingBranchDoc = 0
    , formattingNestedProduction = 0, formattingNestedTest = 0, formattingNestedComment = 0, formattingNestedDoc = 0
    , lowPlainProduction = 2, lowPlainTest = 0, lowPlainComment = 0, lowPlainDoc = 0
    , lowBranchProduction = 3, lowBranchTest = 0, lowBranchComment = 0, lowBranchDoc = 0
    , lowNestedProduction = 4, lowNestedTest = 0, lowNestedComment = 0, lowNestedDoc = 0
    , mediumLowPlainProduction = 0, mediumLowPlainTest = 0, mediumLowPlainComment = 0, mediumLowPlainDoc = 0
    , mediumLowBranchProduction = 0, mediumLowBranchTest = 0, mediumLowBranchComment = 0, mediumLowBranchDoc = 0
    , mediumLowNestedProduction = 0, mediumLowNestedTest = 0, mediumLowNestedComment = 0, mediumLowNestedDoc = 0
    , mediumHighPlainProduction = 0, mediumHighPlainTest = 0, mediumHighPlainComment = 0, mediumHighPlainDoc = 0
    , mediumHighBranchProduction = 0, mediumHighBranchTest = 0, mediumHighBranchComment = 0, mediumHighBranchDoc = 0
    , mediumHighNestedProduction = 0, mediumHighNestedTest = 0, mediumHighNestedComment = 0, mediumHighNestedDoc = 0
    , highPlainProduction = 0, highPlainTest = 0, highPlainComment = 10, highPlainDoc = 0
    , highBranchProduction = 0, highBranchTest = 0, highBranchComment = 0, highBranchDoc = 0
    , highNestedProduction = 0, highNestedTest = 0, highNestedComment = 20, highNestedDoc = 0
    , movePlainProduction = 0, movePlainTest = 0, movePlainComment = 0, movePlainDoc = 0
    , moveBranchProduction = 0, moveBranchTest = 0, moveBranchComment = 0, moveBranchDoc = 0
    , moveNestedProduction = 0, moveNestedTest = 0, moveNestedComment = 0, moveNestedDoc = 0
    , copyPlainProduction = 0, copyPlainTest = 0, copyPlainComment = 0, copyPlainDoc = 0
    , copyBranchProduction = 0, copyBranchTest = 0, copyBranchComment = 0, copyBranchDoc = 0
    , copyNestedProduction = 0, copyNestedTest = 0, copyNestedComment = 0, copyNestedDoc = 0
    , newPlainProduction = 0, newPlainTest = 0, newPlainComment = 0, newPlainDoc = 0
    , newBranchProduction = 0, newBranchTest = 0, newBranchComment = 0, newBranchDoc = 0
    , newNestedProduction = 0, newNestedTest = 0, newNestedComment = 0, newNestedDoc = 0
    }


complexityWeightsFixture : ComplexityWeights
complexityWeightsFixture =
    { complexityPlain = 1.0
    , complexityBranch = 1.5
    , complexityNested = 2.0
    , complexityCap = 1.2
    , tokensPerUnit = 10.0
    }


applyShapeComplexitySuite : Test
applyShapeComplexitySuite =
    describe "Score.applyShapeComplexity"
        [ test "scales each shape by min(multiplier, cap) and sums back to one grid cell" <|
            \_ ->
                let
                    result : RawScoringGrid
                    result =
                        Score.applyShapeComplexity complexityWeightsFixture shapeGridAllZero
                in
                Expect.all
                    [ -- 2 * min(1.0, 1.2) + 3 * min(1.5, 1.2) + 4 * min(2.0, 1.2) = 2 + 3.6 + 4.8 = 10.4
                      .lowProduction >> Expect.within (Expect.Absolute 1.0e-9) 10.4
                    , -- 10 * min(1.0, 1.2) + 0 * min(1.5, 1.2) + 20 * min(2.0, 1.2) = 10 + 0 + 24 = 34.0
                      .highComment >> Expect.within (Expect.Absolute 1.0e-9) 34.0
                    , .formattingProduction >> Expect.within (Expect.Absolute 1.0e-9) 0
                    , .newDoc >> Expect.within (Expect.Absolute 1.0e-9) 0
                    ]
                    result
        ]


{-| `Score.redistributeContent`'s own fixture: `low`'s only populated
bucket, `base` carries a 4:1 Production:Test ratio (`40`/`10`) that
`splitCodeByExistingRatio` must reproduce on the redistributed `code`
share, and `neutral`'s pooled `comment = 30, doc = 10, code = 60`
(`total = 100`) under live factors `factorComment = 2.0, factorDoc = 0.5`
exercises `redistributeContentCell`'s weighted-share formula directly
(see that function's own doc for the arithmetic).
-}
neutralGridAllZero : NeutralContentGrid
neutralGridAllZero =
    { formattingNeutralComment = 0, formattingNeutralDoc = 0, formattingNeutralCode = 0
    , lowNeutralComment = 30, lowNeutralDoc = 10, lowNeutralCode = 60
    , mediumLowNeutralComment = 0, mediumLowNeutralDoc = 0, mediumLowNeutralCode = 0
    , mediumHighNeutralComment = 0, mediumHighNeutralDoc = 0, mediumHighNeutralCode = 0
    , highNeutralComment = 0, highNeutralDoc = 0, highNeutralCode = 0
    , moveNeutralComment = 0, moveNeutralDoc = 0, moveNeutralCode = 0
    , copyNeutralComment = 0, copyNeutralDoc = 0, copyNeutralCode = 0
    , newNeutralComment = 0, newNeutralDoc = 0, newNeutralCode = 0
    }


contentFactorsFixture : ContentFactors
contentFactorsFixture =
    { factorProduction = 1.0
    , factorTest = 1.0
    , factorComment = 2.0
    , factorDoc = 0.5
    , factorBlank = 0.0
    , removedContentWeight = 0.0
    }


baseGridFixture : RawScoringGrid
baseGridFixture =
    { formattingProduction = 0, formattingTest = 0, formattingComment = 0, formattingDoc = 0
    , lowProduction = 40, lowTest = 10, lowComment = 0, lowDoc = 0
    , mediumLowProduction = 0, mediumLowTest = 0, mediumLowComment = 0, mediumLowDoc = 0
    , mediumHighProduction = 0, mediumHighTest = 0, mediumHighComment = 0, mediumHighDoc = 0
    , highProduction = 0, highTest = 0, highComment = 0, highDoc = 0
    , moveProduction = 0, moveTest = 0, moveComment = 0, moveDoc = 0
    , copyProduction = 0, copyTest = 0, copyComment = 0, copyDoc = 0
    , newProduction = 0, newTest = 0, newComment = 0, newDoc = 0
    }


redistributeContentSuite : Test
redistributeContentSuite =
    describe "Score.redistributeContent"
        [ test "re-splits one bucket's pooled comment/doc/code under live factors, apportioning code by the base Production:Test ratio" <|
            \_ ->
                let
                    result : RawScoringGrid
                    result =
                        Score.redistributeContent contentFactorsFixture neutralGridAllZero baseGridFixture
                in
                Expect.all
                    [ -- total = 100, denom = 2.0*30 + 0.5*10 + 60 = 125
                      -- comment = 100 * 60 / 125 = 48.0, doc = 100 * 5 / 125 = 4.0, code = 100 - 48 - 4 = 48.0
                      .lowComment >> Expect.within (Expect.Absolute 1.0e-9) 48.0
                    , .lowDoc >> Expect.within (Expect.Absolute 1.0e-9) 4.0
                    , -- code (48.0) split 4:1 by base's own 40:10 Production:Test ratio
                      .lowProduction >> Expect.within (Expect.Absolute 1.0e-9) 38.4
                    , .lowTest >> Expect.within (Expect.Absolute 1.0e-9) 9.6
                    , .highProduction >> Expect.within (Expect.Absolute 1.0e-9) 0
                    ]
                    result
        , test "every bucket's redistributed cells still sum to that bucket's own pooled neutral total (content is redistributed, not created or destroyed)" <|
            \_ ->
                let
                    result : RawScoringGrid
                    result =
                        Score.redistributeContent contentFactorsFixture neutralGridAllZero baseGridFixture
                in
                Expect.within (Expect.Absolute 1.0e-9)
                    (neutralGridAllZero.lowNeutralComment + neutralGridAllZero.lowNeutralDoc + neutralGridAllZero.lowNeutralCode)
                    (result.lowProduction + result.lowTest + result.lowComment + result.lowDoc)
        ]


{-| `applyLiveWeights`'s chaining fixture (`Just` Complexity, `Just`
Content-type, both at once): identity-ish `ComplexityWeights`
(`complexityPlain = complexityBranch = complexityNested = 1.0`, cap `10.0`
never binds) so `applyShapeComplexity`'s output is just `lowPlainProduction
+ lowPlainTest` summed straight through (`20`, `5`), then the same
`redistributeContent` arithmetic as `redistributeContentSuite` runs on top
of *that* (not the raw flat grid) -- this is the one thing a unit test on
either function alone can't prove: that `applyLiveWeights` actually
threads the complexity-adjusted grid into `redistributeContent` as `base`,
per `redistributeContent`'s own doc on composing the two.
-}
chainFixtureBreakdown : WeightedLocBreakdown
chainFixtureBreakdown =
    { addedPoints = 0
    , removedPoints = 0
    , formattingPoints = 0
    , lowPoints = 0
    , mediumLowPoints = 0
    , mediumHighPoints = 0
    , highPoints = 0
    , movePoints = 0
    , copyPoints = 0
    , newPoints = 0
    , productionPoints = 0
    , testPoints = 0
    , commentPoints = 0
    , docPoints = 0
    , traceabilityPoints = 0
    , traceabilityAddedRemovedCount = 0
    , traceabilityRelocatedCount = 0
    , formattingProduction = 0, formattingTest = 0, formattingComment = 0, formattingDoc = 0
    , lowProduction = 0, lowTest = 0, lowComment = 0, lowDoc = 0
    , mediumLowProduction = 0, mediumLowTest = 0, mediumLowComment = 0, mediumLowDoc = 0
    , mediumHighProduction = 0, mediumHighTest = 0, mediumHighComment = 0, mediumHighDoc = 0
    , highProduction = 0, highTest = 0, highComment = 0, highDoc = 0
    , moveProduction = 0, moveTest = 0, moveComment = 0, moveDoc = 0
    , copyProduction = 0, copyTest = 0, copyComment = 0, copyDoc = 0
    , newProduction = 0, newTest = 0, newComment = 0, newDoc = 0
    , formattingPlainProduction = 0, formattingPlainTest = 0, formattingPlainComment = 0, formattingPlainDoc = 0
    , formattingBranchProduction = 0, formattingBranchTest = 0, formattingBranchComment = 0, formattingBranchDoc = 0
    , formattingNestedProduction = 0, formattingNestedTest = 0, formattingNestedComment = 0, formattingNestedDoc = 0
    , lowPlainProduction = 20, lowPlainTest = 5, lowPlainComment = 0, lowPlainDoc = 0
    , lowBranchProduction = 0, lowBranchTest = 0, lowBranchComment = 0, lowBranchDoc = 0
    , lowNestedProduction = 0, lowNestedTest = 0, lowNestedComment = 0, lowNestedDoc = 0
    , mediumLowPlainProduction = 0, mediumLowPlainTest = 0, mediumLowPlainComment = 0, mediumLowPlainDoc = 0
    , mediumLowBranchProduction = 0, mediumLowBranchTest = 0, mediumLowBranchComment = 0, mediumLowBranchDoc = 0
    , mediumLowNestedProduction = 0, mediumLowNestedTest = 0, mediumLowNestedComment = 0, mediumLowNestedDoc = 0
    , mediumHighPlainProduction = 0, mediumHighPlainTest = 0, mediumHighPlainComment = 0, mediumHighPlainDoc = 0
    , mediumHighBranchProduction = 0, mediumHighBranchTest = 0, mediumHighBranchComment = 0, mediumHighBranchDoc = 0
    , mediumHighNestedProduction = 0, mediumHighNestedTest = 0, mediumHighNestedComment = 0, mediumHighNestedDoc = 0
    , highPlainProduction = 0, highPlainTest = 0, highPlainComment = 0, highPlainDoc = 0
    , highBranchProduction = 0, highBranchTest = 0, highBranchComment = 0, highBranchDoc = 0
    , highNestedProduction = 0, highNestedTest = 0, highNestedComment = 0, highNestedDoc = 0
    , movePlainProduction = 0, movePlainTest = 0, movePlainComment = 0, movePlainDoc = 0
    , moveBranchProduction = 0, moveBranchTest = 0, moveBranchComment = 0, moveBranchDoc = 0
    , moveNestedProduction = 0, moveNestedTest = 0, moveNestedComment = 0, moveNestedDoc = 0
    , copyPlainProduction = 0, copyPlainTest = 0, copyPlainComment = 0, copyPlainDoc = 0
    , copyBranchProduction = 0, copyBranchTest = 0, copyBranchComment = 0, copyBranchDoc = 0
    , copyNestedProduction = 0, copyNestedTest = 0, copyNestedComment = 0, copyNestedDoc = 0
    , newPlainProduction = 0, newPlainTest = 0, newPlainComment = 0, newPlainDoc = 0
    , newBranchProduction = 0, newBranchTest = 0, newBranchComment = 0, newBranchDoc = 0
    , newNestedProduction = 0, newNestedTest = 0, newNestedComment = 0, newNestedDoc = 0
    , formattingNeutralComment = 0, formattingNeutralDoc = 0, formattingNeutralCode = 0
    , lowNeutralComment = 30, lowNeutralDoc = 10, lowNeutralCode = 60
    , mediumLowNeutralComment = 0, mediumLowNeutralDoc = 0, mediumLowNeutralCode = 0
    , mediumHighNeutralComment = 0, mediumHighNeutralDoc = 0, mediumHighNeutralCode = 0
    , highNeutralComment = 0, highNeutralDoc = 0, highNeutralCode = 0
    , moveNeutralComment = 0, moveNeutralDoc = 0, moveNeutralCode = 0
    , copyNeutralComment = 0, copyNeutralDoc = 0, copyNeutralCode = 0
    , newNeutralComment = 0, newNeutralDoc = 0, newNeutralCode = 0
    , movedLines = 0
    , movedLinesCrossPr = 0
    , copiedLines = 0
    , prTouchedLines = 0
    }


chainBucketWeightsFixture : BucketWeights
chainBucketWeightsFixture =
    { bucketFormatting = 0
    , bucketLow = 2
    , bucketMediumLow = 0
    , bucketMediumHigh = 0
    , bucketHigh = 0
    , bucketMove = 0
    , bucketCopy = 0
    , bucketNew = 0
    , thresholdLow = 0.2
    , thresholdMediumLow = 0.5
    , thresholdMediumHigh = 0.8
    }


identityComplexityWeightsFixture : ComplexityWeights
identityComplexityWeightsFixture =
    { complexityPlain = 1.0
    , complexityBranch = 1.0
    , complexityNested = 1.0
    , complexityCap = 10.0
    , tokensPerUnit = 10.0
    }


liveComplexityAndContentChainSuite : Test
liveComplexityAndContentChainSuite =
    describe "Score.applyLiveWeights (live Complexity and Content-type chained together)"
        [ test "threads applyShapeComplexity's output into redistributeContent as its base, not the raw flat grid" <|
            \_ ->
                let
                    result : WeightedLocBreakdown
                    result =
                        Score.applyLiveWeights
                            chainBucketWeightsFixture
                            (Just identityComplexityWeightsFixture)
                            (Just contentFactorsFixture)
                            contentFactorsFixture.factorProduction
                            contentFactorsFixture.factorTest
                            0.0
                            chainFixtureBreakdown
                in
                Expect.all
                    [ -- (38.4 + 9.6 + 48.0 + 4.0) * bucketLow (2) = 100 * 2 = 200
                      .lowPoints >> Expect.within (Expect.Absolute 1.0e-9) 200.0
                    , .addedPoints >> Expect.within (Expect.Absolute 1.0e-9) 200.0
                    , .productionPoints >> Expect.within (Expect.Absolute 1.0e-9) 76.8
                    , .testPoints >> Expect.within (Expect.Absolute 1.0e-9) 19.2
                    , .commentPoints >> Expect.within (Expect.Absolute 1.0e-9) 96.0
                    , .docPoints >> Expect.within (Expect.Absolute 1.0e-9) 8.0
                    ]
                    result
        ]
