module MonthlyTrends exposing (Msg, Point, State, init, points, toPoint, update, view, viewPoints)

{-| "Opened vs Merged PRs by Month" -- the Phase 3 vertical slice
(`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): an interactive `terezka/elm-charts`
replacement for `src/emit/charts_svg.rs`'s `svg_bar_chart` rendering of the
same data (see `render_delivered_charts_html`'s eighth tile). Chosen over
hand-rolled inline SVG specifically for real hover tooltips/events now, and
headroom to add more chart features later without touching `charts_svg.rs`
at all (per-session steering decision -- see chat history).

No dependency on anything section-specific beyond `Model.Row`, same
"pure data in, data out" shape as `Score.elm`, except this module also owns
its own small interaction `State`/`Msg` (hover tracking), since a chart
-- unlike a plain number -- has interaction state `Main.elm` must thread
through `update`.

-}

import Chart as C
import Chart.Attributes as CA
import Chart.Events as CE
import Chart.Item as CI
import Html exposing (Html)
import Html.Attributes as HA
import Model exposing (MonthlyTrendInfo, Row)


{-| One month's opened/merged PR counts, `Float`-valued (elm-charts' `C.bar`
accessors need `Float`, not `Int`) -- otherwise a direct copy of
`Generated.Types.MonthlyTrendInfo`/Rust's `rows::MonthlyTrendInfo`.
-}
type alias Point =
    { month : String
    , opened : Float
    , merged : Float
    }


toPoint : MonthlyTrendInfo -> Point
toPoint info =
    { month = info.month
    , opened = toFloat info.openedPrs
    , merged = toFloat info.mergedPrs
    }


{-| Extracts every row's `MonthlyTrendInfo` (present only on
`RowType.MonthlyTrend` rows -- every other row's `monthlyTrend` field is
`Nothing`), excluding the trailing `"TOTAL"` row: mirrors
`src/emit/shared.rs`'s `monthly_trend_rows` output being filtered to
`m != "TOTAL"` before either renderer charts it (see
`render_delivered_charts_html`'s `month_rows`).
-}
points : List Row -> List Point
points rows =
    rows
        |> List.filterMap .monthlyTrend
        |> List.filter (\info -> info.month /= "TOTAL")
        |> List.map toPoint


{-| Which bar(s) the cursor is nearest to right now, or none -- drives the
hover tooltip (`Chart.Events`/`Chart.Item`); empty renders no tooltip at all.
-}
type alias State =
    { hovering : List (CI.One Point CI.Bar) }


init : State
init =
    { hovering = [] }


type Msg
    = OnHover (List (CI.One Point CI.Bar))


update : Msg -> State -> State
update msg state =
    case msg of
        OnHover hovering ->
            { state | hovering = hovering }


{-| Renders nothing when there's no monthly trend data at all, matching the
Rust renderer's own `month_rows.is_empty()` gate (`render_delivered_charts_html`
folds this chart in only when it has something to draw).
-}
view : State -> List Row -> Html Msg
view state rows =
    viewPoints state (points rows)


{-| `view`'s own chart, minus the CLI-report-specific `List Row -> List
Point` extraction step -- `DashboardMain.elm`'s `/trends` page (Phase 6
Slice 6c) calls this directly with `Point`s built straight from
`GT.MonthlyTrendInfo`/`GET /api/trends/monthly`, since it has no `Model.Row`
of its own to filter (that type is the CLI-report program's, a separate
compiled Elm app -- see `DashboardMain.elm`'s own module doc comment on why
the two share no `Model`/`Msg`).
-}
viewPoints : State -> List Point -> Html Msg
viewPoints state data =
    if List.isEmpty data then
        Html.text ""

    else
        -- `.elm-chart-card` (see the HTML head's CSS) gives the chart's own
        -- percentage-sized SVG (`terezka/elm-charts` renders
        -- `width="100%"; height="100%"`) a real, non-percentage height to
        -- resolve against, and doubles as the flex item `#monthly-trends-
        -- chart-root` (see `render_elm_monthly_trends_mount`) needs to pack
        -- evenly alongside this gallery's other, plain-SVG tiles -- without
        -- it, the chart collapses to whatever the browser's SVG fallback
        -- size is instead of the real 640x300 `CA.width`/`CA.height` below.
        Html.div [ HA.class "elm-chart-card" ]
            [ C.chart
                [ CA.height 300
                , CA.width 640
                , CE.onMouseMove OnHover (CE.getNearest CI.bars)
                , CE.onMouseLeave (OnHover [])

                -- `bottom` reserves real room for `C.binLabels` below,
                -- same rationale as `DeliveredCharts.elm`/`LocVelocity.elm`'s
                -- own chart margins -- a bare `moveDown` with the default
                -- `bottom = 0` was pushing the label past this chart's own
                -- box.
                , CA.margin { top = 0, bottom = 58, left = 0, right = 0 }
                ]
                [ C.yLabels []
                , C.bars []
                    [ C.bar .opened [ CA.color "#4472C4" ] |> C.named "Opened PRs"
                    , C.bar .merged [ CA.color "#ED7D31" ] |> C.named "Merged PRs"
                    ]
                    data

                -- `C.xLabels []` (a numeric axis, meant for a continuous
                -- x-axis) used to sit here too, rendering its own
                -- index-based tick numbers on top of this categorical
                -- `C.binLabels` text -- see `DeliveredCharts.elm`'s own
                -- comment on its identical `viewBarChart`. Rotated +
                -- right-anchored so multiple month labels don't crowd into
                -- each other horizontally.
                , C.binLabels .month [ CA.moveDown 34, CA.rotate -35, CA.alignRight ]
                , C.legendsAt .max
                    .max
                    [ CA.column, CA.alignRight, CA.moveRight 20 ]
                    [ CA.width 20 ]
                , C.each state.hovering <|
                    \_ item ->
                        -- elm-charts' own tooltip defaults to a hardcoded
                        -- `background = "white"` with no color of its own
                        -- (see `WeightedBreakdown.elm`'s `viewChart`, same
                        -- fix) -- nearly unreadable once dark mode's light
                        -- body text color lands on that same hardcoded
                        -- white. Point it at this report's own theme-aware
                        -- chart variables instead.
                        [ C.tooltip item
                            [ CA.background "var(--chart-bg)", CA.border "var(--border)" ]
                            [ HA.style "color" "var(--chart-text)" ]
                            []
                        ]
                ]
            ]
