module WeightedBreakdownTable exposing (Msg, State, init, tocLabel, update, view)

{-| The "Weighted Change Breakdown" section's two tables ("Merged PRs"/
"Closed PRs") -- Phase 5's second `Table.elm` caller
(`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`), replacing
`render_weighted_loc_breakdown_table_html`'s pair of server-rendered
`table.data-table`s with one mount point plus flat JSON flags, same
"mount + JSON flags" pattern `Churn.elm` already uses. Unlike `Churn.elm`
(one table, no total row), this section needs **two** independently
sortable/filterable `Table.elm` instances under one `Msg` (mirrors
`weighted_loc_breakdown_rows_for_state(rows, "merged"/"closed")`'s own
split -- delivered and declined effort are never mixed in one table, same
convention as the `delivered_*`/`closed_*` split everywhere else in this
report), each ending in its own GRAND TOTAL row scoped to just that
state's rows (`Table.Config.grandTotal`, this field's first real caller).

Column order mirrors `render_weighted_loc_breakdown_table_html`'s own
`<thead>` exactly: Title (sticky, link when `pr_url` is present), User,
nine points columns (Production/Test/Formatting/Low/Medium-Low/
Medium-High/High/Move/Copy), four reuse-volume columns (Moved Lines/
% PR Moved/Cross-PR Moved Lines/Copied Lines), four more points columns
(New/Comment/Doc/Traceability), Added Points, Removed Points, then Repo
trailing (not following User, matching the original's own "Repo at the
end" convention). No "PR State" column -- the two tables' own "Merged
PRs"/"Closed PRs" headings already say each row's state.

The `<details>`/heading/"How to read this table"/sliders-panel/charts/
legend/coefficients wrapper around these two tables is now this module's
own responsibility too (the `<details>`/legend/TOC phase): `render_html` no
longer emits any static `<details><summary><h2>Weighted Change Breakdown
(N PRs)</h2></summary>`/`html_bullet_section`/`html_legend_section`/
charts-gallery markup around `#weighted-breakdown-table-root` at all --
it just drops the bare mount `<div>` unconditionally (see
`render_elm_weighted_breakdown_table_mount`), and `view` below renders
the entire disclosure (or nothing at all, when neither state has a
scored row, same gate `render_weighted_loc_breakdown_html` used to check
server-side). `flags.legends`/`flags.notices`/`flags.charts` (`Main.elm`'s
own `Flags`) carry what the server-rendered wrapper used to know
statically -- the legend's column data, the "How to read this table"
orientation bullets (already `[1..]`-sliced server-side, see
`Notices.elm`), and whether `--charts` was passed. The Coefficients
reference and the charts gallery (`WeightedBreakdown.elm`) are both now
rendered/managed directly by this module (`State.chart`, `view`'s own
`weights` param) rather than separate `Elm.Main.init()` mounts -- the
mount-collapsing phase (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`) folded
them in, same "don't boot Elm for nothing" spirit the former separate
mounts used to follow, just applied one level up: this module still
decides whether (and where) they're worth placing in the DOM, it just
does the placing itself now instead of leaving a `<div id="...-root">`
for a second Elm program to find.

-}

import Coefficients
import Dict exposing (Dict)
import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as HA
import Html.Events as HE
import Json.Decode
import Legend
import Model exposing (EffortWeights, Row, WeightedLocBreakdown)
import Notices
import Score
import Table
import WeightedBreakdown
import WeightsPanel


{-| The mount-collapsing phase (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`)
folded this section's own chart gallery (`WeightedBreakdown.elm`) into
this module's own `State` as a nested TEA child -- see `chartsMount`'s
own doc comment for why it can no longer be a separate, independent
`Elm.Main.init()` instance. `Coefficients.elm` stays stateless (no `Msg`
of its own to absorb, see `view`'s own call site) -- only its mount
`<div>` placeholder is replaced by its actual rendered output now.

`expandedCharts` is `PR_FILE_LEVEL_CHARTS_PLAN.md` Phase A's per-row
drill-down: one independent `WeightedBreakdown.State` (its own hover state
per chart) per currently-expanded PR, keyed by `rowKey` -- a `Dict` rather
than a `Set` of expanded keys because each expanded chart needs somewhere
to keep its own hover state across renders, not just an on/off flag.
Collapsing a row (`ToggleExpand`) drops its entry entirely rather than
hiding it, so re-expanding the same PR later starts from a fresh
`WeightedBreakdown.init` -- cheap, and avoids keeping stale hover state
around indefinitely for a row the user is no longer looking at.

Unlike the chart/table sub-states above, this module no longer owns a
`WeightsPanel.State` of its own (`DASHBOARD_PARITY_PLAN.md` Phase 1):
`Main.elm` originally had no other section reading live weights, so this
module keeping a private panel cost nothing; the dashboard's History
page already keeps its own top-level `WeightsPanel.State` driving its
main table's Added/Removed Pts columns (`DashboardMain.elm`'s
`scoredRowsFor`), and mounting this module with a *second*, independent
panel would desync the two -- moving one slider would rescore this
section's tables but not the row list above them, or vice versa. `view`/
`update` below take the caller's own `WeightsPanel.State` as a plain
argument instead (threaded through exactly like `Main.elm`'s `weights`
flag already was), so both the static report (which now keeps its own
top-level panel purely for this section) and the dashboard (which
reuses its pre-existing one) each have exactly one panel, never two.
-}
type alias State =
    { merged : Table.State
    , closed : Table.State
    , chart : WeightedBreakdown.State
    , expandedCharts : Dict String WeightedBreakdown.State
    }


