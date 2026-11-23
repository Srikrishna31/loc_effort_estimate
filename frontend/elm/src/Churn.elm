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
                    Table.update tableMsg state
            in
            ( next, Cmd.map TableMsg cmd )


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


config : Table.Config Row
config =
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
    , grandTotal = Nothing
    , rowClass = always Nothing
    }


{-| Mirrors `render_churn_html`'s own early return (`if churn_rows.is_empty()
{ return String::new(); }`), now guarding the whole `<details>` disclosure:
a mount given only other sections' rows (e.g. this `Elm.Main` instance
happened to receive monthly-trend data, never `ChurnFile` rows) renders
nothing at all, not an empty `<details>` shell with a heading and legend
but no table.
-}
view : State -> List Legend.Column -> List Row -> Html Msg
view state legendColumns rows =
    case churnRows rows of
        [] ->
            Html.text ""

        nonEmpty ->
            Html.details []
                [ Html.summary []
                    [ Html.h2 [ HA.style "display" "inline" ]
                        [ Html.text ("High-Churn Files (" ++ String.fromInt (List.length nonEmpty) ++ " files)") ]
                    ]
                , Html.a [ HA.id "churn" ] []
                , Html.map TableMsg (Table.view config state nonEmpty)
                , Legend.view legendColumns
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
