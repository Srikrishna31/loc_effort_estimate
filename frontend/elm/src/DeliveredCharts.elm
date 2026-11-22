module DeliveredCharts exposing
    ( Hover
    , Msg
    , ParetoHover
    , ParetoPoint
    , State
    , UserEntry
    , init
    , paretoPoints
    , update
    , userEntries
    , view
    )

{-| The "Delivered Charts" gallery's own seven user-breakdown tiles --
Phase 4's second `terezka/elm-charts` migration target
(`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): an interactive replacement for
`src/emit/charts_svg.rs`'s `svg_bar_chart`/`svg_pareto_chart` calls in
`render_delivered_charts_html` (see that function's own doc comment for the
exact titles/order this mirrors -- Lines Added vs Removed, Merged vs Closed
PRs, Share of Total Delivered Effort (Pareto), New vs Modified Lines, Avg
Delivered Lines/PR, Test vs Production Lines, Share of Total Effort merged +
closed combined (Pareto)). The eighth tile in that same gallery, "Opened vs
Merged PRs by Month", is `MonthlyTrends.elm`'s own mount, not this one --
see `render_elm_delivered_charts_mount`'s doc comment for why these seven
live at a second, independent mount point instead of folding into that one.

Same "pure data in, data out, plus a small interaction State/Msg" shape as
`MonthlyTrends.elm`/`WeightedBreakdown.elm`: `userEntries` mirrors
`shared::delivered_summary_rows` (minus the synthetic "GRAND TOTAL" row,
which never exists as a real `RowType.Total` row to begin with -- see
`userEntries`'s own doc comment) and `paretoPoints` mirrors
`shared::pareto_sort_and_accumulate` field-for-field, so the bars/cumulative
line this module renders are the same numbers the Rust renderer would have
drawn.

-}

import Chart as C
import Chart.Attributes as CA
import Chart.Events as CE
import Chart.Item as CI
import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as HA
import Model exposing (Row)
import Svg.Attributes as SA


{-| One user's `delivered_summary_rows` figures this gallery charts,
`Float`-valued (elm-charts' accessors need `Float`, not `Int`/`Maybe`) --
mirrors `shared::DeliveredSummaryEntry` field-for-field, minus the three
visible-table-only columns ("Delivered Lines Net", "Closed PRs" is kept
since the "Merged vs Closed PRs" chart needs it) no chart here reads.
-}
type alias UserEntry =
    { user : String
    , prs : Float
    , added : Float
    , removed : Float
    , totalChange : Float
    , avgPerPr : Float
    , closed : Float
    , testAdded : Float
    , productionAdded : Float
    , newAdded : Float
    , modifiedAdded : Float
    , totalEffortChange : Float
    }


{-| One `RowType.Total` row's figures, defaulting every optional field to
`0` -- mirrors `delivered_summary_rows`'s own `unwrap_or(0)` fallbacks when
`r.summary`/`r.counts.breakdown` is `None`. `Nothing` for every other row
type (`Pr`, `File`, `MonthlyTrend`, ...), which `userEntries` filters out,
same gate as Rust's `matches!(r.identity.row_type, RowType::Total)`.
-}
toEntry : Row -> Maybe UserEntry
toEntry row =
    if row.identity.rowType /= GT.Total then
        Nothing

    else
        let
            delivered : Maybe GT.EffortTotals
            delivered =
                row.summary |> Maybe.map .delivered

            prs : Float
            prs =
                delivered |> Maybe.map (.prs >> toFloat) |> Maybe.withDefault 0

            added : Float
            added =
                delivered |> Maybe.map (.lines >> .added >> toFloat) |> Maybe.withDefault 0

            removed : Float
            removed =
                delivered |> Maybe.map (.lines >> .removed >> toFloat) |> Maybe.withDefault 0

            totalChange : Float
            totalChange =
                delivered |> Maybe.map (.lines >> .totalChange >> toFloat) |> Maybe.withDefault 0

            closed : Float
            closed =
                row.summary |> Maybe.map (.closed >> .prs >> toFloat) |> Maybe.withDefault 0

            breakdown : Maybe GT.BreakdownCounts
            breakdown =
                row.counts.breakdown

            newAdded : Float
            newAdded =
                breakdown |> Maybe.map (.new >> .added >> toFloat) |> Maybe.withDefault 0

            modifiedAdded : Float
            modifiedAdded =
                breakdown |> Maybe.map (.modified >> .added >> toFloat) |> Maybe.withDefault 0

            testAdded : Float
            testAdded =
                breakdown |> Maybe.map (.test >> .added >> toFloat) |> Maybe.withDefault 0

            productionAdded : Float
            productionAdded =
                breakdown |> Maybe.map (.production >> .added >> toFloat) |> Maybe.withDefault 0
        in
        Just
            { user = row.identity.user
            , prs = prs
            , added = added
            , removed = removed
            , totalChange = totalChange
            , avgPerPr =
                if prs > 0 then
                    added / prs

                else
                    0
            , closed = closed
            , testAdded = testAdded
            , productionAdded = productionAdded
            , newAdded = newAdded
            , modifiedAdded = modifiedAdded
            , totalEffortChange = toFloat row.counts.total.totalChange
            }


{-| Every `RowType.Total` row's figures, in `rows` order -- mirrors
`delivered_summary_rows`'s per-user entries exactly, minus the trailing
synthetic "GRAND TOTAL" row: that row is computed and appended by
`delivered_summary_rows` itself from summed totals, never emitted as an
actual `Row` with `row_type: "total"` in the JSON this reads, so no
"exclude the last entry" step is needed here the way `html.rs`'s own
`user_rows` slice trick needs one.
-}
userEntries : List Row -> List UserEntry
userEntries rows =
    List.filterMap toEntry rows


{-| Excel's default chart-theme accent colors, in the same order as
`charts_svg::CHART_COLORS` -- kept in sync by hand (no `elm_codegen` path
exists for a plain Rust `const` array), same list `WeightedBreakdown.elm`
duplicates for the same reason.
-}
chartColors : List String
chartColors =
    [ "#4472C4", "#ED7D31", "#A5A5A5", "#FFC000", "#5B9BD5", "#70AD47", "#264478", "#9E480E" ]


colorAt : Int -> String
colorAt i =
    chartColors
        |> List.drop (modBy (List.length chartColors) i)
        |> List.head
        |> Maybe.withDefault "#4472C4"


{-| Zero-padded, thousands-grouped fixed-point formatting, matching
`charts_svg::format_scaled_value`'s own two cases (`decimals == 0` ->
grouped integer; otherwise -> fixed decimal places) -- copied from
`WeightedBreakdown.elm` (no shared formatting module exists yet, same
"each chart module owns its own copy" convention that one established).
Assumes a non-negative input (every field this module reads is a line/PR
count or a lines-per-PR average, never negative).
-}
formatValue : Int -> Float -> String
formatValue decimals v =
    if decimals <= 0 then
        v |> round |> abs |> String.fromInt |> groupThousands

    else
        let
            factor : Float
            factor =
                10 ^ toFloat decimals

            scaled : Float
            scaled =
                toFloat (round (v * factor))

            whole : Int
            whole =
                floor (scaled / factor)

            fracDigits : String
            fracDigits =
                round (scaled - toFloat whole * factor)
                    |> String.fromInt
                    |> String.padLeft decimals '0'
        in
        String.fromInt whole ++ "." ++ fracDigits


groupThousands : String -> String
groupThousands digits =
    digits
        |> String.reverse
        |> String.toList
        |> chunksOf3
        |> List.map (List.reverse >> String.fromList)
        |> List.reverse
        |> String.join ","


chunksOf3 : List Char -> List (List Char)
chunksOf3 chars =
    case chars of
        [] ->
            []

        _ ->
            List.take 3 chars :: chunksOf3 (List.drop 3 chars)


{-| One named, colored series of a grouped/stacked bar chart -- `accessor`
reads this series' value straight off a `UserEntry`.
-}
type alias SeriesSpec =
    { name : String
    , color : String
    , accessor : UserEntry -> Float
    }


{-| Whether a bar chart's series sit side-by-side per user (`Grouped`,
e.g. Added vs Removed) or on top of each other as one stacked total per
user (`Stacked`, e.g. New vs Modified) -- mirrors `svg_bar_chart`'s own
`stacked: bool` parameter.
-}
type Stacking
    = Grouped
    | Stacked


{-| Which bar(s) the cursor is nearest to right now, per bar chart --
independent hover state so hovering one chart never affects another's
tooltip, same role as `WeightedBreakdown.Hover`.
-}
type alias Hover =
    List (CI.One UserEntry CI.Bar)


{-| Same role as `Hover`, but for the two Pareto charts' bars (`ParetoPoint`
instead of `UserEntry`).
-}
type alias ParetoHover =
    List (CI.One ParetoPoint CI.Bar)


type alias State =
    { addedRemoved : Hover
    , mergedClosed : Hover
    , deliveredShare : ParetoHover
    , newModified : Hover
    , avgPerPr : Hover
    , testProduction : Hover
    , totalShare : ParetoHover
    }


init : State
init =
    { addedRemoved = []
    , mergedClosed = []
    , deliveredShare = []
    , newModified = []
    , avgPerPr = []
    , testProduction = []
    , totalShare = []
    }


type Msg
    = OnHoverAddedRemoved Hover
    | OnHoverMergedClosed Hover
    | OnHoverDeliveredShare ParetoHover
    | OnHoverNewModified Hover
    | OnHoverAvgPerPr Hover
    | OnHoverTestProduction Hover
    | OnHoverTotalShare ParetoHover


update : Msg -> State -> State
update msg state =
    case msg of
        OnHoverAddedRemoved h ->
            { state | addedRemoved = h }

        OnHoverMergedClosed h ->
            { state | mergedClosed = h }

        OnHoverDeliveredShare h ->
            { state | deliveredShare = h }

        OnHoverNewModified h ->
            { state | newModified = h }

        OnHoverAvgPerPr h ->
            { state | avgPerPr = h }

        OnHoverTestProduction h ->
            { state | testProduction = h }

        OnHoverTotalShare h ->
            { state | totalShare = h }


{-| Renders nothing when there's no user to chart, matching
`render_delivered_charts_html`'s own `user_rows.is_empty()` gate.
-}
view : State -> List Row -> Html Msg
view state rows =
    let
        entries : List UserEntry
        entries =
            userEntries rows
    in
    if List.isEmpty entries then
        Html.text ""

    else
        Html.div [ HA.class "charts" ]
            [ viewBarChart
                { title = "Delivered Lines Added vs Removed by User"
                , yAxisLabel = "Lines of Code"
                , decimals = 0
                , stacking = Grouped
                , seriesList =
                    [ { name = "Delivered Lines Added", color = colorAt 0, accessor = .added }
                    , { name = "Delivered Lines Removed", color = colorAt 1, accessor = .removed }
                    ]
                , entries = entries
                , hovering = state.addedRemoved
                , toMsg = OnHoverAddedRemoved
                }
            , viewBarChart
                { title = "Merged vs Closed PRs by User"
                , yAxisLabel = "PR Count"
                , decimals = 0
                , stacking = Grouped
                , seriesList =
                    [ { name = "Delivered (Merged) PRs", color = colorAt 0, accessor = .prs }
                    , { name = "Closed PRs", color = colorAt 1, accessor = .closed }
                    ]
                , entries = entries
                , hovering = state.mergedClosed
                , toMsg = OnHoverMergedClosed
                }
            , viewParetoChart
                { title = "Share of Total Delivered Effort by User"
                , yAxisLabel = "Lines of Code"
                , decimals = 0
                , pairs = List.map (\e -> ( e.user, e.totalChange )) entries
                , hovering = state.deliveredShare
                , toMsg = OnHoverDeliveredShare
                }
            , viewBarChart
                { title = "New vs Modified Lines Added by User"
                , yAxisLabel = "Lines of Code"
                , decimals = 0
                , stacking = Stacked
                , seriesList =
                    [ { name = "New Lines Added", color = colorAt 0, accessor = .newAdded }
                    , { name = "Modified Lines Added", color = colorAt 1, accessor = .modifiedAdded }
                    ]
                , entries = entries
                , hovering = state.newModified
                , toMsg = OnHoverNewModified
                }
            , viewBarChart
                { title = "Average Delivered Lines per PR by User"
                , yAxisLabel = "Lines per PR"
                , decimals = 1
                , stacking = Grouped
                , seriesList =
                    [ { name = "Avg Delivered Lines/PR", color = colorAt 0, accessor = .avgPerPr } ]
                , entries = entries
                , hovering = state.avgPerPr
                , toMsg = OnHoverAvgPerPr
                }
            , viewBarChart
                { title = "Test vs Production Lines Added by User"
                , yAxisLabel = "Lines of Code"
                , decimals = 0
                , stacking = Stacked
                , seriesList =
                    [ { name = "Test Lines Added", color = colorAt 0, accessor = .testAdded }
                    , { name = "Production Lines Added", color = colorAt 1, accessor = .productionAdded }
                    ]
                , entries = entries
                , hovering = state.testProduction
                , toMsg = OnHoverTestProduction
                }
            , viewParetoChart
                { title = "Share of Total Effort (Merged + Closed) by User"
                , yAxisLabel = "Lines of Code"
                , decimals = 0
                , pairs = List.map (\e -> ( e.user, e.totalEffortChange )) entries
                , hovering = state.totalShare
                , toMsg = OnHoverTotalShare
                }
            ]


{-| `"<user> — <series>: <value>"` when the chart has more than one series,
or just `"<user>: <value>"` otherwise -- matches
`charts_svg::bar_tooltip_text`'s own two cases exactly.
-}
tooltipText : List SeriesSpec -> Int -> CI.One UserEntry CI.Bar -> String
tooltipText seriesList decimals item =
    let
        datum : UserEntry
        datum =
            CI.getData item

        name : String
        name =
            CI.getName item

        value : Float
        value =
            seriesList
                |> List.filter (\s -> s.name == name)
                |> List.head
                |> Maybe.map (\s -> s.accessor datum)
                |> Maybe.withDefault 0
    in
    if List.length seriesList > 1 then
        datum.user ++ " \u{2014} " ++ name ++ ": " ++ formatValue decimals value

    else
        datum.user ++ ": " ++ formatValue decimals value


viewBarChart :
    { title : String
    , yAxisLabel : String
    , decimals : Int
    , stacking : Stacking
    , seriesList : List SeriesSpec
    , entries : List UserEntry
    , hovering : Hover
    , toMsg : Hover -> msg
    }
    -> Html msg
viewBarChart cfg =
    let
        barProps : List (C.Property UserEntry () CI.Bar)
        barProps =
            cfg.seriesList
                |> List.map (\s -> C.bar s.accessor [ CA.color s.color ] |> C.named s.name)

        properties : List (C.Property UserEntry () CI.Bar)
        properties =
            case cfg.stacking of
                Grouped ->
                    barProps

                Stacked ->
                    [ C.stacked barProps ]
    in
    Html.div [ HA.class "elm-chart-card" ]
        [ Html.h4 [ HA.class "chart-title" ] [ Html.text cfg.title ]
        , Html.div [ HA.class "chart-subtitle" ] [ Html.text cfg.yAxisLabel ]
        , C.chart
            [ -- Same height/width/non-uniform-scaling rationale as
              -- `WeightedBreakdown.elm`'s `viewChart` -- see its own
              -- comment for why `preserveAspectRatio "none"` and a real
              -- CSS height on `.elm-chart-card .elm-charts__container`
              -- both matter together.
              CA.height 380
            , CA.width 640
            , CE.onMouseMove cfg.toMsg (CE.getNearest CI.bars)
            , CE.onMouseLeave (cfg.toMsg [])
            , CA.attrs [ SA.style "overflow: visible;", SA.preserveAspectRatio "none" ]

            -- Same top/left margin rationale as `WeightedBreakdown.elm`'s
            -- non-`hideMaxLabel` charts: a plain top strip clears the
            -- `.chart-subtitle` div immediately above the `<svg>`, and a
            -- left strip keeps the y-axis's own tick text (anchored at
            -- the plot's x=0, so it renders starting left of it) from
            -- bleeding into whichever chart card sits to this one's left
            -- in the gallery's flex row. These values aren't log-scaled
            -- (unlike Weighted Breakdown's), so there's no outsized top
            -- label to additionally guard against. `bottom` reserves real
            -- room (same rationale as `LocVelocity.elm`'s own chart) for
            -- `C.binLabels` below, instead of a bare `moveDown` bleeding
            -- it past the box into `viewLegend`'s plain HTML row.
            , CA.margin { top = 20, bottom = 74, left = 70, right = 0 }
            ]
            ([ C.yLabels [ CA.withGrid, CA.format (\v -> formatValue cfg.decimals v) ]
             , C.bars [] properties cfg.entries

             -- `C.xLabels []` (a numeric axis, meant for a continuous
             -- x-axis) used to sit here too, rendering its own index-based
             -- tick numbers on top of `C.binLabels`' own category text --
             -- this axis is categorical, so only `binLabels` belongs here.
             -- Rotated + right-anchored so multiple user names don't crowd
             -- into each other horizontally. `moveDown` has to clear more
             -- than just the tick gap -- see `LocVelocity.elm`'s own
             -- comment -- and full names (e.g. "Krishna Addepalli") are
             -- long enough that 20 still bled the rotated text's start
             -- back up into whichever bar was nonzero at that tick.
             , C.binLabels .user [ CA.moveDown 50, CA.rotate -35, CA.alignRight ]
             ]
                ++ List.map
                    (\item ->
                        -- Same dark-mode tooltip-theming fix as
                        -- `WeightedBreakdown.elm`/`MonthlyTrends.elm`.
                        C.tooltip item
                            [ CA.background "var(--chart-bg)", CA.border "var(--border)" ]
                            [ HA.style "color" "var(--chart-text)" ]
                            [ Html.text (tooltipText cfg.seriesList cfg.decimals item) ]
                    )
                    cfg.hovering
            )
        , viewLegend cfg.seriesList
        ]


{-| One row of `paretoPoints`' output: a category's real value plus its
running share of the total, already rescaled into the *bars'* own value
units (`lineY = cumulativeFraction * axisMax`, `pct = cumulativeFraction *
100` for display) rather than a separate `0..1` fraction -- `C.bars` and
`C.series` must share one `data` type to coexist in the same `C.chart` call
(elm-charts has no independent per-element y-domain), so this single record
carries every field either element reads, the same "one record, several
accessors" shape `WeightedBreakdown.Slots` uses for its up-to-eight bar
segments.
-}
type alias ParetoPoint =
    { category : String
    , index : Float
    , value : Float
    , lineY : Float
    , pct : Float
    }


{-| Sorts `(category, value)` pairs by value descending (`List.sortBy` is
stable, so ties keep their original relative order, matching Rust's
`sort_by`/`partial_cmp` also being stable) and computes each entry's running
share of the total, rescaled into `[0, axisMax]` units via `axisMaxFor` --
mirrors `shared::pareto_sort_and_accumulate` field-for-field, including
forcing the final fraction to exactly `1.0` (barring an all-zero input)
to guard the same floating-point summation drift that function's own doc
comment calls out, and guarding the same divide-by-zero when every value is
`0`.
-}
paretoPoints : List ( String, Float ) -> List ParetoPoint
paretoPoints pairs =
    let
        sorted : List ( String, Float )
        sorted =
            List.sortBy (\( _, v ) -> -v) pairs

        total : Float
        total =
            pairs |> List.map Tuple.second |> List.sum

        lastIndex : Int
        lastIndex =
            List.length sorted - 1

        step : Int -> ( String, Float ) -> ( Float, List ( String, Float, Float ) ) -> ( Float, List ( String, Float, Float ) )
        step i ( cat, v ) ( running, acc ) =
            let
                running_ : Float
                running_ =
                    running + v

                frac : Float
                frac =
                    if total <= 0 then
                        0

                    else if i == lastIndex then
                        1.0

                    else
                        running_ / total
            in
            ( running_, ( cat, v, frac ) :: acc )

        withFractions : List ( String, Float, Float )
        withFractions =
            sorted
                |> List.indexedMap Tuple.pair
                |> List.foldl (\( i, pair ) acc -> step i pair acc) ( 0, [] )
                |> Tuple.second
                |> List.reverse

        axisMax : Float
        axisMax =
            withFractions |> List.map (\( _, v, _ ) -> v) |> axisMaxForValues
    in
    withFractions
        |> List.indexedMap
            (\i ( cat, v, frac ) ->
                { category = cat
                , index = toFloat i
                , value = v
                , lineY = frac * axisMax
                , pct = frac * 100
                }
            )


{-| Picks a "nice" gridline step (1/2/5 x a power of ten) for at most
`maxTicks` gridlines spanning `[0, maxVal]` -- a direct port of
`charts_svg::nice_axis_step`.
-}
niceAxisStep : Float -> Int -> Float
niceAxisStep maxVal maxTicks =
    if maxVal <= 0 then
        1

    else
        let
            rawStep : Float
            rawStep =
                maxVal / toFloat maxTicks

            magnitude : Float
            magnitude =
                10 ^ toFloat (floor (logBase 10 rawStep))

            normalized : Float
            normalized =
                rawStep / magnitude

            nice : Float
            nice =
                if normalized <= 1 then
                    1

                else if normalized <= 2 then
                    2

                else if normalized <= 5 then
                    5

                else
                    10
        in
        nice * magnitude


{-| The y-axis ceiling every Pareto chart's bars (and, rescaled, its
cumulative line) plot against -- mirrors `svg_pareto_chart`'s own
`(raw_max_val / step).ceil() * step`, `step` from `niceAxisStep` at (at
most) 5 gridlines, same as the Rust original.
-}
axisMaxForValues : List Float -> Float
axisMaxForValues values =
    let
        rawMax : Float
        rawMax =
            values |> List.maximum |> Maybe.withDefault 0

        rawMax_ : Float
        rawMax_ =
            if rawMax <= 0 then
                1

            else
                rawMax

        step : Float
        step =
            niceAxisStep rawMax_ 5
    in
    toFloat (ceiling (rawMax_ / step)) * step


paretoBarColor : String
paretoBarColor =
    colorAt 0


{-| Matches `charts_svg::PARETO_LINE_COLOR` exactly. -}
paretoLineColor : String
paretoLineColor =
    "#C00000"


{-| `"<category>: <value> (Cumulative: <pct>%)"` -- folds
`charts_svg::bar_tooltip_text`'s bar-value text and `svg_pareto_chart`'s own
separate marker-hover text ("<cat> — Cumulative: <pct>%") into one combined
tooltip triggered by hovering the bar, rather than wiring a second,
independent hover for the line's dots -- a deliberate scope simplification
(see this module's own doc comment); still surfaces both figures the legacy
SVG chart showed, just from a single hover target instead of two.
-}
paretoTooltipText : Int -> CI.One ParetoPoint CI.Bar -> String
paretoTooltipText decimals item =
    let
        p : ParetoPoint
        p =
            CI.getData item
    in
    p.category ++ ": " ++ formatValue decimals p.value ++ " (Cumulative: " ++ String.fromInt (round p.pct) ++ "%)"


viewParetoChart :
    { title : String
    , yAxisLabel : String
    , decimals : Int
    , pairs : List ( String, Float )
    , hovering : ParetoHover
    , toMsg : ParetoHover -> msg
    }
    -> Html msg
viewParetoChart cfg =
    let
        points : List ParetoPoint
        points =
            paretoPoints cfg.pairs

        axisMax : Float
        axisMax =
            axisMaxForValues (List.map .value points)
    in
    Html.div [ HA.class "elm-chart-card" ]
        [ Html.h4 [ HA.class "chart-title" ] [ Html.text cfg.title ]
        , Html.div [ HA.class "chart-subtitle" ] [ Html.text cfg.yAxisLabel ]
        , C.chart
            [ CA.height 380
            , CA.width 640
            , CE.onMouseMove cfg.toMsg (CE.getNearest CI.bars)
            , CE.onMouseLeave (cfg.toMsg [])
            , CA.attrs [ SA.style "overflow: visible;", SA.preserveAspectRatio "none" ]

            -- Same top/left rationale as `viewBarChart`'s margin; `right`
            -- additionally reserves room for the secondary (flipped) %
            -- axis's own tick labels, matching `svg_pareto_chart`'s own
            -- `margin_right = 55.0`. `bottom` reserves real room for
            -- `C.binLabels` below (same rationale as `viewBarChart`'s own
            -- margin fix), instead of a bare `moveDown` bleeding it past
            -- the box into `viewParetoLegend`'s plain HTML row.
            , CA.margin { top = 20, bottom = 74, left = 70, right = 55 }
            ]
            ([ C.yAxis [ CA.limits [ CA.lowest 0 CA.exactly, CA.highest axisMax CA.exactly ] ]
             , C.yLabels
                [ CA.limits [ CA.lowest 0 CA.exactly, CA.highest axisMax CA.exactly ]
                , CA.withGrid
                , CA.format (\v -> formatValue cfg.decimals v)
                ]
             , C.yAxis [ CA.pinned .max, CA.limits [ CA.lowest 0 CA.exactly, CA.highest axisMax CA.exactly ] ]

             -- `CA.flip` alone only mirrors a label's own text anchor --
             -- it does NOT move the label to the axis it visually sits
             -- next to. Without its own `CA.pinned .max` (matching the
             -- `C.yAxis` line above), these defaulted to `pinned = zero`
             -- (elm-charts' own default) and rendered at the LEFT, stacked
             -- directly on top of the primary axis' own tick numbers --
             -- right on top of the plotted bars. `CA.pinned .max` here
             -- moves the label positions themselves to the right edge,
             -- matching where their axis line actually is.
             , C.yLabels
                [ CA.pinned .max
                , CA.flip
                , CA.limits [ CA.lowest 0 CA.exactly, CA.highest axisMax CA.exactly ]
                , CA.amount 6
                , CA.format (\v -> String.fromInt (round (v / axisMax * 100)) ++ "%")
                ]
             , C.bars [] [ C.bar .value [ CA.color paretoBarColor ] |> C.named cfg.yAxisLabel ] points

             -- `C.xLabels []` (a numeric axis) used to render its own
             -- index-based tick numbers on top of this categorical
             -- `C.binLabels` text -- see `viewBarChart`'s own comment.
             -- Rotated + right-anchored so multiple category names don't
             -- crowd into each other horizontally.
             , C.binLabels .category [ CA.moveDown 50, CA.rotate -35, CA.alignRight ]
             , C.series (\p -> p.index + 1)
                [ C.interpolated .lineY
                    [ CA.color paretoLineColor, CA.width 2 ]
                    [ CA.circle, CA.color paretoLineColor, CA.size 6 ]
                ]
                points
             , C.dotLabels
                [ CA.moveUp 10
                , CA.format (\item -> String.fromInt (round (CI.getData item |> .pct)) ++ "%")
                ]
             ]
                ++ List.map
                    (\item ->
                        C.tooltip item
                            [ CA.background "var(--chart-bg)", CA.border "var(--border)" ]
                            [ HA.style "color" "var(--chart-text)" ]
                            [ Html.text (paretoTooltipText cfg.decimals item) ]
                    )
                    cfg.hovering
            )
        , viewParetoLegend cfg.yAxisLabel
        ]


{-| A plain HTML legend below the chart instead of `terezka/elm-charts`'
own in-plot overlay -- same "never collides with the plot" rationale as
`WeightedBreakdown.viewLegend`.
-}
viewLegend : List SeriesSpec -> Html msg
viewLegend seriesList =
    Html.div [ HA.class "chart-legend" ] (List.map (\s -> viewLegendItem s.color s.name) seriesList)


viewParetoLegend : String -> Html msg
viewParetoLegend barName =
    Html.div [ HA.class "chart-legend" ]
        [ viewLegendItem paretoBarColor barName
        , viewLegendItem paretoLineColor "Cumulative %"
        ]


viewLegendItem : String -> String -> Html msg
viewLegendItem color name =
    Html.span [ HA.class "chart-legend-item" ]
        [ Html.span
            [ HA.class "chart-legend-swatch"
            , HA.style "background-color" color
            ]
            []
        , Html.text name
        ]
