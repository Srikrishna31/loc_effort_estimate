module ModelTest exposing (sampleBreakdown, suite)

{-| Phase 2 task 1 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): proves
`Model.rawScoringGrid` re-groups `Generated.Types.WeightedLocBreakdown`'s
32 flattened grid fields (`elm_rs` can't express `#[serde(flatten)]`,
see `elm_codegen.rs`'s doc comment) back into `RawScoringGrid` with no
transcription mistakes -- every field below gets a distinct value so a
copy-paste error (e.g. `lowTest` reading `formattingTest`) fails loudly
instead of coincidentally matching.

The dynamic-weight-adjustment follow-up's Slice 2/3 extends this same
proof to `Model.rawScoringGridByShape`/`neutralContentGrid`, the
`RawScoringGridByShape`'s 96 fields and `NeutralContentGrid`'s 24 fields
(`src/rows.rs`) that arrive flattened into the same
`WeightedLocBreakdown` -- `sampleBreakdown` below carries a distinct
value for every field across all three groupings (1-32 for
`RawScoringGrid`'s own fields, 33-128 for `RawScoringGridByShape`'s,
129-152 for `NeutralContentGrid`'s) so a cross-wiring mistake between any
two of the three builders fails loudly too.

Exposed (not just `suite`) so `WeightedBreakdownTest.elm` can reuse it as a
single-row `WeightedLocBreakdown` fixture too (`PR_FILE_LEVEL_CHARTS_PLAN.md`
Phase A) -- one canonical "every field distinct" fixture, rather than a
second hand-maintained ~130-field record drifting out of sync with this one.
-}

import Expect
import Generated.Types exposing (WeightedLocBreakdown)
import Model exposing (NeutralContentGrid, RawScoringGrid, RawScoringGridByShape, neutralContentGrid, rawScoringGrid, rawScoringGridByShape)
import Test exposing (Test, describe, test)


sampleBreakdown : WeightedLocBreakdown
sampleBreakdown =
    { addedPoints = 1000.0
    , removedPoints = 1001.0
    , formattingPoints = 1002.0
    , lowPoints = 1003.0
    , mediumLowPoints = 1004.0
    , mediumHighPoints = 1005.0
    , highPoints = 1006.0
    , movePoints = 1007.0
    , copyPoints = 1008.0
    , newPoints = 1009.0
    , productionPoints = 1010.0
    , testPoints = 1011.0
    , commentPoints = 1012.0
    , docPoints = 1013.0
    , traceabilityPoints = 1014.0
    , traceabilityAddedRemovedCount = 1014.5
    , traceabilityRelocatedCount = 1014.6
    , formattingProduction = 1.0
    , formattingTest = 2.0
    , formattingComment = 3.0
    , formattingDoc = 4.0
    , lowProduction = 5.0
    , lowTest = 6.0
    , lowComment = 7.0
    , lowDoc = 8.0
    , mediumLowProduction = 9.0
    , mediumLowTest = 10.0
    , mediumLowComment = 11.0
    , mediumLowDoc = 12.0
    , mediumHighProduction = 13.0
    , mediumHighTest = 14.0
    , mediumHighComment = 15.0
    , mediumHighDoc = 16.0
    , highProduction = 17.0
    , highTest = 18.0
    , highComment = 19.0
    , highDoc = 20.0
    , moveProduction = 21.0
    , moveTest = 22.0
    , moveComment = 23.0
    , moveDoc = 24.0
    , copyProduction = 25.0
    , copyTest = 26.0
    , copyComment = 27.0
    , copyDoc = 28.0
    , newProduction = 29.0
    , newTest = 30.0
    , newComment = 31.0
    , newDoc = 32.0
    , formattingPlainProduction = 33.0
    , formattingPlainTest = 34.0
    , formattingPlainComment = 35.0
    , formattingPlainDoc = 36.0
    , formattingBranchProduction = 37.0
    , formattingBranchTest = 38.0
    , formattingBranchComment = 39.0
    , formattingBranchDoc = 40.0
    , formattingNestedProduction = 41.0
    , formattingNestedTest = 42.0
    , formattingNestedComment = 43.0
    , formattingNestedDoc = 44.0
    , lowPlainProduction = 45.0
    , lowPlainTest = 46.0
    , lowPlainComment = 47.0
    , lowPlainDoc = 48.0
    , lowBranchProduction = 49.0
    , lowBranchTest = 50.0
    , lowBranchComment = 51.0
    , lowBranchDoc = 52.0
    , lowNestedProduction = 53.0
    , lowNestedTest = 54.0
    , lowNestedComment = 55.0
    , lowNestedDoc = 56.0
    , mediumLowPlainProduction = 57.0
    , mediumLowPlainTest = 58.0
    , mediumLowPlainComment = 59.0
    , mediumLowPlainDoc = 60.0
    , mediumLowBranchProduction = 61.0
    , mediumLowBranchTest = 62.0
    , mediumLowBranchComment = 63.0
    , mediumLowBranchDoc = 64.0
    , mediumLowNestedProduction = 65.0
    , mediumLowNestedTest = 66.0
    , mediumLowNestedComment = 67.0
    , mediumLowNestedDoc = 68.0
    , mediumHighPlainProduction = 69.0
    , mediumHighPlainTest = 70.0
    , mediumHighPlainComment = 71.0
    , mediumHighPlainDoc = 72.0
    , mediumHighBranchProduction = 73.0
    , mediumHighBranchTest = 74.0
    , mediumHighBranchComment = 75.0
    , mediumHighBranchDoc = 76.0
    , mediumHighNestedProduction = 77.0
    , mediumHighNestedTest = 78.0
    , mediumHighNestedComment = 79.0
    , mediumHighNestedDoc = 80.0
    , highPlainProduction = 81.0
    , highPlainTest = 82.0
    , highPlainComment = 83.0
    , highPlainDoc = 84.0
    , highBranchProduction = 85.0
    , highBranchTest = 86.0
    , highBranchComment = 87.0
    , highBranchDoc = 88.0
    , highNestedProduction = 89.0
    , highNestedTest = 90.0
    , highNestedComment = 91.0
    , highNestedDoc = 92.0
    , movePlainProduction = 93.0
    , movePlainTest = 94.0
    , movePlainComment = 95.0
    , movePlainDoc = 96.0
    , moveBranchProduction = 97.0
    , moveBranchTest = 98.0
    , moveBranchComment = 99.0
    , moveBranchDoc = 100.0
    , moveNestedProduction = 101.0
    , moveNestedTest = 102.0
    , moveNestedComment = 103.0
    , moveNestedDoc = 104.0
    , copyPlainProduction = 105.0
    , copyPlainTest = 106.0
    , copyPlainComment = 107.0
    , copyPlainDoc = 108.0
    , copyBranchProduction = 109.0
    , copyBranchTest = 110.0
    , copyBranchComment = 111.0
    , copyBranchDoc = 112.0
    , copyNestedProduction = 113.0
    , copyNestedTest = 114.0
    , copyNestedComment = 115.0
    , copyNestedDoc = 116.0
    , newPlainProduction = 117.0
    , newPlainTest = 118.0
    , newPlainComment = 119.0
    , newPlainDoc = 120.0
    , newBranchProduction = 121.0
    , newBranchTest = 122.0
    , newBranchComment = 123.0
    , newBranchDoc = 124.0
    , newNestedProduction = 125.0
    , newNestedTest = 126.0
    , newNestedComment = 127.0
    , newNestedDoc = 128.0
    , formattingNeutralComment = 129.0
    , formattingNeutralDoc = 130.0
    , formattingNeutralCode = 131.0
    , lowNeutralComment = 132.0
    , lowNeutralDoc = 133.0
    , lowNeutralCode = 134.0
    , mediumLowNeutralComment = 135.0
    , mediumLowNeutralDoc = 136.0
    , mediumLowNeutralCode = 137.0
    , mediumHighNeutralComment = 138.0
    , mediumHighNeutralDoc = 139.0
    , mediumHighNeutralCode = 140.0
    , highNeutralComment = 141.0
    , highNeutralDoc = 142.0
    , highNeutralCode = 143.0
    , moveNeutralComment = 144.0
    , moveNeutralDoc = 145.0
    , moveNeutralCode = 146.0
    , copyNeutralComment = 147.0
    , copyNeutralDoc = 148.0
    , copyNeutralCode = 149.0
    , newNeutralComment = 150.0
    , newNeutralDoc = 151.0
    , newNeutralCode = 152.0
    , movedLines = 2000
    , movedLinesCrossPr = 2001
    , copiedLines = 2002
    , prTouchedLines = 2003
    }


suite : Test
suite =
    describe "Model"
        [ describe "rawScoringGrid"
            [ test "re-groups all 32 flattened grid fields with no cross-wiring" <|
                \_ ->
                    let
                        grid : RawScoringGrid
                        grid =
                            rawScoringGrid sampleBreakdown
                    in
                    Expect.equal
                        { formattingProduction = 1.0
                        , formattingTest = 2.0
                        , formattingComment = 3.0
                        , formattingDoc = 4.0
                        , lowProduction = 5.0
                        , lowTest = 6.0
                        , lowComment = 7.0
                        , lowDoc = 8.0
                        , mediumLowProduction = 9.0
                        , mediumLowTest = 10.0
                        , mediumLowComment = 11.0
                        , mediumLowDoc = 12.0
                        , mediumHighProduction = 13.0
                        , mediumHighTest = 14.0
                        , mediumHighComment = 15.0
                        , mediumHighDoc = 16.0
                        , highProduction = 17.0
                        , highTest = 18.0
                        , highComment = 19.0
                        , highDoc = 20.0
                        , moveProduction = 21.0
                        , moveTest = 22.0
                        , moveComment = 23.0
                        , moveDoc = 24.0
                        , copyProduction = 25.0
                        , copyTest = 26.0
                        , copyComment = 27.0
                        , copyDoc = 28.0
                        , newProduction = 29.0
                        , newTest = 30.0
                        , newComment = 31.0
                        , newDoc = 32.0
                        }
                        grid
            ]
        , describe "rawScoringGridByShape"
            [ test "re-groups all 96 flattened by-shape grid fields with no cross-wiring" <|
                \_ ->
                    let
                        grid : RawScoringGridByShape
                        grid =
                            rawScoringGridByShape sampleBreakdown
                    in
                    Expect.equal
                        { formattingPlainProduction = 33.0
                        , formattingPlainTest = 34.0
                        , formattingPlainComment = 35.0
                        , formattingPlainDoc = 36.0
                        , formattingBranchProduction = 37.0
                        , formattingBranchTest = 38.0
                        , formattingBranchComment = 39.0
                        , formattingBranchDoc = 40.0
                        , formattingNestedProduction = 41.0
                        , formattingNestedTest = 42.0
                        , formattingNestedComment = 43.0
                        , formattingNestedDoc = 44.0
                        , lowPlainProduction = 45.0
                        , lowPlainTest = 46.0
                        , lowPlainComment = 47.0
                        , lowPlainDoc = 48.0
                        , lowBranchProduction = 49.0
                        , lowBranchTest = 50.0
                        , lowBranchComment = 51.0
                        , lowBranchDoc = 52.0
                        , lowNestedProduction = 53.0
                        , lowNestedTest = 54.0
                        , lowNestedComment = 55.0
                        , lowNestedDoc = 56.0
                        , mediumLowPlainProduction = 57.0
                        , mediumLowPlainTest = 58.0
                        , mediumLowPlainComment = 59.0
                        , mediumLowPlainDoc = 60.0
                        , mediumLowBranchProduction = 61.0
                        , mediumLowBranchTest = 62.0
                        , mediumLowBranchComment = 63.0
                        , mediumLowBranchDoc = 64.0
                        , mediumLowNestedProduction = 65.0
                        , mediumLowNestedTest = 66.0
                        , mediumLowNestedComment = 67.0
                        , mediumLowNestedDoc = 68.0
                        , mediumHighPlainProduction = 69.0
                        , mediumHighPlainTest = 70.0
                        , mediumHighPlainComment = 71.0
                        , mediumHighPlainDoc = 72.0
                        , mediumHighBranchProduction = 73.0
                        , mediumHighBranchTest = 74.0
                        , mediumHighBranchComment = 75.0
                        , mediumHighBranchDoc = 76.0
                        , mediumHighNestedProduction = 77.0
                        , mediumHighNestedTest = 78.0
                        , mediumHighNestedComment = 79.0
                        , mediumHighNestedDoc = 80.0
                        , highPlainProduction = 81.0
                        , highPlainTest = 82.0
                        , highPlainComment = 83.0
                        , highPlainDoc = 84.0
                        , highBranchProduction = 85.0
                        , highBranchTest = 86.0
                        , highBranchComment = 87.0
                        , highBranchDoc = 88.0
                        , highNestedProduction = 89.0
                        , highNestedTest = 90.0
                        , highNestedComment = 91.0
                        , highNestedDoc = 92.0
                        , movePlainProduction = 93.0
                        , movePlainTest = 94.0
                        , movePlainComment = 95.0
                        , movePlainDoc = 96.0
                        , moveBranchProduction = 97.0
                        , moveBranchTest = 98.0
                        , moveBranchComment = 99.0
                        , moveBranchDoc = 100.0
                        , moveNestedProduction = 101.0
                        , moveNestedTest = 102.0
                        , moveNestedComment = 103.0
                        , moveNestedDoc = 104.0
                        , copyPlainProduction = 105.0
                        , copyPlainTest = 106.0
                        , copyPlainComment = 107.0
                        , copyPlainDoc = 108.0
                        , copyBranchProduction = 109.0
                        , copyBranchTest = 110.0
                        , copyBranchComment = 111.0
                        , copyBranchDoc = 112.0
                        , copyNestedProduction = 113.0
                        , copyNestedTest = 114.0
                        , copyNestedComment = 115.0
                        , copyNestedDoc = 116.0
                        , newPlainProduction = 117.0
                        , newPlainTest = 118.0
                        , newPlainComment = 119.0
                        , newPlainDoc = 120.0
                        , newBranchProduction = 121.0
                        , newBranchTest = 122.0
                        , newBranchComment = 123.0
                        , newBranchDoc = 124.0
                        , newNestedProduction = 125.0
                        , newNestedTest = 126.0
                        , newNestedComment = 127.0
                        , newNestedDoc = 128.0
                        }
                        grid
            ]
        , describe "neutralContentGrid"
            [ test "re-groups all 24 flattened neutral-content-grid fields with no cross-wiring" <|
                \_ ->
                    let
                        grid : NeutralContentGrid
                        grid =
                            neutralContentGrid sampleBreakdown
                    in
                    Expect.equal
                        { formattingNeutralComment = 129.0
                        , formattingNeutralDoc = 130.0
                        , formattingNeutralCode = 131.0
                        , lowNeutralComment = 132.0
                        , lowNeutralDoc = 133.0
                        , lowNeutralCode = 134.0
                        , mediumLowNeutralComment = 135.0
                        , mediumLowNeutralDoc = 136.0
                        , mediumLowNeutralCode = 137.0
                        , mediumHighNeutralComment = 138.0
                        , mediumHighNeutralDoc = 139.0
                        , mediumHighNeutralCode = 140.0
                        , highNeutralComment = 141.0
                        , highNeutralDoc = 142.0
                        , highNeutralCode = 143.0
                        , moveNeutralComment = 144.0
                        , moveNeutralDoc = 145.0
                        , moveNeutralCode = 146.0
                        , copyNeutralComment = 147.0
                        , copyNeutralDoc = 148.0
                        , copyNeutralCode = 149.0
                        , newNeutralComment = 150.0
                        , newNeutralDoc = 151.0
                        , newNeutralCode = 152.0
                        }
                        grid
            ]
        ]
