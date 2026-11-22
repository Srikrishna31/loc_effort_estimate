module ReportTable exposing (Msg, State, init, update, view)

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
mirrors `render_html`'s own unconditional Detailed LOC Report `<details>`
(the heading/legend wrapper around this table is unchanged server-
rendered HTML, same "wrapper stays, table body goes client-side" split).

`includeFileStatus`/`includeWeightedLoc` are derived from the *whole*
`rows` payload (every row type, not just this table's own `Pr`/`File`/
subtotal/total/grand_total rows), matching `has_file_rows`/
`has_weighted_loc_rows`'s own full-payload scan.
-}

import Generated.Types as GT
import Html exposing (Html)
import Model exposing (Row)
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


view : State -> List Row -> Html Msg
view state rows =
    let
        entries : List Entry
        entries =
            ReportRow.entriesFor isReportRowType rows
    in
    Html.map TableMsg
        (Table.view (config (hasFileRows rows) (hasWeightedLocRows rows)) state entries)
