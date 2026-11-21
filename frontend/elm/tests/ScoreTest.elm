module ScoreTest exposing (suite)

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
import Model exposing (BucketWeights, EffortWeights, RawScoringGrid)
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
        , traceabilityTagPatterns = []
        }
    }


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
