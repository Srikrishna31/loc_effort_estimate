module WeightsPanel exposing (Msg, State, effectiveBuckets, init, update, view)

{-| The "Weighted Change Breakdown" section's dynamic-weights panel
(`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 7, Tier-1 scope). Session-only
-- `liveBuckets` lives only in this `State`, never written back to the
report's own `#page-data`, and resets to the report's own run-time
defaults on reload or on an explicit `Reset`. Only the eight
`BucketWeights` fields are exposed, not the full `EffortWeights` --
`Score.elm`'s own doc comment is the authoritative "why" (complexity/
content-type/traceability weights are baked into `raw_grid` at
report-generation time and can't be safely replayed client-side).

`SetBuckets` carries the *whole next record*, not a `(Bucket, Float)`
pair, so `update` stays a trivial, weights-agnostic setter -- `view`
already has the current effective `BucketWeights` in scope to build the
next record itself (see `sliderRow`'s `setter` argument), so there is no
need to thread the report's own defaults through `update` just to resolve
one field.
-}

import Html exposing (Html, button, div, input, label, p, span, text)
import Html.Attributes as HA
import Html.Events exposing (onClick, onInput)
import Model exposing (BucketWeights)
import Round


type alias State =
    { liveBuckets : Maybe BucketWeights }


init : State
init =
    { liveBuckets = Nothing }


type Msg
    = SetBuckets BucketWeights
    | Reset


update : Msg -> State -> State
update msg state =
    case msg of
        SetBuckets b ->
            { state | liveBuckets = Just b }

        Reset ->
            { state | liveBuckets = Nothing }


{-| The weights every consumer should actually score rows with: the
user's in-progress edits when there are any, the report's own run-time
defaults otherwise.
-}
effectiveBuckets : BucketWeights -> State -> BucketWeights
effectiveBuckets reportDefaults state =
    Maybe.withDefault reportDefaults state.liveBuckets


sliderRow : BucketWeights -> String -> Float -> (BucketWeights -> Float -> BucketWeights) -> Html Msg
sliderRow current label_ value setter =
    div [ HA.class "weights-panel-row" ]
        [ label [] [ text label_ ]
        , input
            [ HA.type_ "range"
            , HA.min "0"
            , HA.max "2"
            , HA.step "0.05"
            , HA.value (String.fromFloat value)
            , onInput
                (\s -> SetBuckets (setter current (Maybe.withDefault value (String.toFloat s))))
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
view : BucketWeights -> Bool -> State -> Html Msg
view reportDefaults showCopy state =
    let
        current : BucketWeights
        current =
            effectiveBuckets reportDefaults state

        adjusted : Bool
        adjusted =
            state.liveBuckets /= Nothing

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
    in
    div [ HA.class "weights-panel" ]
        (h3_
            :: p []
                [ text "Drag to recompute the tables, GRAND TOTAL rows, and charts below instantly. Session-only -- this never changes the report file, and resets if you reload the page."
                ]
            :: rows
            ++ [ button
                    [ HA.type_ "button", HA.disabled (not adjusted), onClick Reset ]
                    [ text "Reset to report defaults" ]
               ]
        )


h3_ : Html msg
h3_ =
    Html.h3 [] [ text "Adjust Novelty Bucket Weights" ]
