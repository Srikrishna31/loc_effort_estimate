port module DashboardMain exposing
    ( Flags
    , LocTrendRow
    , LocTrendRows
    , Model
    , MonthlyTrendRows
    , Msg
    , Page
    , Rows
    , ScanState
    , Weights
    , main
    )

{-| Phase 6's Elm frontend for the dashboard's board (`GET /`, Slice 6a),
history (`GET /history`, Slice 6b), and trends (`GET /trends`, Slice 6c)
pages: all three routes now drop the same empty mount plus
`workspace`/`version`/`theme`/`page`/`stateFilter`/`bucket` flags
(`dashboard_mount.js`) instead of `dashboard::server`'s former
server-rendered `table.data-table` + `EDIT_SCRIPT`/`REFRESH_SCRIPT`
(board), `render_history_html` (history), or `render_trends_html`
(trends). `page` (`"board"`/`"history"`/`"trends"`, see `Page`),
`stateFilter` (`?state=merged`/`?state=closed` off the original request,
`/history` only), and `bucket` (`?bucket=week`/`?bucket=month`, `/trends`
only) are the flag-level differences -- board/history share everything
else (fetch-from-`/api/prs`, editable cells, `Table.elm`): their rows are
the same `GT.DashboardPrRow` shape, just scoped to a different
`pr_state`. Trends is a different shape entirely (no editable rows at
all -- a `MonthlyTrends.elm` chart over `GET /api/trends/monthly` plus a
plain LOC-velocity pivot table over `GET /api/trends/loc`), but is still
folded into this same program rather than a second compiled one, per the
same "one page-mode branch, not two Elm apps" precedent Slice 6b set for
history. This is still a **separate** compiled Elm program from the CLI
report's `Main.elm` (its own `frontend/elm/src/DashboardMain.elm` ->
`templates/shared/dashboard_app.js` bundle, `build.rs`) -- the two apps
share no `Model`/`Msg` (a dashboard row is live, editable, server-fetched;
a CLI report row is a static, already-computed `Model.Row`), but do
share `Table.elm`/`ThemeToggle.elm` (nothing report-specific in either)
and now also `MonthlyTrends.elm`'s chart-rendering half (`viewPoints`,
deliberately split from its CLI-report-specific `view`/`points`, which
stay `Model.Row`-shaped) -- see that module's own doc comment.

Unlike `Main.elm` (which gets its one `Row` array inlined into
`#page-data` since the CLI has no server to ask), this app fetches its
own rows from the JSON API that already exists (`GET /api/prs`) rather
than having the server inline them -- Phase 6's whole point is "JSON API
+ Elm frontend" rather than "server-rendered HTML", so either page's own
initial load is just its first API call, exactly like any refresh
after it. The board always asks for `?state=open`; history asks for
whatever `?state=` the page itself was loaded with (`stateFilter`), or,
unfiltered, asks for everything and filters out `open` rows client-side
(see `rowsForPage`) -- there's no single `?state=` value meaning "not
open" to ask the API for instead. `workspace` (page title), `version`
(this page's own "stale build" baseline, see `checkVersionInterval`),
`page`, and `stateFilter` are passed as flags, all static per-process
(or per-request, for the latter two) values not worth a round trip.

Editable cells (`DASHBOARD_DESIGN.md` §7 -- status text/color/remarks)
are `Table.editableColumn`s whose cell is a plain `<input>` that `PATCH`es
on the native `change` event (`onChangeString`, not `onInput`) -- same
"commit on change, not on every keystroke" semantics `EDIT_SCRIPT`'s
delegated listener always had, and (unlike `onInput`) safe against
`elm/virtual-dom` fighting whatever the user is still mid-typing in some
other row's cell when an unrelated `Msg` (e.g. `CheckVersion`'s own timer
tick) triggers a re-render -- that other input's `value` attribute string
is unchanged between the two renders, so the diff never touches its live
DOM node at all.

The Refresh button (§5/§6) replaces `REFRESH_SCRIPT`'s poll-then-
`location.reload()` with a poll-then-refetch (`fetchRows`): same
`POST /api/scan` + poll `GET /api/scan/status` driver, but landing back
in this same running Elm program's own model instead of a full page
reload. `checkVersionInterval`'s periodic `GET /api/version` poll (phase
6 task 3/4) is this app's one genuinely new piece of behavior with no
`EDIT_SCRIPT`/`REFRESH_SCRIPT` precedent: a mismatch against the
`version` flag this page loaded with means the server has restarted onto
a different build since, so the client's own bundle/expectations may be
stale -- shown as a banner rather than silently misbehaving.
-}

import Browser
import Dict exposing (Dict)
import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as HA
import Html.Events as HE
import Http
import Json.Decode as Decode
import Json.Encode as Encode
import MonthlyTrends
import Round
import Score
import Table
import ThemeToggle
import Time
import Url
import WeightsPanel


port setTheme : String -> Cmd msg


main : Program Flags Model Msg
main =
    Browser.element
        { init = init
        , update = update
        , view = view
        , subscriptions = subscriptions
        }


type alias Flags =
    { workspace : String
    , version : String
    , theme : String
    , page : String
    , stateFilter : Maybe String
    , bucket : String
    }


{-| `server.rs`'s `render_dashboard_shell` only ever passes `"board"`,
`"history"`, or `"trends"` (its own `data-page` attribute) -- anything
else falls back to `Board` rather than crashing on a flags mismatch.
-}
type Page
    = Board
    | History
    | Trends


pageFromFlag : String -> Page
pageFromFlag s =
    case s of
        "history" ->
            History

        "trends" ->
            Trends

        _ ->
            Board


{-| A page's own remote-fetched data: three states shared by `Rows`
(board/history), `MonthlyTrendRows`, and `LocTrendRows` (trends) alike --
genericized because Elm can't define three same-named `Loading`/`Loaded`/
`LoadFailed` constructor trios in one module.
-}
type Remote a
    = Loading
    | Loaded a
    | LoadFailed Http.Error


{-| Loaded rows are always exactly what this page's `fetchRowsFor`
asked for -- `Board` is always `pr_state = 'open'`; `History` is
whatever `?state=` `model.stateFilter` carries, or (unfiltered)
everything except `open` (`rowsForPage` applies that one client-side,
since `/api/prs` has no single `?state=` value meaning "not open").
-}
type alias Rows =
    Remote (List GT.DashboardPrRow)


type alias MonthlyTrendRows =
    Remote (List GT.MonthlyTrendInfo)


type alias LocTrendRows =
    Remote (List LocTrendRow)


{-| `store::LocTrendRow`'s wire shape, hand-mirrored rather than routed
through `elm_codegen.rs` (see `locTrendRowDecoder`'s own doc comment for
why) -- `GET /api/trends/loc`'s one row per `(bucket, user)` pair, the
data `viewLocTrendTable`'s pivot (buckets as columns, one row per user)
is built from.
-}
type alias LocTrendRow =
    { bucket : String
    , userName : String
    , linesAdded : Int
    , linesRemoved : Int
    }


