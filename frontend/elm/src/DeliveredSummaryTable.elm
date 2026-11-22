module DeliveredSummaryTable exposing (Msg, State, init, update, view)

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

The `<details>`/heading/legend/charts wrapper around this table is
unchanged server-rendered HTML (see `render_html`'s own Delivered Summary
section) -- only the table itself moves here, same "wrapper stays, table
body goes client-side" split every other `Table.elm` caller's own module
doc describes.

-}

import Generated.Types as GT
import Html exposing (Html)
import Model exposing (Row)
import Table


type alias State =
    Table.State


type Msg
    = TableMsg Table.Msg


init : State
init =
    Table.init


{-| Same "`Table.update` itself returns a `Cmd`" plumbing as
`Churn.update`/`WeightedBreakdownTable.update` -- the filter panel's
`Browser.Dom.getElement` round-trip must flow back out through `Cmd.map`.
-}
update : Msg -> State -> ( State, Cmd Msg )
update msg state =
    case msg of
        TableMsg tableMsg ->
            let
                ( next, cmd ) =
                    Table.update tableMsg state
            in
            ( next, Cmd.map TableMsg cmd )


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


{-| Mirrors `render_html`'s implicit early return: a mount given only
other sections' rows (no `Total` rows at all) renders nothing, not an
empty table shell with headers and a blank body -- same redundant
client-side safety `Churn.elm`/`WeightedBreakdownTable.elm` already have.
-}
view : State -> List Row -> Html Msg
view state rows =
    case totalRows rows of
        [] ->
            Html.text ""

        nonEmpty ->
            Html.map TableMsg (Table.view config state nonEmpty)
