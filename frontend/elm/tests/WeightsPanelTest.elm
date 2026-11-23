module WeightsPanelTest exposing (suite)

{-| `ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 7 (Tier-1 dynamic-weights
panel): `WeightsPanel.Msg`'s two constructors aren't exposed outside the
module (only the opaque `Msg` type name is, same convention every other
`State`/`Msg` module here already uses -- see `Table.elm` and friends).
So rather than constructing `SetBuckets`/`Reset` directly, these tests
drive `view`'s own rendered `onInput`/`onClick` handlers via
`Test.Html.Event.simulate` to obtain real `Msg` values, then feed those
into `update` -- the same round trip `WeightedBreakdownTable.elm`'s
runtime actually performs.
-}

import Expect
import Model exposing (BucketWeights)
import Test exposing (Test, describe, test)
import Test.Html.Event as Event
import Test.Html.Query as Query
import Test.Html.Selector exposing (class, tag)
import WeightsPanel


reportDefaults : BucketWeights
reportDefaults =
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


reportDefaultTraceabilityWeight : Float
reportDefaultTraceabilityWeight =
    1.0


{-| Row order in `WeightsPanel.view`'s own `rows` list when `showCopy =
True`: Formatting, Low, Medium-Low, Medium-High, High, Move, Copy, New,
then the Traceability weight row on its own (outside this list, see
`traceabilityRowIndex`).
-}
lowRowIndex : Int
lowRowIndex =
    1


{-| The Traceability weight row's own index among every
`div.weights-panel-row` in `view`'s rendered output: eight bucket rows
(Formatting..New, `showCopy = True`) come first, then this one.
-}
traceabilityRowIndex : Int
traceabilityRowIndex =
    8


simulateSliderInput : WeightsPanel.State -> Int -> String -> Result String WeightsPanel.Msg
simulateSliderInput state rowIndex value =
    WeightsPanel.view reportDefaults reportDefaultTraceabilityWeight True state
        |> Query.fromHtml
        |> Query.findAll [ tag "div", class "weights-panel-row" ]
        |> Query.index rowIndex
        |> Query.find [ tag "input" ]
        |> Event.simulate (Event.input value)
        |> Event.toResult


simulateResetClick : WeightsPanel.State -> Result String WeightsPanel.Msg
simulateResetClick state =
    WeightsPanel.view reportDefaults reportDefaultTraceabilityWeight True state
        |> Query.fromHtml
        |> Query.find [ tag "button" ]
        |> Event.simulate Event.click
        |> Event.toResult


suite : Test
suite =
    describe "WeightsPanel"
        [ test "a fresh State's effective weights are the report's own defaults" <|
            \_ ->
                Expect.equal reportDefaults (WeightsPanel.effectiveBuckets reportDefaults WeightsPanel.init)
        , test "dragging the Low slider updates bucketLow only, leaving every other bucket at its report default" <|
            \_ ->
                case simulateSliderInput WeightsPanel.init lowRowIndex "0.9" of
                    Err err ->
                        Expect.fail err

                    Ok msg ->
                        let
                            next : BucketWeights
                            next =
                                WeightsPanel.effectiveBuckets reportDefaults (WeightsPanel.update msg WeightsPanel.init)
                        in
                        Expect.equal { reportDefaults | bucketLow = 0.9 } next
        , test "Reset after an edit falls back to report defaults again" <|
            \_ ->
                case simulateSliderInput WeightsPanel.init lowRowIndex "0.9" of
                    Err err ->
                        Expect.fail err

                    Ok editMsg ->
                        let
                            afterEdit : WeightsPanel.State
                            afterEdit =
                                WeightsPanel.update editMsg WeightsPanel.init
                        in
                        case simulateResetClick afterEdit of
                            Err err ->
                                Expect.fail err

                            Ok resetMsg ->
                                Expect.equal reportDefaults
                                    (WeightsPanel.effectiveBuckets reportDefaults (WeightsPanel.update resetMsg afterEdit))
        , test "a fresh State's effective Traceability weight is the report's own default" <|
            \_ ->
                Expect.within (Expect.Absolute 1.0e-9)
                    reportDefaultTraceabilityWeight
                    (WeightsPanel.effectiveTraceabilityWeight reportDefaultTraceabilityWeight WeightsPanel.init)
        , test "dragging the Traceability Weight slider updates only the live Traceability weight, leaving the buckets at their report defaults" <|
            \_ ->
                case simulateSliderInput WeightsPanel.init traceabilityRowIndex "3.5" of
                    Err err ->
                        Expect.fail err

                    Ok msg ->
                        let
                            next : WeightsPanel.State
                            next =
                                WeightsPanel.update msg WeightsPanel.init
                        in
                        Expect.all
                            [ \_ ->
                                Expect.within (Expect.Absolute 1.0e-9)
                                    3.5
                                    (WeightsPanel.effectiveTraceabilityWeight reportDefaultTraceabilityWeight next)
                            , \_ ->
                                Expect.equal reportDefaults (WeightsPanel.effectiveBuckets reportDefaults next)
                            ]
                            ()
        , test "Reset after a Traceability-weight edit falls back to the report default again" <|
            \_ ->
                case simulateSliderInput WeightsPanel.init traceabilityRowIndex "3.5" of
                    Err err ->
                        Expect.fail err

                    Ok editMsg ->
                        let
                            afterEdit : WeightsPanel.State
                            afterEdit =
                                WeightsPanel.update editMsg WeightsPanel.init
                        in
                        case simulateResetClick afterEdit of
                            Err err ->
                                Expect.fail err

                            Ok resetMsg ->
                                Expect.within (Expect.Absolute 1.0e-9)
                                    reportDefaultTraceabilityWeight
                                    (WeightsPanel.effectiveTraceabilityWeight reportDefaultTraceabilityWeight (WeightsPanel.update resetMsg afterEdit))
        ]
