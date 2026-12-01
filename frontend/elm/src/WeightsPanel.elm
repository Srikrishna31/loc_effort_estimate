module WeightsPanel exposing
    ( Msg
    , State
    , effectiveBuckets
    , effectiveComplexity
    , effectiveContentFactors
    , effectiveCopyMatchThreshold
    , effectiveMoveMatchThreshold
    , effectiveTraceabilityWeight
    , init
    , liveComplexity
    , liveContentFactors
    , update
    , view
    )

{-| The "Weighted Change Breakdown" section's dynamic-weights panel
(`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 7, Tier-1 scope, extended to
the Traceability weight, and then Complexity/Content-type factors, per
the dynamic-weight-adjustment follow-up's Slice 1/2/3). Session-only --
every `live*` field lives only in this `State`, never written back to
the report's own `#page-data`, and reset to the report's own run-time
defaults on reload or on an explicit `Reset`. Only the eight
`BucketWeights` fields, `traceability_weight`, `complexity_plain/branch/
nested/cap`, and all five `ContentFactors` fields (`factor_comment`/
`factor_doc`/`factor_production`/`factor_test`; `factor_blank` has no
slider, see `contentRows`'s own doc) are exposed, not the full
`EffortWeights` -- `factor_production`/`factor_test` were dead config
(`ALGORITHM_VERSION` 4-8) but are a real, user-tunable live multiplier
from `ALGORITHM_VERSION` 9 onward (see `version.rs`'s bump note and
`src/weighted_loc/summary/stages/content.rs`'s `apply_content_split`),
so they get sliders here like every other factor now -- away from their
`1.0` default, Production Pts/Test Pts no longer sum to Added Points
alongside Comment/Doc Pts the way every other column here still does;
`contentRows`' trailing warning paragraph says so. `cross_pr_move`/the
non-threshold `move_detect`/`copy_detect` tuning knobs (shingle size,
LSH bands/rows, min tokens, candidate budgets, max days) stay out as
expert-only structural tuning, not reviewer-facing dials.

Tier-2 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 7 task 3) adds three
more fields that *do* govern detection/classification rather than pure
scoring: `BucketWeights`'s own `threshold_low/medium_low/medium_high`
(bucket cutoffs), `move_detect.move_match_threshold`, and
`copy_detect.copy_detect_match_threshold` -- these change which bucket a
line lands in, or whether a block counts as moved/copied at all, so a
client-side `Score.applyLiveWeights` recompute cannot reflect a change to
them (that function only re-weights lines already bucketed under the
report's last real scan). `view`'s `canRescan` flag renders their
sliders `disabled` with a tooltip when `False` (the static single-file
report, which has no server to re-run the real scorer against) and live
when `True` (the dashboard, which owns the Apply/"save as defaults"
server round-trips entirely itself -- see `DashboardMain.elm`'s own
`viewWeightsPanel`/`effectiveServerWeights`, not this module, since
rescanning needs the full row list and a server call this module has no
`Cmd` to make). Moving these sliders here is otherwise inert for the
visible table/chart until the dashboard's own Apply sends the resulting
`EffortWeights` to `POST /api/rescan`.

`SetBuckets`/`SetComplexity`/`SetContentFactors` each carry the *whole
next record*, not a single field's new value, so `update` stays a
trivial, weights-agnostic setter -- `view` already has the current
effective record in scope to build the next one itself (see
`sliderRow`'s `setter` argument), so there is no need to thread the
report's own defaults through `update` just to resolve one field.

`liveComplexity`/`liveContentFactors` are exposed as plain `Maybe`
accessors (unlike `effectiveComplexity`/`effectiveContentFactors`, which
resolve `Nothing` to `reportDefaults`) because `Score.applyLiveWeights`
itself needs to know "untouched" as `Nothing`, not as "equal to the
report's defaults" -- see its own doc comment for why that distinction
protects `redistributeContent`'s approximation from ever firing before
the user actually drags a Content-type slider.

Every slider (bucket weights, Traceability, Complexity, Content-type,
the three bucket thresholds) shares the same `0-5` range for visual
uniformity, even though bucket weights are `[0, 1]`-validated
server-side and the others only require `>= 0` -- these sliders are a
session-only "what-if" sandbox that never writes back to the report's
config, so they were never bound by the server's own validation range to
begin with (the bucket sliders already went to `2`, above the server's
own `1.0` ceiling, before this change). The two Tier-2 match-threshold
sliders (move/copy) are the one exception -- `[0, 1]` is a hard
server-side `validate()` bound for those two specifically (an actual
similarity score, not a size-in-lines cutoff), so their own slider stays
`0-1`/step `0.01` rather than the usual `0-5`.
-}

import Html exposing (Html, button, div, input, label, p, span, text)
import Html.Attributes as HA
import Html.Events exposing (onClick, onInput)
import Model exposing (BucketWeights, ComplexityWeights, ContentFactors)
import Round


type alias State =
    { liveBuckets : Maybe BucketWeights
    , liveTraceabilityWeight : Maybe Float
    , liveComplexity_ : Maybe ComplexityWeights
    , liveContentFactors_ : Maybe ContentFactors
    , liveMoveMatchThreshold : Maybe Float
    , liveCopyMatchThreshold : Maybe Float
    }


init : State
init =
    { liveBuckets = Nothing
    , liveTraceabilityWeight = Nothing
    , liveComplexity_ = Nothing
    , liveContentFactors_ = Nothing
    , liveMoveMatchThreshold = Nothing
    , liveCopyMatchThreshold = Nothing
    }


type Msg
    = SetBuckets BucketWeights
    | SetTraceabilityWeight Float
    | SetComplexity ComplexityWeights
    | SetContentFactors ContentFactors
    | SetMoveMatchThreshold Float
    | SetCopyMatchThreshold Float
    | Reset


update : Msg -> State -> State
update msg state =
    case msg of
        SetBuckets b ->
            { state | liveBuckets = Just b }

        SetTraceabilityWeight w ->
            { state | liveTraceabilityWeight = Just w }

        SetComplexity c ->
            { state | liveComplexity_ = Just c }

        SetContentFactors f ->
            { state | liveContentFactors_ = Just f }

        SetMoveMatchThreshold t ->
            { state | liveMoveMatchThreshold = Just t }

        SetCopyMatchThreshold t ->
            { state | liveCopyMatchThreshold = Just t }

        Reset ->
            { state
                | liveBuckets = Nothing
                , liveTraceabilityWeight = Nothing
                , liveComplexity_ = Nothing
                , liveContentFactors_ = Nothing
                , liveMoveMatchThreshold = Nothing
                , liveCopyMatchThreshold = Nothing
            }


{-| The weights every consumer should actually score rows with: the
user's in-progress edits when there are any, the report's own run-time
defaults otherwise.
-}
effectiveBuckets : BucketWeights -> State -> BucketWeights
effectiveBuckets reportDefaults state =
    Maybe.withDefault reportDefaults state.liveBuckets


{-| The Traceability weight every consumer should actually score rows
with -- the `effectiveBuckets` analog for the Traceability slider.
-}
effectiveTraceabilityWeight : Float -> State -> Float
effectiveTraceabilityWeight reportDefault state =
    Maybe.withDefault reportDefault state.liveTraceabilityWeight


{-| The Complexity weights every consumer should actually score rows
with -- the `effectiveBuckets` analog for the Complexity sliders. For
display/the Coefficients reference only -- `Score.applyLiveWeights`
itself takes `liveComplexity`'s raw `Maybe` instead, not this.
-}
effectiveComplexity : ComplexityWeights -> State -> ComplexityWeights
effectiveComplexity reportDefaults state =
    Maybe.withDefault reportDefaults state.liveComplexity_


{-| The Content-type factors every consumer should actually score rows
with -- the `effectiveBuckets` analog for the Content-type sliders. For
display/the Coefficients reference only -- `Score.applyLiveWeights`
itself takes `liveContentFactors`'s raw `Maybe` instead, not this (see
this module's own doc comment on why the distinction matters for
`redistributeContent`'s approximation).
-}
effectiveContentFactors : ContentFactors -> State -> ContentFactors
effectiveContentFactors reportDefaults state =
    Maybe.withDefault reportDefaults state.liveContentFactors_


{-| `Nothing` when the user has not touched either Complexity slider this
session -- the exact signal `Score.applyLiveWeights` needs to skip its
(exact, but still a no-op-when-unneeded) `applyShapeComplexity` stage.
-}
liveComplexity : State -> Maybe ComplexityWeights
liveComplexity state =
    state.liveComplexity_


{-| `Nothing` when the user has not touched either Content-type slider
this session -- the exact signal `Score.applyLiveWeights` needs to skip
`redistributeContent`'s approximation entirely until the user actually
asks for it.
-}
liveContentFactors : State -> Maybe ContentFactors
liveContentFactors state =
    state.liveContentFactors_


{-| The move-detect match threshold every consumer should actually
rescan with -- the `effectiveBuckets` analog for the Tier-2 move-match
slider. Unlike `effectiveBuckets`/`effectiveComplexity`/
`effectiveContentFactors`, this has no client-side scoring consumer:
`Score.applyLiveWeights` cannot reflect a changed match threshold
without a real rescan, so this is read only by `DashboardMain`'s own
Apply action and by `view`'s slider itself.
-}
effectiveMoveMatchThreshold : Float -> State -> Float
effectiveMoveMatchThreshold reportDefault state =
    Maybe.withDefault reportDefault state.liveMoveMatchThreshold


{-| The copy-detect match threshold every consumer should actually
rescan with -- `effectiveMoveMatchThreshold`'s copy-detect analog.
-}
effectiveCopyMatchThreshold : Float -> State -> Float
effectiveCopyMatchThreshold reportDefault state =
    Maybe.withDefault reportDefault state.liveCopyMatchThreshold


sliderMax : String
sliderMax =
    "5"


sliderRow : BucketWeights -> String -> Float -> (BucketWeights -> Float -> BucketWeights) -> Html Msg
sliderRow current label_ value setter =
    div [ HA.class "weights-panel-row" ]
        [ label [] [ text label_ ]
        , input
            [ HA.type_ "range"
            , HA.min "0"
            , HA.max sliderMax
            , HA.step "0.05"
            , HA.value (String.fromFloat value)
            , onInput
                (\s -> SetBuckets (setter current (Maybe.withDefault value (String.toFloat s))))
            ]
            []
        , span [ HA.class "weights-panel-value" ] [ text (Round.round 2 value) ]
        ]


traceabilitySliderRow : Float -> Html Msg
traceabilitySliderRow value =
    div [ HA.class "weights-panel-row" ]
        [ label [ HA.for "traceability-weight" ] [ text "Traceability Weight" ]
        , input
            [ HA.type_ "range"
            , HA.id "traceability-weight"
            , HA.min "0"
            , HA.max sliderMax
            , HA.step "0.05"
            , HA.value (String.fromFloat value)
            , onInput
                (\s -> SetTraceabilityWeight (Maybe.withDefault value (String.toFloat s)))
            ]
            []
        , span [ HA.class "weights-panel-value" ] [ text (Round.round 2 value) ]
        ]


complexitySliderRow : ComplexityWeights -> String -> Float -> (ComplexityWeights -> Float -> ComplexityWeights) -> Html Msg
complexitySliderRow current label_ value setter =
    div [ HA.class "weights-panel-row" ]
        [ label [] [ text label_ ]
        , input
            [ HA.type_ "range"
            , HA.min "0"
            , HA.max sliderMax
            , HA.step "0.05"
            , HA.value (String.fromFloat value)
            , onInput
                (\s -> SetComplexity (setter current (Maybe.withDefault value (String.toFloat s))))
            ]
            []
        , span [ HA.class "weights-panel-value" ] [ text (Round.round 2 value) ]
        ]


contentSliderRow : ContentFactors -> String -> Float -> (ContentFactors -> Float -> ContentFactors) -> Html Msg
contentSliderRow current label_ value setter =
    div [ HA.class "weights-panel-row" ]
        [ label [] [ text label_ ]
        , input
            [ HA.type_ "range"
            , HA.min "0"
            , HA.max sliderMax
            , HA.step "0.05"
            , HA.value (String.fromFloat value)
            , onInput
                (\s -> SetContentFactors (setter current (Maybe.withDefault value (String.toFloat s))))
            ]
            []
        , span [ HA.class "weights-panel-value" ] [ text (Round.round 2 value) ]
        ]


{-| Shown under the Content-type sliders only while `factorProduction`/
`factorTest` sit away from their shared `1.0` default -- at `1.0` the
usual guarantee (`Production Pts + Test Pts + Comment Pts + Doc Pts ==
Added Points`) holds exactly, same as every other slider in this panel,
so there is nothing to warn about yet. Away from `1.0` it deliberately
does not -- see `Score.applyLiveWeights`'s own doc comment and
`ALGORITHM_VERSION`'s Rust-side bump note for why that is this feature's
whole point, not a bug.
-}
contentFactorWarning : ContentFactors -> List (Html msg)
contentFactorWarning factors =
    if factors.factorProduction /= 1.0 || factors.factorTest /= 1.0 then
        [ p [ HA.class "weights-panel-warning" ]
            [ text "Production and Test Pts are scaled by these two factors and no longer sum to Added Points alongside Comment/Doc Pts -- that is the deliberate effect of tuning them away from 1.0, not a reconciliation bug." ]
        ]

    else
        []


{-| This report has no server to rescan against -- Tier-2's sliders are
rendered but `disabled`, with a tooltip explaining why, rather than
hidden outright (so a reviewer can still see the dashboard's current
classification settings here).
-}
classificationDisabledTooltip : String
classificationDisabledTooltip =
    "Changes which bucket a line lands in, or whether a block counts as moved/copied -- this needs a real rescan, which only the dashboard (not this static report) can do. Open this PR from the dashboard to use it."


disabledTitleAttrs : Bool -> List (Html.Attribute msg)
disabledTitleAttrs canRescan =
    if canRescan then
        []

    else
        [ HA.title classificationDisabledTooltip ]


{-| `sliderRow`'s Tier-2 analog for the three `BucketWeights` threshold
fields -- same `0-5` range as every other bucket slider (see this
module's own doc comment on why), but `disabled` when `canRescan` is
`False`.
-}
thresholdSliderRow : Bool -> BucketWeights -> String -> Float -> (BucketWeights -> Float -> BucketWeights) -> Html Msg
thresholdSliderRow canRescan current label_ value setter =
    div [ HA.class "weights-panel-row" ]
        [ label [] [ text label_ ]
        , input
            ([ HA.type_ "range"
             , HA.min "0"
             , HA.max sliderMax
             , HA.step "0.05"
             , HA.value (String.fromFloat value)
             , HA.disabled (not canRescan)
             , onInput
                (\s -> SetBuckets (setter current (Maybe.withDefault value (String.toFloat s))))
             ]
                ++ disabledTitleAttrs canRescan
            )
            []
        , span [ HA.class "weights-panel-value" ] [ text (Round.round 2 value) ]
        ]


{-| The two match-threshold sliders (`move_match_threshold`,
`copy_detect_match_threshold`) -- `0-1`/step `0.01` rather than the
usual `0-5`, since both are hard `[0, 1]`-validated similarity scores
server-side (see this module's own doc comment), plus the same
`canRescan`-gated `disabled`/tooltip treatment as `thresholdSliderRow`.
-}
matchThresholdSliderRow : Bool -> String -> Float -> (Float -> Msg) -> Html Msg
matchThresholdSliderRow canRescan label_ value toMsg =
    div [ HA.class "weights-panel-row" ]
        [ label [] [ text label_ ]
        , input
            ([ HA.type_ "range"
             , HA.min "0"
             , HA.max "1"
             , HA.step "0.01"
             , HA.value (String.fromFloat value)
             , HA.disabled (not canRescan)
             , onInput (\s -> toMsg (Maybe.withDefault value (String.toFloat s)))
             ]
                ++ disabledTitleAttrs canRescan
            )
            []
        , span [ HA.class "weights-panel-value" ] [ text (Round.round 2 value) ]
        ]


{-| `showCopy` mirrors `Coefficients.noveltyBucketWeightsTable`'s own
opt-in convention for `bucketCopy` -- only worth a slider when this
report actually has copy-detect data to react to it (`WeightedBreakdownTable.view`'s
own call site decides that, from the same rows this panel's edits will
rescore).
-}
view : BucketWeights -> ComplexityWeights -> ContentFactors -> Float -> Float -> Float -> Bool -> Bool -> State -> Html Msg
view reportDefaults reportDefaultComplexity reportDefaultContentFactors reportDefaultTraceabilityWeight reportDefaultMoveMatchThreshold reportDefaultCopyMatchThreshold showCopy canRescan state =
    let
        current : BucketWeights
        current =
            effectiveBuckets reportDefaults state

        currentComplexity : ComplexityWeights
        currentComplexity =
            effectiveComplexity reportDefaultComplexity state

        currentContentFactors : ContentFactors
        currentContentFactors =
            effectiveContentFactors reportDefaultContentFactors state

        currentTraceabilityWeight : Float
        currentTraceabilityWeight =
            effectiveTraceabilityWeight reportDefaultTraceabilityWeight state

        currentMoveMatchThreshold : Float
        currentMoveMatchThreshold =
            effectiveMoveMatchThreshold reportDefaultMoveMatchThreshold state

        currentCopyMatchThreshold : Float
        currentCopyMatchThreshold =
            effectiveCopyMatchThreshold reportDefaultCopyMatchThreshold state

        adjusted : Bool
        adjusted =
            state.liveBuckets
                /= Nothing
                || state.liveTraceabilityWeight
                /= Nothing
                || state.liveComplexity_
                /= Nothing
                || state.liveContentFactors_
                /= Nothing
                || state.liveMoveMatchThreshold
                /= Nothing
                || state.liveCopyMatchThreshold
                /= Nothing

        rows : List (Html Msg)
        rows =
            [ sliderRow current "Formatting" current.bucketFormatting (\c v -> { c | bucketFormatting = v })
            , sliderRow current "Low" current.bucketLow (\c v -> { c | bucketLow = v })
            , sliderRow current "Medium-Low" current.bucketMediumLow (\c v -> { c | bucketMediumLow = v })
            , sliderRow current "Medium-High" current.bucketMediumHigh (\c v -> { c | bucketMediumHigh = v })
            , sliderRow current "High" current.bucketHigh (\c v -> { c | bucketHigh = v })
            , sliderRow current "Move" current.bucketMove (\c v -> { c | bucketMove = v })
            ]
                ++ (if showCopy then
                        [ sliderRow current "Copy" current.bucketCopy (\c v -> { c | bucketCopy = v }) ]

                    else
                        []
                   )
                ++ [ sliderRow current "New" current.bucketNew (\c v -> { c | bucketNew = v }) ]

        complexityRows : List (Html Msg)
        complexityRows =
            [ complexitySliderRow currentComplexity "Plain" currentComplexity.complexityPlain (\c v -> { c | complexityPlain = v })
            , complexitySliderRow currentComplexity "Branching" currentComplexity.complexityBranch (\c v -> { c | complexityBranch = v })
            , complexitySliderRow currentComplexity "Nested" currentComplexity.complexityNested (\c v -> { c | complexityNested = v })
            , complexitySliderRow currentComplexity "Cap" currentComplexity.complexityCap (\c v -> { c | complexityCap = v })
            ]

        contentRows : List (Html Msg)
        contentRows =
            [ contentSliderRow currentContentFactors "Production" currentContentFactors.factorProduction (\c v -> { c | factorProduction = v })
            , contentSliderRow currentContentFactors "Test" currentContentFactors.factorTest (\c v -> { c | factorTest = v })
            , contentSliderRow currentContentFactors "Comment" currentContentFactors.factorComment (\c v -> { c | factorComment = v })
            , contentSliderRow currentContentFactors "Doc" currentContentFactors.factorDoc (\c v -> { c | factorDoc = v })
            ]
                ++ contentFactorWarning currentContentFactors

        classificationRows : List (Html Msg)
        classificationRows =
            [ thresholdSliderRow canRescan current "Low / Medium-Low cutoff" current.thresholdLow (\c v -> { c | thresholdLow = v })
            , thresholdSliderRow canRescan current "Medium-Low / Medium-High cutoff" current.thresholdMediumLow (\c v -> { c | thresholdMediumLow = v })
            , thresholdSliderRow canRescan current "Medium-High / High cutoff" current.thresholdMediumHigh (\c v -> { c | thresholdMediumHigh = v })
            , matchThresholdSliderRow canRescan "Move match threshold" currentMoveMatchThreshold SetMoveMatchThreshold
            , matchThresholdSliderRow canRescan "Copy match threshold" currentCopyMatchThreshold SetCopyMatchThreshold
            ]
    in
    div [ HA.class "weights-panel" ]
        (h3_
            :: p []
                [ text
                    (if canRescan then
                        "Preview supported weight changes in this table. Apply rescans the loaded PRs, including any classification changes. Saving server defaults is a separate action."

                     else
                        "Drag to recompute the tables, GRAND TOTAL rows, and charts below instantly. Session-only -- this never changes the report file, and resets if you reload the page."
                    )
                ]
            :: rows
            ++ (traceabilityH3_ :: traceabilitySliderRow currentTraceabilityWeight :: [])
            ++ (complexityH3_ :: complexityRows)
            ++ (contentH3_ :: contentRows)
            ++ (classificationH3_ canRescan :: classificationRows)
            ++ [ button
                    [ HA.type_ "button", HA.disabled (not adjusted), onClick Reset ]
                    [ text
                        (if canRescan then
                            "Reset to server defaults"

                         else
                            "Reset to report defaults"
                        )
                    ]
               ]
        )


h3_ : Html msg
h3_ =
    Html.h3 [] [ text "Adjust Novelty Bucket Weights" ]


traceabilityH3_ : Html msg
traceabilityH3_ =
    Html.h3 [] [ text "Adjust Traceability Weight" ]


complexityH3_ : Html msg
complexityH3_ =
    Html.h3 [] [ text "Adjust Complexity Multiplier" ]


contentH3_ : Html msg
contentH3_ =
    Html.h3 [] [ text "Adjust Content-Type Factors" ]


{-| Unlike the other section headers, this one's own label changes with
`canRescan` -- "(dashboard only)" is dropped once a server to rescan
against actually exists, rather than always showing a caveat that only
applies to the static report.
-}
classificationH3_ : Bool -> Html msg
classificationH3_ canRescan =
    Html.h3 []
        [ text
            (if canRescan then
                "Adjust Classification Thresholds"

             else
                "Adjust Classification Thresholds (dashboard only)"
            )
        ]