init : State
init =
    { merged = Table.init
    , closed = Table.init
    , chart = WeightedBreakdown.init
    , expandedCharts = Dict.empty
    }


type Msg
    = MergedMsg Table.Msg
    | ClosedMsg Table.Msg
    | ChartMsg WeightedBreakdown.Msg
    | PanelMsg WeightsPanel.Msg
    | ToggleExpand String
    | ExpandedChartMsg String WeightedBreakdown.Msg


{-| Same "`Table.update` itself returns a `Cmd`" plumbing as `Churn.update`
-- each sub-table's filter-panel `Browser.Dom.getElement` round-trip must
flow back out through its own `Cmd.map`. `WeightedBreakdown.update` is
plain (no `Cmd` of its own, just hover-state tracking), so that branch
needs no `Cmd.map`.

`panel` is the caller's own externally-owned `WeightsPanel.State` (see
`State`'s own doc comment) -- every branch but `PanelMsg` passes it
through unchanged in the returned triple; `PanelMsg` is the one case
that actually advances it, via the same `WeightsPanel.update` this
module always called, just no longer writing the result back into its
own `State`.
-}
update : WeightsPanel.State -> Msg -> State -> ( State, WeightsPanel.State, Cmd Msg )
update panel msg state =
    case msg of
        MergedMsg tableMsg ->
            let
                ( next, cmd ) =
                    Table.update tableMsg state.merged
            in
            ( { state | merged = next }, panel, Cmd.map MergedMsg cmd )

        ClosedMsg tableMsg ->
            let
                ( next, cmd ) =
                    Table.update tableMsg state.closed
            in
            ( { state | closed = next }, panel, Cmd.map ClosedMsg cmd )

        ChartMsg chartMsg ->
            ( { state | chart = WeightedBreakdown.update chartMsg state.chart }, panel, Cmd.none )

        PanelMsg panelMsg ->
            ( state, WeightsPanel.update panelMsg panel, Cmd.none )

        ToggleExpand key ->
            ( { state
                | expandedCharts =
                    if Dict.member key state.expandedCharts then
                        Dict.remove key state.expandedCharts

                    else
                        Dict.insert key WeightedBreakdown.init state.expandedCharts
              }
            , panel
            , Cmd.none
            )

        ExpandedChartMsg key chartMsg ->
            case Dict.get key state.expandedCharts of
                Just chartState ->
                    ( { state | expandedCharts = Dict.insert key (WeightedBreakdown.update chartMsg chartState) state.expandedCharts }
                    , panel
                    , Cmd.none
                    )

                Nothing ->
                    ( state, panel, Cmd.none )


