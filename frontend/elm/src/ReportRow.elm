module ReportRow exposing (Entry, FileChartsOpts, columns, entriesFor, fileBreakdownOf, fileRowKey, rowClass)

{-| Shared column-building/row-filtering logic for the "Detailed LOC
Report" and "Open/WIP PRs" sections (`ReportTable.elm`/`OpenPrsTable.elm`,
Phase 5's third and fourth `Table.elm` callers) -- the two tables share
`shared::main_table_headers`/`main_row_values`'s entire 22-25 column
shape (see `src/emit/html.rs`'s own "One combined legend covers both this
table and the Open/WIP PRs table" comment, which is this module's Elm
mirror: one column-set description instead of two near-identical
duplicates, one per sibling module).

`Entry` pairs a `Row` with its already-computed S.No (see
`computeSerials`, mirroring `shared::compute_serial_numbers` exactly,
including its cross-row-type "same user, counter carries over" quirk) --
`entriesFor` takes the *whole*, unfiltered `rows` payload so that
quirk-for-quirk replication stays correct, then filters down to just the
calling table's own row types, same order.
-}

import Dict exposing (Dict)
import Generated.Types as GT
import Html
import Html.Attributes as HA
import Html.Events as HE
import Model exposing (Row, WeightedLocBreakdown)
import Table
import WeightedBreakdown


{-| One table row plus its pre-computed serial number (`Nothing` for
every row type but `Pr`/`OpenPr`, see `computeSerials`).
-}
type alias Entry =
    { row : Row, serial : Maybe Int }


{-| Mirrors `compute_serial_numbers` field-for-field: a per-user counter,
restarting at 0 whenever `row.identity.user` changes from the previous
row *in the full, unfiltered list*, incrementing (and recording) only on
`Pr`/`OpenPr` rows. Must run over the whole payload before any table-
specific filtering -- a `Pr` row's serial depends on every row before it
since that user's last reset, not just the ones belonging to this table.
-}
computeSerials : List Row -> List (Maybe Int)
computeSerials rows =
    let
        step : Row -> ( Maybe String, Int, List (Maybe Int) ) -> ( Maybe String, Int, List (Maybe Int) )
        step row ( currentUser, counter, acc ) =
            let
                ( user, count ) =
                    if currentUser == Just row.identity.user then
                        ( currentUser, counter )

                    else
                        ( Just row.identity.user, 0 )
            in
            if row.identity.rowType == GT.Pr || row.identity.rowType == GT.OpenPr then
                let
                    next : Int
                    next =
                        count + 1
                in
                ( user, next, Just next :: acc )

            else
                ( user, count, Nothing :: acc )

        ( _, _, serials ) =
            List.foldl step ( Nothing, 0, [] ) rows
    in
    List.reverse serials


{-| The full payload zipped with `computeSerials`, then filtered down to
rows matching `predicate` (`ReportTable.isReportRowType`/
`OpenPrsTable.isOpenRowType`) -- order-preserving, so sort/filter in
`Table.elm` itself still operates on each table's own natural row order.
-}
entriesFor : (GT.RowType -> Bool) -> List Row -> List Entry
entriesFor predicate rows =
    List.map2 (\row serial -> { row = row, serial = serial }) rows (computeSerials rows)
        |> List.filter (\e -> predicate e.row.identity.rowType)


{-| Mirrors `row_style_class`: subtotal/total/grand_total shading plus
file-row shading, same CSS classes `head.html` already styles. `Pr`/
`OpenPr` rows (and the handful of row types that never reach either
table) get no class.
-}
rowClass : Entry -> Maybe String
rowClass entry =
    case entry.row.identity.rowType of
        GT.Subtotal ->
            Just "subtotal"

        GT.OpenSubtotal ->
            Just "subtotal"

        GT.Total ->
            Just "total"

        GT.OpenTotal ->
            Just "total"

        GT.GrandTotal ->
            Just "grand-total"

        GT.OpenGrandTotal ->
            Just "grand-total"

        GT.File ->
            Just "file-row"

        GT.OpenFile ->
            Just "file-row"

        _ ->
            Nothing


titleOrFileText : Entry -> String
titleOrFileText entry =
    case entry.row.identity.rowType of
        GT.File ->
            entry.row.file |> Maybe.map .path |> Maybe.withDefault ""

        GT.OpenFile ->
            entry.row.file |> Maybe.map .path |> Maybe.withDefault ""

        _ ->
            Maybe.withDefault "" entry.row.identity.title


fileStatusText : Entry -> String
fileStatusText entry =
    entry.row.file |> Maybe.map .status |> Maybe.withDefault ""


{-| `Pr`/`OpenPr` rows only, first 10 characters (`YYYY-MM-DD`) -- mirrors
`main_row_values`'s own `&merged[..merged.len().min(10)]`, including its
"blank for a closed PR" fallback (`merged_on` is only ever `Some` on a
merged PR).
-}
mergedOnText : Entry -> String
mergedOnText entry =
    if entry.row.identity.rowType == GT.Pr || entry.row.identity.rowType == GT.OpenPr then
        entry.row.identity.mergedOn |> Maybe.withDefault "" |> String.left 10

    else
        ""


