module Churn exposing (Msg, State, init, tocLabel, update, view)

{-| The "High-Churn Files" section (`--file-churn`) -- Phase 5's first
`Table.elm` caller (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): replaces
`render_churn_html`'s server-rendered `table.data-table` with an empty
mount point plus flat JSON flags, same "mount + JSON flags" pattern every
Phase 4 chart gallery already uses. `State`/`Msg` are a thin wrapper over
`Table.elm`'s own (that module owns every bit of sort/filter/sticky-col
behavior) -- this module's real job is picking `ChurnFile` rows back out
of the shared `Row` payload and describing their ten columns, column-for-
column matching `render_churn_html`'s own `<thead>` order: File, Churn %,
Pre-PR Lines, Lines Added, Lines Removed, Total Change, PR #, PR State,
User, Repo.

The `<details>`/heading/legend wrapper around this table is now this
module's own responsibility too (the `<details>`/legend/TOC phase):
`render_html` no longer emits any static `<details><summary><h2>
High-Churn Files (N files)</h2></summary>`/`html_legend_section` markup
around `#churn-table-root` at all -- it just drops the bare mount `<div>`
unconditionally (see `render_elm_churn_mount`), and `view` below renders
the entire disclosure, same "wrapper moves client-side alongside the
table it wraps" pattern `DeliveredSummaryTable.elm`'s own pilot
established.
-}

import Dict exposing (Dict)
import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as HA
import Html.Events as HE
import Legend
import Model exposing (Row, WeightedLocBreakdown)
import Notices
import Table
import WeightedBreakdown


