module WeightsPanel exposing
    ( Msg
    , State
    , effectiveBuckets
    , effectiveComplexity
    , effectiveContentFactors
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
nested/cap`, and `factor_comment/factor_doc` are exposed, not the full
`EffortWeights` -- `factor_production`/`factor_test` stay out (dead
config since `ALGORITHM_VERSION` 4, see `version.rs`), and
`move_detect`/`cross_pr_move`/`copy_detect` stay out because they govern
detection, not scoring, so there is nothing for a live recompute to do
with them.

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

Every slider (bucket weights, Traceability, Complexity, Content-type)
shares the same `0-5` range for visual uniformity, even though bucket
weights are `[0, 1]`-validated server-side and the others only require
`>= 0` -- these sliders are a session-only "what-if" sandbox that never
writes back to the report's config, so they were never bound by the
server's own validation range to begin with (the bucket sliders already
went to `2`, above the server's own `1.0` ceiling, before this change).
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
    }


init : State
init =
    { liveBuckets = Nothing
    , liveTraceabilityWeight = Nothing
    , liveComplexity_ = Nothing
    , liveContentFactors_ = Nothing
    }


type Msg
    = SetBuckets BucketWeights
    | SetTraceabilityWeight Float
    | SetComplexity ComplexityWeights
    | SetContentFactors ContentFactors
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

        Reset ->
            { state
                | liveBuckets = Nothing
                , liveTraceabilityWeight = Nothing
                , liveComplexity_ = Nothing
                , liveContentFactors_ = Nothing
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
        [ label [] [ text "Traceability Weight" ]
        , input
            [ HA.type_ "range"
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


{-| `showCopy` mirrors `Coefficients.noveltyBucketWeightsTable`'s own
opt-in convention for `bucketCopy` -- only worth a slider when this
report actually has copy-detect data to react to it (`WeightedBreakdownTable.view`'s
own call site decides that, from the same rows this panel's edits will
rescore).
-}
view : BucketWeights -> ComplexityWeights -> ContentFactors -> Float -> Bool -> State -> Html Msg
view reportDefaults reportDefaultComplexity reportDefaultContentFactors reportDefaultTraceabilityWeight showCopy state =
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
            [ contentSliderRow currentContentFactors "Comment" currentContentFactors.factorComment (\c v -> { c | factorComment = v })
            , contentSliderRow currentContentFactors "Doc" currentContentFactors.factorDoc (\c v -> { c | factorDoc = v })
            ]
    in
    div [ HA.class "weights-panel" ]
        (h3_
            :: p []
                [ text "Drag to recompute the tables, GRAND TOTAL rows, and charts below instantly. Session-only -- this never changes the report file, and resets if you reload the page."
                ]
            :: rows
            ++ (traceabilityH3_ :: traceabilitySliderRow currentTraceabilityWeight :: [])
            ++ (complexityH3_ :: complexityRows)
            ++ (contentH3_ :: contentRows)
            ++ [ button
                    [ HA.type_ "button", HA.disabled (not adjusted), onClick Reset ]
                    [ text "Reset to report defaults" ]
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
