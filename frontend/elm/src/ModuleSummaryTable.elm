module ModuleSummaryTable exposing (Msg, State, init, tocLabel, update, view)

{-| The optional "Module Summary" table (only rendered when `modules:` was
configured, i.e. at least one `RowType.Module` row exists) -- the
entire-HTML-rewrite's next post-stage-1 migration target after
`DeliveredSummaryTable.elm`, replacing `render_html`'s server-rendered
`table.data-table` with an empty mount point (an eleventh, independent
mount point, `#module-summary-table-root`) plus the one shared
`#page-data` flags every mount already reads -- same "mount + JSON flags"
pattern `DeliveredSummaryTable.elm`/`Churn.elm` use.

Column order mirrors `shared::module_summary_headers`/`src/emit/html.rs`'s
own `<thead>` exactly: Module (sticky), Delivered PRs, Delivered Files,
Delivered Lines Added, Delivered Lines Removed, Delivered Lines Net,
Closed PRs, Closed Lines Added, Closed Lines Removed, Closed Lines Net --
deliberately no "Worked On" group, same rationale `module_summary_headers`'
own doc comment gives.

Two things make this table's shape different from `DeliveredSummaryTable.elm`:

  - A pre-seeded "no activity" module (`ModuleInfo.noActivity`, a
    configured module that matched zero files) renders every numeric cell
    as the literal text "N/A" rather than "0" (mirrors
    `module_cell_i64`/`module_cell_u64`'s "N/A" convention, distinct from
    `opt_i64`/`opt_u64`'s blank-for-`None` used elsewhere), styled with
    the `module-no-activity` row class (`head.html`'s
    `tr.module-no-activity` CSS rule, unchanged/still server-side static)
    -- mirrors `module_row_style_class`'s own red-highlighting rule via
    `Table.Config.rowClass`.
  - Like `DeliveredSummaryTable.elm`, this table ends in its own reactive
    GRAND TOTAL row (`Table.Config.grandTotal`) summed across every
    *real* module row -- a no-activity row contributes 0 to every sum
    (not its own, always-zero `ModuleInfo` fields, which this module
    never reads for such a row), same "no-activity rows contribute
    nothing" rule `module_summary_rows`'s own doc comment describes.

The `<details>`/heading/legend wrapper around this table, and the
presence gate deciding whether the whole section renders at all, are
now this module's own responsibility too (the `<details>`/legend/TOC
phase's second migration target after `DeliveredSummaryTable.elm`):
`render_html` no longer emits any static `<details><summary><h2>Module
Summary</h2></summary>`/`html_legend_section` markup around
`#module-summary-table-root` at all -- it just drops the bare mount
`<div>` unconditionally (see `render_elm_module_summary_mount`), and
`view` below renders the entire disclosure (or nothing at all, when
there are no `Module` rows -- same "mount given only other sections'
rows" early return every `Table.elm` caller already has, just now
gating the wrapper too instead of only the table). `flags.legends`
(`Main.elm`'s own `Flags`) carries the legend's column data the same
way `DeliveredSummaryTable.elm`'s own `legendColumns` argument does.

-}

import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as HA
import Legend
import Model exposing (Row)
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


{-| Mirrors `module_summary_rows`'s own source filter
(`matches!(r.identity.row_type, RowType::Module)`) -- the synthetic
"GRAND TOTAL" entry that function appends is never a real `Row` with
`row_type: "module"` in the JSON this reads, same observation
`DeliveredSummaryTable.totalRows`'s own doc comment makes about its own
synthetic GRAND TOTAL; it's instead reconstructed reactively by
`grandTotalCells` below.
-}
moduleRows : List Row -> List Row
moduleRows rows =
    List.filter (\r -> r.identity.rowType == GT.Module) rows


isNoActivity : Row -> Bool
isNoActivity row =
    row.moduleInfo |> Maybe.map .noActivity |> Maybe.withDefault False


moduleName : Row -> String
moduleName row =
    row.moduleInfo |> Maybe.map .moduleInfo |> Maybe.withDefault ""


{-| One numeric field off `row.moduleInfo`, or `Nothing` on a no-activity
row (regardless of what that row's own, always-zero `ModuleInfo` fields
happen to hold) -- mirrors `module_summary_rows`'s own "no-activity ->
`None`, real module -> `Some(value)`" branch, so `cellText`'s "N/A"
fallback and `grandTotalCells`' "contributes 0" fallback both see the same
`Nothing` a no-activity row produces anywhere else in this module.
-}
statValue : (GT.ModuleInfo -> Int) -> Row -> Maybe Int
statValue getter row =
    if isNoActivity row then
        Nothing

    else
        row.moduleInfo |> Maybe.map getter


deliveredPrs : Row -> Maybe Int
deliveredPrs row =
    statValue (.delivered >> .prs) row


deliveredFiles : Row -> Maybe Int
deliveredFiles row =
    statValue (.delivered >> .fileCount) row


deliveredAdded : Row -> Maybe Int
deliveredAdded row =
    statValue (.delivered >> .lines >> .added) row


deliveredRemoved : Row -> Maybe Int
deliveredRemoved row =
    statValue (.delivered >> .lines >> .removed) row


deliveredNet : Row -> Maybe Int
deliveredNet row =
    statValue (.delivered >> .lines >> .net) row


closedPrs : Row -> Maybe Int
closedPrs row =
    statValue (.closed >> .prs) row


closedAdded : Row -> Maybe Int
closedAdded row =
    statValue (.closed >> .lines >> .added) row


closedRemoved : Row -> Maybe Int
closedRemoved row =
    statValue (.closed >> .lines >> .removed) row


closedNet : Row -> Maybe Int
closedNet row =
    statValue (.closed >> .lines >> .net) row


{-| "N/A" for a no-activity row's cell, same literal text
`module_cell_i64`/`module_cell_u64` render -- distinct from `Table.elm`'s
own `parseNumeric`, which already treats "N/A" as "not a number" (same as
the original `table_controls_script.js`'s `parseNumeric`), so sorting this
column still puts no-activity rows last/first consistently rather than
treating "N/A" as zero.
-}
cellText : Maybe Int -> String
cellText v =
    v |> Maybe.map String.fromInt |> Maybe.withDefault "N/A"


{-| `module-no-activity` for a pre-seeded no-activity row, or no class
otherwise -- mirrors `module_row_style_class` exactly (its other branch,
`"grand-total"` for a module literally named "GRAND TOTAL", never applies
to a real `Row` here: that name only ever appears on `grandTotalCells`'
own reactive row, which `Table.view` already renders with the
`grand-total` class itself, see `Table.elm`'s `viewGrandTotalRow`).
-}
rowClass : Row -> Maybe String
rowClass row =
    if isNoActivity row then
        Just "module-no-activity"

    else
        Nothing


sumMaybe : (Row -> Maybe Int) -> List Row -> Int
sumMaybe f rows =
    List.sum (List.map (f >> Maybe.withDefault 0) rows)


{-| The trailing GRAND TOTAL row's cell text, one per column in `config`'s
own order -- mirrors `module_summary_rows`'s own `grand` accumulator
field-for-field. Reactive to this table's current filters, same
`Table.Config.grandTotal` convention `DeliveredSummaryTable.grandTotalCells`
uses. A no-activity row's `Maybe.withDefault 0` fallback here reproduces
`module_summary_rows`'s own "no-activity rows contribute nothing" rule
without needing a separate exclusion step.
-}
grandTotalCells : List Row -> List String
grandTotalCells visibleRows =
    [ "GRAND TOTAL"
    , String.fromInt (sumMaybe deliveredPrs visibleRows)
    , String.fromInt (sumMaybe deliveredFiles visibleRows)
    , String.fromInt (sumMaybe deliveredAdded visibleRows)
    , String.fromInt (sumMaybe deliveredRemoved visibleRows)
    , String.fromInt (sumMaybe deliveredNet visibleRows)
    , String.fromInt (sumMaybe closedPrs visibleRows)
    , String.fromInt (sumMaybe closedAdded visibleRows)
    , String.fromInt (sumMaybe closedRemoved visibleRows)
    , String.fromInt (sumMaybe closedNet visibleRows)
    ]


config : Table.Config Row
config =
    { id = "module-summary-table"
    , columns =
        [ Table.textColumn { label = "Module", sticky = True, toText = moduleName }
        , Table.numericColumn { label = "Delivered PRs", sticky = False, toText = deliveredPrs >> cellText }
        , Table.numericColumn { label = "Delivered Files", sticky = False, toText = deliveredFiles >> cellText }
        , Table.numericColumn { label = "Delivered Lines Added", sticky = False, toText = deliveredAdded >> cellText }
        , Table.numericColumn { label = "Delivered Lines Removed", sticky = False, toText = deliveredRemoved >> cellText }
        , Table.numericColumn { label = "Delivered Lines Net", sticky = False, toText = deliveredNet >> cellText }
        , Table.numericColumn { label = "Closed PRs", sticky = False, toText = closedPrs >> cellText }
        , Table.numericColumn { label = "Closed Lines Added", sticky = False, toText = closedAdded >> cellText }
        , Table.numericColumn { label = "Closed Lines Removed", sticky = False, toText = closedRemoved >> cellText }
        , Table.numericColumn { label = "Closed Lines Net", sticky = False, toText = closedNet >> cellText }
        ]
    , grandTotal = Just grandTotalCells
    , rowClass = rowClass
    }


{-| Mirrors `render_html`'s former `if !module_rows.is_empty()` gate, now
guarding the whole `<details>` disclosure (not just the table): a mount
given no `Module` rows at all renders nothing at all, not an empty
`<details>` shell with a heading and legend but no table.
-}
view : State -> List Legend.Column -> List Row -> Html Msg
view state legendColumns rows =
    case moduleRows rows of
        [] ->
            Html.text ""

        nonEmpty ->
            Html.details []
                [ Html.summary []
                    [ Html.h2 [ HA.style "display" "inline" ]
                        [ Html.text "Module Summary" ]
                    ]
                , Html.a [ HA.id "module-summary" ] []
                , Html.map TableMsg (Table.view config state nonEmpty)
                , Legend.view legendColumns
                ]


{-| This section's own "Contents" entry -- see
`DeliveredSummaryTable.tocLabel`'s doc comment for the shared rationale.
`Nothing` when there are no `Module` rows at all, mirroring `view`'s own
gate exactly, so a report with no `modules:` configured gets no
"Contents" entry for this section either.
-}
tocLabel : List Row -> Maybe String
tocLabel rows =
    case moduleRows rows of
        [] ->
            Nothing

        _ ->
            Just "Module Summary"
