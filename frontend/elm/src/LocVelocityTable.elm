module LocVelocityTable exposing (Msg, State, init, update, view)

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
deciding whether the whole section renders at all, are unchanged
server-rendered HTML (see `render_loc_velocity_html`'s own
`if buckets.is_empty() || users.is_empty()` check) -- only the table
itself moves here, same "wrapper stays, table body goes client-side"
split every other `Table.elm` caller's own module doc describes.

-}

import Dict exposing (Dict)
import Html exposing (Html)
import LocVelocity exposing (BucketPoint)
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


{-| Mirrors `render_loc_velocity_html`'s own
`if buckets.is_empty() || users.is_empty()` gate -- note this is a lower
bar than the chart gallery's own "needs at least two buckets" gate
(`LocVelocity.view`'s own `List.length buckets < 2` check): a report with
exactly one bucket gets a one-bucket-wide table here but no chart
gallery at all, same split `render_loc_velocity_html`/
`render_velocity_charts_html`'s own two separate gates produce.
-}
view : State -> List Row -> Html Msg
view state rows =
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
        Html.map TableMsg (Table.view (buildConfig buckets) state rowsForTable)
