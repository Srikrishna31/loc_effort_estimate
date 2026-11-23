module ModelTest exposing (suite)

{-| Phase 2 task 1 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): proves
`Model.rawScoringGrid` re-groups `Generated.Types.WeightedLocBreakdown`'s
32 flattened grid fields (`elm_rs` can't express `#[serde(flatten)]`,
see `elm_codegen.rs`'s doc comment) back into `RawScoringGrid` with no
transcription mistakes -- every field below gets a distinct value so a
copy-paste error (e.g. `lowTest` reading `formattingTest`) fails loudly
instead of coincidentally matching.
-}

import Expect
import Generated.Types exposing (WeightedLocBreakdown)
import Model exposing (RawScoringGrid, rawScoringGrid)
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
    , movedLines = 2000
    , movedLinesCrossPr = 2001
    , copiedLines = 2002
    , prTouchedLines = 2003
    }


suite : Test
suite =
    describe "Model.rawScoringGrid"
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