{-| `expandedCharts` is `PR_FILE_LEVEL_CHARTS_PLAN.md` Phase C's per-file
drill-down (confirmed in scope for `ChurnFile` rows alongside
`ReportTable.elm`'s `File` rows) -- one independent `WeightedBreakdown.State`
per currently-expanded file, keyed by `rowKey`, same "`Dict`, not `Set`,
drop-on-collapse" shape as `WeightedBreakdownTable.State.expandedCharts`
(see that module's own doc comment for the full rationale).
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


{-| `Table.update` itself returns a `Cmd` (the filter panel's
`Browser.Dom.getElement` round-trip, see `Table.elm`'s own doc comment)
-- unlike every Phase 4 chart gallery's plain `State -> State` update,
this is `Churn.elm`'s first real `Cmd`, so it must flow back out through
`Cmd.map` rather than being discarded as `Cmd.none` the way `Main.update`'s
other section branches currently are.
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


churnRows : List Row -> List Row
churnRows rows =
    List.filter (\r -> r.identity.rowType == GT.ChurnFile) rows


{-| `,`/`%`-free fixed-point percentage, matching `render_churn_html`'s own
`format!("{p:.2}%")` -- `Nothing` (no churn info at all, or a present
`ChurnInfo` with no `churnPct`) renders "N/A" exactly as the Rust original
does for a missing value, never for the legitimate `0.0` a binary/
untrackable file carries (that still prints as "0.00%").
-}
churnPctText : Row -> String
churnPctText row =
    case row.churn |> Maybe.andThen .churnPct of
        Just pct ->
            formatFixed 2 pct ++ "%"

        Nothing ->
            "N/A"


prePrLinesText : Row -> String
prePrLinesText row =
    case row.churn |> Maybe.andThen .prePrLines of
        Just lines ->
            String.fromInt lines

        Nothing ->
            "N/A"


filePathText : Row -> String
filePathText row =
    row.file |> Maybe.map .path |> Maybe.withDefault ""


{-| Mirrors `ReportRow.weightedScoreText`/`shared::weighted_score_cell`:
`{:.2}`-formatted when present, literal "N/A" for `None` (a scored PR
whose `per_file` has no entry for this exact path, e.g. a pure binary
diff, still renders "N/A" here rather than 0 -- same "never fabricate a
zero" rule the Rust original enforces).
-}
weightedScoreText : (GT.WeightedLocInfo -> Maybe Float) -> Row -> String
weightedScoreText accessor row =
    case row.weightedLoc |> Maybe.andThen accessor of
        Just v ->
            formatFixed 2 v

        Nothing ->
            "N/A"


weightedStatusText : Row -> String
weightedStatusText row =
    row.weightedLoc |> Maybe.map .status |> Maybe.withDefault ""


breakdownOf : Row -> Maybe WeightedLocBreakdown
breakdownOf row =
    row.weightedLoc |> Maybe.andThen .breakdown


{-| A `ChurnFile` row's unique key within this table -- repo, parent PR
number, and file path together (two different PRs can easily touch the
same path) -- used to key `State.expandedCharts`, mirroring
`WeightedBreakdownTable.rowKey`'s own rationale.
-}
rowKey : Row -> String
rowKey row =
    row.identity.repo
        ++ "#"
        ++ (row.identity.prId |> Maybe.map String.fromInt |> Maybe.withDefault "?")
        ++ ":"
        ++ filePathText row


{-| Mirrors `push_weighted_loc`'s own gate in `emit/table.rs`: at least
one `ChurnFile` row must carry a computed `points_added` before the
Weighted Change Score columns (and the legend/notice that explain them)
are worth showing at all -- a row whose parent PR was never scored still
carries a `weighted_loc` of `status: "unavailable"`, `points_added:
Nothing`, which must not trigger this.
-}
hasWeightedLocRows : List Row -> Bool
hasWeightedLocRows rows =
    List.any (\r -> (r.weightedLoc |> Maybe.andThen .pointsAdded) /= Nothing) rows


{-| Zero-padded fixed-point formatting assuming a non-negative input --
churn % is always in `[0, 100]` -- same duplicated-per-module convention
as `WeightedBreakdown.formatValue`/`LocVelocity.formatValue`/
`DeliveredCharts.formatValue`, just without their thousands-grouping
branch (never needed for a percentage).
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


{-| The per-row "Show chart"/"Hide chart" button
(`PR_FILE_LEVEL_CHARTS_PLAN.md` Phase C's `ChurnFile` extension) -- mirrors
`WeightedBreakdownTable.chartToggleColumn` exactly, except a row with no
scored breakdown (parent PR never weighted-loc scored, or this exact path
has no `per_file` entry) shows plain "N/A" text instead of a button, same
"never offer an action a row can't back up" convention
`weightedScoreText` already uses for this same row set.
-}
chartToggleColumn : Dict String WeightedBreakdown.State -> Table.Column Row Msg
chartToggleColumn expandedCharts =
    Table.editableColumn
        { label = "Chart"
        , sticky = False
        , toText =
            \row ->
                case breakdownOf row of
                    Nothing ->
                        "N/A"

                    Just _ ->
                        if Dict.member (rowKey row) expandedCharts then
                            "Expanded"

                        else
                            "Collapsed"
        , render =
            \row ->
                case breakdownOf row of
                    Nothing ->
                        Html.text "N/A"

                    Just _ ->
                        let
                            key : String
                            key =
                                rowKey row
                        in
                        Html.button
                            [ HA.type_ "button", HE.onClick (ToggleExpand key) ]
                            [ Html.text
                                (if Dict.member key expandedCharts then
                                    "Hide chart"

                                 else
                                    "Show chart"
                                )
                            ]
        }


{-| `includeWeightedLoc` appends the Weighted Change Score Added/Removed/
Status columns, mirroring `ReportRow.columns`'s own
`opts.includeWeightedLoc` branch -- `view` only ever passes `True` when
`hasWeightedLocRows` says at least one `ChurnFile` row actually carries a
computed score (see that function's own doc comment). `chartsEnabled`
appends the trailing Chart toggle column (Phase C), same `--charts`-less
report has no chart to expand into" gate `WeightedBreakdownTable.configFor`
already applies.
-}
config : Bool -> Bool -> Dict String WeightedBreakdown.State -> Table.Config Row Msg
config includeWeightedLoc chartsEnabled expandedCharts =
    { id = "churn-table"
    , columns =
        [ Table.linkColumn
            { label = "File"
            , sticky = True
            , toText = filePathText
            , href = \row -> row.identity.prUrl
            }
        , Table.numericColumn { label = "Churn %", sticky = False, toText = churnPctText }
        , Table.numericColumn { label = "Pre-PR Lines", sticky = False, toText = prePrLinesText }
        , Table.numericColumn { label = "Lines Added", sticky = False, toText = \r -> String.fromInt r.counts.total.added }
        , Table.numericColumn { label = "Lines Removed", sticky = False, toText = \r -> String.fromInt r.counts.total.removed }
        , Table.numericColumn { label = "Total Change", sticky = False, toText = \r -> String.fromInt r.counts.total.totalChange }
        , Table.numericColumn { label = "PR #", sticky = False, toText = \r -> String.fromInt (Maybe.withDefault 0 r.identity.prId) }
        , Table.textColumn { label = "PR State", sticky = False, toText = \r -> Maybe.withDefault "" r.identity.prState }
        , Table.textColumn { label = "User", sticky = False, toText = \r -> r.identity.user }
        , Table.textColumn { label = "Repo", sticky = False, toText = \r -> r.identity.repo }
        ]
            ++ (if includeWeightedLoc then
                    [ Table.numericColumn { label = "Weighted Change Score Added", sticky = False, toText = weightedScoreText .pointsAdded }
                    , Table.numericColumn { label = "Weighted Change Score Removed", sticky = False, toText = weightedScoreText .pointsRemoved }
                    , Table.textColumn { label = "Weighted Change Score Status", sticky = False, toText = weightedStatusText }
                    ]

                else
                    []
               )
            ++ (if chartsEnabled then
                    [ chartToggleColumn expandedCharts ]

                else
                    []
               )
    , grandTotal = Nothing
    , rowClass = always Nothing
    }


{-| Renders one expanded chart gallery per entry currently in
`expandedCharts` (Phase C's `ChurnFile` extension) -- mirrors
`WeightedBreakdownTable.viewExpandedCharts` exactly, just keyed/labeled by
file path instead of PR title; looks up each key against `rows` rather
than iterating `expandedCharts` directly so a row that drops out of view
(e.g. a future filter) silently drops its expanded chart too.
-}
viewExpandedCharts : Dict String WeightedBreakdown.State -> List Row -> Html Msg
viewExpandedCharts expandedCharts rows =
    if Dict.isEmpty expandedCharts then
        Html.text ""

    else
        Html.div [ HA.class "expanded-pr-charts" ]
            (rows
                |> List.filterMap
                    (\row ->
                        let
                            key : String
                            key =
                                rowKey row
                        in
                        Dict.get key expandedCharts
                            |> Maybe.andThen
                                (\chartState ->
                                    breakdownOf row
                                        |> Maybe.map
                                            (\b ->
                                                Html.div [ HA.class "expanded-pr-chart" ]
                                                    [ Html.h4 [] [ Html.text (filePathText row) ]
                                                    , Html.map (ExpandedChartMsg key)
                                                        (WeightedBreakdown.viewFor chartState (filePathText row) WeightedBreakdown.LinearScale [ b ])
                                                    ]
                                            )
                                )
                    )
            )


{-| Mirrors `render_churn_html`'s own early return (`if churn_rows.is_empty()
{ return String::new(); }`), now guarding the whole `<details>` disclosure:
a mount given only other sections' rows (e.g. this `Elm.Main` instance
happened to receive monthly-trend data, never `ChurnFile` rows) renders
nothing at all, not an empty `<details>` shell with a heading and legend
but no table. `weightedLocNotices` is the same `notices.weighted_loc`
free-text block `ReportTable.elm` shows under its own table -- shown here
too, under the same `hasWeightedLocRows` gate, since Phase C gave
`ChurnFile` rows a real weighted-loc score of their own (mirrors
`emit/table.rs`'s own conditional `weighted_loc_legend()` append after
`churn_legend()`).
-}
view : State -> List Legend.Column -> List String -> Bool -> List Row -> Html Msg
view state legendColumns weightedLocNotices chartsEnabled rows =
    case churnRows rows of
        [] ->
            Html.text ""

        nonEmpty ->
            let
                includeWeightedLoc : Bool
                includeWeightedLoc =
                    hasWeightedLocRows nonEmpty
            in
            Html.details []
                [ Html.summary []
                    [ Html.h2 [ HA.style "display" "inline" ]
                        [ Html.text ("High-Churn Files (" ++ String.fromInt (List.length nonEmpty) ++ " files)") ]
                    ]
                , Html.a [ HA.id "churn" ] []
                , Table.view TableMsg (config includeWeightedLoc chartsEnabled state.expandedCharts) state.table nonEmpty
                , if chartsEnabled then
                    viewExpandedCharts state.expandedCharts nonEmpty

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
`Nothing` when there are no `ChurnFile` rows at all, mirroring `view`'s
own gate exactly; the count in the label text mirrors `view`'s own
heading text exactly too, kept in sync with it rather than with a
separately stored anchor id (`"churn"`, stable regardless of count).
-}
tocLabel : List Row -> Maybe String
tocLabel rows =
    case churnRows rows of
        [] ->
            Nothing

        nonEmpty ->
            Just ("High-Churn Files (" ++ String.fromInt (List.length nonEmpty) ++ " files)")
