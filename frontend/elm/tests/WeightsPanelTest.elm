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
import Model exposing (BucketWeights, ComplexityWeights, ContentFactors)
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


reportDefaultMoveMatchThreshold : Float
reportDefaultMoveMatchThreshold =
    0.5


reportDefaultCopyMatchThreshold : Float
reportDefaultCopyMatchThreshold =
    0.5


reportDefaultComplexity : ComplexityWeights
reportDefaultComplexity =
    { complexityPlain = 1.0
    , complexityBranch = 1.3
    , complexityNested = 1.6
    , complexityCap = 1.6
    , tokensPerUnit = 10.0
    }


reportDefaultContentFactors : ContentFactors
reportDefaultContentFactors =
    { factorProduction = 1.0
    , factorTest = 1.0
    , factorComment = 1.0
    , factorDoc = 1.0
    , factorBlank = 0.0
    , removedContentWeight = 0.3
    }


{-| Row order in `WeightsPanel.view`'s own `rows` list when `showCopy =
True`: Formatting, Low, Medium-Low, Medium-High, High, Move, Copy, New,
then the Traceability weight row, then the four Complexity rows, then
the two Content-type rows (see `complexityRowIndex`/`contentRowIndex`).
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


{-| The Complexity "Plain" row's own index: eight bucket rows, then the
Traceability row, then this one is the first of the four Complexity rows
(Plain, Branching, Nested, Cap, in that order).
-}
complexityRowIndex : Int
complexityRowIndex =
    9


{-| The Content-type "Production" row's own index: eight bucket rows,
the Traceability row, four Complexity rows, then this one is the first
of the four Content-type rows (Production, Test, Comment, Doc -- see
`WeightsPanel.elm`'s `contentRows`).
-}
productionRowIndex : Int
productionRowIndex =
    13


{-| The Content-type "Test" row's own index -- immediately after
`productionRowIndex`.
-}
testRowIndex : Int
testRowIndex =
    14


{-| The Content-type "Comment" row's own index -- after the Production/Test
rows now that `ALGORITHM_VERSION` 9 gave them sliders too (see
`WeightsPanel.elm`'s module doc comment).
-}
contentRowIndex : Int
contentRowIndex =
    15


simulateSliderInput : WeightsPanel.State -> Int -> String -> Result String WeightsPanel.Msg
simulateSliderInput state rowIndex value =
    WeightsPanel.view reportDefaults reportDefaultComplexity reportDefaultContentFactors reportDefaultTraceabilityWeight reportDefaultMoveMatchThreshold reportDefaultCopyMatchThreshold True True state
        |> Query.fromHtml
        |> Query.findAll [ tag "div", class "weights-panel-row" ]
        |> Query.index rowIndex
        |> Query.find [ tag "input" ]
        |> Event.simulate (Event.input value)
        |> Event.toResult


simulateResetClick : WeightsPanel.State -> Result String WeightsPanel.Msg
simulateResetClick state =
    WeightsPanel.view reportDefaults reportDefaultComplexity reportDefaultContentFactors reportDefaultTraceabilityWeight reportDefaultMoveMatchThreshold reportDefaultCopyMatchThreshold True True state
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
        , test "a fresh State's effective Complexity weights are the report's own defaults" <|
            \_ ->
                Expect.equal reportDefaultComplexity (WeightsPanel.effectiveComplexity reportDefaultComplexity WeightsPanel.init)
        , test "a fresh State's live Complexity is Nothing (untouched)" <|
            \_ ->
                Expect.equal Nothing (WeightsPanel.liveComplexity WeightsPanel.init)
        , test "dragging the Complexity Plain slider updates only complexityPlain, leaving buckets and other Complexity fields at their report defaults" <|
            \_ ->
                case simulateSliderInput WeightsPanel.init complexityRowIndex "2.5" of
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
                                Expect.equal { reportDefaultComplexity | complexityPlain = 2.5 }
                                    (WeightsPanel.effectiveComplexity reportDefaultComplexity next)
                            , \_ ->
                                Expect.equal (Just { reportDefaultComplexity | complexityPlain = 2.5 }) (WeightsPanel.liveComplexity next)
                            , \_ ->
                                Expect.equal reportDefaults (WeightsPanel.effectiveBuckets reportDefaults next)
                            ]
                            ()
        , test "Reset after a Complexity edit falls back to the report default again, and live Complexity goes back to Nothing" <|
            \_ ->
                case simulateSliderInput WeightsPanel.init complexityRowIndex "2.5" of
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
                                let
                                    afterReset : WeightsPanel.State
                                    afterReset =
                                        WeightsPanel.update resetMsg afterEdit
                                in
                                Expect.all
                                    [ \_ -> Expect.equal reportDefaultComplexity (WeightsPanel.effectiveComplexity reportDefaultComplexity afterReset)
                                    , \_ -> Expect.equal Nothing (WeightsPanel.liveComplexity afterReset)
                                    ]
                                    ()
        , test "a fresh State's effective Content-type factors are the report's own defaults" <|
            \_ ->
                Expect.equal reportDefaultContentFactors (WeightsPanel.effectiveContentFactors reportDefaultContentFactors WeightsPanel.init)
        , test "a fresh State's live Content-type factors is Nothing (untouched)" <|
            \_ ->
                Expect.equal Nothing (WeightsPanel.liveContentFactors WeightsPanel.init)
        , test "dragging the Content-type Comment slider updates only factorComment, leaving buckets and factorDoc at their report defaults" <|
            \_ ->
                case simulateSliderInput WeightsPanel.init contentRowIndex "3.0" of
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
                                Expect.equal { reportDefaultContentFactors | factorComment = 3.0 }
                                    (WeightsPanel.effectiveContentFactors reportDefaultContentFactors next)
                            , \_ ->
                                Expect.equal (Just { reportDefaultContentFactors | factorComment = 3.0 }) (WeightsPanel.liveContentFactors next)
                            , \_ ->
                                Expect.equal reportDefaults (WeightsPanel.effectiveBuckets reportDefaults next)
                            ]
                            ()
        , test "Reset after a Content-type edit falls back to the report default again, and live Content-type factors goes back to Nothing" <|
            \_ ->
                case simulateSliderInput WeightsPanel.init contentRowIndex "3.0" of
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
                                let
                                    afterReset : WeightsPanel.State
                                    afterReset =
                                        WeightsPanel.update resetMsg afterEdit
                                in
                                Expect.all
                                    [ \_ -> Expect.equal reportDefaultContentFactors (WeightsPanel.effectiveContentFactors reportDefaultContentFactors afterReset)
                                    , \_ -> Expect.equal Nothing (WeightsPanel.liveContentFactors afterReset)
                                    ]
                                    ()
        , test "dragging the Content-type Production slider updates only factorProduction, leaving factorTest/Comment/Doc at their report defaults" <|
            \_ ->
                case simulateSliderInput WeightsPanel.init productionRowIndex "3.0" of
                    Err err ->
                        Expect.fail err

                    Ok msg ->
                        Expect.equal { reportDefaultContentFactors | factorProduction = 3.0 }
                            (WeightsPanel.effectiveContentFactors reportDefaultContentFactors (WeightsPanel.update msg WeightsPanel.init))
        , test "dragging the Content-type Test slider updates only factorTest, leaving factorProduction/Comment/Doc at their report defaults" <|
            \_ ->
                case simulateSliderInput WeightsPanel.init testRowIndex "3.0" of
                    Err err ->
                        Expect.fail err

                    Ok msg ->
                        Expect.equal { reportDefaultContentFactors | factorTest = 3.0 }
                            (WeightsPanel.effectiveContentFactors reportDefaultContentFactors (WeightsPanel.update msg WeightsPanel.init))
        , test "no sum-to-Added-Points warning is rendered while factorProduction/factorTest sit at their 1.0 report defaults" <|
            \_ ->
                WeightsPanel.view reportDefaults reportDefaultComplexity reportDefaultContentFactors reportDefaultTraceabilityWeight reportDefaultMoveMatchThreshold reportDefaultCopyMatchThreshold True True WeightsPanel.init
                    |> Query.fromHtml
                    |> Query.findAll [ class "weights-panel-warning" ]
                    |> Query.count (Expect.equal 0)
        , test "dragging the Content-type Production slider away from 1.0 renders the sum-to-Added-Points warning" <|
            \_ ->
                case simulateSliderInput WeightsPanel.init productionRowIndex "3.0" of
                    Err err ->
                        Expect.fail err

                    Ok msg ->
                        WeightsPanel.view reportDefaults reportDefaultComplexity reportDefaultContentFactors reportDefaultTraceabilityWeight reportDefaultMoveMatchThreshold reportDefaultCopyMatchThreshold True True (WeightsPanel.update msg WeightsPanel.init)
                            |> Query.fromHtml
                            |> Query.findAll [ class "weights-panel-warning" ]
                            |> Query.count (Expect.equal 1)
        ]