prStateText : Entry -> String
prStateText entry =
    Maybe.withDefault "" entry.row.identity.prState


serialText : Entry -> String
serialText entry =
    entry.serial |> Maybe.map String.fromInt |> Maybe.withDefault ""


{-| Blank for `Nothing`, matching `opt_i64`/`opt_u64`'s convention
(distinct from `weightedScoreText`'s "N/A", see that function's own doc
comment) -- "not computed for this row type", not "not available".
-}
breakdownCell : (GT.BreakdownCounts -> Int) -> Entry -> String
breakdownCell accessor entry =
    entry.row.counts.breakdown
        |> Maybe.map (accessor >> String.fromInt)
        |> Maybe.withDefault ""


lineStatsCell : (GT.LineCounts -> Int) -> Entry -> String
lineStatsCell accessor entry =
    entry.row.counts.lineStats
        |> Maybe.map (accessor >> String.fromInt)
        |> Maybe.withDefault ""


{-| Mirrors `weighted_score_cell` exactly: `{:.2}`-formatted when
present, literal "N/A" for `None` -- a deliberately different blank-vs-
"N/A" convention than `breakdownCell`/`lineStatsCell` (see
`shared::weighted_score_cell`'s own doc comment on why).
-}
weightedScoreText : (GT.WeightedLocInfo -> Maybe Float) -> Entry -> String
weightedScoreText accessor entry =
    case entry.row.weightedLoc |> Maybe.andThen accessor of
        Just v ->
            formatFixed 2 v

        Nothing ->
            "N/A"


weightedStatusText : Entry -> String
weightedStatusText entry =
    entry.row.weightedLoc |> Maybe.map .status |> Maybe.withDefault ""


{-| Zero-padded fixed-point formatting assuming a non-negative input --
a Weighted Change Score is always an additive points total, never
negative -- same duplicated-per-module convention as
`WeightedBreakdownTable.formatFixed`/`Churn.formatFixed`.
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


{-| `File` row only, `Nothing` for every other row type (including
`OpenFile` -- that row type never gets a weighted-loc score at all, see
`OpenPrsTable.elm`'s own doc comment on why its table never passes
`includeWeightedLoc = True`).
-}
fileBreakdownOf : Entry -> Maybe WeightedLocBreakdown
fileBreakdownOf entry =
    if entry.row.identity.rowType == GT.File then
        entry.row.weightedLoc |> Maybe.andThen .breakdown

    else
        Nothing


{-| A `File` row's unique key within `ReportTable.elm` -- repo, parent PR
number, and file path together (two different PRs can easily touch the
same path) -- used to key `ReportTable.State.expandedCharts`, mirroring
`WeightedBreakdownTable.rowKey`'s/`Churn.rowKey`'s own rationale. Only
ever called on `File` entries (`fileBreakdownOf entry /= Nothing`
already guards every call site), but total over any `Entry` since a key
function has no natural "doesn't apply" case to return instead.
-}
fileRowKey : Entry -> String
fileRowKey entry =
    entry.row.identity.repo
        ++ "#"
        ++ (entry.row.identity.prId |> Maybe.map String.fromInt |> Maybe.withDefault "?")
        ++ ":"
        ++ titleOrFileText entry


{-| `ReportTable.elm`'s per-`File`-row "Show chart"/"Hide chart" toggle
(`PR_FILE_LEVEL_CHARTS_PLAN.md` Phase C's extension of Phase A's per-PR
pattern) -- `Nothing` from `columns` entirely omits the column (the
Open/WIP PRs table, which never scores weighted-loc, passes `Nothing`);
`toggle` lets this shared, `msg`-polymorphic module raise `ReportTable`'s
own concrete `ToggleExpand` constructor without depending on it.
-}
type alias FileChartsOpts msg =
    { expandedCharts : Dict String WeightedBreakdown.State
    , toggle : String -> msg
    }


{-| Blank for any non-`File` row (mirrors `breakdownCell`/`lineStatsCell`'s
"not computed for this row type" convention), "N/A" for a `File` row
with no scored breakdown (mirrors `weightedScoreText`'s own convention
for that case), and an actual toggle button otherwise.
-}
chartToggleColumn : FileChartsOpts msg -> Table.Column Entry msg
chartToggleColumn opts =
    Table.editableColumn
        { label = "Chart"
        , sticky = False
        , toText =
            \entry ->
                if entry.row.identity.rowType /= GT.File then
                    ""

                else
                    case fileBreakdownOf entry of
                        Nothing ->
                            "N/A"

                        Just _ ->
                            if Dict.member (fileRowKey entry) opts.expandedCharts then
                                "Expanded"

                            else
                                "Collapsed"
        , render =
            \entry ->
                if entry.row.identity.rowType /= GT.File then
                    Html.text ""

                else
                    case fileBreakdownOf entry of
                        Nothing ->
                            Html.text "N/A"

                        Just _ ->
                            let
                                key : String
                                key =
                                    fileRowKey entry
                            in
                            Html.button
                                [ HA.type_ "button", HE.onClick (opts.toggle key) ]
                                [ Html.text
                                    (if Dict.member key opts.expandedCharts then
                                        "Hide chart"

                                     else
                                        "Show chart"
                                    )
                                ]
        }


{-| The full column set, in `main_table_headers`'s own order, minus the
"File Status"/"Weighted Change Score *" columns when the caller says
they don't apply (`ReportTable.elm`'s `includeWeightedLoc`; the Open/WIP
PRs table never passes `includeWeightedLoc = True`, since it never
scores weighted-loc at all, same as the Rust original). `fileCharts`
appends the trailing Chart toggle column (Phase C) when given `Just`;
the Open/WIP PRs table always passes `Nothing`, since `OpenFile` rows
never carry a weighted-loc score to chart in the first place.
-}
columns : { includeFileStatus : Bool, includeWeightedLoc : Bool, fileCharts : Maybe (FileChartsOpts msg) } -> List (Table.Column Entry msg)
columns opts =
    [ Table.numericColumn { label = "S.No", sticky = False, toText = serialText }
    , Table.textColumn { label = "User", sticky = False, toText = \e -> e.row.identity.user }
    , Table.linkColumn
        { label = "Title / File"
        , sticky = True
        , toText = titleOrFileText
        , href = \e -> e.row.identity.prUrl
        }
    ]
        ++ (if opts.includeFileStatus then
                [ Table.textColumn { label = "File Status", sticky = False, toText = fileStatusText } ]

            else
                []
           )
        ++ [ Table.textColumn { label = "Merged On", sticky = False, toText = mergedOnText }
           , Table.textColumn { label = "PR State", sticky = False, toText = prStateText }
           , Table.numericColumn { label = "Lines Added", sticky = False, toText = \e -> String.fromInt e.row.counts.total.added }
           , Table.numericColumn { label = "Lines Removed", sticky = False, toText = \e -> String.fromInt e.row.counts.total.removed }
           , Table.numericColumn { label = "Lines Net", sticky = False, toText = \e -> String.fromInt e.row.counts.total.net }
           , Table.numericColumn { label = "Total Change", sticky = False, toText = \e -> String.fromInt e.row.counts.total.totalChange }
           , Table.numericColumn { label = "Added (New Files)", sticky = False, toText = breakdownCell (.new >> .added) }
           , Table.numericColumn { label = "Removed (New Files)", sticky = False, toText = breakdownCell (.new >> .removed) }
           , Table.numericColumn { label = "Added (Modified Files)", sticky = False, toText = breakdownCell (.modified >> .added) }
           , Table.numericColumn { label = "Removed (Modified Files)", sticky = False, toText = breakdownCell (.modified >> .removed) }
           , Table.numericColumn { label = "Added (Test)", sticky = False, toText = breakdownCell (.test >> .added) }
           , Table.numericColumn { label = "Removed (Test)", sticky = False, toText = breakdownCell (.test >> .removed) }
           , Table.numericColumn { label = "Added (Production)", sticky = False, toText = breakdownCell (.production >> .added) }
           , Table.numericColumn { label = "Removed (Production)", sticky = False, toText = breakdownCell (.production >> .removed) }
           , Table.numericColumn { label = "Comment Lines Added", sticky = False, toText = lineStatsCell .commentAdded }
           , Table.numericColumn { label = "Comment Lines Removed", sticky = False, toText = lineStatsCell .commentRemoved }
           , Table.numericColumn { label = "Source Lines Added", sticky = False, toText = lineStatsCell .sourceAdded }
           , Table.numericColumn { label = "Source Lines Removed", sticky = False, toText = lineStatsCell .sourceRemoved }
           , Table.numericColumn { label = "Blank Lines Added", sticky = False, toText = lineStatsCell .blankAdded }
           , Table.numericColumn { label = "Blank Lines Removed", sticky = False, toText = lineStatsCell .blankRemoved }
           ]
        ++ (if opts.includeWeightedLoc then
                [ Table.numericColumn { label = "Weighted Change Score Added", sticky = False, toText = weightedScoreText .pointsAdded }
                , Table.numericColumn { label = "Weighted Change Score Removed", sticky = False, toText = weightedScoreText .pointsRemoved }
                , Table.textColumn { label = "Weighted Change Score Status", sticky = False, toText = weightedStatusText }
                ]

            else
                []
           )
        ++ [ Table.textColumn { label = "Repo", sticky = False, toText = \e -> e.row.identity.repo } ]
        ++ (case opts.fileCharts of
                Just fileChartsOpts ->
                    [ chartToggleColumn fileChartsOpts ]

                Nothing ->
                    []
           )