breakdownOf : Row -> Maybe WeightedLocBreakdown
breakdownOf row =
    row.weightedLoc |> Maybe.andThen .breakdown


{-| A merged/closed PR row's unique key within this section -- `repo` plus
`prId` (`PrIdentity`'s only other per-PR identifier, `title`, isn't
guaranteed unique) -- used to key `State.expandedCharts`, so expanding one
PR's chart never collides with another PR of the same number in a
different repo.
-}
rowKey : Row -> String
rowKey row =
    row.identity.repo ++ "#" ++ (row.identity.prId |> Maybe.map String.fromInt |> Maybe.withDefault "?")


{-| The expanded chart's own bin label (`WeightedBreakdown.viewFor`'s
`binLabel`, also reused as its title suffix) -- the PR number when present
(every real `Pr` row has one), falling back to its title so this is still a
total function for the hypothetical case it's missing.
-}
prBinLabel : Row -> String
prBinLabel row =
    case row.identity.prId of
        Just n ->
            "PR #" ++ String.fromInt n

        Nothing ->
            titleText row


{-| Rescales every row's breakdown under `liveBuckets` (`WeightsPanel`'s
effective weights), `liveComplexity`/`liveContentFactors` (`WeightsPanel`'s
raw `Maybe`, *not* resolved to report defaults -- see `Score.applyLiveWeights`'s
own doc comment for why that distinction matters), and `liveFactorProduction`/
`liveFactorTest` (unlike `liveContentFactors`, these two *are* resolved
effective values -- see `Score.applyLiveWeights`'s own doc on why that
distinction matters for exactly these two fields), before anything in
this module reads it -- both tables, their GRAND TOTAL rows, and the
chart gallery (`WeightedBreakdown.elm`) all read `.weightedLoc.breakdown`
fields directly, so transforming the `Row` list once here is the only
change any of them need. Rows without a scored breakdown pass through
unchanged.
-}
applyLiveWeightsToRows : Model.BucketWeights -> Maybe Model.ComplexityWeights -> Maybe Model.ContentFactors -> Float -> Float -> Float -> List Row -> List Row
applyLiveWeightsToRows liveBuckets liveComplexity liveContentFactors liveFactorProduction liveFactorTest liveTraceabilityWeight rows =
    List.map
        (\row ->
            case row.weightedLoc of
                Nothing ->
                    row

                Just info ->
                    case info.breakdown of
                        Nothing ->
                            row

                        Just b ->
                            { row
                                | weightedLoc =
                                    Just
                                        { info
                                            | breakdown =
                                                Just
                                                    (Score.applyLiveWeights
                                                        liveBuckets
                                                        liveComplexity
                                                        liveContentFactors
                                                        liveFactorProduction
                                                        liveFactorTest
                                                        liveTraceabilityWeight
                                                        b
                                                    )
                                        }
                            }
        )
        rows


{-| Mirrors `weighted_loc_breakdown_rows_for_state`: `Pr` rows in this
`state` ("merged"/"closed") carrying a scored `breakdown` -- a PR whose
weighted-loc score came back "unavailable" (no breakdown) never appears
in either table, only in the main Report table with "N/A" cells.
-}
rowsForState : String -> List Row -> List Row
rowsForState state rows =
    rows
        |> List.filter
            (\r ->
                r.identity.rowType
                    == GT.Pr
                    && r.identity.prState
                    == Just state
                    && breakdownOf r
                    /= Nothing
            )


titleText : Row -> String
titleText row =
    Maybe.withDefault "" row.identity.title


{-| A points field, `{:.2}`-formatted exactly like the Rust original --
"N/A" is never actually reached (`rowsForState` already filtered to rows
with a present `breakdown`), kept only so this is a total function.
-}
pointsText : (WeightedLocBreakdown -> Float) -> Row -> String
pointsText accessor row =
    case breakdownOf row of
        Just b ->
            formatFixed 2 (accessor b)

        Nothing ->
            "N/A"


