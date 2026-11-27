module ModernPreferencesTest exposing (suite)

import Expect
import Model exposing (BucketWeights)
import Modern.Scoring as Scoring
import Test exposing (Test, describe, test)
import WeightsPanel


buckets : BucketWeights
buckets =
    { bucketLow = 0.15, bucketMediumLow = 0.4, bucketMediumHigh = 0.7, bucketHigh = 1, bucketNew = 1, bucketMove = 0.1, bucketCopy = 0.125, bucketFormatting = 0, thresholdLow = 0.2, thresholdMediumLow = 0.5, thresholdMediumHigh = 0.8 }


suite : Test
suite =
    describe "Browser-local defaults"
        [ test "restores Tier-1 edits but keeps thresholds from the newly opened report" <|
            \_ ->
                let
                    original : WeightsPanel.State
                    original =
                        WeightsPanel.init

                    edited : WeightsPanel.State
                    edited =
                        { original | liveBuckets = Just { buckets | bucketNew = 0.5, thresholdLow = 0.9 }, liveTraceabilityWeight = Just 3, liveCopyMatchThreshold = Just 0.3 }

                    restored : WeightsPanel.State
                    restored =
                        { original | liveBuckets = Just { buckets | bucketNew = 0.5 }, liveTraceabilityWeight = Just 3 }
                in
                Scoring.decodeSaved buckets (Scoring.encodeSaved edited) |> Expect.equal (Just restored)
        , test "ignores corrupt or unknown saved preferences" <|
            \_ ->
                [ "{}", "not JSON", "{\"version\":2}" ] |> List.map (Scoring.decodeSaved buckets) |> Expect.equal [ Nothing, Nothing, Nothing ]
        ]
