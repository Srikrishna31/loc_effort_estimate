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

import Dict exposing (Dict)
import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as HA
import Legend
import Model exposing (Row)
import Notices
import ReportRow exposing (Entry)
import Table
import WeightedBreakdown


{-| `expandedCharts` is `PR_FILE_LEVEL_CHARTS_PLAN.md` Phase C's per-file
drill-down -- one independent `WeightedBreakdown.State` per currently-
expanded `File` row, keyed by `rowKey`, same "`Dict`, not `Set`,
drop-on-collapse" shape as `WeightedBreakdownTable.State.expandedCharts`
(see that module's own doc comment for the full rationale). `Pr` rows in
this table never get a chart toggle of their own -- that's
`WeightedBreakdownTable.elm`'s job for merged/closed PRs -- so this is
strictly narrower in scope than that module's `expandedCharts`.
-}
type alias State =
    { table : Table.State
    , expandedCharts : Dict String WeightedBreakdown.State
    }


type Msg
    = TableMsg Table.Msg
    | ToggleExpand String
    | ExpandedChartMsg String WeightedBreakdown.Msg


init : State
init =
    { table = Table.init, expandedCharts = Dict.empty }


update : Msg -> State -> ( State, Cmd Msg )
update msg state =
    case msg of
        TableMsg tableMsg ->
            let
                ( next, cmd ) =
                    Table.update tableMsg state.table
            in
            ( { state | table = next }, Cmd.map TableMsg cmd )

        ToggleExpand key ->
            ( { state
                | expandedCharts =
                    if Dict.member key state.expandedCharts then
                        Dict.remove key state.expandedCharts

                    else
                        Dict.insert key WeightedBreakdown.init state.expandedCharts
              }
            , Cmd.none
            )

        ExpandedChartMsg key chartMsg ->
            case Dict.get key state.expandedCharts of
                Just chartState ->
                    ( { state | expandedCharts = Dict.insert key (WeightedBreakdown.update chartMsg chartState) state.expandedCharts }
                    , Cmd.none
                    )

                Nothing ->
                    ( state, Cmd.none )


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


config : Bool -> Bool -> Bool -> Dict String WeightedBreakdown.State -> Table.Config Entry Msg
config includeFileStatus includeWeightedLoc chartsEnabled expandedCharts =
    { id = "report-table"
    , columns =
        ReportRow.columns
            { includeFileStatus = includeFileStatus
            , includeWeightedLoc = includeWeightedLoc
            , fileCharts =
                if chartsEnabled then
                    Just { expandedCharts = expandedCharts, toggle = ToggleExpand }

                else
                    Nothing
            }
    , grandTotal = Nothing
    , rowClass = ReportRow.rowClass
    }


{-| One expanded chart gallery per entry currently in `state.expandedCharts`
(Phase C) -- mirrors `WeightedBreakdownTable.viewExpandedCharts`/
`Churn.viewExpandedCharts` exactly, keyed/labeled by file path. Looks up
each key against `entries` rather than iterating `expandedCharts`
directly so a `File` row that drops out of view (e.g. a future filter)
silently drops its expanded chart too.
-}
viewExpandedCharts : Dict String WeightedBreakdown.State -> List Entry -> Html Msg
viewExpandedCharts expandedCharts entries =
    if Dict.isEmpty expandedCharts then
        Html.text ""

    else
        Html.div [ HA.class "expanded-pr-charts" ]
            (entries
                |> List.filterMap
                    (\entry ->
                        let
                            key : String
                            key =
                                ReportRow.fileRowKey entry
                        in
                        Dict.get key expandedCharts
                            |> Maybe.andThen
                                (\chartState ->
                                    ReportRow.fileBreakdownOf entry
                                        |> Maybe.map
                                            (\b ->
                                                let
                                                    label : String
                                                    label =
                                                        entry.row.file |> Maybe.map .path |> Maybe.withDefault ""
                                                in
                                                Html.div [ HA.class "expanded-pr-chart" ]
                                                    [ Html.h4 [] [ Html.text label ]
                                                    , Html.map (ExpandedChartMsg key)
                                                        (WeightedBreakdown.viewFor chartState label WeightedBreakdown.LinearScale [ b ])
                                                    ]
                                            )
                                )
                    )
            )


view : State -> List Legend.Column -> List String -> Bool -> List Row -> Html Msg
view state legendColumns weightedLocNotices chartsEnabled rows =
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
        , Table.view TableMsg (config (hasFileRows rows) includeWeightedLoc chartsEnabled state.expandedCharts) state.table entries
        , if chartsEnabled then
            viewExpandedCharts state.expandedCharts entries

          else
            Html.text ""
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
