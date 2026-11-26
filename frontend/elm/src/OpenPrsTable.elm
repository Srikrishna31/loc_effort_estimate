module OpenPrsTable exposing (Msg, State, init, tocLabel, update, view)

{-| The separate "Open/WIP PRs" section -- Phase 5's fourth and final
`Table.elm` caller (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`), replacing
`render_html`'s server-rendered `table.data-table` (same
`main_table_headers`/`main_row_values` shape as `ReportTable.elm`, just
`OpenPr`/`OpenFile`/`Open*` rows and no Weighted Change Score columns)
with an empty mount point plus flat JSON flags. Column definitions/row
filtering live in `ReportRow.elm`, shared with `ReportTable.elm` -- see
that module's own doc comment, and `src/emit/html.rs`'s "One combined
legend covers both this table and the Open/WIP PRs table" comment, for
why the two tables don't each carry their own independent legend
section the way `Churn.elm`/`WeightedBreakdownTable.elm` do: `render_html`
still renders that one shared legend itself, directly after
`ReportTable.elm`'s mount, unchanged server-rendered HTML -- this
module's own job stays just the table.

Mirrors `render_html`'s former `if rows.iter().any(is_open_row)` gate,
now checked client-side too (`view` below): `render_html` no longer
emits any static `<details><summary><h2>Open/WIP PRs</h2></summary>`
markup around `#open-prs-table-root` at all -- it just drops the bare
mount `<div>` unconditionally (see `render_elm_open_prs_mount`), and
`view` renders the entire disclosure, or nothing at all when given no
open-row-typed rows (`isOpenRowType`-filtered, the same five row types
`is_open_row` checked), same "wrapper moves client-side alongside the
table it wraps" pattern `ReportTable.elm`'s own migration used.
-}

import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as HA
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


{-| Mirrors `html::is_open_row` exactly. -}
isOpenRowType : GT.RowType -> Bool
isOpenRowType rowType =
    case rowType of
        GT.OpenPr ->
            True

        GT.OpenFile ->
            True

        GT.OpenSubtotal ->
            True

        GT.OpenTotal ->
            True

        GT.OpenGrandTotal ->
            True

        _ ->
            False


hasOpenFileRows : List Row -> Bool
hasOpenFileRows rows =
    List.any (\r -> r.identity.rowType == GT.OpenFile) rows


{-| `includeWeightedLoc` is always `False` -- the Open/WIP PRs table
never scores weighted-loc at all (mirrors `main_table_headers(open_include_file_status,
false)`'s own hardcoded `false`), so these rows need no `hasWeightedLocRows`
check of their own.
-}
config : Bool -> Table.Config Entry Msg
config includeFileStatus =
    { id = "open-prs-table"
    , columns = ReportRow.columns { includeFileStatus = includeFileStatus, includeWeightedLoc = False, fileCharts = Nothing }
    , grandTotal = Nothing
    , rowClass = ReportRow.rowClass
    }


view : State -> List Row -> Html Msg
view state rows =
    case ReportRow.entriesFor isOpenRowType rows of
        [] ->
            Html.text ""

        entries ->
            Html.details []
                [ Html.summary []
                    [ Html.h2 [ HA.style "display" "inline" ]
                        [ Html.text "Open/WIP PRs" ]
                    ]
                , Html.a [ HA.id "open-prs" ] []
                , Table.view TableMsg (config (hasOpenFileRows rows)) state entries
                ]


{-| This section's own "Contents" entry -- see
`DeliveredSummaryTable.tocLabel`'s doc comment for the shared rationale.
`Nothing` when there are no open/WIP-row-typed rows at all, mirroring
`view`'s own gate exactly.
-}
tocLabel : List Row -> Maybe String
tocLabel rows =
    case ReportRow.entriesFor isOpenRowType rows of
        [] ->
            Nothing

        _ ->
            Just "Open/WIP PRs"