intText : (WeightedLocBreakdown -> Int) -> Row -> String
intText accessor row =
    case breakdownOf row of
        Just b ->
            String.fromInt (accessor b)

        Nothing ->
            "N/A"


{-| `moved_lines / pr_touched_lines * 100`, mirroring
`WeightedLocBreakdown::move_pct` exactly (`0.0`, not NaN, when
`pr_touched_lines` is `0`).
-}
movePct : WeightedLocBreakdown -> Float
movePct b =
    if b.prTouchedLines == 0 then
        0

    else
        toFloat b.movedLines / toFloat b.prTouchedLines * 100


movePctText : Row -> String
movePctText row =
    case breakdownOf row of
        Just b ->
            formatFixed 2 (movePct b) ++ "%"

        Nothing ->
            "N/A"


{-| Zero-padded fixed-point formatting assuming a non-negative input --
every `WeightedLocBreakdown` field this module reads is an additive
points/line total, never negative -- same duplicated-per-module
convention as `Churn.formatFixed`/`WeightedBreakdown.formatValue`.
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


{-| The trailing GRAND TOTAL row's cell text, one per column in
`configFor`'s own order -- mirrors `weighted_loc_breakdown_grand_total`
field-for-field, except "% PR Moved" is the *ratio of sums*
(`sum(moved_lines) / sum(pr_touched_lines) * 100`), not a sum/average of
each row's own already-computed percentage, same as the Rust original's
`g.move_pct()` called on its own already-summed `WeightedLocBreakdown`
total. Reactive to this table's current filters -- `visibleRows` is
`Table.view`'s own post-filter row list (see `Table.elm`'s module doc on
`Config.grandTotal`), so this recomputes whenever a filter does, same as
`table_controls_script.js`'s `recomputeGrandTotals` did for the
server-rendered table this replaces.
-}
grandTotalCells : List Row -> List String
grandTotalCells visibleRows =
    let
        bs : List WeightedLocBreakdown
        bs =
            List.filterMap breakdownOf visibleRows

        sumF : (WeightedLocBreakdown -> Float) -> Float
        sumF f =
            List.sum (List.map f bs)

        sumI : (WeightedLocBreakdown -> Int) -> Int
        sumI f =
            List.sum (List.map f bs)

        movedSum : Int
        movedSum =
            sumI .movedLines

        touchedSum : Int
        touchedSum =
            sumI .prTouchedLines

        pct : Float
        pct =
            if touchedSum == 0 then
                0

            else
                toFloat movedSum / toFloat touchedSum * 100
    in
    [ "GRAND TOTAL"
    , ""
    , formatFixed 2 (sumF .productionPoints)
    , formatFixed 2 (sumF .testPoints)
    , formatFixed 2 (sumF .formattingPoints)
    , formatFixed 2 (sumF .lowPoints)
    , formatFixed 2 (sumF .mediumLowPoints)
    , formatFixed 2 (sumF .mediumHighPoints)
    , formatFixed 2 (sumF .highPoints)
    , formatFixed 2 (sumF .movePoints)
    , formatFixed 2 (sumF .copyPoints)
    , String.fromInt movedSum
    , formatFixed 2 pct ++ "%"
    , String.fromInt (sumI .movedLinesCrossPr)
    , String.fromInt (sumI .copiedLines)
    , formatFixed 2 (sumF .newPoints)
    , formatFixed 2 (sumF .commentPoints)
    , formatFixed 2 (sumF .docPoints)
    , formatFixed 2 (sumF .traceabilityPoints)
    , formatFixed 2 (sumF .addedPoints)
    , formatFixed 2 (sumF .removedPoints)
    , ""
    , "" -- the trailing Chart toggle column's own grand-total cell when
         -- `chartsEnabled`; harmless/unused otherwise (`Table.viewGrandTotalRow`'s
         -- `List.map2` with `config.columns` just ignores a longer `cells` list).
    ]


