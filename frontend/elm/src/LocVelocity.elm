module LocVelocity exposing
    ( BucketPoint
    , Hover
    , Msg
    , State
    , init
    , pointsForUser
    , update
    , velocityBuckets
    , velocityCells
    , velocityUsers
    , view
    )

{-| The "LOC Velocity by User" section's own chart gallery -- Phase 4's
fourth and final `terezka/elm-charts` migration target
(`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): replaces
`render_velocity_charts_html`'s per-user `svg_bar_chart` pairs (see that
function's own doc comment for the "why small multiples, not one combined
chart" rationale this keeps) with a single empty mount point plus its own
JSON flags payload, same "mount + JSON flags" pattern as every other
gallery in this app (`MonthlyTrends.elm`/`WeightedBreakdown.elm`/
`DeliveredCharts.elm`), at a fourth, independent mount point
(`#loc-velocity-chart-root`/`#loc-velocity-chart-data`).

Unlike those three galleries, this one's tile *count* is dynamic (one pair
of charts per distinct user, not a fixed list of named charts) --
`velocityBuckets`/`velocityUsers`/`velocityCells` port `html.rs`'s own
`loc_velocity_pivot` technique exactly (rows are bucket-major then
user-major; a consecutive dedup recovers the chronological bucket axis,
the first bucket's own prefix recovers the user axis, and a `(bucket,
user)`-keyed lookup recovers each cell, defaulting a missing one to `0`
the same way `html.rs`'s own `cell(...).unwrap_or(0)` closure does) --
and hover state is keyed by user in a `Dict` rather than one named field
per chart, since the set of users isn't known until the data arrives.

-}

import Chart as C
import Chart.Attributes as CA
import Chart.Events as CE
import Chart.Item as CI
import Dict exposing (Dict)
import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as HA
import Model exposing (Row)
import Svg.Attributes as SA


{-| One user's figures for one bucket -- `Float`-valued (elm-charts'
accessors need `Float`, not `Int`) -- mirrors `GT.LocVelocityInfo` minus
the `bucket` field name clash (kept here since it also doubles as this
chart's own `C.binLabels` category).
-}
type alias BucketPoint =
    { bucket : String
    , opened : Float
    , merged : Float
    , added : Float
    , removed : Float
    }


{-| Consecutive-dedup of `LocVelocity` rows' own `bucket` field, in row
order -- a direct port of `loc_velocity_pivot`'s own bucket recovery
(rows are bucket-major, so a plain consecutive dedup recovers the
chronological axis without re-sorting).
-}
velocityBuckets : List Row -> List String
velocityBuckets rows =
    rows
        |> List.filterMap (\r -> r.locVelocity |> Maybe.map .bucket)
        |> dedupConsecutive


dedupConsecutive : List String -> List String
dedupConsecutive values =
    values
        |> List.foldl
            (\v acc ->
                case acc of
                    last :: _ ->
                        if last == v then
                            acc

                        else
                            v :: acc

                    [] ->
                        [ v ]
            )
            []
        |> List.reverse


{-| Recovers the user axis the same way `loc_velocity_pivot` does: the
first bucket's own prefix of `LocVelocity` rows, in order -- since rows
are bucket-major then user-major, this is exactly the chronological user
list every other bucket repeats.
-}
velocityUsers : List Row -> List String
velocityUsers rows =
    let
        velocityRows : List Row
        velocityRows =
            List.filter (\r -> r.identity.rowType == GT.LocVelocity) rows

        firstBucket : Maybe String
        firstBucket =
            velocityRows |> List.head |> Maybe.andThen (\r -> r.locVelocity |> Maybe.map .bucket)
    in
    case firstBucket of
        Nothing ->
            []

        Just bucket ->
            takeWhileSameBucket bucket velocityRows |> List.map (\r -> r.identity.user)


takeWhileSameBucket : String -> List Row -> List Row
takeWhileSameBucket bucket rows =
    case rows of
        [] ->
            []

        r :: rest ->
            if (r.locVelocity |> Maybe.map .bucket) == Just bucket then
                r :: takeWhileSameBucket bucket rest

            else
                []


{-| A `(bucket, user)`-keyed lookup of every `LocVelocity` row -- mirrors
`loc_velocity_pivot`'s own `cells` `HashMap`, consumed the same way via
`pointsForUser`'s own `Dict.get`/`unwrap_or(0)`-equivalent fallback.
-}
velocityCells : List Row -> Dict ( String, String ) Row
velocityCells rows =
    rows
        |> List.filter (\r -> r.identity.rowType == GT.LocVelocity)
        |> List.filterMap
            (\r ->
                r.locVelocity
                    |> Maybe.map (\lv -> ( ( lv.bucket, r.identity.user ), r ))
            )
        |> Dict.fromList


{-| One user's small-multiple data, one `BucketPoint` per bucket in
`buckets`' own order, defaulting a missing `(bucket, user)` cell's every
field to `0` -- mirrors `render_velocity_charts_html`'s own per-series
`.unwrap_or(0)` mapping over `velocity_buckets`.
-}
pointsForUser : List String -> Dict ( String, String ) Row -> String -> List BucketPoint
pointsForUser buckets cells user =
    buckets
        |> List.map
            (\bucket ->
                let
                    info : Maybe GT.LocVelocityInfo
                    info =
                        Dict.get ( bucket, user ) cells |> Maybe.andThen .locVelocity
                in
                { bucket = bucket
                , opened = info |> Maybe.map (.prsOpened >> toFloat) |> Maybe.withDefault 0
                , merged = info |> Maybe.map (.prsMerged >> toFloat) |> Maybe.withDefault 0
                , added = info |> Maybe.map (.linesAdded >> toFloat) |> Maybe.withDefault 0
                , removed = info |> Maybe.map (.linesRemoved >> toFloat) |> Maybe.withDefault 0
                }
            )


{-| Excel's default chart-theme accent colors, in the same order as
`charts_svg::CHART_COLORS` (now retired -- see `DeliveredCharts.elm`'s own
copy of this same list for why each chart module keeps its own rather
than sharing one).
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


{-| Zero-padded, thousands-grouped fixed-point formatting -- copied from
`DeliveredCharts.elm` (no shared formatting module exists yet, same
"each chart module owns its own copy" convention that one established).
Assumes a non-negative input (every field this module reads is a line/PR
count, never negative).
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


{-| One named, colored series of a grouped bar chart -- `accessor` reads
this series' value straight off a `BucketPoint`. Both of this module's
charts are grouped, never stacked (mirrors `svg_bar_chart`'s own
`stacked: false` argument at both call sites this replaces).
-}
type alias SeriesSpec =
    { name : String
    , color : String
    , accessor : BucketPoint -> Float
    }


{-| Which bar(s) the cursor is nearest to right now, for one chart --
independent hover state per chart so hovering one tile never affects
another's tooltip, same role as `DeliveredCharts.Hover`.
-}
type alias Hover =
    List (CI.One BucketPoint CI.Bar)


{-| Hover state for both charts in every user's small-multiple pair,
keyed by user -- a `Dict` rather than one named field per chart (unlike
`DeliveredCharts.State`/`WeightedBreakdown.State`) since the set of users
isn't known until the data arrives; a user with no entry yet (or no
longer hovered) reads back as `[]` via `hoverFor`.
-}
type alias State =
    { openedMerged : Dict String Hover
    , addedRemoved : Dict String Hover
    }


init : State
init =
    { openedMerged = Dict.empty
    , addedRemoved = Dict.empty
    }


type Msg
    = OnHoverOpenedMerged String Hover
    | OnHoverAddedRemoved String Hover


update : Msg -> State -> State
update msg state =
    case msg of
        OnHoverOpenedMerged user hover ->
            { state | openedMerged = Dict.insert user hover state.openedMerged }

        OnHoverAddedRemoved user hover ->
            { state | addedRemoved = Dict.insert user hover state.addedRemoved }


hoverFor : Dict String Hover -> String -> Hover
hoverFor dict user =
    Dict.get user dict |> Maybe.withDefault []


{-| Renders nothing when there are fewer than two buckets or no user to
chart -- same "needs at least two buckets for a meaningful trend" gate as
`render_velocity_charts_html`'s own early return.
-}
view : State -> List Row -> Html Msg
view state rows =
    let
        buckets : List String
        buckets =
            velocityBuckets rows

        users : List String
        users =
            velocityUsers rows
    in
    if List.length buckets < 2 || List.isEmpty users then
        Html.text ""

    else
        let
            cells : Dict ( String, String ) Row
            cells =
                velocityCells rows
        in
        Html.div [ HA.class "charts" ]
            (users
                |> List.concatMap
                    (\user ->
                        let
                            points : List BucketPoint
                            points =
                                pointsForUser buckets cells user
                        in
                        [ viewBarChart
                            { title = "PRs Opened & Merged by User per Bucket - " ++ user
                            , yAxisLabel = "PR Count"
                            , decimals = 0
                            , seriesList =
                                [ { name = "Opened", color = colorAt 0, accessor = .opened }
                                , { name = "Merged", color = colorAt 1, accessor = .merged }
                                ]
                            , points = points
                            , hovering = hoverFor state.openedMerged user
                            , toMsg = OnHoverOpenedMerged user
                            }
                        , viewBarChart
                            { title = "Lines Added vs Removed by User per Bucket - " ++ user
                            , yAxisLabel = "Lines of Code"
                            , decimals = 0
                            , seriesList =
                                [ { name = "Added", color = colorAt 0, accessor = .added }
                                , { name = "Removed", color = colorAt 1, accessor = .removed }
                                ]
                            , points = points
                            , hovering = hoverFor state.addedRemoved user
                            , toMsg = OnHoverAddedRemoved user
                            }
                        ]
                    )
            )


{-| `"<bucket> — <series>: <value>"` when the chart has more than one
series, or just `"<bucket>: <value>"` otherwise -- matches
`charts_svg::bar_tooltip_text`'s own two cases exactly (both of this
module's charts are always two-series, but the single-series branch is
kept for parity with every other chart module's `tooltipText`).
-}
tooltipText : List SeriesSpec -> Int -> CI.One BucketPoint CI.Bar -> String
tooltipText seriesList decimals item =
    let
        datum : BucketPoint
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
        datum.bucket ++ " \u{2014} " ++ name ++ ": " ++ formatValue decimals value

    else
        datum.bucket ++ ": " ++ formatValue decimals value


viewBarChart :
    { title : String
    , yAxisLabel : String
    , decimals : Int
    , seriesList : List SeriesSpec
    , points : List BucketPoint
    , hovering : Hover
    , toMsg : Hover -> msg
    }
    -> Html msg
viewBarChart cfg =
    let
        properties : List (C.Property BucketPoint () CI.Bar)
        properties =
            cfg.seriesList
                |> List.map (\s -> C.bar s.accessor [ CA.color s.color ] |> C.named s.name)
    in
    Html.div [ HA.class "elm-chart-card" ]
        [ Html.h4 [ HA.class "chart-title" ] [ Html.text cfg.title ]
        , Html.div [ HA.class "chart-subtitle" ] [ Html.text cfg.yAxisLabel ]
        , C.chart
            [ -- Same height/width/non-uniform-scaling/margin rationale as
              -- `DeliveredCharts.viewBarChart`'s own grouped bar chart --
              -- see its own comment for why `preserveAspectRatio "none"`
              -- and a real CSS height on `.elm-chart-card
              -- .elm-charts__container` both matter together.
              CA.height 380
            , CA.width 640
            , CE.onMouseMove cfg.toMsg (CE.getNearest CI.bars)
            , CE.onMouseLeave (cfg.toMsg [])
            , CA.attrs [ SA.style "overflow: visible;", SA.preserveAspectRatio "none" ]

            -- `bottom` reserves real room (in the same SVG-unit-per-pixel
            -- space `CA.height`/`CA.width` use, since `preserveAspectRatio
            -- "none"` maps them 1:1 onto the real 380px-tall `.elm-chart-
            -- card .elm-charts__container`) for `C.binLabels` below, so its
            -- text renders *inside* this chart's own box instead of
            -- bleeding past it (via `overflow: visible`) into
            -- `viewLegend`'s plain HTML row immediately after it in the
            -- DOM. A bare `moveDown` offset with `bottom = 0` was pushing
            -- the label past the box entirely -- this was colliding with
            -- the legend below, not a margin/rotation shortfall alone.
            , CA.margin { top = 20, bottom = 58, left = 70, right = 0 }
            ]
            ([ C.yLabels [ CA.withGrid, CA.format (\v -> formatValue cfg.decimals v) ]
             , C.bars [] properties cfg.points

             -- `C.xLabels []` (a numeric "nice number" axis, meant for a
             -- continuous x-axis) used to sit here too, rendering its own
             -- index-based tick numbers (e.g. "0.5", "1.5") directly on
             -- top of `C.binLabels`' own category text below -- this is a
             -- categorical axis, so only `binLabels` belongs here.
             -- Rotated + right-anchored so multi-word user-name-suffixed
             -- titles' bucket labels (e.g. several date buckets) don't
             -- crowd into each other horizontally either. `moveDown` has
             -- to clear more than just the tick gap: rotating a
             -- right-anchored label pivots it around its own end, so the
             -- (now upper-left) start of the text rises back up toward the
             -- axis by roughly `textWidth * sin(35deg)` -- 20 was only
             -- enough to clear the axis for short text, and bled into
             -- whichever bar's value was nonzero at that tick otherwise.
             , C.binLabels .bucket [ CA.moveDown 34, CA.rotate -35, CA.alignRight ]
             ]
                ++ List.map
                    (\item ->
                        -- Same dark-mode tooltip-theming fix as every
                        -- other chart module in this app.
                        C.tooltip item
                            [ CA.background "var(--chart-bg)", CA.border "var(--border)" ]
                            [ HA.style "color" "var(--chart-text)" ]
                            [ Html.text (tooltipText cfg.seriesList cfg.decimals item) ]
                    )
                    cfg.hovering
            )
        , viewLegend cfg.seriesList
        ]


{-| A plain HTML legend below the chart instead of `terezka/elm-charts`'
own in-plot overlay -- same "never collides with the plot" rationale as
`WeightedBreakdown.viewLegend`/`DeliveredCharts.viewLegend`.
-}
viewLegend : List SeriesSpec -> Html msg
viewLegend seriesList =
    Html.div [ HA.class "chart-legend" ] (List.map (\s -> viewLegendItem s.color s.name) seriesList)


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
