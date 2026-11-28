module Modern.Scoring exposing
    ( decodeSaved
    , encodeSaved
    , isCustom
    , savedKey
    , score
    )

{-| What-if weights for the modern report UI.

`score` previews the What-if weights relative to the recorded PR scores
using `Score.previewFromReport`. It keeps the adjusted total separate from
the novelty breakdown. Untouched weights leave the breakdown as scanned.

"Save as my defaults" (`MODERN_HTML_UI_PLAN.md` D5) stores the panel's
Tier-1 edits in the browser under `savedKey`, as JSON written by
`encodeSaved`; `decodeSaved` restores them into a fresh panel state when
the report is reopened in that storage scope. Only the scoring weights are saved
(bucket weights, Traceability, Complexity, Content-type factors): the
Tier-2 detection thresholds need a rescan, which a static report cannot
do, so a restored panel always uses the opened report's own thresholds.

-}

import Generated.Types as GT
import Json.Decode as D
import Json.Encode as E
import Model exposing (BucketWeights, EffortWeights)
import Modern.Data exposing (Pr)
import Score
import WeightsPanel


savedKey : String
savedKey =
    "bb_loc_report_saved_weights"


score : EffortWeights -> WeightsPanel.State -> List Pr -> List Pr
score weights panel prs =
    let
        custom : Bool
        custom =
            isCustom weights panel
    in
    if not custom && weights.content.factorProduction == 1 && weights.content.factorTest == 1 then
        prs

    else
        let
            content : GT.ContentFactors
            content =
                WeightsPanel.effectiveContentFactors weights.content panel

            rescore : GT.WeightedLocBreakdown -> ( GT.WeightedLocBreakdown, Float )
            rescore =
                Score.previewFromReport weights
                    { buckets = WeightsPanel.effectiveBuckets weights.buckets panel
                    , complexity = WeightsPanel.liveComplexity panel
                    , content = content
                    , traceability = WeightsPanel.effectiveTraceabilityWeight weights.traceability.traceabilityWeight panel
                    }
        in
        List.map
            (\pr ->
                case pr.weighted of
                    Just info ->
                        case info.breakdown of
                            Just b ->
                                let
                                    ( next, adjusted ) =
                                        rescore b
                                in
                                { pr
                                    | adjustedAddedPoints = Just adjusted
                                    , weighted =
                                        if custom then
                                            Just
                                                { info
                                                    | breakdown = Just next
                                                    , pointsAdded = Just next.addedPoints
                                                    , pointsRemoved = Just next.removedPoints
                                                }

                                        else
                                            pr.weighted
                                }

                            Nothing ->
                                pr

                    Nothing ->
                        pr
            )
            prs


{-| Whether the panel's effective scoring weights differ from the
report's own -- drives the top bar's "Custom weights" chip. A slider
dragged away and back counts as unchanged.
-}
isCustom : EffortWeights -> WeightsPanel.State -> Bool
isCustom weights panel =
    let
        b : BucketWeights
        b =
            WeightsPanel.effectiveBuckets weights.buckets panel

        bucketValues : BucketWeights -> List Float
        bucketValues x =
            [ x.bucketFormatting, x.bucketLow, x.bucketMediumLow, x.bucketMediumHigh, x.bucketHigh, x.bucketMove, x.bucketCopy, x.bucketNew ]
    in
    (bucketValues b /= bucketValues weights.buckets)
        || (WeightsPanel.effectiveTraceabilityWeight weights.traceability.traceabilityWeight panel /= weights.traceability.traceabilityWeight)
        || (WeightsPanel.effectiveComplexity weights.complexity panel /= weights.complexity)
        || (WeightsPanel.effectiveContentFactors weights.content panel /= weights.content)


encodeSaved : WeightsPanel.State -> String
encodeSaved panel =
    E.encode 0 <|
        E.object
            [ ( "version", E.int 1 )
            , ( "buckets", nullable GT.bucketWeightsEncoder panel.liveBuckets )
            , ( "traceability_weight", nullable E.float panel.liveTraceabilityWeight )
            , ( "complexity", nullable GT.complexityWeightsEncoder panel.liveComplexity_ )
            , ( "content", nullable GT.contentFactorsEncoder panel.liveContentFactors_ )
            ]


nullable : (a -> E.Value) -> Maybe a -> E.Value
nullable encode =
    Maybe.map encode >> Maybe.withDefault E.null


{-| A panel state carrying the saved edits, with saved bucket thresholds
replaced by `reportBuckets`' own (see the module doc). `Nothing` for
anything unreadable, including a future format version.
-}
decodeSaved : BucketWeights -> String -> Maybe WeightsPanel.State
decodeSaved reportBuckets text =
    let
        withReportThresholds : BucketWeights -> BucketWeights
        withReportThresholds saved =
            { saved
                | thresholdLow = reportBuckets.thresholdLow
                , thresholdMediumLow = reportBuckets.thresholdMediumLow
                , thresholdMediumHigh = reportBuckets.thresholdMediumHigh
            }

        decoder : D.Decoder WeightsPanel.State
        decoder =
            D.field "version" D.int
                |> D.andThen
                    (\v ->
                        if v == 1 then
                            D.map4
                                (\buckets trace complexity content ->
                                    { liveBuckets = Maybe.map withReportThresholds buckets
                                    , liveTraceabilityWeight = trace
                                    , liveComplexity_ = complexity
                                    , liveContentFactors_ = content
                                    , liveMoveMatchThreshold = Nothing
                                    , liveCopyMatchThreshold = Nothing
                                    }
                                )
                                (D.field "buckets" (D.nullable GT.bucketWeightsDecoder))
                                (D.field "traceability_weight" (D.nullable D.float))
                                (D.field "complexity" (D.nullable GT.complexityWeightsDecoder))
                                (D.field "content" (D.nullable GT.contentFactorsDecoder))

                        else
                            D.fail "unsupported saved-weights version"
                    )
    in
    D.decodeString decoder text |> Result.toMaybe