{-| One state-scoped table's column set -- identical for "Merged PRs" and
"Closed PRs", just under a different `Table.Config.id` (so the two
tables' own generated filter-button DOM ids never collide on the same
page, see `Table.elm`'s own doc on `Config.id`). The trailing Chart toggle
column (`PR_FILE_LEVEL_CHARTS_PLAN.md` Phase A) only appears when
`chartsEnabled` -- a `--charts`-less report has no per-PR chart to expand
into, same gate `chartsMount` already applies to the aggregate gallery.
-}
configFor : String -> Bool -> Dict String WeightedBreakdown.State -> Table.Config Row Msg
configFor tableId chartsEnabled expandedCharts =
    { id = tableId
    , columns =
        [ Table.linkColumn
            { label = "Title"
            , sticky = True
            , toText = titleText
            , href = \row -> row.identity.prUrl
            }
        , Table.textColumn { label = "User", sticky = False, toText = \r -> r.identity.user }
        , Table.numericColumn { label = "Production Pts", sticky = False, toText = pointsText .productionPoints }
        , Table.numericColumn { label = "Test Pts", sticky = False, toText = pointsText .testPoints }
        , Table.numericColumn { label = "Formatting Pts", sticky = False, toText = pointsText .formattingPoints }
        , Table.numericColumn { label = "Low Pts", sticky = False, toText = pointsText .lowPoints }
        , Table.numericColumn { label = "Medium-Low Pts", sticky = False, toText = pointsText .mediumLowPoints }
        , Table.numericColumn { label = "Medium-High Pts", sticky = False, toText = pointsText .mediumHighPoints }
        , Table.numericColumn { label = "High Pts", sticky = False, toText = pointsText .highPoints }
        , Table.numericColumn { label = "Move Pts", sticky = False, toText = pointsText .movePoints }
        , Table.numericColumn { label = "Copy Pts", sticky = False, toText = pointsText .copyPoints }
        , Table.numericColumn { label = "Moved Lines", sticky = False, toText = intText .movedLines }
        , Table.numericColumn { label = "% PR Moved", sticky = False, toText = movePctText }
        , Table.numericColumn { label = "Cross-PR Moved Lines", sticky = False, toText = intText .movedLinesCrossPr }
        , Table.numericColumn { label = "Copied Lines", sticky = False, toText = intText .copiedLines }
        , Table.numericColumn { label = "New Pts", sticky = False, toText = pointsText .newPoints }
        , Table.numericColumn { label = "Comment Pts", sticky = False, toText = pointsText .commentPoints }
        , Table.numericColumn { label = "Doc Pts", sticky = False, toText = pointsText .docPoints }
        , Table.numericColumn { label = "Traceability Pts", sticky = False, toText = pointsText .traceabilityPoints }
        , Table.numericColumn { label = "Added Points", sticky = False, toText = pointsText .addedPoints }
        , Table.numericColumn { label = "Removed Points", sticky = False, toText = pointsText .removedPoints }
        , Table.textColumn { label = "Repo", sticky = False, toText = \r -> r.identity.repo }
        ]
            ++ (if chartsEnabled then
                    [ chartToggleColumn expandedCharts ]

                else
                    []
               )
    , grandTotal = Just grandTotalCells
    , rowClass = always Nothing
    }


{-| The per-row "Show chart"/"Hide chart" button (`PR_FILE_LEVEL_CHARTS_PLAN.md`
Phase A) -- an `editableColumn` since it needs a real `onClick` producing
this module's own `Msg`, unlike every other column here. `toText` (used
only for this column's own sort/filter, see `Table.elm`'s doc on
`editableColumn`) reports expanded/collapsed state as plain text, not the
button's own label, so filtering this column reads naturally.
-}
chartToggleColumn : Dict String WeightedBreakdown.State -> Table.Column Row Msg
chartToggleColumn expandedCharts =
    Table.editableColumn
        { label = "Chart"
        , sticky = False
        , toText =
            \row ->
                if Dict.member (rowKey row) expandedCharts then
                    "Expanded"

                else
                    "Collapsed"
        , render =
            \row ->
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


{-| Mirrors `render_weighted_loc_breakdown_html`'s overall early return
(neither state has a scored row at all), now guarding the whole
`<details>` disclosure: renders nothing at all, not an empty `<details>`
shell with a heading/orientation/legend but no tables. `weights` is
`Main.elm`'s already-decoded `Result Json.Decode.Error EffortWeights`
(`AppModel.weights`) -- `Coefficients.view` used to be its own,
independent `Elm.Main.init()` mount (`#coefficients-root`) that decoded
these flags itself; the mount-collapsing phase folds that decode-once,
render-everywhere value straight into this call instead, same as every
other now-single-root section reads shared flags straight off `model`.

`panel` is the caller's own externally-owned `WeightsPanel.State` (see
`State`'s own doc comment) -- `Main.elm` keeps one just for this section
(nothing else there reads live weights); `DashboardMain.elm` passes its
pre-existing top-level one through instead, so the panel rendered here
and the one already driving its main table's Added/Removed Pts columns
are the same value. `canRescan` gates `WeightsPanel.view`'s Tier-2
classification sliders' `disabled` state -- `False` for the static
report (no server to rescan against); the dashboard passes `True`.
-}
view : State -> WeightsPanel.State -> List Legend.Column -> List String -> Result Json.Decode.Error EffortWeights -> Bool -> Bool -> List Row -> Html Msg
view state panel legendColumns orientationLines weights chartsEnabled canRescan rows =
    let
        scoredRows : List Row
        scoredRows =
            case weights of
                Ok w ->
                    let
                        effectiveContent : Model.ContentFactors
                        effectiveContent =
                            WeightsPanel.effectiveContentFactors w.content panel
                    in
                    applyLiveWeightsToRows
                        (WeightsPanel.effectiveBuckets w.buckets panel)
                        (WeightsPanel.liveComplexity panel)
                        (WeightsPanel.liveContentFactors panel)
                        effectiveContent.factorProduction
                        effectiveContent.factorTest
                        (WeightsPanel.effectiveTraceabilityWeight w.traceability.traceabilityWeight panel)
                        rows

                Err _ ->
                    rows

        merged : List Row
        merged =
            rowsForState "merged" scoredRows

        closed : List Row
        closed =
            rowsForState "closed" scoredRows
    in
    if List.isEmpty merged && List.isEmpty closed then
        Html.text ""

    else
        Html.details []
            [ Html.summary []
                [ Html.h2 [ HA.style "display" "inline" ]
                    [ Html.text
                        ("Weighted Change Breakdown ("
                            ++ String.fromInt (List.length merged + List.length closed)
                            ++ " PRs)"
                        )
                    ]
                ]
            , Html.a [ HA.id "weighted-breakdown" ] []
            , Notices.bulletSection "How to read this table" orientationLines
            , case weights of
                Ok w ->
                    let
                        showCopySlider : Bool
                        showCopySlider =
                            List.any (\r -> breakdownOf r |> Maybe.map (\b -> b.copiedLines > 0) |> Maybe.withDefault False) (merged ++ closed)
                    in
                    Html.map PanelMsg
                        (WeightsPanel.view
                            w.buckets
                            w.complexity
                            w.content
                            w.traceability.traceabilityWeight
                            w.moveDetect.moveMatchThreshold
                            w.copyDetect.copyDetectMatchThreshold
                            showCopySlider
                            canRescan
                            panel
                        )

                Err _ ->
                    Html.text ""
            , chartsMount state chartsEnabled merged
            , viewStateTable "Merged PRs" MergedMsg (configFor "weighted-breakdown-merged-table" chartsEnabled state.expandedCharts) state.merged merged
            , viewStateTable "Closed PRs" ClosedMsg (configFor "weighted-breakdown-closed-table" chartsEnabled state.expandedCharts) state.closed closed
            , if chartsEnabled then
                viewExpandedCharts state.expandedCharts (merged ++ closed)

              else
                Html.text ""
            , Legend.view legendColumns
            , case weights of
                Ok w ->
                    Coefficients.view
                        (WeightsPanel.effectiveBuckets w.buckets panel)
                        (WeightsPanel.effectiveComplexity w.complexity panel)
                        (WeightsPanel.effectiveContentFactors w.content panel)
                        (WeightsPanel.effectiveTraceabilityWeight w.traceability.traceabilityWeight panel)
                        w

                Err err ->
                    Html.text ("Failed to load coefficients: " ++ Json.Decode.errorToString err)
            ]


{-| Direct port of `render_weighted_loc_breakdown_html`'s own
`if charts && !merged_rows.is_empty()` gate -- merged PRs only, same
"delivered effort" convention as every other chart in this report (see
`render_weighted_loc_breakdown_charts_html`'s own doc comment). The
chart is now a nested TEA child (`state.chart`, `ChartMsg`) rather than
a separate `Elm.Main.init()` instance -- the mount-collapsing phase
retired `elm_mount.js`'s former second mounting pass entirely, so this
module's own `view`/`update` render and react to it directly instead,
same as the two tables above.
-}
chartsMount : State -> Bool -> List Row -> Html Msg
chartsMount state chartsEnabled merged =
    if not chartsEnabled || List.isEmpty merged then
        Html.text ""

    else
        Html.div []
            [ Html.h3 [] [ Html.text "Charts" ]
            , Html.div [ HA.class "charts" ]
                [ Html.map ChartMsg (WeightedBreakdown.view state.chart merged) ]
            ]


{-| Renders one expanded chart gallery per entry currently in
`expandedCharts` (`PR_FILE_LEVEL_CHARTS_PLAN.md` Phase A's per-row
drill-down) -- `rows` is `merged ++ closed` so a toggled row is found and
rendered regardless of which table it lives in. Looks up each key against
`rows` rather than iterating `expandedCharts` directly so a row that
disappears from view (e.g. a future filter) silently drops its expanded
chart too, rather than rendering a chart for a row no longer on screen.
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
                                                    [ Html.h4 [] [ Html.text (titleText row) ]
                                                    , Html.map (ExpandedChartMsg key)
                                                        (WeightedBreakdown.viewFor chartState (prBinLabel row) WeightedBreakdown.LinearScale [ b ])
                                                    ]
                                            )
                                )
                    )
            )