{-| Hand-written rather than routed through `elm_codegen.rs`: unlike
`GT.DashboardPrRow` (Slice 6a's codegen mirror) or `GT.MonthlyTrendInfo`
(already wire-compatible with `store::MonthlyTrendRow`, reused as-is --
see this module's doc comment), `store::LocTrendRow` has no existing Elm
counterpart -- `GT.LocVelocityInfo` is a different, CLI-report-specific
shape (no `user_name` field; that report already splits LOC velocity into
one `Model.Row` per user instead, see `LocVelocity.elm`). A plain 4-field
flattened record is not worth a codegen round trip for, same precedent as
`scanStatusDecoder`.
-}
locTrendRowDecoder : Decode.Decoder LocTrendRow
locTrendRowDecoder =
    Decode.map4 LocTrendRow
        (Decode.field "bucket" Decode.string)
        (Decode.field "user_name" Decode.string)
        (Decode.field "lines_added" Decode.int)
        (Decode.field "lines_removed" Decode.int)


{-| Mirrors `REFRESH_SCRIPT`'s own three-way `polling`/`disabled`/
`statusEl.textContent` state machine, now a real type instead of three
DOM properties read back out of the button/span.
-}
type ScanState
    = ScanIdle
    | ScanRunning
    | ScanErrored String


{-| The report-default `EffortWeights` `GET /api/weights` serves
(`server::get_weights`, Phase 7 Tier 1) -- a `Remote` like `Rows`, since
it is its own independent fetch, not bundled into `/api/prs`'s own
response. `Board`/`History` both fetch it (see `init`); `Trends` never
does (no `WeightsPanel`/editable rows on that page), so it stays
`Loading` there forever, same as `rows`/`table` do today.
-}
type alias Weights =
    Remote GT.EffortWeights


{-| `POST /api/rescan`'s own progress, one per PR currently loaded on
this page -- `ClickedApplyWeights` fires one request per row of
`model.rows` at once (Phase 7 task 4's "allow concurrent rescans, no
single-flight queue" decision), so this tracks completions/failures
against the one `total` that batch started with rather than per-row
state. `RescanDone` is a terminal "last batch's outcome" banner, cleared
back to `RescanIdle` by the next `ClickedApplyWeights`, not auto-cleared
on a timer.
-}
type RescanState
    = RescanIdle
    | RescanRunning { total : Int, completed : Int, failed : Int }
    | RescanDone { total : Int, failed : Int }


{-| `POST /api/weights/save`'s own state -- `ClickedSaveWeights` only
opens `model.saveWeightsConfirm`'s confirmation step (Phase 7 task 5a:
"require an explicit confirmation step... not a single click");
`ConfirmSaveWeights` is the one `Msg` that actually fires the request.
-}
type SaveWeightsState
    = SaveIdle
    | SaveSaving
    | SaveSucceeded { updatedBy : String, updatedAt : String }
    | SaveFailed String


type alias Model =
    { workspace : String
    , startupVersion : String
    , page : Page
    , stateFilter : Maybe String
    , bucket : String
    , rows : Rows
    , weights : Weights
    , weightsPanel : WeightsPanel.State
    , monthlyTrend : MonthlyTrendRows
    , monthlyTrendState : MonthlyTrends.State
    , locTrend : LocTrendRows
    , table : Table.State
    , themeToggle : ThemeToggle.State
    , scan : ScanState
    , patchError : Maybe String
    , staleServer : Bool
    , rescanState : RescanState
    , saveWeightsConfirm : Bool
    , saveWeightsState : SaveWeightsState
    }


init : Flags -> ( Model, Cmd Msg )
init flags =
    let
        page : Page
        page =
            pageFromFlag flags.page

        initialCmd : Cmd Msg
        initialCmd =
            case page of
                Trends ->
                    Cmd.batch [ fetchMonthlyTrend, fetchLocTrend flags.bucket ]

                _ ->
                    Cmd.batch [ fetchRowsFor page flags.stateFilter, fetchWeights ]
    in
    ( { workspace = flags.workspace
      , startupVersion = flags.version
      , page = page
      , stateFilter = flags.stateFilter
      , bucket = flags.bucket
      , rows = Loading
      , weights = Loading
      , weightsPanel = WeightsPanel.init
      , monthlyTrend = Loading
      , monthlyTrendState = MonthlyTrends.init
      , locTrend = Loading
      , table = Table.init
      , themeToggle = ThemeToggle.init flags.theme
      , scan = ScanIdle
      , patchError = Nothing
      , staleServer = False
      , rescanState = RescanIdle
      , saveWeightsConfirm = False
      , saveWeightsState = SaveIdle
      }
    , initialCmd
    )


type Msg
    = GotRows (Result Http.Error (List GT.DashboardPrRow))
    | TableMsg Table.Msg
    | ThemeToggleMsg ThemeToggle.Msg
    | EditField String Int String String
    | GotPatchResult (Result Http.Error GT.DashboardPrRow)
    | ClickedRefresh
    | PostedScan (Result String ())
    | PollTick
    | GotScanStatus (Result Http.Error ScanStatusResponse)
    | CheckVersion
    | GotVersion (Result Http.Error String)
    | GotMonthlyTrend (Result Http.Error (List GT.MonthlyTrendInfo))
    | GotLocTrend (Result Http.Error (List LocTrendRow))
    | MonthlyTrendsMsg MonthlyTrends.Msg
    | GotWeights (Result Http.Error GT.EffortWeights)
    | WeightsPanelMsg WeightsPanel.Msg
    | ClickedApplyWeights
    | GotRescanResult (Result Http.Error GT.DashboardPrRow)
    | ClickedSaveWeights
    | ConfirmSaveWeights
    | CancelSaveWeights
    | GotSaveWeightsResult (Result Http.Error SaveWeightsResponse)


{-| `GET /api/prs`, scoped by page: the board always asks `?state=open`;
history asks whatever `stateFilter` says (`?state=merged`/`?state=closed`),
or, unfiltered, asks for every row with no `?state=` param at all --
`rowsForPage` applies the "except open" narrowing to that last case once
the rows come back, since `/api/prs` has no single `?state=` value
meaning "not open" to ask for instead. Same joined `prs LEFT JOIN
pr_overrides` rows `dashboard_html`/`history_html` used to query
directly via `store::list_prs`/`list_prs_page` before Slices 6a/6b, now
over the JSON API every other consumer of this data already uses
(`store.rs`'s own `DashboardPrRow` -- see this module's doc comment for
why that's the deliberate Phase 6 shape change).
-}
fetchRowsFor : Page -> Maybe String -> Cmd Msg
fetchRowsFor page stateFilter =
    let
        query : String
        query =
            case ( page, stateFilter ) of
                ( Board, _ ) ->
                    "?state=open"

                ( History, Just s ) ->
                    "?state=" ++ s

                ( History, Nothing ) ->
                    ""

                -- Unreachable: `Trends` never calls this (`init`/
                -- `GotScanStatus` route it to `fetchMonthlyTrend`/
                -- `fetchLocTrend` instead), but `Page` is a 3-constructor
                -- type now, so this match still has to be exhaustive.
                ( Trends, _ ) ->
                    ""
    in
    Http.get
        { url = "/api/prs" ++ query
        , expect = Http.expectJson GotRows (Decode.list GT.dashboardPrRowDecoder)
        }


{-| `GET /api/weights` (Phase 7 Tier 1): the report-default `EffortWeights`
`WeightsPanel`'s sliders start from -- see `Weights`'s own doc comment
for why this is a separate fetch from `fetchRowsFor`.
-}
fetchWeights : Cmd Msg
fetchWeights =
    Http.get
        { url = "/api/weights"
        , expect = Http.expectJson GotWeights GT.effortWeightsDecoder
        }


{-| `POST /api/weights/save`'s response body (Phase 7 Tier 2): hand-written
rather than routed through `elm_codegen.rs`, same "plain flattened record,
not worth a codegen round trip" precedent as `LocTrendRow`/
`scanStatusDecoder` -- this is a 2-field ad hoc shape (`server.rs`'s own
`post_save_weights`), not a type shared with any Rust struct.
-}
type alias SaveWeightsResponse =
    { updatedBy : String
    , updatedAt : String
    }


saveWeightsResponseDecoder : Decode.Decoder SaveWeightsResponse
saveWeightsResponseDecoder =
    Decode.map2 SaveWeightsResponse
        (Decode.field "updated_by" Decode.string)
        (Decode.field "updated_at" Decode.string)


{-| The full, adjusted `EffortWeights` every Tier-2 write (`POST
/api/rescan`, `POST /api/weights/save`) submits -- both endpoints
validate/score from a *complete* `EffortWeights`, not a diff against the
report default (see `RescanRequest`'s own doc comment in `server.rs`),
so this merges every `WeightsPanel.State` field the panel actually
exposes (Tier-1's buckets/traceability/complexity/content -- including
`content.factorProduction`/`factorTest` now that the panel has sliders
for them too, see `WeightsPanel.elm`'s own doc -- and Tier-2's three
threshold fields and two match thresholds) onto the report default `w`
for everything the panel has no slider for at all (`crossPrMove`, the
non-threshold `moveDetect`/`copyDetect` tuning knobs) -- those stay
exactly what the server already resolved them to.
-}
effectiveEffortWeights : GT.EffortWeights -> WeightsPanel.State -> GT.EffortWeights
effectiveEffortWeights w panel =
    { w
        | buckets = WeightsPanel.effectiveBuckets w.buckets panel
        , complexity = WeightsPanel.effectiveComplexity w.complexity panel
        , content = WeightsPanel.effectiveContentFactors w.content panel
        , traceability =
            let
                traceability : GT.TraceabilityConfig
                traceability =
                    w.traceability
            in
            { traceability
                | traceabilityWeight = WeightsPanel.effectiveTraceabilityWeight traceability.traceabilityWeight panel
            }
        , moveDetect =
            let
                moveDetect : GT.MoveDetectParams
                moveDetect =
                    w.moveDetect
            in
            { moveDetect
                | moveMatchThreshold = WeightsPanel.effectiveMoveMatchThreshold moveDetect.moveMatchThreshold panel
            }
        , copyDetect =
            let
                copyDetect : GT.CopyDetectParams
                copyDetect =
                    w.copyDetect
            in
            { copyDetect
                | copyDetectMatchThreshold = WeightsPanel.effectiveCopyMatchThreshold copyDetect.copyDetectMatchThreshold panel
            }
    }


{-| `POST /api/rescan` (Phase 7 Tier 2): one call per PR -- `effective`
is already the whole submitted `EffortWeights` (see
`effectiveEffortWeights`), computed once per `ClickedApplyWeights` batch
and reused across every row's own request rather than recomputed per
row.
-}
postRescan : String -> Int -> GT.EffortWeights -> Cmd Msg
postRescan repo prId effective =
    Http.post
        { url = "/api/rescan"
        , body =
            Http.jsonBody
                (Encode.object
                    [ ( "repo", Encode.string repo )
                    , ( "pr_id", Encode.int prId )
                    , ( "weights", GT.effortWeightsEncoder effective )
                    ]
                )
        , expect = Http.expectJson GotRescanResult GT.dashboardPrRowDecoder
        }


{-| `POST /api/weights/save` (Phase 7 Tier 2): only ever fired by
`ConfirmSaveWeights`, after the blast-radius confirmation step
(`viewSaveWeightsControls`) has actually been accepted.
-}
postSaveWeights : GT.EffortWeights -> Cmd Msg
postSaveWeights effective =
    Http.post
        { url = "/api/weights/save"
        , body = Http.jsonBody (Encode.object [ ( "weights", GT.effortWeightsEncoder effective ) ])
        , expect = Http.expectJson GotSaveWeightsResult saveWeightsResponseDecoder
        }


{-| `GET /api/trends/monthly` (§1.2.1): always every month on record, no
query params -- the monthly opened/merged chart is deliberately
month-only (see `monthly_trends`'s own doc comment), unlike the LOC
velocity pivot below it.
-}
fetchMonthlyTrend : Cmd Msg
fetchMonthlyTrend =
    Http.get
        { url = "/api/trends/monthly"
        , expect = Http.expectJson GotMonthlyTrend (Decode.list GT.monthlyTrendInfoDecoder)
        }


{-| `GET /api/trends/loc?bucket=week|month` (§1.2): the LOC-velocity
pivot's one row per `(bucket, user)` pair.
-}
fetchLocTrend : String -> Cmd Msg
fetchLocTrend bucket =
    Http.get
        { url = "/api/trends/loc?bucket=" ++ bucket
        , expect = Http.expectJson GotLocTrend (Decode.list locTrendRowDecoder)
        }


{-| The one client-side narrowing `fetchRowsFor` can't ask the API for
directly: an unfiltered history page means "merged or closed", i.e.
everything except `open` -- open PRs live on the board, not here. A
no-op on the board (always already `?state=open`-scoped) and on a
filtered history fetch (already exactly one state).
-}
rowsForPage : Page -> Maybe String -> List GT.DashboardPrRow -> List GT.DashboardPrRow
rowsForPage page stateFilter rows =
    case ( page, stateFilter ) of
        ( History, Nothing ) ->
            List.filter (\r -> r.lifecycle.prState /= "open") rows

        _ ->
            rows


{-| `PATCH /api/prs/{workspace}/{repo}/{pr_id}` (§6/§7): a single-field
partial update, same wire shape `PatchRequest` expects (`null`/omitted
fields left unchanged -- this only ever sends the one field that
changed). The response is the full merged `DashboardPrRow` `patch_pr`
re-fetches after the write, so `GotPatchResult` can replace this row in
`model.rows` directly with no second request.
-}
patchField : String -> String -> Int -> String -> String -> Cmd Msg
patchField workspace repo prId field value =
    Http.request
        { method = "PATCH"
        , headers = []
        , url =
            "/api/prs/"
                ++ Url.percentEncode workspace
                ++ "/"
                ++ Url.percentEncode repo
                ++ "/"
                ++ String.fromInt prId
        , body = Http.jsonBody (Encode.object [ ( field, Encode.string value ) ])
        , expect = Http.expectJson GotPatchResult GT.dashboardPrRowDecoder
        , timeout = Nothing
        , tracker = Nothing
        }


{-| `POST /api/scan` (§5/§6): a `409` ("a scan is already in progress")
needs its own message rather than folding into a generic `Http.Error`,
the one case `Http.expectJson`/`expectWhatever` can't distinguish from
any other non-2xx status without reading the body -- mirrors
`REFRESH_SCRIPT`'s own explicit `res.status === 409` branch.
-}
expectScanStart : Http.Expect Msg
expectScanStart =
    Http.expectStringResponse PostedScan
        (\response ->
            case response of
                Http.GoodStatus_ _ _ ->
                    Ok ()

                Http.BadStatus_ meta body ->
                    if meta.statusCode == 409 then
                        Err "a scan is already in progress"

                    else
                        Err ("failed to start scan (" ++ String.fromInt meta.statusCode ++ "): " ++ body)

                Http.BadUrl_ u ->
                    Err ("bad URL: " ++ u)

                Http.Timeout_ ->
                    Err "timed out starting scan"

                Http.NetworkError_ ->
                    Err "network error starting scan"
        )


startScan : Cmd Msg
startScan =
    Http.post
        { url = "/api/scan"
        , body = Http.emptyBody
        , expect = expectScanStart
        }


type alias ScanStatusResponse =
    { running : Bool
    , lastResult : Maybe String
    , lastError : Maybe String
    }


{-| Hand-written rather than routed through `elm_codegen.rs` -- this is a
plain 6-field flattened record (`refresh::ScanStatus`) this app only
reads 3 fields of, not worth a codegen round trip for.
-}
scanStatusDecoder : Decode.Decoder ScanStatusResponse
scanStatusDecoder =
    Decode.map3 ScanStatusResponse
        (Decode.field "running" Decode.bool)
        (Decode.field "last_result" (Decode.nullable Decode.string))
        (Decode.field "last_error" (Decode.nullable Decode.string))


pollScanStatus : Cmd Msg
pollScanStatus =
    Http.get
        { url = "/api/scan/status"
        , expect = Http.expectJson GotScanStatus scanStatusDecoder
        }


versionDecoder : Decode.Decoder String
versionDecoder =
    Decode.field "version" Decode.string


checkVersion : Cmd Msg
checkVersion =
    Http.get
        { url = "/api/version"
        , expect = Http.expectJson GotVersion versionDecoder
        }


{-| Replaces the one row matching `updated`'s own identity (`repo`/
`prId` -- unique within a workspace, and every row here is already
scoped to this page's one `workspace`) -- the same "whichever row this
edit/refresh landed on" target `EDIT_SCRIPT`'s `tr.dataset.*` lookup used
to resolve via the DOM.
-}
replaceRow : GT.DashboardPrRow -> Rows -> Rows
replaceRow updated rows =
    case rows of
        Loaded list ->
            Loaded
                (List.map
                    (\r ->
                        if r.identity.repo == updated.identity.repo && r.identity.prId == updated.identity.prId then
                            updated

                        else
                            r
                    )
                    list
                )

        other ->
            other


update : Msg -> Model -> ( Model, Cmd Msg )
update msg model =
    case msg of
        GotRows (Ok rows) ->
            ( { model | rows = Loaded (rowsForPage model.page model.stateFilter rows) }, Cmd.none )

        GotRows (Err e) ->
            ( { model | rows = LoadFailed e }, Cmd.none )

        TableMsg tableMsg ->
            let
                ( next, cmd ) =
                    Table.update tableMsg model.table
            in
            ( { model | table = next }, Cmd.map TableMsg cmd )

        ThemeToggleMsg toggleMsg ->
            let
                next : ThemeToggle.State
                next =
                    ThemeToggle.toggle toggleMsg model.themeToggle
            in
            ( { model | themeToggle = next }, setTheme (ThemeToggle.themeString next) )

        EditField repo prId field value ->
            ( model, patchField model.workspace repo prId field value )

        GotPatchResult (Ok row) ->
            ( { model | rows = replaceRow row model.rows, patchError = Nothing }, Cmd.none )

        GotPatchResult (Err e) ->
            ( { model | patchError = Just (httpErrorToString e) }, Cmd.none )

        ClickedRefresh ->
            if model.scan == ScanRunning then
                ( model, Cmd.none )

            else
                ( { model | scan = ScanRunning }, startScan )

        PostedScan (Ok ()) ->
            ( { model | scan = ScanRunning }, Cmd.none )

        PostedScan (Err e) ->
            ( { model | scan = ScanErrored e }, Cmd.none )

        PollTick ->
            ( model, pollScanStatus )

        GotScanStatus (Ok status) ->
            if status.running then
                ( model, Cmd.none )

            else
                case status.lastResult of
                    Just "error" ->
                        ( { model | scan = ScanErrored (Maybe.withDefault "unknown error" status.lastError) }
                        , Cmd.none
                        )

                    _ ->
                        ( { model | scan = ScanIdle }, fetchRowsFor model.page model.stateFilter )

        GotScanStatus (Err e) ->
            ( { model | scan = ScanErrored (httpErrorToString e) }, Cmd.none )

        CheckVersion ->
            ( model, checkVersion )

        GotVersion (Ok v) ->
            ( { model | staleServer = v /= model.startupVersion }, Cmd.none )

        GotVersion (Err _) ->
            -- A single failed poll (transient network hiccup) isn't
            -- worth surfacing -- the next tick tries again.
            ( model, Cmd.none )

        GotMonthlyTrend (Ok rows) ->
            ( { model | monthlyTrend = Loaded rows }, Cmd.none )

        GotMonthlyTrend (Err e) ->
            ( { model | monthlyTrend = LoadFailed e }, Cmd.none )

        GotLocTrend (Ok rows) ->
            ( { model | locTrend = Loaded rows }, Cmd.none )

        GotLocTrend (Err e) ->
            ( { model | locTrend = LoadFailed e }, Cmd.none )

        MonthlyTrendsMsg trendMsg ->
            ( { model | monthlyTrendState = MonthlyTrends.update trendMsg model.monthlyTrendState }, Cmd.none )

        GotWeights (Ok w) ->
            ( { model | weights = Loaded w }, Cmd.none )

        GotWeights (Err e) ->
            ( { model | weights = LoadFailed e }, Cmd.none )

        WeightsPanelMsg panelMsg ->
            ( { model | weightsPanel = WeightsPanel.update panelMsg model.weightsPanel }, Cmd.none )

        ClickedApplyWeights ->
            case ( model.weights, model.rows ) of
                ( Loaded w, Loaded rows ) ->
                    let
                        total : Int
                        total =
                            List.length rows
                    in
                    if total == 0 then
                        ( model, Cmd.none )

                    else
                        let
                            effective : GT.EffortWeights
                            effective =
                                effectiveEffortWeights w model.weightsPanel
                        in
                        ( { model | rescanState = RescanRunning { total = total, completed = 0, failed = 0 } }
                        , Cmd.batch (List.map (\r -> postRescan r.identity.repo r.identity.prId effective) rows)
                        )

                _ ->
                    ( model, Cmd.none )

        GotRescanResult result ->
            case model.rescanState of
                RescanRunning progress ->
                    let
                        ( rowsNext, failedNext ) =
                            case result of
                                Ok row ->
                                    ( replaceRow row model.rows, progress.failed )

                                Err _ ->
                                    ( model.rows, progress.failed + 1 )

                        completedNext : Int
                        completedNext =
                            progress.completed + 1

                        stateNext : RescanState
                        stateNext =
                            if completedNext >= progress.total then
                                RescanDone { total = progress.total, failed = failedNext }

                            else
                                RescanRunning { progress | completed = completedNext, failed = failedNext }
                    in
                    ( { model | rows = rowsNext, rescanState = stateNext }, Cmd.none )

                _ ->
                    -- A straggler response arriving after `RescanDone`/
                    -- `RescanIdle` already settled (e.g. this batch's
                    -- very last two responses raced) -- still worth
                    -- applying the row update, just with no progress
                    -- counter left to advance.
                    case result of
                        Ok row ->
                            ( { model | rows = replaceRow row model.rows }, Cmd.none )

                        Err _ ->
                            ( model, Cmd.none )

        ClickedSaveWeights ->
            ( { model | saveWeightsConfirm = True }, Cmd.none )

        CancelSaveWeights ->
            ( { model | saveWeightsConfirm = False }, Cmd.none )

        ConfirmSaveWeights ->
            case model.weights of
                Loaded w ->
                    ( { model | saveWeightsConfirm = False, saveWeightsState = SaveSaving }
                    , postSaveWeights (effectiveEffortWeights w model.weightsPanel)
                    )

                _ ->
                    ( { model | saveWeightsConfirm = False }, Cmd.none )

        GotSaveWeightsResult (Ok resp) ->
            ( { model | saveWeightsState = SaveSucceeded { updatedBy = resp.updatedBy, updatedAt = resp.updatedAt } }, Cmd.none )

        GotSaveWeightsResult (Err e) ->
            ( { model | saveWeightsState = SaveFailed (httpErrorToString e) }, Cmd.none )


httpErrorToString : Http.Error -> String
httpErrorToString err =
    case err of
        Http.BadUrl u ->
            "bad URL: " ++ u

        Http.Timeout ->
            "request timed out"

        Http.NetworkError ->
            "network error"

        Http.BadStatus code ->
            "server returned " ++ String.fromInt code

        Http.BadBody body ->
            "bad response: " ++ body


{-| Scan-status polling only runs while a scan is actually in flight
(mirrors `REFRESH_SCRIPT`'s own `setTimeout(poll, 1000)` loop, started on
click and stopped once `s.running` goes `false`); the version check is
a flat interval for the whole page lifetime.
-}
subscriptions : Model -> Sub Msg
subscriptions model =
    Sub.batch
        [ if model.scan == ScanRunning then
            Time.every 1000 (always PollTick)

          else
            Sub.none
        , Time.every 15000 (always CheckVersion)
        ]


{-| `Html.Events.on "change"` rather than `onInput` -- see the module
doc comment for why "commit on native `change`" is the deliberate choice
for every editable cell, not just color's (where it's also the only
option that doesn't PATCH on every drag tick of the picker).
-}
onChangeString : (String -> Msg) -> Html.Attribute Msg
onChangeString toMsg =
    HE.on "change" (Decode.map toMsg HE.targetValue)


viewStatusCell : GT.DashboardPrRow -> Html Msg
viewStatusCell row =
    Html.input
        [ HA.type_ "text"
        , HA.value (Maybe.withDefault "" row.overlay.statusText)
        , onChangeString (EditField row.identity.repo row.identity.prId "status_text")
        ]
        []


viewColorCell : GT.DashboardPrRow -> Html Msg
viewColorCell row =
    Html.input
        [ HA.type_ "color"
        , HA.value (Maybe.withDefault "#ffffff" row.overlay.statusColor)
        , onChangeString (EditField row.identity.repo row.identity.prId "status_color")
        ]
        []


viewRemarksCell : GT.DashboardPrRow -> Html Msg
viewRemarksCell row =
    Html.input
        [ HA.type_ "text"
        , HA.value (Maybe.withDefault "" row.overlay.remarks)
        , onChangeString (EditField row.identity.repo row.identity.prId "remarks")
        ]
        []


{-| A row's scored `WeightedLocBreakdown`, if its last scan had one --
`Nothing` for a PR whose weighted-loc score came back "unavailable"
(mirrors `WeightedBreakdownTable.breakdownOf`'s own two-layer `Maybe`:
no `weightedLoc` at all, or a `weightedLoc` with no `breakdown`).
-}
breakdownOf : GT.DashboardPrRow -> Maybe GT.WeightedLocBreakdown
breakdownOf row =
    row.scan.weightedLoc |> Maybe.andThen .breakdown


{-| `WeightedBreakdownTable.applyLiveWeightsToRows`'s analog for
`GT.DashboardPrRow` -- re-scores every row's own `scan.weightedLoc.breakdown`
under the panel's live weights via `Score.applyLiveWeights`, leaving a row
with no breakdown at all untouched. `tableConfig`'s Added/Removed Pts
columns read straight off whatever row list this produced, same
"recompute once, render many times" split that module's `view` uses.
-}
applyLiveWeightsToRows :
    GT.BucketWeights
    -> Maybe GT.ComplexityWeights
    -> Maybe GT.ContentFactors
    -> Float
    -> Float
    -> Float
    -> List GT.DashboardPrRow
    -> List GT.DashboardPrRow
applyLiveWeightsToRows liveBuckets liveComplexity liveContentFactors liveFactorProduction liveFactorTest liveTraceabilityWeight rows =
    List.map
        (\row ->
            case row.scan.weightedLoc of
                Nothing ->
                    row

                Just info ->
                    case info.breakdown of
                        Nothing ->
                            row

                        Just b ->
                            let
                                scan : GT.DashboardPrScanStats
                                scan =
                                    row.scan
                            in
                            { row
                                | scan =
                                    { scan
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
                            }
        )
        rows


{-| `rows` rescored under `weights`/`panel`'s current live weights, or
unchanged while `weights` hasn't loaded yet (or failed) -- `viewRows`'s
one recompute point, mirroring `WeightedBreakdownTable.view`'s own
`scoredRows` let-binding.
-}
scoredRowsFor : Weights -> WeightsPanel.State -> List GT.DashboardPrRow -> List GT.DashboardPrRow
scoredRowsFor weights panel rows =
    case weights of
        Loaded w ->
            let
                effectiveContent : GT.ContentFactors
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

        _ ->
            rows


{-| A points field, `{:.2}`-formatted exactly like
`WeightedBreakdownTable.pointsText` -- "N/A" for a row with no scored
breakdown at all.
-}
weightedPointsText : (GT.WeightedLocBreakdown -> Float) -> GT.DashboardPrRow -> String
weightedPointsText accessor row =
    case breakdownOf row of
        Just b ->
            Round.round 2 (accessor b)

        Nothing ->
            "N/A"


{-| The "Weighted Change Breakdown" section's dynamic-weights panel
(`WeightsPanel.elm`), reused unchanged on the board/history pages --
`showCopy` mirrors `WeightedBreakdownTable.view`'s own gating (only worth
a Copy slider when this page's own rows actually have copy-detect data
to react to it). Renders nothing until `model.weights` has loaded -- a
`Nothing`-shaped panel would have no report defaults to fall back to.
-}
viewWeightsPanel : Model -> List GT.DashboardPrRow -> Html Msg
viewWeightsPanel model rows =
    case model.weights of
        Loaded w ->
            let
                showCopy : Bool
                showCopy =
                    List.any (\r -> breakdownOf r |> Maybe.map (\b -> b.copiedLines > 0) |> Maybe.withDefault False) rows
            in
            Html.details []
                [ Html.summary [] [ Html.text "Adjust Weighted LOC Weights" ]
                , Html.map WeightsPanelMsg
                    (WeightsPanel.view
                        w.buckets
                        w.complexity
                        w.content
                        w.traceability.traceabilityWeight
                        w.moveDetect.moveMatchThreshold
                        w.copyDetect.copyDetectMatchThreshold
                        showCopy
                        True
                        model.weightsPanel
                    )
                , viewApplyWeightsControls model (List.length rows)
                , viewSaveWeightsControls model
                ]

        _ ->
            Html.text ""


{-| "Apply" (Phase 7 task 3/5): rescans every PR currently loaded on
this page under the panel's live weights, via `ClickedApplyWeights`
(disabled mid-batch, same `HA.disabled`-while-in-flight convention as
`viewRefreshControls`'s own Refresh button). `rowCount` is only used to
label the button ("Apply (rescan N PRs)") -- the batch itself always
rescans whatever `model.rows` holds at the moment it's clicked, not this
stale count.
-}
viewApplyWeightsControls : Model -> Int -> Html Msg
viewApplyWeightsControls model rowCount =
    let
        running : Bool
        running =
            case model.rescanState of
                RescanRunning _ ->
                    True

                _ ->
                    False

        statusText : String
        statusText =
            case model.rescanState of
                RescanIdle ->
                    ""

                RescanRunning progress ->
                    "Rescanning... " ++ String.fromInt progress.completed ++ " / " ++ String.fromInt progress.total

                RescanDone done ->
                    if done.failed == 0 then
                        "Rescanned " ++ String.fromInt done.total ++ " PR(s) under the new weights."

                    else
                        "Rescanned "
                            ++ String.fromInt (done.total - done.failed)
                            ++ " / "
                            ++ String.fromInt done.total
                            ++ " PR(s); "
                            ++ String.fromInt done.failed
                            ++ " failed -- see the browser console/network tab for details."
    in
    Html.p []
        [ Html.button
            [ HA.type_ "button"
            , HA.disabled running
            , HE.onClick ClickedApplyWeights
            ]
            [ Html.text ("Apply (rescan " ++ String.fromInt rowCount ++ " PR(s))") ]
        , Html.text (" " ++ statusText)
        ]


{-| "Save as defaults" (Phase 7 task 5): a two-step action, never a
single click -- `ClickedSaveWeights` only opens the confirmation text
below (`model.saveWeightsConfirm`); `ConfirmSaveWeights` is the one `Msg`
that actually calls `POST /api/weights/save`. Unlike "Apply", this
changes config shared by every future scan/report that reads this
server's own config file, not just the rows currently on screen -- the
confirmation text says so explicitly rather than leaving that implicit
in a button label.
-}
viewSaveWeightsControls : Model -> Html Msg
viewSaveWeightsControls model =
    let
        saving : Bool
        saving =
            model.saveWeightsState == SaveSaving

        resultText : Html Msg
        resultText =
            case model.saveWeightsState of
                SaveIdle ->
                    Html.text ""

                SaveSaving ->
                    Html.text " Saving..."

                SaveSucceeded saved ->
                    Html.text
                        (" Saved as the new report defaults (by " ++ saved.updatedBy ++ " at " ++ saved.updatedAt ++ ").")

                SaveFailed e ->
                    Html.text (" Failed to save: " ++ e)
    in
    if model.saveWeightsConfirm then
        Html.p [ HA.class "dashboard-patch-error" ]
            [ Html.text "This changes the weight defaults for every future scan/report that reads this server's own config file, not just the PRs on this page. Continue?"
            , Html.text " "
            , Html.button [ HA.type_ "button", HE.onClick ConfirmSaveWeights ] [ Html.text "Yes, save as defaults" ]
            , Html.text " "
            , Html.button [ HA.type_ "button", HE.onClick CancelSaveWeights ] [ Html.text "Cancel" ]
            ]

    else
        Html.p []
            [ Html.button
                [ HA.type_ "button"
                , HA.disabled saving
                , HE.onClick ClickedSaveWeights
                ]
                [ Html.text "Save as defaults" ]
            , resultText
            ]


{-| Same ten columns on both pages (board and history rows are the same
`GT.DashboardPrRow` shape) -- what used to be `render_table`'s/
`render_history_html`'s shared `<thead>`, Status/Remarks now
`editableColumn`s (Color split into its own column here, rather than
`render_table`'s one `<td>` holding both the text and color `<input>`s --
a cleaner fit for `Table.elm`'s one-cell-per-column model, and each
still `PATCH`es its own single field independently either way). `id`
is the one thing that varies by page, keeping each page's sort/filter
DOM ids distinct in case both are ever mounted in the same document
(e.g. a future embedded preview) even though today each is its own
full-page load.
-}
tableConfig : Page -> Table.Config GT.DashboardPrRow Msg
tableConfig page =
    { id =
        case page of
            Board ->
                "dashboard-board-table"

            History ->
                "dashboard-history-table"

            -- Unreachable: `viewRows` (this config's only caller) is
            -- never rendered on `Trends` (see `view`'s own page-mode
            -- branch), but `Page` is a 3-constructor type now, so this
            -- match still has to be exhaustive.
            Trends ->
                "dashboard-trends-table"
    , columns =
        [ Table.textColumn { label = "Repo", sticky = True, toText = \r -> r.identity.repo }
        , Table.linkColumn
            { label = "PR"
            , sticky = False
            , toText = \r -> String.fromInt r.identity.prId
            , href = \r -> Just r.identity.prUrl
            }
        , Table.textColumn { label = "Title", sticky = False, toText = \r -> r.identity.title }
        , Table.textColumn { label = "User", sticky = False, toText = \r -> r.identity.userName }
        , Table.textColumn { label = "State", sticky = False, toText = \r -> r.lifecycle.prState }
        , Table.textColumn { label = "Updated", sticky = False, toText = \r -> r.lifecycle.updatedOn }
        , Table.numericColumn { label = "+Lines", sticky = False, toText = \r -> String.fromInt r.scan.linesAdded }
        , Table.numericColumn { label = "-Lines", sticky = False, toText = \r -> String.fromInt r.scan.linesRemoved }
        , Table.numericColumn { label = "Added Pts", sticky = False, toText = weightedPointsText .addedPoints }
        , Table.numericColumn { label = "Removed Pts", sticky = False, toText = weightedPointsText .removedPoints }
        , Table.editableColumn
            { label = "Status"
            , sticky = False
            , toText = \r -> Maybe.withDefault "" r.overlay.statusText
            , render = viewStatusCell
            }
        , Table.editableColumn
            { label = "Color"
            , sticky = False
            , toText = \r -> Maybe.withDefault "#ffffff" r.overlay.statusColor
            , render = viewColorCell
            }
        , Table.editableColumn
            { label = "Remarks"
            , sticky = False
            , toText = \r -> Maybe.withDefault "" r.overlay.remarks
            , render = viewRemarksCell
            }
        ]
    , grandTotal = Nothing
    , rowClass = always Nothing
    }


viewVersionBanner : Model -> Html Msg
viewVersionBanner model =
    if model.staleServer then
        Html.p [ HA.class "dashboard-version-banner" ]
            [ Html.text "A new version of this dashboard is available -- "
            , Html.a [ HA.href "/" ] [ Html.text "reload" ]
            , Html.text " to pick it up."
            ]

    else
        Html.text ""


viewRefreshControls : Model -> Html Msg
viewRefreshControls model =
    let
        statusText : String
        statusText =
            case model.scan of
                ScanIdle ->
                    ""

                ScanRunning ->
                    "Scanning..."

                ScanErrored e ->
                    "Last scan failed: " ++ e
    in
    Html.p []
        [ Html.button
            [ HA.type_ "button"
            , HA.disabled (model.scan == ScanRunning)
            , HE.onClick ClickedRefresh
            ]
            [ Html.text "Refresh" ]
        , Html.text (" " ++ statusText)
        ]


viewPatchError : Model -> Html Msg
viewPatchError model =
    case model.patchError of
        Nothing ->
            Html.text ""

        Just e ->
            Html.p [ HA.class "dashboard-patch-error" ] [ Html.text ("Update failed: " ++ e) ]


viewRows : Model -> Html Msg
viewRows model =
    case model.rows of
        Loading ->
            Html.p [] [ Html.text "Loading..." ]

        LoadFailed e ->
            Html.p [] [ Html.text ("Failed to load PRs: " ++ httpErrorToString e) ]

        Loaded rows ->
            Html.div []
                [ viewWeightsPanel model rows
                , Table.view TableMsg (tableConfig model.page) model.table (scoredRowsFor model.weights model.weightsPanel rows)
                ]


{-| Each page links forward to the other two -- the same reciprocal nav
`render_history_html`/`render_trends_html` used to render as a fixed
"&larr; Back to board" `<p>`, now one function's page-mode branch.
-}
viewNav : Model -> Html Msg
viewNav model =
    case model.page of
        Board ->
            Html.p []
                [ Html.a [ HA.href "/history" ] [ Html.text "View merged/closed history \u{2192}" ]
                , Html.text " | "
                , Html.a [ HA.href "/trends" ] [ Html.text "View monthly trends \u{2192}" ]
                ]

        History ->
            Html.p []
                [ Html.a [ HA.href "/" ] [ Html.text "\u{2190} Back to board" ]
                , Html.text " | "
                , Html.a [ HA.href "/trends" ] [ Html.text "View monthly trends \u{2192}" ]
                ]

        Trends ->
            Html.p []
                [ Html.a [ HA.href "/" ] [ Html.text "\u{2190} Back to board" ]
                , Html.text " | "
                , Html.a [ HA.href "/history" ] [ Html.text "View merged/closed history \u{2192}" ]
                ]


{-| History-only: the same "all"/"merged"/"closed" tabs
`render_history_html` used to render as plain `<a>`/`<strong>` links to
`/history`/`/history?state=merged`/`/history?state=closed` -- a full
page navigation either way (not an in-page `Msg`), since each lands on
a fresh `?state=` flag this program re-reads from its own mount node on
the next load.
-}
viewHistoryFilter : Model -> Html Msg
viewHistoryFilter model =
    let
        tab : String -> String -> Maybe String -> Html Msg
        tab label href filter =
            if model.stateFilter == filter then
                Html.strong [] [ Html.text label ]

            else
                Html.a [ HA.href href ] [ Html.text label ]
    in
    Html.p []
        [ Html.text "Filter: "
        , tab "all" "/history" Nothing
        , Html.text " "
        , tab "merged" "/history?state=merged" (Just "merged")
        , Html.text " "
        , tab "closed" "/history?state=closed" (Just "closed")
        ]


{-| Trends-only: the same "month"/"week" granularity tabs
`render_loc_trends_section` used to render as plain `<a>`/`<strong>`
links to `/trends`/`/trends?bucket=week` -- a full page navigation
either way, same rationale as `viewHistoryFilter`'s own tabs (this
program re-reads `data-bucket` fresh off its mount node on the next
load, no in-page `Msg` for it). The XLSX download link rides along here
since it's the same bucket-scoped control.
-}
viewBucketFilter : Model -> Html Msg
viewBucketFilter model =
    let
        tab : String -> String -> String -> Html Msg
        tab label href bucket =
            if model.bucket == bucket then
                Html.strong [] [ Html.text label ]

            else
                Html.a [ HA.href href ] [ Html.text label ]
    in
    Html.p []
        [ Html.text "Granularity: "
        , tab "month" "/trends?bucket=month" "month"
        , Html.text " "
        , tab "week" "/trends?bucket=week" "week"
        , Html.text " | "
        , Html.a [ HA.href ("/api/trends/loc.xlsx?bucket=" ++ model.bucket) ] [ Html.text "Download as XLSX" ]
        ]


{-| "Opened vs. merged PRs by month": `MonthlyTrends.elm`'s own chart
(`viewPoints`), fed `Point`s built straight from `GT.MonthlyTrendInfo`
(already wire-compatible with `GET /api/trends/monthly`, see this
module's doc comment) -- empty/loading/error states mirror `viewRows`'s
own three-way match on its `Remote`.
-}
viewMonthlyTrendChart : Model -> Html Msg
viewMonthlyTrendChart model =
    case model.monthlyTrend of
        Loading ->
            Html.p [] [ Html.text "Loading..." ]

        LoadFailed e ->
            Html.p [] [ Html.text ("Failed to load monthly trends: " ++ httpErrorToString e) ]

        Loaded [] ->
            Html.p [] [ Html.text "No dated PR data yet -- run a scan, then reload this page." ]

        Loaded infos ->
            Html.map MonthlyTrendsMsg
                (MonthlyTrends.viewPoints model.monthlyTrendState (List.map MonthlyTrends.toPoint infos))


{-| Consecutive-dedup, in row order -- same helper `LocVelocity.elm`'s
own `dedupConsecutive` is (ported here rather than imported/shared,
since that module's version is tied to its own `Row`-shaped type, see
this module's doc comment on why `LocTrendRow` isn't that shape).
-}
dedupConsecutive : List String -> List String
dedupConsecutive values =
    values
        |> List.foldl
            (\v acc ->
                case acc of
                    last :: _ ->
                        if last == v then
                            acc

                        else
                            v :: acc

                    [] ->
                        [ v ]
            )
            []
        |> List.reverse


takeWhile : (a -> Bool) -> List a -> List a
takeWhile pred list =
    case list of
        [] ->
            []

        x :: rest ->
            if pred x then
                x :: takeWhile pred rest

            else
                []


{-| `loc` is bucket-major (every bucket's full run of users, in the same
user order, before the next bucket starts -- see `store::loc_trends`'s
construction loop), so a consecutive dedup of `.bucket` recovers the
chronological bucket axis without re-sorting anything -- a direct port
of `render_loc_trends_section`'s own `buckets` recovery.
-}
locTrendBuckets : List LocTrendRow -> List String
locTrendBuckets rows =
    dedupConsecutive (List.map .bucket rows)


{-| The first bucket's own prefix of rows, in order -- the user axis,
recovered the same way `render_loc_trends_section`'s own `users`
`take_while` does.
-}
locTrendUsers : List LocTrendRow -> List String
locTrendUsers rows =
    case rows of
        [] ->
            []

        first :: _ ->
            rows
                |> takeWhile (\r -> r.bucket == first.bucket)
                |> List.map .userName


{-| A `(bucket, user)`-keyed lookup of every row's added/removed lines --
mirrors `render_loc_trends_section`'s own `cells` `HashMap`, consumed the
same "default a missing cell to `(0, 0)`" way as its own `.unwrap_or((0, 0))`.
-}
locTrendCells : List LocTrendRow -> Dict ( String, String ) ( Int, Int )
locTrendCells rows =
    rows
        |> List.map (\r -> ( ( r.bucket, r.userName ), ( r.linesAdded, r.linesRemoved ) ))
        |> Dict.fromList


{-| The pivot table itself (buckets as columns, one row per user,
"+added / -removed" cells) -- a direct port of
`render_loc_trends_section`'s own `<table class="data-table">`.
-}
viewLocTrendTable : List LocTrendRow -> Html Msg
viewLocTrendTable rows =
    if List.isEmpty rows then
        Html.p [] [ Html.text "No merged, dated PR data yet -- run a scan, then reload this page." ]

    else
        let
            buckets : List String
            buckets =
                locTrendBuckets rows

            users : List String
            users =
                locTrendUsers rows

            cells : Dict ( String, String ) ( Int, Int )
            cells =
                locTrendCells rows

            cellText : String -> String -> String
            cellText bucket user =
                let
                    ( added, removed ) =
                        Dict.get ( bucket, user ) cells |> Maybe.withDefault ( 0, 0 )
                in
                "+" ++ String.fromInt added ++ " / -" ++ String.fromInt removed
        in
        Html.table [ HA.class "data-table" ]
            [ Html.thead []
                [ Html.tr [] (Html.th [] [ Html.text "User" ] :: List.map (\b -> Html.th [] [ Html.text b ]) buckets)
                ]
            , Html.tbody []
                (List.map
                    (\user ->
                        Html.tr []
                            (Html.td [] [ Html.text user ]
                                :: List.map (\b -> Html.td [] [ Html.text (cellText b user) ]) buckets
                            )
                    )
                    users
                )
            ]


viewLocTrendSection : Model -> Html Msg
viewLocTrendSection model =
    case model.locTrend of
        Loading ->
            Html.p [] [ Html.text "Loading..." ]

        LoadFailed e ->
            Html.p [] [ Html.text ("Failed to load LOC trends: " ++ httpErrorToString e) ]

        Loaded rows ->
            viewLocTrendTable rows


viewTrends : Model -> Html Msg
viewTrends model =
    Html.div []
        [ Html.h2 [] [ Html.text "Opened vs. merged PRs by month" ]
        , viewMonthlyTrendChart model
        , Html.h2 [] [ Html.text "LOC velocity by user" ]
        , viewBucketFilter model
        , viewLocTrendSection model
        ]


view : Model -> Html Msg
view model =
    let
        title : String
        title =
            case model.page of
                Board ->
                    "Dashboard"

                History ->
                    "PR History"

                Trends ->
                    "Monthly Trends"

        body : List (Html Msg)
        body =
            case model.page of
                Board ->
                    [ viewRefreshControls model, viewPatchError model, viewRows model ]

                History ->
                    [ viewHistoryFilter model, viewPatchError model, viewRows model ]

                Trends ->
                    [ viewTrends model ]
    in
    Html.div [] <|
        [ Html.map ThemeToggleMsg (ThemeToggle.view model.themeToggle)
        , Html.h1 [] [ Html.text (title ++ " -- " ++ model.workspace) ]
        , viewVersionBanner model
        , viewNav model
        ]
            ++ body
