module WeightedBreakdown exposing
    ( Hover
    , Msg
    , Scale(..)
    , Segment
    , SegmentsByChart
    , Slots
    , State
    , Totals
    , init
    , segmentsFor
    , totals
    , update
    , view
    , viewFor
    )

{-| The "Weighted Change Breakdown" section's own chart gallery -- Phase 4's
first `terezka/elm-charts` migration target (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`):
an interactive replacement for `src/emit/charts_svg.rs`'s `svg_bar_chart_log`
rendering of the same six charts (see
`render_weighted_loc_breakdown_charts_html`'s own doc comment for the exact
titles/order this mirrors -- Novelty, Net Direction, Reuse Volume, Move
Locality, Artifact, then a dedicated Production-vs-Test reconciliation
chart). Chosen for the same reason Monthly Trends was (real hover tooltips),
following the same "pure data in, data out, plus a small interaction
State/Msg" shape as `MonthlyTrends.elm`.

Every chart here has a single category ("Merged PRs") with one named series
per segment (Formatting/Low/.../New, Production/Test/.../Traceability, ...),
never the "one bar per user/bucket" shape -- this is one summed grand total,
not a per-user breakdown (mirrors `render_weighted_loc_breakdown_charts_html`'s
own doc comment on this point exactly). Each chart's y-axis is log-scaled
(segments routinely span several orders of magnitude -- e.g. "Low" ~970
points next to "New" ~110,000 -- where a linear axis reduces the small
segments to invisible sub-pixel slivers), achieved by log10-transforming the
plotted value while every label/tooltip still reads the real, untransformed
figure straight off `Segment.real` (see `plottedValue`/`realValueFor`).

`view`/`viewFor`'s single aggregate bin ("Merged PRs") was this gallery's
only caller for a while; `viewFor` generalizes it to any single named bin
(`PR_FILE_LEVEL_CHARTS_PLAN.md`'s Phase A) -- a per-PR or per-file chart
reuses the exact same six-chart layout and live-weight plumbing, just one
PR/file's own `WeightedLocBreakdown` (wrapped in a one-element list, so
`totals`/`segmentsFor` need no special-casing) instead of every merged PR
summed together, and `Scale.LinearScale` instead of the aggregate's
`LogScale` (decided in that plan's Phase A, §1 -- a single PR/file's
segments don't span the many orders of magnitude the whole-report rollup
does, so log-scale's "never let the small segment vanish" rationale
doesn't apply at that scope).

-}

import Chart as C
import Chart.Attributes as CA
import Chart.Events as CE
import Chart.Item as CI
import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as HA
import Model exposing (Row, WeightedLocBreakdown)
import Svg.Attributes as SA


{-| The subset of `WeightedLocBreakdown`'s fields this chart group reads,
summed across every merged `Pr` row with a breakdown -- mirrors
`shared::weighted_loc_breakdown_grand_total`'s own field list exactly, minus
the 32 flattened raw-scoring-grid fields (`Score.elm`/`RawScoringGrid`'s own
concern, not this chart group's) and `pr_touched_lines` (unused by any of
the six charts below).
-}
type alias Totals =
    { addedPoints : Float
    , removedPoints : Float
    , formattingPoints : Float
    , lowPoints : Float
    , mediumLowPoints : Float
    , mediumHighPoints : Float
    , highPoints : Float
    , movePoints : Float
    , copyPoints : Float
    , newPoints : Float
    , productionPoints : Float
    , testPoints : Float
    , commentPoints : Float
    , docPoints : Float
    , traceabilityPoints : Float
    , movedLines : Float
    , movedLinesCrossPr : Float
    , copiedLines : Float
    }


zero : Totals
zero =
    { addedPoints = 0
    , removedPoints = 0
    , formattingPoints = 0
    , lowPoints = 0
    , mediumLowPoints = 0
    , mediumHighPoints = 0
    , highPoints = 0
    , movePoints = 0
    , copyPoints = 0
    , newPoints = 0
    , productionPoints = 0
    , testPoints = 0
    , commentPoints = 0
    , docPoints = 0
    , traceabilityPoints = 0
    , movedLines = 0
    , movedLinesCrossPr = 0
    , copiedLines = 0
    }


addBreakdown : WeightedLocBreakdown -> Totals -> Totals
addBreakdown b t =
    { addedPoints = t.addedPoints + b.addedPoints
    , removedPoints = t.removedPoints + b.removedPoints
    , formattingPoints = t.formattingPoints + b.formattingPoints
    , lowPoints = t.lowPoints + b.lowPoints
    , mediumLowPoints = t.mediumLowPoints + b.mediumLowPoints
    , mediumHighPoints = t.mediumHighPoints + b.mediumHighPoints
    , highPoints = t.highPoints + b.highPoints
    , movePoints = t.movePoints + b.movePoints
    , copyPoints = t.copyPoints + b.copyPoints
    , newPoints = t.newPoints + b.newPoints
    , productionPoints = t.productionPoints + b.productionPoints
    , testPoints = t.testPoints + b.testPoints
    , commentPoints = t.commentPoints + b.commentPoints
    , docPoints = t.docPoints + b.docPoints
    , traceabilityPoints = t.traceabilityPoints + b.traceabilityPoints
    , movedLines = t.movedLines + toFloat b.movedLines
    , movedLinesCrossPr = t.movedLinesCrossPr + toFloat b.movedLinesCrossPr
    , copiedLines = t.copiedLines + toFloat b.copiedLines
    }


{-| Every merged `Pr` row's breakdown, in `rows` order -- mirrors
`shared::weighted_loc_breakdown_rows_for_state(rows, "merged")`'s own filter
(`RowType.Pr`, `prState == Just "merged"`, `weightedLoc.breakdown` present).
An empty result means this chart group has nothing to show, same "no rows ->
no section" rule every other gallery in this app follows (see `view`).
-}
breakdowns : List Row -> List WeightedLocBreakdown
breakdowns rows =
    rows
        |> List.filter (\r -> r.identity.rowType == GT.Pr && r.identity.prState == Just "merged")
        |> List.filterMap (.weightedLoc >> Maybe.andThen .breakdown)


{-| Sums every merged row's breakdown -- mirrors
`shared::weighted_loc_breakdown_grand_total(weighted_loc_breakdown_rows_for_state(rows, "merged"))`.
-}
totals : List WeightedLocBreakdown -> Totals
totals =
    List.foldl addBreakdown zero


{-| One named, colored segment of a chart -- `color` matches
`charts_svg::CHART_COLORS`'s own cycling so this port looks like the SVG
chart it replaces; `real` is the exact, unclamped figure (never the
log-transformed plotted value -- see `plottedValue`).
-}
type alias Segment =
    { name : String
    , color : String
    , real : Float
    }


{-| Excel's default chart-theme accent colors, in the same order as
`charts_svg::CHART_COLORS` -- kept in sync by hand (no `elm_codegen` path
exists for a plain Rust `const` array).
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


segment : Int -> String -> Float -> Segment
segment index name real =
    { name = name, color = colorAt index, real = real }


{-| `LogScale` is the aggregate "Merged PRs" gallery's original axis
(`view`); `LinearScale` is `viewFor`'s per-PR/per-file variant (decided,
`PR_FILE_LEVEL_CHARTS_PLAN.md` §1) -- a single bin's segments don't span
the orders-of-magnitude range the whole-report rollup does, so neither
the log transform (`plottedValue`) nor its `hideMaxLabel` margin
workaround (both artifacts of that range) are needed at that scope; see
`viewChart`'s own use of `effectiveHideMaxLabel`.
-}
type Scale
    = LogScale
    | LinearScale


{-| One `List Segment` per chart in the gallery, in the same order `view`
renders them.
-}
type alias SegmentsByChart =
    { novelty : List Segment
    , netDirection : List Segment
    , reuseVolume : List Segment
    , moveLocality : List Segment
    , artifact : List Segment
    , productionVsTest : List Segment
    }


{-| The six charts' segment lists, built from one grand `Totals` -- mirrors
`render_weighted_loc_breakdown_charts_html`'s six `svg_bar_chart_log` calls
field-for-field (same titles, same segment order, same source fields).
-}
segmentsFor : Totals -> SegmentsByChart
segmentsFor t =
    { novelty =
        [ segment 0 "Formatting" t.formattingPoints
        , segment 1 "Low" t.lowPoints
        , segment 2 "Medium-Low" t.mediumLowPoints
        , segment 3 "Medium-High" t.mediumHighPoints
        , segment 4 "High" t.highPoints
        , segment 5 "Move" t.movePoints
        , segment 6 "Copy" t.copyPoints
        , segment 7 "New" t.newPoints
        ]
    , netDirection =
        [ segment 0 "Added Points" t.addedPoints
        , segment 1 "Removed Points" t.removedPoints
        ]
    , reuseVolume =
        [ segment 0 "Moved Lines" t.movedLines
        , segment 1 "Copied Lines" t.copiedLines
        ]
    , moveLocality =
        [ segment 0 "Cross-PR Moved Lines" t.movedLinesCrossPr
        , segment 1 "In-PR-only Moved Lines" (max 0 (t.movedLines - t.movedLinesCrossPr))
        ]
    , artifact =
        [ segment 0 "Production" t.productionPoints
        , segment 1 "Test" t.testPoints
        , segment 2 "Comment" t.commentPoints
        , segment 3 "Doc" t.docPoints
        , segment 4 "Traceability" t.traceabilityPoints
        ]
    , productionVsTest =
        [ segment 0 "Production Points" t.productionPoints
        , segment 1 "Test Points" t.testPoints
        ]
    }


{-| The chart's plotted (not displayed) value: log10, floored to a thin but
nonzero sliver for any real value at or below `1` (including a literal `0`,
which has no position on a log scale at all) -- same "never let the small
segment disappear" intent as `charts_svg::LOG_AXIS_FLOOR`/`LOG_MIN_BAR_PX`,
just expressed as a small fixed plotted height instead of a pixel floor
(this module has no pixel-space access to reproduce that exactly). Never
used for display -- every label/tooltip reads `Segment.real` directly
instead of inverting this, so a genuine `0` always prints as `0`, not `1`.
-}
plottedValue : Float -> Float
plottedValue v =
    if v <= 1 then
        0.02

    else
        logBase 10 v


{-| The y-axis's top decade (as a power-of-ten exponent): at least `1` (so
even an all-zero chart still shows a `1`/`10` gridline pair), otherwise the
smallest exponent at or above every segment's real value -- mirrors
`charts_svg::nice_log_ceiling`'s own "round up to the next whole decade"
rule.
-}
tickCountFor : List Segment -> Int
tickCountFor segments_ =
    segments_
        |> List.map .real
        |> List.maximum
        |> Maybe.withDefault 1
        |> max 1
        |> logBase 10
        |> ceiling
        |> max 1


realValueFor : List Segment -> String -> Float
realValueFor segments_ name =
    segments_
        |> List.filter (\s -> s.name == name)
        |> List.head
        |> Maybe.map .real
        |> Maybe.withDefault 0


{-| `"<binLabel> — <series>: <value>"`, matching
`charts_svg::bar_tooltip_text`'s multi-series format exactly (every chart in
this gallery has at least two segments, so that branch is the only one that
ever applies here) -- `binLabel` is `"Merged PRs"` for the aggregate gallery
(`view`), or a PR/file identifier for `viewFor`'s single-bin variant.
-}
tooltipText : String -> List Segment -> Int -> CI.One Slots CI.Bar -> String
tooltipText binLabel segments_ decimals item =
    let
        name : String
        name =
            CI.getName item
    in
    binLabel ++ " — " ++ name ++ ": " ++ formatValue decimals (realValueFor segments_ name)


{-| Up to eight named `Float` slots -- the single "Merged PRs" data row every
chart below plots, one named `C.bar` property per populated slot (unused
slots, for a chart with fewer than eight segments, are simply never wired to
a property -- see `barProperties`).
-}
type alias Slots =
    { s1 : Float, s2 : Float, s3 : Float, s4 : Float, s5 : Float, s6 : Float, s7 : Float, s8 : Float }


slotAccessors : List (Slots -> Float)
slotAccessors =
    [ .s1, .s2, .s3, .s4, .s5, .s6, .s7, .s8 ]


nthOr0 : Int -> List Float -> Float
nthOr0 i xs =
    xs |> List.drop i |> List.head |> Maybe.withDefault 0


toSlots : Scale -> List Segment -> Slots
toSlots scale segments_ =
    let
        toPlotted : Float -> Float
        toPlotted =
            case scale of
                LogScale ->
                    plottedValue

                LinearScale ->
                    identity

        vals : List Float
        vals =
            List.map (.real >> toPlotted) segments_
    in
    { s1 = nthOr0 0 vals
    , s2 = nthOr0 1 vals
    , s3 = nthOr0 2 vals
    , s4 = nthOr0 3 vals
    , s5 = nthOr0 4 vals
    , s6 = nthOr0 5 vals
    , s7 = nthOr0 6 vals
    , s8 = nthOr0 7 vals
    }


barProperties : List Segment -> List (C.Property Slots () CI.Bar)
barProperties segments_ =
    List.map2
        (\acc seg_ -> C.bar acc [ CA.color seg_.color ] |> C.named seg_.name)
        slotAccessors
        segments_


{-| Zero-padded, thousands-grouped fixed-point formatting, matching
`charts_svg::format_scaled_value`'s own two cases (`decimals == 0` ->
grouped integer; otherwise -> fixed decimal places). Assumes a non-negative
input (every field this module reads is a point/line count, never
negative), unlike the Rust original which also handles a negative sign --
dropped here since it would otherwise never execute.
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


{-| Which chart's bar(s) the cursor is nearest to right now, per chart
(independent hover state so hovering one chart never affects another's
tooltip) -- same role as `MonthlyTrends.State`.
-}
type alias Hover =
    List (CI.One Slots CI.Bar)


type alias State =
    { novelty : Hover
    , netDirection : Hover
    , reuseVolume : Hover
    , moveLocality : Hover
    , artifact : Hover
    , productionVsTest : Hover
    }


init : State
init =
    { novelty = [], netDirection = [], reuseVolume = [], moveLocality = [], artifact = [], productionVsTest = [] }


type Msg
    = OnHoverNovelty Hover
    | OnHoverNetDirection Hover
    | OnHoverReuseVolume Hover
    | OnHoverMoveLocality Hover
    | OnHoverArtifact Hover
    | OnHoverProductionVsTest Hover


update : Msg -> State -> State
update msg state =
    case msg of
        OnHoverNovelty h ->
            { state | novelty = h }

        OnHoverNetDirection h ->
            { state | netDirection = h }

        OnHoverReuseVolume h ->
            { state | reuseVolume = h }

        OnHoverMoveLocality h ->
            { state | moveLocality = h }

        OnHoverArtifact h ->
            { state | artifact = h }

        OnHoverProductionVsTest h ->
            { state | productionVsTest = h }


{-| Renders nothing when there's no merged weighted-loc breakdown data at
all, matching `render_weighted_loc_breakdown_html`'s own
`!merged_rows.is_empty()` gate. The aggregate gallery -- `viewFor` scoped to
every merged PR's summed breakdown, `"Merged PRs"`, log-scaled.
-}
view : State -> List Row -> Html Msg
view state rows =
    viewFor state "Merged PRs" LogScale (breakdowns rows)


{-| Generalizes `view` to any single named bin -- a per-PR or per-file chart
(`PR_FILE_LEVEL_CHARTS_PLAN.md` Phase A) passes its own one-element
`List WeightedLocBreakdown` and `Scale.LinearScale` instead of every merged
PR's breakdown and `LogScale`; `totals`/`segmentsFor` need no special-casing
either way (summing a one-element list is just that element). Renders
nothing when `bs` is empty, same gate `view` itself relies on.
-}
viewFor : State -> String -> Scale -> List WeightedLocBreakdown -> Html Msg
viewFor state binLabel scale bs =
    if List.isEmpty bs then
        Html.text ""

    else
        let
            t : Totals
            t =
                totals bs

            s : SegmentsByChart
            s =
                segmentsFor t

            titleSuffix : String
            titleSuffix =
                " (" ++ binLabel ++ ")"
        in
        Html.div [ HA.class "charts" ]
            [ viewChart
                { title = "Effort by Novelty" ++ titleSuffix
                , yAxisLabel = "Points"
                , decimals = 2
                , segments = s.novelty
                , hovering = state.novelty
                , toMsg = OnHoverNovelty
                , hideMaxLabel = True
                , scale = scale
                , binLabel = binLabel
                }
            , viewChart
                { title = "Net Effort Direction" ++ titleSuffix
                , yAxisLabel = "Points"
                , decimals = 2
                , segments = s.netDirection
                , hovering = state.netDirection
                , toMsg = OnHoverNetDirection
                , hideMaxLabel = True
                , scale = scale
                , binLabel = binLabel
                }
            , viewChart
                { title = "Reuse Volume: Moved vs Copied Lines" ++ titleSuffix
                , yAxisLabel = "Lines"
                , decimals = 0
                , segments = s.reuseVolume
                , hovering = state.reuseVolume
                , toMsg = OnHoverReuseVolume
                , hideMaxLabel = False
                , scale = scale
                , binLabel = binLabel
                }
            , viewChart
                { title = "Move Locality" ++ titleSuffix
                , yAxisLabel = "Lines"
                , decimals = 0
                , segments = s.moveLocality
                , hovering = state.moveLocality
                , toMsg = OnHoverMoveLocality
                , hideMaxLabel = False
                , scale = scale
                , binLabel = binLabel
                }
            , viewChart
                { title = "Effort by Artifact Category" ++ titleSuffix
                , yAxisLabel = "Points"
                , decimals = 2
                , segments = s.artifact
                , hovering = state.artifact
                , toMsg = OnHoverArtifact
                , hideMaxLabel = False
                , scale = scale
                , binLabel = binLabel
                }
            , viewChart
                { title = "Reconciliation: Production vs Test Effort" ++ titleSuffix
                , yAxisLabel = "Points"
                , decimals = 2
                , segments = s.productionVsTest
                , hovering = state.productionVsTest
                , toMsg = OnHoverProductionVsTest
                , hideMaxLabel = False
                , scale = scale
                , binLabel = binLabel
                }
            ]


viewChart :
    { title : String
    , yAxisLabel : String
    , decimals : Int
    , segments : List Segment
    , hovering : Hover
    , toMsg : Hover -> msg
    , hideMaxLabel : Bool
    , scale : Scale
    , binLabel : String
    }
    -> Html msg
viewChart cfg =
    let
        data : List Slots
        data =
            [ toSlots cfg.scale cfg.segments ]

        -- The margin/blank-top-label workaround below exists only for
        -- `LogScale`'s wide high-decade labels (see the `CA.margin` comment
        -- below) -- `LinearScale`'s per-PR/file values don't climb into the
        -- same range, so this never fires for them regardless of what the
        -- call site passed (every `viewFor` call site still passes the
        -- same per-chart `hideMaxLabel` `view` always did, so this is the
        -- one place that distinction needs to live, not every call site).
        effectiveHideMaxLabel : Bool
        effectiveHideMaxLabel =
            cfg.hideMaxLabel && cfg.scale == LogScale

        subtitle : String
        subtitle =
            case cfg.scale of
                LogScale ->
                    cfg.yAxisLabel ++ " (log scale)"

                LinearScale ->
                    cfg.yAxisLabel

        axisElements : List (C.Element Slots msg)
        axisElements =
            case cfg.scale of
                LogScale ->
                    let
                        tickCount : Int
                        tickCount =
                            tickCountFor cfg.segments
                    in
                    [ C.yAxis [ CA.limits [ CA.lowest 0 CA.exactly, CA.highest (toFloat tickCount) CA.exactly ] ]
                    , C.yLabels
                        [ CA.limits [ CA.lowest 0 CA.exactly, CA.highest (toFloat tickCount) CA.exactly ]
                        , CA.ints
                        , CA.amount (tickCount + 1)
                        , CA.withGrid
                        , CA.format
                            (\v ->
                                if effectiveHideMaxLabel && v == toFloat tickCount then
                                    ""

                                else
                                    formatValue cfg.decimals (10 ^ v)
                            )
                        ]
                    ]

                LinearScale ->
                    [ C.yAxis []
                    , C.yLabels [ CA.withGrid, CA.format (formatValue cfg.decimals) ]
                    ]
    in
    Html.div [ HA.class "elm-chart-card" ]
        [ Html.h4 [ HA.class "chart-title" ] [ Html.text cfg.title ]
        , Html.div [ HA.class "chart-subtitle" ] [ Html.text subtitle ]
        , C.chart
            [ -- `.elm-chart-card .elm-charts__container`'s CSS `height`
              -- (`head.html`) must track this number: the wrapper div, not
              -- the SVG, is what actually gets a real pixel height (see
              -- that rule's own comment), so the two are two halves of one
              -- setting. 380 (up from an original 300) fills the empty
              -- strip that used to sit between the bin label ("Merged
              -- PRs") and `viewLegend` below the chart -- the plot simply
              -- had more vertical space available in the card than it was
              -- using. The extra height also gives every tick/title more
              -- breathing room per pixel of real content, on top of (not
              -- instead of) the margin/`hideMaxLabel` fixes below.
              CA.height 380
            , CA.width 640
            , CE.onMouseMove cfg.toMsg (CE.getNearest CI.bars)
            , CE.onMouseLeave (cfg.toMsg [])

            -- elm-charts never sets an explicit `width`/`height` attribute
            -- on its root `<svg>`, only a `viewBox` of "0 0 640 <height
            -- above>" -- so the browser's default `preserveAspectRatio`
            -- ("xMidYMid meet") kicks in and uniform-scales that 640-wide
            -- viewBox to fit *whichever* of this card's actual rendered
            -- width/height is more constraining, then centers it, padding
            -- the other axis. This card's width is fluid (flex-basis
            -- 420px, `.elm-charts__container`'s own CSS is `width: 100%`)
            -- so it's essentially never exactly 640px; the real width
            -- was consistently the tighter constraint, so the chart was
            -- quietly rendering *shorter* than its 380px box and leaving
            -- the remainder as dead vertical padding above `viewLegend`
            -- below it -- this, not a layout/margin shortfall, was the
            -- actual empty strip being chased by the height bump above.
            -- `none` instead stretches non-uniformly to fill the real box
            -- exactly, so every pixel of the container height set above
            -- is real plot, and growing that CSS/`CA.height` pair from
            -- here on actually enlarges the plot instead of its padding.
            , CA.attrs [ SA.style "overflow: visible;", SA.preserveAspectRatio "none" ]

            -- The topmost `C.yLabels` tick (the chart's highest value, often
            -- its longest label too) sits right at the plot's y=0 edge by
            -- default (`CA.margin`'s default `top` is 0) and SVG text isn't
            -- clipped to its container, so without headroom it visually
            -- collides with the `.chart-subtitle` div immediately above the
            -- `<svg>` in the DOM. A top margin leaves that tick its own
            -- clear strip of the chart to render in. For Novelty and
            -- Net Direction specifically, that strip still isn't enough --
            -- their real values run to a higher decade than the other four
            -- charts, so the topmost label (e.g. "1,000,000.00") is wide/tall
            -- enough to climb back out of the margin and into `.chart-title`
            -- above. Rather than keep growing the margin for the one widest
            -- label in the gallery, `cfg.hideMaxLabel` blanks just that
            -- tick's text (see the `C.yLabels` format below) while leaving
            -- its gridline in place. Likewise every
            -- `C.yLabels` tick is right-aligned text anchored at the plot's
            -- own x=0 (`yLabel`'s default `xOff = -8`), so with the default
            -- `left = 0` margin its text renders starting left of x=0 --
            -- outside this chart's own plot area entirely. elm-charts'
            -- `<svg>` container is explicitly `overflow: visible` (so a
            -- rotated/long label is never clipped out of the box by
            -- default), so that text doesn't just vanish off-canvas, it
            -- bleeds into whichever chart card happens to sit to its left
            -- in the gallery's flex row. A real left margin reserves room
            -- in the plot's own coordinate space instead, exactly like the
            -- top margin above. For Novelty/Net Direction, blanking the
            -- top label's *text* still leaves that tick's gridline (plus
            -- the y-axis's own small arrowhead, drawn at that same exact
            -- top-of-plot position); confirmed (via rendered screenshot)
            -- that at this chart's larger `tickCount` this unlabeled
            -- top gridline/arrow pair was rendering well *above* the
            -- plot box entirely, through `.chart-subtitle` and into
            -- `.chart-title` itself -- `20`, the margin that's enough
            -- for every other chart's (labeled) top tick, was nowhere
            -- near enough here. `70`, re-confirmed the same way, clears
            -- it with comfortable room for both charts' own tickCount.
            , CA.margin
                { top =
                    if effectiveHideMaxLabel then
                        70

                    else
                        20
                , bottom = 0
                , left = 70
                , right = 0
                }
            ]
            (axisElements
                ++ [ C.bars [] (barProperties cfg.segments) data
                   , C.binLabels (always cfg.binLabel) [ CA.moveDown -7 ]
                   , C.barLabels
                        [ CA.moveUp 6
                        , CA.format (\item -> formatValue cfg.decimals (realValueFor cfg.segments (CI.getName item)))
                        ]
                   ]
                ++ List.map
                    (\item ->
                        -- elm-charts' own tooltip defaults to a hardcoded
                        -- `background = "white"` (see `Internal/Svg.elm`)
                        -- with no color of its own, so it only reads in
                        -- light mode by accident -- inheriting dark mode's
                        -- light body text color onto that same hardcoded
                        -- white background is nearly unreadable. Pointing
                        -- it at this report's own theme-aware chart
                        -- variables (`--chart-bg`/`--border`/`--chart-text`,
                        -- see `head.html`) keeps it legible in both themes,
                        -- matching every other chart-card color already.
                        C.tooltip item
                            [ CA.background "var(--chart-bg)", CA.border "var(--border)" ]
                            [ HA.style "color" "var(--chart-text)" ]
                            [ Html.text (tooltipText cfg.binLabel cfg.segments cfg.decimals item) ]
                    )
                    cfg.hovering
            )
        , viewLegend cfg.segments
        ]


{-| A plain HTML legend below the chart instead of `terezka/elm-charts`' own
in-plot `C.legendsAt` overlay (what this gallery used until it was found to
be unreadable -- see chat history): every chart here is a single tall
"Merged PRs" bin, often filling most of the plot height/width on its own
(unlike a scatter/line chart or a many-bucket bar chart, which leaves an
empty corner for an overlay legend to sit in), so an in-plot legend has
nowhere to go without sitting on top of a bar or its value label -- doubly
so with up to 8 segments stacked in `CA.column` mode. A legend built from
plain, separately laid-out HTML can never collide with the plot regardless
of segment count or how skewed their log-scaled values are.
-}
viewLegend : List Segment -> Html msg
viewLegend segments_ =
    Html.div [ HA.class "chart-legend" ] (List.map viewLegendItem segments_)


viewLegendItem : Segment -> Html msg
viewLegendItem seg_ =
    Html.span [ HA.class "chart-legend-item" ]
        [ Html.span
            [ HA.class "chart-legend-swatch"
            , HA.style "background-color" seg_.color
            ]
            []
        , Html.text seg_.name
        ]
