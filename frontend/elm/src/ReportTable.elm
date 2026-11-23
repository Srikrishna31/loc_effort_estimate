module ReportTable exposing (Msg, State, init, tocLabel, update, view)

{-| The "Detailed LOC Report" section -- Phase 5's third `Table.elm`
caller (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`), replacing `render_html`'s
server-rendered `table.data-table` (built from `main_table_headers`/
`main_row_values`) with an empty mount point plus flat JSON flags, same
"mount + JSON flags" pattern `Churn.elm`/`WeightedBreakdownTable.elm`
already use. Column definitions/row filtering live in `ReportRow.elm`,
shared with `OpenPrsTable.elm` -- see that module's own doc comment for
why.

Unlike `Churn.elm`'s "renders nothing when empty" early return, this
table always renders (even a 0-row report still shows the header row) --
mirrors `render_html`'s own unconditional Detailed LOC Report `<details>`.
The `<details>`/heading/legend/weighted-loc-notice wrapper around this
table is now this module's own responsibility too (the `<details>`/
legend/TOC phase): `render_html` no longer emits any static
`<details><summary><h2>Detailed LOC Report</h2></summary>`/
`html_legend_section`/`html_plain_lines` markup around
`#report-table-root` at all -- it just drops the bare mount `<div>`
unconditionally (see `render_elm_report_table_mount`), and `view` below
renders the entire disclosure (always -- same "never gated" rule as the
table itself). `flags.legends`'s shared `report_and_open_prs` key
(`Main.elm`'s own `Flags`) covers both this table and `OpenPrsTable.elm`'s
own (see that module's own doc comment for why there's no second,
near-identical legend there); `flags.notices`'s `weighted_loc` key is
this table's own "N/A"/assessment-caveat disclaimer, shown only when
`hasWeightedLocRows` says so (same gate `include_weighted_loc` used
server-side).

`includeFileStatus`/`includeWeightedLoc` are derived from the *whole*
`rows` payload (every row type, not just this table's own `Pr`/`File`/
subtotal/total/grand_total rows), matching `has_file_rows`/
`has_weighted_loc_rows`'s own full-payload scan.
-}

import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as HA
import Legend
import Model exposing (Row)
import Notices
import ReportRow exposing (Entry)
import Table


type alias State =
    Table.State


type Msg
    = TableMsg Table.Msg


init : State
init =
    Table.init


update : Msg -> State -> ( State, Cmd Msg )
update msg state =
    case msg of
        TableMsg tableMsg ->
            let
                ( next, cmd ) =
                    Table.update tableMsg state
            in
            ( next, Cmd.map TableMsg cmd )


{-| Every row type the Detailed LOC Report table shows -- mirrors
`html::is_report_row`'s negation exactly (everything except Module/
MonthlyTrend/LocVelocity/ChurnFile/Open*).
-}
isReportRowType : GT.RowType -> Bool
isReportRowType rowType =
    case rowType of
        GT.Module ->
            False

        GT.MonthlyTrend ->
            False

        GT.LocVelocity ->
            False

        GT.ChurnFile ->
            False

        GT.OpenPr ->
            False

        GT.OpenFile ->
            False

        GT.OpenSubtotal ->
            False

        GT.OpenTotal ->
            False

        GT.OpenGrandTotal ->
            False

        _ ->
            True


hasFileRows : List Row -> Bool
hasFileRows rows =
    List.any (\r -> r.identity.rowType == GT.File) rows


{-| Mirrors `has_weighted_loc_rows` exactly: a row whose `weighted_loc` is
present *and* has a computed `points_added` -- not merely "has a
`weighted_loc` at all", since a `status: "unavailable"` row still carries
one with `points_added: Nothing`.
-}
hasWeightedLocRows : List Row -> Bool
hasWeightedLocRows rows =
    List.any (\r -> (r.weightedLoc |> Maybe.andThen .pointsAdded) /= Nothing) rows


config : Bool -> Bool -> Table.Config Entry
config includeFileStatus includeWeightedLoc =
    { id = "report-table"
    , columns = ReportRow.columns { includeFileStatus = includeFileStatus, includeWeightedLoc = includeWeightedLoc }
    , grandTotal = Nothing
    , rowClass = ReportRow.rowClass
    }


view : State -> List Legend.Column -> List String -> List Row -> Html Msg
view state legendColumns weightedLocNotices rows =
    let
        entries : List Entry
        entries =
            ReportRow.entriesFor isReportRowType rows

        includeWeightedLoc : Bool
        includeWeightedLoc =
            hasWeightedLocRows rows
    in
    Html.details []
        [ Html.summary []
            [ Html.h2 [ HA.style "display" "inline" ]
                [ Html.text "Detailed LOC Report" ]
            ]
        , Html.a [ HA.id "report-table" ] []
        , Html.map TableMsg
            (Table.view (config (hasFileRows rows) includeWeightedLoc) state entries)
        , Legend.view legendColumns
        , if includeWeightedLoc then
            Notices.paragraphs weightedLocNotices

          else
            Html.text ""
        ]


{-| This section's own "Contents" entry -- see
`DeliveredSummaryTable.tocLabel`'s doc comment for the shared rationale.
Always `Just` -- this section's own disclosure is unconditional (see
`view`'s own doc comment), so it's always worth a "Contents" entry too.
-}
tocLabel : List Row -> Maybe String
tocLabel =
    always (Just "Detailed LOC Report")