{-| One state's own heading + table -- mirrors
`render_weighted_loc_breakdown_table_html`'s own per-state early return:
a state with zero scored rows (e.g. only "Closed PRs" has data) renders
nothing at all for its half, not an empty table.
-}
viewStateTable : String -> (Table.Msg -> Msg) -> Table.Config Row Msg -> Table.State -> List Row -> Html Msg
viewStateTable label toMsg config tableState rows =
    case rows of
        [] ->
            Html.text ""

        nonEmpty ->
            Html.div []
                [ Html.h3 [] [ Html.text (label ++ " (" ++ String.fromInt (List.length nonEmpty) ++ ")") ]
                , Table.view toMsg config tableState nonEmpty
                ]


{-| This section's own "Contents" entry -- see
`DeliveredSummaryTable.tocLabel`'s doc comment for the shared rationale.
`Nothing` when neither state has a scored row at all, mirroring `view`'s
own gate exactly; the count in the label text mirrors `view`'s own
heading text exactly too, same "stable anchor id, dynamic label" split
`Churn.tocLabel` uses.
-}
tocLabel : List Row -> Maybe String
tocLabel rows =
    let
        merged : List Row
        merged =
            rowsForState "merged" rows

        closed : List Row
        closed =
            rowsForState "closed" rows
    in
    if List.isEmpty merged && List.isEmpty closed then
        Nothing

    else
        Just
            ("Weighted Change Breakdown ("
                ++ String.fromInt (List.length merged + List.length closed)
                ++ " PRs)"
            )
