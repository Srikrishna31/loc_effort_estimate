module DeliveredSummaryTable exposing (Msg, State, init, tocLabel, update, view)

{-| The "Delivered (Merged) Summary" table -- the entire-HTML-rewrite's
next post-stage-1 migration target after Phase A's `Coefficients.elm`
(`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`), replacing `render_html`'s
server-rendered `table.data-table` with an empty mount point (a tenth,
independent mount point, `#delivered-summary-table-root`) plus the one
shared `#page-data` flags every mount already reads -- same "mount + JSON
flags" pattern `Churn.elm`/`WeightedBreakdownTable.elm` use.

Column order mirrors `shared::delivered_summary_headers`/
`src/emit/html.rs`'s own `<thead>` exactly: User (sticky), Delivered PRs,
Production Lines Added, Test Lines Added, Delivered Lines Added, Delivered
Lines Removed, Delivered Lines Net, Delivered Total Change, Avg Delivered
Lines/PR, Closed PRs. Unlike `Churn.elm` (no total row) and like
`WeightedBreakdownTable.elm`, this table ends in its own reactive GRAND
TOTAL row (`Table.Config.grandTotal`) -- `shared::delivered_summary_rows`
appends a `"GRAND TOTAL"` entry summed across every `Total` row, and that
row's `Avg Delivered Lines/PR` is the *ratio of sums*
(`sum(added) / sum(prs)`), not a sum/average of each row's own
already-computed average, same convention as
`WeightedBreakdownTable.grandTotalCells`'s "% PR Moved" column.

The `<details>`/heading/legend/charts wrapper **is** this module's own
responsibility now (the `<details>`/legend/TOC phase,
`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`'s pilot section): `render_html` no
longer emits any static `<details><summary><h2>Delivered (Merged)
Summary</h2></summary>`/`html_legend_section`/charts-gallery markup
around `#delivered-summary-table-root` at all -- it just drops the bare
mount `<div>` (see `render_elm_delivered_summary_mount`), and `view`
below renders the entire disclosure, same "wrapper moves client-side
alongside the table it wraps" pattern every later section's own
migration will repeat. `flags.legends`/`flags.charts` (`Main.elm`'s own
`Flags`) carry what the server-rendered wrapper used to know statically
-- the legend's column data (`Legend.elm`) and whether `--charts` was
passed -- since this module no longer has a Rust-side caller to supply
them as literal markup.

-}

import DeliveredCharts
import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as HA
import Legend
import Model exposing (Row)
import MonthlyTrends
import Table


{-| The mount-collapsing phase (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`)
folded this gallery's two chart mounts (`MonthlyTrends.elm`/
`DeliveredCharts.elm`) into this module's own `State` as nested TEA
children, now that there is only one `Elm.Main.init()` call for the
whole document (`Main.elm`) instead of one per mount -- see `chartsSection`'s
own doc comment for why they can no longer be separate, independent
`Elm.Main.init()` instances the way `elm_mount.js`'s former second
mounting pass treated them.
-}
type alias State =
    { table : Table.State
    , trend : MonthlyTrends.State
    , deliveredCharts : DeliveredCharts.State
    }


type Msg
    = TableMsg Table.Msg
    | TrendMsg MonthlyTrends.Msg
    | DeliveredChartsMsg DeliveredCharts.Msg


init : State
init =
    { table = Table.init
    , trend = MonthlyTrends.init
    , deliveredCharts = DeliveredCharts.init
    }


{-| Same "`Table.update` itself returns a `Cmd`" plumbing as
`Churn.update`/`WeightedBreakdownTable.update` -- the filter panel's
`Browser.Dom.getElement` round-trip must flow back out through `Cmd.map`.
`MonthlyTrends.update`/`DeliveredCharts.update` are both plain (no `Cmd`
of their own, just hover-state tracking), so those two branches need no
`Cmd.map`.
-}
update : Msg -> State -> ( State, Cmd Msg )
update msg state =
    case msg of
        TableMsg tableMsg ->
            let
                ( next, cmd ) =
                    Table.update tableMsg state.table
            in
            ( { state | table = next }, Cmd.map TableMsg cmd )

        TrendMsg trendMsg ->
            ( { state | trend = MonthlyTrends.update trendMsg state.trend }, Cmd.none )

        DeliveredChartsMsg chartsMsg ->
            ( { state | deliveredCharts = DeliveredCharts.update chartsMsg state.deliveredCharts }, Cmd.none )


{-| Mirrors `delivered_summary_rows`'s own source filter
(`matches!(r.identity.row_type, RowType::Total)`) -- the synthetic
"GRAND TOTAL" entry that function appends is never a real `Row` with
`row_type: "total"` in the JSON this reads (same observation
`DeliveredCharts.userEntries`'s own doc comment makes), so no
"exclude the last entry" step is needed here either; it's instead
reconstructed reactively by `grandTotalCells` below.
-}
totalRows : List Row -> List Row
totalRows rows =
    List.filter (\r -> r.identity.rowType == GT.Total) rows


deliveredPrs : Row -> Int
deliveredPrs row =
    row.summary |> Maybe.map (.delivered >> .prs) |> Maybe.withDefault 0


deliveredAdded : Row -> Int
deliveredAdded row =
    row.summary |> Maybe.map (.delivered >> .lines >> .added) |> Maybe.withDefault 0


deliveredRemoved : Row -> Int
deliveredRemoved row =
    row.summary |> Maybe.map (.delivered >> .lines >> .removed) |> Maybe.withDefault 0


deliveredNet : Row -> Int
deliveredNet row =
    row.summary |> Maybe.map (.delivered >> .lines >> .net) |> Maybe.withDefault 0


deliveredTotalChange : Row -> Int
deliveredTotalChange row =
    row.summary |> Maybe.map (.delivered >> .lines >> .totalChange) |> Maybe.withDefault 0


closedPrs : Row -> Int
closedPrs row =
    row.summary |> Maybe.map (.closed >> .prs) |> Maybe.withDefault 0


testAdded : Row -> Int
testAdded row =
    row.counts.breakdown |> Maybe.map (.test >> .added) |> Maybe.withDefault 0


productionAdded : Row -> Int
productionAdded row =
    row.counts.breakdown |> Maybe.map (.production >> .added) |> Maybe.withDefault 0


{-| `delivered_lines_added / delivered_prs`, guarding divide-by-zero --
mirrors `delivered_summary_rows`'s own per-row `avg_per_pr` derivation
exactly.
-}
avgPerPr : Row -> Float
avgPerPr row =
    let
        prs : Int
        prs =
            deliveredPrs row
    in
    if prs > 0 then
        toFloat (deliveredAdded row) / toFloat prs

    else
        0


{-| Zero-padded fixed-point formatting assuming a non-negative input --
same duplicated-per-module convention as `Churn.formatFixed`/
`WeightedBreakdownTable.formatFixed`.
-}
formatFixed : Int -> Float -> String
formatFixed decimals v =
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


{-| The trailing GRAND TOTAL row's cell text, one per column in `config`'s
own order -- mirrors `delivered_summary_rows`'s own `grand` accumulator
field-for-field. Reactive to this table's current filters --
`visibleRows` is `Table.view`'s own post-filter row list (see
`Table.elm`'s module doc on `Config.grandTotal`), so this recomputes
whenever a filter does, same as `table_controls_script.js`'s
`recomputeGrandTotals` did for the server-rendered table this replaces.
-}
grandTotalCells : List Row -> List String
grandTotalCells visibleRows =
    let
        prsSum : Int
        prsSum =
            List.sum (List.map deliveredPrs visibleRows)

        addedSum : Int
        addedSum =
            List.sum (List.map deliveredAdded visibleRows)

        avg : Float
        avg =
            if prsSum > 0 then
                toFloat addedSum / toFloat prsSum

            else
                0
    in
    [ "GRAND TOTAL"
    , String.fromInt prsSum
    , String.fromInt (List.sum (List.map productionAdded visibleRows))
    , String.fromInt (List.sum (List.map testAdded visibleRows))
    , String.fromInt addedSum
    , String.fromInt (List.sum (List.map deliveredRemoved visibleRows))
    , String.fromInt (List.sum (List.map deliveredNet visibleRows))
    , String.fromInt (List.sum (List.map deliveredTotalChange visibleRows))
    , formatFixed 2 avg
    , String.fromInt (List.sum (List.map closedPrs visibleRows))
    ]


config : Table.Config Row
config =
    { id = "delivered-summary-table"
    , columns =
        [ Table.textColumn { label = "User", sticky = True, toText = \r -> r.identity.user }
        , Table.numericColumn { label = "Delivered PRs", sticky = False, toText = deliveredPrs >> String.fromInt }
        , Table.numericColumn { label = "Production Lines Added", sticky = False, toText = productionAdded >> String.fromInt }
        , Table.numericColumn { label = "Test Lines Added", sticky = False, toText = testAdded >> String.fromInt }
        , Table.numericColumn { label = "Delivered Lines Added", sticky = False, toText = deliveredAdded >> String.fromInt }
        , Table.numericColumn { label = "Delivered Lines Removed", sticky = False, toText = deliveredRemoved >> String.fromInt }
        , Table.numericColumn { label = "Delivered Lines Net", sticky = False, toText = deliveredNet >> String.fromInt }
        , Table.numericColumn { label = "Delivered Total Change", sticky = False, toText = deliveredTotalChange >> String.fromInt }
        , Table.numericColumn { label = "Avg Delivered Lines/PR", sticky = False, toText = \r -> formatFixed 2 (avgPerPr r) }
        , Table.numericColumn { label = "Closed PRs", sticky = False, toText = closedPrs >> String.fromInt }
        ]
    , grandTotal = Just grandTotalCells
    , rowClass = always Nothing
    }


{-| The whole "Delivered (Merged) Summary" disclosure -- `<details>`
(collapsed by default, no `open` attribute, matching every other
section's own `<details>` here), its `<summary>`/`<h2>` heading, the
table itself, its legend (`Legend.elm`, from `legendColumns`), then
-- only when `chartsEnabled` and there's something to draw -- the
"Charts" sub-heading plus this gallery's two mount `<div>`s. Unlike
`tableSection` below, this wrapper itself is unconditional: a mount given
only other sections' rows still shows the (now contentless) disclosure
and its legend, same as `render_html`'s own former static markup always
did regardless of whether the table itself had any `Total` rows to show.
-}
view : State -> List Legend.Column -> Bool -> List Row -> Html Msg
view state legendColumns chartsEnabled rows =
    Html.details []
        [ Html.summary []
            [ Html.h2 [ HA.style "display" "inline" ]
                [ Html.text "Delivered (Merged) Summary" ]
            ]
        , Html.a [ HA.id "delivered-summary" ] []
        , tableSection state rows
        , Legend.view legendColumns
        , chartsSection state chartsEnabled rows
        ]


{-| This section's own "Contents" entry -- `Toc.elm` reads this (and every
other migrated section's own `tocLabel`) to rebuild the "Contents" nav
client-side, now that every heading only exists inside a mount's own
client-rendered output (see `src/emit/html.rs`'s module doc comment for
why the old server-side `<h2>` scan can't do this anymore). Always
`Just` -- this section's own disclosure is unconditional (see `view`'s
own doc comment), so it's always worth a "Contents" entry too. The
anchor `view` places right after `<summary>` (`id="delivered-summary"`)
is this entry's jump target -- same stable id, not derived from this
label text, so a future count/wording change here never breaks the
anchor.
-}
tocLabel : List Row -> Maybe String
tocLabel =
    always (Just "Delivered (Merged) Summary")


{-| Mirrors `render_html`'s implicit early return: a mount given only
other sections' rows (no `Total` rows at all) renders nothing, not an
empty table shell with headers and a blank body -- same redundant
client-side safety `Churn.elm`/`WeightedBreakdownTable.elm` already have.
-}
tableSection : State -> List Row -> Html Msg
tableSection state rows =
    case totalRows rows of
        [] ->
            Html.text ""

        nonEmpty ->
            Html.map TableMsg (Table.view config state.table nonEmpty)


{-| Direct port of `render_delivered_charts_html`'s own gate: nothing at
all when `--charts` wasn't passed, or when neither half (per-user totals
for `DeliveredCharts.elm`, monthly trend points for `MonthlyTrends.elm`)
has anything to draw -- same "each half renders independently of the
other being present" rule that Rust function's own doc comment states,
just re-derived here from the same raw `rows` flags every mount already
reads (`totalRows`/`MonthlyTrends.points`) rather than a pre-filtered
slice shaped for a Rust-side renderer that no longer exists. Both charts
are now nested TEA children (`state.deliveredCharts`/`state.trend`,
`DeliveredChartsMsg`/`TrendMsg`) rather than separate `Elm.Main.init()`
instances -- the mount-collapsing phase's single-root rewrite retired
`elm_mount.js`'s former second mounting pass entirely, so there is no
other Elm program left to mount `#delivered-charts-chart-root`/
`#monthly-trends-chart-root` into; this module's own `view`/`update`
render and react to them directly instead, same as the table above.
-}
chartsSection : State -> Bool -> List Row -> Html Msg
chartsSection state chartsEnabled rows =
    if not chartsEnabled then
        Html.text ""

    else
        let
            hasUserCharts : Bool
            hasUserCharts =
                not (List.isEmpty (totalRows rows))

            hasMonthChart : Bool
            hasMonthChart =
                not (List.isEmpty (MonthlyTrends.points rows))
        in
        if not hasUserCharts && not hasMonthChart then
            Html.text ""

        else
            Html.div []
                [ Html.h3 [] [ Html.text "Charts" ]
                , Html.div [ HA.class "charts" ]
                    ((if hasUserCharts then
                        [ Html.map DeliveredChartsMsg (DeliveredCharts.view state.deliveredCharts rows) ]

                      else
                        []
                     )
                        ++ (if hasMonthChart then
                                [ Html.h4 [ HA.class "chart-title" ]
                                    [ Html.text "Opened vs Merged PRs by Month" ]
                                , Html.map TrendMsg (MonthlyTrends.view state.trend rows)
                                ]

                            else
                                []
                           )
                    )
                ]
