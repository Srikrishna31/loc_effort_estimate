module LocVelocityTable exposing (Msg, State, init, tocLabel, update, view)

{-| The optional "LOC Velocity by User" table (only rendered when `--bucket`
was used, i.e. at least one `RowType.LocVelocity` row exists) -- the
entire-HTML-rewrite's next post-stage-1 migration target after
`ModuleSummaryTable.elm`, replacing `render_loc_velocity_html`'s
server-rendered `table.data-table` with an empty mount point (a twelfth,
independent mount point, `#loc-velocity-table-root`) plus the one shared
`#page-data` flags every mount already reads -- same "mount + JSON flags"
pattern `ModuleSummaryTable.elm`/`DeliveredSummaryTable.elm` use. Its own
chart gallery, right below it in the rendered page, made this migration
easier than it looks: `LocVelocity.elm` (that gallery's own module)
already ports `html.rs`'s `loc_velocity_pivot` pivot-recovery technique to
Elm (`velocityBuckets`/`velocityUsers`/`velocityCells`/`pointsForUser`),
so this module reuses those directly rather than re-deriving the same
bucket/user axes a second time.

Unlike every prior `Table.elm` caller, this table's *columns* are
data-dependent, not a fixed list known at compile time: one row per user
(mirroring `loc_velocity_pivot`'s own user-major axis), but a "PRs Opened
/ PRs Merged / Added / Removed" column *group* per bucket -- and the
bucket axis (hence the total column count) varies report to report. There
is nothing `Table.elm`'s `Config` type itself requires to be static,
though: `buildConfig` below just builds that `List (Column UserRow)`
dynamically off `velocityBuckets`'s result instead of writing it out by
hand the way `DeliveredSummaryTable.config`/`ModuleSummaryTable.config` do
for their own fixed column lists.

No GRAND TOTAL row (`render_loc_velocity_html`'s original never had one,
unlike the Delivered/Module Summary tables) and no special row styling
(`rowClass` is always `Nothing`) -- a plain `<tr>` per user, same as the
table this replaces.

The `<details>`/heading/legend wrapper around this table, the chart
gallery that follows it when `--charts` is set, and the presence gate
deciding whether the whole section renders at all, are now this
module's own responsibility too (the `<details>`/legend/TOC phase):
`render_html` no longer emits any static `<details><summary><h2>LOC
Velocity by User</h2></summary>`/`html_legend_section`/charts-gallery
markup around `#loc-velocity-table-root` at all -- it just drops the
bare mount `<div>` unconditionally (see
`render_elm_loc_velocity_table_mount`), and `view` below renders the
entire disclosure (or nothing at all, when `buckets`/`users` are empty,
same gate `render_loc_velocity_html` used to check server-side). The
chart gallery itself (`LocVelocity.elm`, already gating on its own
"needs at least two buckets" rule) is now a nested TEA child
of this module's own `State` rather than a separate `Elm.Main.init()`
mount -- the mount-collapsing phase
(`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`) folded it in; this module still
decides whether it's worth placing in the DOM at all, same "don't boot
Elm for nothing" convention `render_velocity_charts_html` used to apply
server-side, it just does the placing (and the reacting to its `Msg`s)
itself now.

-}

import Dict exposing (Dict)
import Html exposing (Html)
import Html.Attributes as HA
import Legend
import LocVelocity exposing (BucketPoint)
import Model exposing (Row)
import Table


type alias State =
    { table : Table.State
    , chart : LocVelocity.State
    }


type Msg
    = TableMsg Table.Msg
    | ChartMsg LocVelocity.Msg


init : State
init =
    { table = Table.init
    , chart = LocVelocity.init
    }


{-| `LocVelocity.update` is plain (no `Cmd` of its own, just hover-state
tracking), so that branch needs no `Cmd.map` -- same split
`DeliveredSummaryTable.update` already has between its own `TableMsg`
and chart-`Msg` branches.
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

        ChartMsg chartMsg ->
            ( { state | chart = LocVelocity.update chartMsg state.chart }, Cmd.none )


{-| One user's pivot row: their own `BucketPoint`s in the same order as
`velocityBuckets`' own axis, one `Maybe` short-circuited to a 0-filled
point by `LocVelocity.pointsForUser` itself (mirrors `loc_velocity_pivot`'s
own `cells.get(&(*b, *user)).unwrap_or((0, 0, 0, 0))` fallback) -- so
every `UserRow` here already has exactly `List.length buckets` points,
never fewer.
-}
type alias UserRow =
    { user : String
    , points : List BucketPoint
    }


userRows : List Row -> List UserRow
userRows rows =
    let
        buckets : List String
        buckets =
            LocVelocity.velocityBuckets rows

        cells : Dict ( String, String ) Row
        cells =
            LocVelocity.velocityCells rows
    in
    LocVelocity.velocityUsers rows
        |> List.map (\user -> { user = user, points = LocVelocity.pointsForUser buckets cells user })


{-| The `i`-th bucket's point for this user, or `Nothing` if `i` is out of
range -- never happens in practice (`userRows` always builds exactly
`List.length buckets` points per user), but `bucketCellText` still needs a
total function to fall back on.
-}
pointAt : Int -> UserRow -> Maybe BucketPoint
pointAt i row =
    row.points |> List.drop i |> List.head


{-| One numeric cell's text for bucket index `i` -- rounds `BucketPoint`'s
`Float` field back to a plain integer count/line-total (every
`LocVelocityInfo` field is integer-valued; `BucketPoint` is only `Float`
because elm-charts' own accessors need it), falling back to "0" the same
way `loc_velocity_pivot`'s own `.unwrap_or(0)` does for a missing cell.
-}
bucketCellText : (BucketPoint -> Float) -> Int -> UserRow -> String
bucketCellText field i row =
    pointAt i row
        |> Maybe.map (field >> round >> String.fromInt)
        |> Maybe.withDefault "0"


{-| One bucket's four columns, in the same "Opened, Merged, Added,
Removed" order as `render_loc_velocity_html`'s own `<thead>` loop, each
labeled with that bucket's name the same way (`"{bucket} PRs Opened"`
etc.).
-}
bucketColumns : Int -> String -> List (Table.Column UserRow)
bucketColumns i bucket =
    [ Table.numericColumn { label = bucket ++ " PRs Opened", sticky = False, toText = bucketCellText .opened i }
    , Table.numericColumn { label = bucket ++ " PRs Merged", sticky = False, toText = bucketCellText .merged i }
    , Table.numericColumn { label = bucket ++ " Added", sticky = False, toText = bucketCellText .added i }
    , Table.numericColumn { label = bucket ++ " Removed", sticky = False, toText = bucketCellText .removed i }
    ]


buildConfig : List String -> Table.Config UserRow
buildConfig buckets =
    { id = "loc-velocity-table"
    , columns =
        Table.textColumn { label = "User", sticky = True, toText = .user }
            :: List.concat (List.indexedMap bucketColumns buckets)
    , grandTotal = Nothing
    , rowClass = always Nothing
    }


{-| Mirrors `render_loc_velocity_html`'s former
`if buckets.is_empty() || users.is_empty()` gate, now guarding the whole
`<details>` disclosure -- note this is a lower bar than the chart
gallery's own "needs at least two buckets" gate (`LocVelocity.view`'s
own `List.length buckets < 2` check, mirrored by `chartsMount` below): a
report with exactly one bucket gets a one-bucket-wide table here but no
chart gallery mount at all, same split `render_loc_velocity_html`/
`render_velocity_charts_html`'s own two separate gates used to produce.
-}
view : State -> List Legend.Column -> Bool -> List Row -> Html Msg
view state legendColumns chartsEnabled rows =
    let
        buckets : List String
        buckets =
            LocVelocity.velocityBuckets rows

        rowsForTable : List UserRow
        rowsForTable =
            userRows rows
    in
    if List.isEmpty buckets || List.isEmpty rowsForTable then
        Html.text ""

    else
        Html.details []
            [ Html.summary []
                [ Html.h2 [ HA.style "display" "inline" ]
                    [ Html.text "LOC Velocity by User" ]
                ]
            , Html.a [ HA.id "loc-velocity" ] []
            , Html.map TableMsg (Table.view (buildConfig buckets) state.table rowsForTable)
            , Legend.view legendColumns
            , chartsMount state chartsEnabled rows
            ]


{-| This section's own "Contents" entry -- see
`DeliveredSummaryTable.tocLabel`'s doc comment for the shared rationale.
Mirrors `view`'s own gate exactly (`buckets`/`rowsForTable` both
non-empty), so a report with no `--bucket` data gets no "Contents" entry
for this section either.
-}
tocLabel : List Row -> Maybe String
tocLabel rows =
    if List.isEmpty (LocVelocity.velocityBuckets rows) || List.isEmpty (userRows rows) then
        Nothing

    else
        Just "LOC Velocity by User"


{-| Direct port of `render_velocity_charts_html`'s own gate: nothing at
all unless `--charts` was passed and there are at least two buckets and
at least one user -- same `terezka/elm-charts`-is-worth-booting rule
that Rust function applied before dropping its own
`#loc-velocity-chart-root` mount `<div>`. The chart is now a nested TEA
child (`state.chart`, `ChartMsg`) rather than a separate
`Elm.Main.init()` instance -- the mount-collapsing phase retired
`elm_mount.js`'s former second mounting pass entirely, so this module's
own `view`/`update` render and react to it directly instead, same as
`DeliveredSummaryTable.elm`'s own `chartsSection` does for
`MonthlyTrends.elm`/`DeliveredCharts.elm`.
-}
chartsMount : State -> Bool -> List Row -> Html Msg
chartsMount state chartsEnabled rows =
    if not chartsEnabled then
        Html.text ""

    else
        let
            buckets : List String
            buckets =
                LocVelocity.velocityBuckets rows

            users : List String
            users =
                LocVelocity.velocityUsers rows
        in
        if List.length buckets < 2 || List.isEmpty users then
            Html.text ""

        else
            Html.div []
                [ Html.h3 [] [ Html.text "Charts" ]
                , Html.div [ HA.class "charts" ]
                    [ Html.map ChartMsg (LocVelocity.view state.chart rows) ]
                ]
