port module DashboardMain exposing
    ( Flags
    , LocTrendRow
    , LocTrendRows
    , LocVelocityRows
    , Model
    , MonthlyTrendRows
    , Msg
    , Page
    , Rows
    , Summary
    , Weights
    , main
    )

{-| The live dashboard: Board (`/`), History (`/history`), and Trends
(`/trends`). Rust supplies page and query flags; Elm fetches live data
from the JSON API. `ReportApp` uses the same `Modern.Shell`, theme, and
presentation components but keeps its own model and embedded snapshot.
See `MODERN_DASHBOARD_UI_PLAN.md`.

`build.rs` compiles this program into Cargo's `OUT_DIR` for the server to embed.

The Board and History share the editable table. Native `change` events
commit edits without PATCHing each keystroke, and unrelated renders do
not disturb an input while its unchanged model value is being edited.
Refresh starts a scan. All pages show its progress and refetch their
data after success. A separate version poll detects a stale client.

-}

import Browser
import Dashboard.Report as Report
import Dashboard.Scan as Scan
import DeliveredSummaryTable
import Dict exposing (Dict)
import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as HA
import Html.Events as HE
import Http
import Json.Decode as Decode
import Json.Encode as Encode
import KpiStrip
import LocVelocityTable
import Modern.Chart as Chart
import Modern.Format as Format
import Modern.Icon as Icon
import Modern.Shell as Shell
import Modern.Theme as Theme exposing (Theme)
import Modern.Ui as Ui
import Modern.Viewer as Viewer
import ModuleSummaryTable
import ReportTable
import Round
import Score
import Table
import Time
import Toc
import Url
import WeightedBreakdownTable
import WeightsPanel


port persist : { key : String, value : Maybe String } -> Cmd msg


port storageResult : ({ key : String, value : Maybe String, ok : Bool } -> msg) -> Sub msg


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
    , savedTheme : Maybe String
    , savedWeights : Maybe String
    , systemDark : Bool
    , page : String
    , stateFilter : Maybe String
    , bucket : String
    }


type Page
    = Board
    | History
    | Trends
    | ReportPage


pageFromFlag : String -> Page
pageFromFlag s =
    case s of
        "history" ->
            History

        "trends" ->
            Trends

        "report" ->
            ReportPage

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
one `Model.Row` per user instead, see `LocVelocity.elm`).
-}
locTrendRowDecoder : Decode.Decoder LocTrendRow
locTrendRowDecoder =
    Decode.map4 LocTrendRow
        (Decode.field "bucket" Decode.string)
        (Decode.field "user_name" Decode.string)
        (Decode.field "lines_added" Decode.int)
        (Decode.field "lines_removed" Decode.int)


{-| The report-default `EffortWeights` `GET /api/weights` serves
(`server::get_weights`, Phase 7 Tier 1) -- a `Remote` like `Rows`, since
it is its own independent fetch, not bundled into `/api/prs`'s own
response. `Board`/`History` both fetch it (see `init`); `Trends` never
does (no `WeightsPanel`/editable rows on that page), so it stays
`Loading` there forever, same as `rows`/`table` do today.
-}
type alias Weights =
    Remote GT.EffortWeights


{-| `GET /api/summary` (History-only, see `init`): per-user merged/closed
totals shaped as `RowType::Total` `GT.Row`s -- a `Remote` like `Rows`,
fetched independently of `/api/prs` for the same reason `Weights` is.
-}
type alias Summary =
    Remote (List GT.Row)


{-| `GET /api/trends/loc-velocity?bucket=` (Trends-only, see `init`):
per-`(bucket, user)` `RowType::LocVelocity` `GT.Row`s, fetched alongside
(not instead of) `LocTrendRows` -- see `viewLocVelocitySection`'s own
doc comment for why both exist.
-}
type alias LocVelocityRows =
    Remote (List GT.Row)


{-| One batch scores the rows and effective weights captured when Apply
was clicked. The queue sends one replacement as each request finishes.
-}
type RescanState
    = RescanIdle
    | RescanRunning
        { total : Int
        , completed : Int
        , failed : Int
        , pending : List ( String, Int )
        , weights : GT.EffortWeights
        }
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
    , weightedBreakdownTable : WeightedBreakdownTable.State
    , monthlyTrend : MonthlyTrendRows
    , locTrend : LocTrendRows
    , report : Report.State
    , table : Table.State
    , theme : Theme
    , sidebarCollapsed : Bool
    , scan : Scan.State
    , patchError : Maybe String
    , staleServer : Bool
    , rescanState : RescanState
    , saveWeightsConfirm : Bool
    , saveWeightsState : SaveWeightsState
    , summary : Summary
    , deliveredSummaryTable : DeliveredSummaryTable.State
    , reportTable : ReportTable.State
    , locVelocityRows : LocVelocityRows
    , locVelocityTable : LocVelocityTable.State
    , moduleSummary : Summary
    , moduleSummaryTable : ModuleSummaryTable.State
    }


init : Flags -> ( Model, Cmd Msg )
init flags =
    let
        page : Page
        page =
            pageFromFlag flags.page

        ( scan, scanCmd ) =
            Scan.init

        ( report, reportCmd ) =
            if page == ReportPage then
                Report.load (Report.init flags.savedWeights)

            else
                ( Report.init flags.savedWeights, Cmd.none )
    in
    ( { workspace = flags.workspace
      , startupVersion = flags.version
      , page = page
      , stateFilter = flags.stateFilter
      , bucket = flags.bucket
      , rows = Loading
      , weights = Loading
      , weightsPanel = WeightsPanel.init
      , weightedBreakdownTable = WeightedBreakdownTable.init
      , monthlyTrend = Loading
      , locTrend = Loading
      , report = report
      , table = Table.init
      , theme = Theme.initial flags.savedTheme flags.systemDark
      , sidebarCollapsed = False
      , scan = scan
      , patchError = Nothing
      , staleServer = False
      , rescanState = RescanIdle
      , saveWeightsConfirm = False
      , saveWeightsState = SaveIdle
      , summary = Loading
      , deliveredSummaryTable = DeliveredSummaryTable.init
      , reportTable = ReportTable.init
      , locVelocityRows = Loading
      , locVelocityTable = LocVelocityTable.init
      , moduleSummary = Loading
      , moduleSummaryTable = ModuleSummaryTable.init
      }
    , Cmd.batch
        [ loadPage page flags.stateFilter flags.bucket
        , if page == Board || page == History then
            fetchWeights

          else
            Cmd.none
        , Cmd.map ScanMsg scanCmd
        , Cmd.map ReportMsg reportCmd
        ]
    )


type Msg
    = GotRows (Result Http.Error (List GT.DashboardPrRow))
    | TableMsg Table.Msg
    | ToggleTheme
    | ToggleSidebar
    | EditField String Int String String
    | GotPatchResult (Result Http.Error GT.DashboardPrRow)
    | ScanMsg Scan.Msg
    | ReportMsg Report.Msg
    | CheckVersion
    | GotVersion (Result Http.Error String)
    | GotMonthlyTrend (Result Http.Error (List GT.MonthlyTrendInfo))
    | GotLocTrend (Result Http.Error (List LocTrendRow))
    | GotWeights (Result Http.Error GT.EffortWeights)
    | WeightsPanelMsg WeightsPanel.Msg
    | WeightedBreakdownTableMsg WeightedBreakdownTable.Msg
    | ClickedApplyWeights
    | GotRescanResult (Result Http.Error GT.DashboardPrRow)
    | ClickedSaveWeights
    | ConfirmSaveWeights
    | CancelSaveWeights
    | GotSaveWeightsResult (Result Http.Error SaveWeightsResponse)
    | GotSummary (Result Http.Error (List GT.Row))
    | DeliveredSummaryTableMsg DeliveredSummaryTable.Msg
    | ReportTableMsg ReportTable.Msg
    | GotLocVelocity (Result Http.Error (List GT.Row))
    | LocVelocityTableMsg LocVelocityTable.Msg
    | GotModuleSummary (Result Http.Error (List GT.Row))
    | ModuleSummaryTableMsg ModuleSummaryTable.Msg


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

                -- `loadPage` uses the trends endpoints instead.
                ( Trends, _ ) ->
                    ""

                ( ReportPage, _ ) ->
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


{-| `GET /api/summary` (`DASHBOARD_PARITY_PLAN.md`'s KPI Strip/Delivered
Summary gap, History-only -- see `init`): per-user merged/closed totals
shaped as `RowType::Total` `GT.Row`s, the same wire shape `GT.rowDecoder`
already decodes for every other `Row`-shaped payload this program has no
other source for.
-}
fetchSummary : Cmd Msg
fetchSummary =
    Http.get
        { url = "/api/summary"
        , expect = Http.expectJson GotSummary (Decode.list GT.rowDecoder)
        }


{-| `GET /api/trends/loc-velocity?bucket=week|month` (`DASHBOARD_PARITY_PLAN.md`'s
LOC Velocity by User gap, Trends-only -- see `init`): the same
per-`(bucket, user)` pivot as `fetchLocTrend`, but shaped as
`RowType::LocVelocity` `GT.Row`s so `LocVelocityTable.elm` (shared with
the CLI report) can mount it directly, instead of this page's own
hand-rolled `viewLocTrendTable`.
-}
fetchLocVelocity : String -> Cmd Msg
fetchLocVelocity bucket =
    Http.get
        { url = "/api/trends/loc-velocity?bucket=" ++ bucket
        , expect = Http.expectJson GotLocVelocity (Decode.list GT.rowDecoder)
        }


{-| `GET /api/module-summary` (`DASHBOARD_PARITY_PLAN.md`'s Module
Summary gap, History-only -- see `init`): live-refetched every request
(no stored per-file data, see `server::get_module_summary`'s own doc),
shaped as `RowType::Module` `GT.Row`s so `ModuleSummaryTable.elm`
(shared with the CLI report) can mount it directly. Comes back `[]`
(not loaded-but-empty-looking the same way) whenever `modules:` isn't
configured, same as every other optional CLI-report section.
-}
fetchModuleSummary : Cmd Msg
fetchModuleSummary =
    Http.get
        { url = "/api/module-summary"
        , expect = Http.expectJson GotModuleSummary (Decode.list GT.rowDecoder)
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


loadPage : Page -> Maybe String -> String -> Cmd Msg
loadPage page stateFilter bucket =
    case page of
        Trends ->
            Cmd.batch [ fetchMonthlyTrend, fetchLocTrend bucket, fetchLocVelocity bucket ]

        ReportPage ->
            Cmd.none

        History ->
            Cmd.batch [ fetchRowsFor page stateFilter, fetchSummary, fetchModuleSummary ]

        Board ->
            fetchRowsFor page stateFilter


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

        ToggleTheme ->
            let
                next : Theme
                next =
                    Theme.toggle model.theme
            in
            ( { model | theme = next }, persist { key = Theme.storageKey, value = Just (Theme.toString next) } )

        ToggleSidebar ->
            ( { model | sidebarCollapsed = not model.sidebarCollapsed }, Cmd.none )

        EditField repo prId field value ->
            ( model, patchField model.workspace repo prId field value )

        GotPatchResult (Ok row) ->
            ( { model | rows = replaceRow row model.rows, patchError = Nothing }, Cmd.none )

        GotPatchResult (Err e) ->
            ( { model | patchError = Just (httpErrorToString e) }, Cmd.none )

        ScanMsg scanMsg ->
            let
                ( scan, cmd, refresh ) =
                    Scan.update scanMsg model.scan

                ( report, reload ) =
                    if refresh && model.page == ReportPage then
                        let
                            ( next, fetch ) =
                                Report.load model.report
                        in
                        ( next, Cmd.map ReportMsg fetch )

                    else if refresh then
                        ( model.report, loadPage model.page model.stateFilter model.bucket )

                    else
                        ( model.report, Cmd.none )
            in
            ( { model | scan = scan, report = report }, Cmd.batch [ Cmd.map ScanMsg cmd, reload ] )

        ReportMsg reportMsg ->
            let
                ( next, cmd ) =
                    Report.update persist reportMsg model.report
            in
            ( { model | report = next }, Cmd.map ReportMsg cmd )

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

        GotWeights (Ok w) ->
            ( { model | weights = Loaded w }, Cmd.none )

        GotWeights (Err e) ->
            ( { model | weights = LoadFailed e }, Cmd.none )

        WeightsPanelMsg panelMsg ->
            ( { model | weightsPanel = WeightsPanel.update panelMsg model.weightsPanel }, Cmd.none )

        WeightedBreakdownTableMsg tableMsg ->
            let
                ( next, nextPanel, cmd ) =
                    WeightedBreakdownTable.update model.weightsPanel tableMsg model.weightedBreakdownTable
            in
            ( { model | weightedBreakdownTable = next, weightsPanel = nextPanel }, Cmd.map WeightedBreakdownTableMsg cmd )

        ClickedApplyWeights ->
            case ( model.weights, model.rows, model.rescanState ) of
                ( _, _, RescanRunning _ ) ->
                    ( model, Cmd.none )

                ( Loaded w, Loaded (_ :: _ as rows), _ ) ->
                    let
                        targets =
                            List.map (\r -> ( r.identity.repo, r.identity.prId )) rows

                        effective =
                            effectiveEffortWeights w model.weightsPanel

                        concurrency =
                            2
                    in
                    ( { model
                        | rescanState =
                            RescanRunning
                                { total = List.length targets
                                , completed = 0
                                , failed = 0
                                , pending = List.drop concurrency targets
                                , weights = effective
                                }
                      }
                    , targets
                        |> List.take concurrency
                        |> List.map (\( repo, id ) -> postRescan repo id effective)
                        |> Cmd.batch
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
                                RescanRunning { progress | completed = completedNext, failed = failedNext, pending = List.drop 1 progress.pending }

                        cmd =
                            case progress.pending of
                                ( repo, id ) :: _ ->
                                    postRescan repo id progress.weights

                                [] ->
                                    Cmd.none
                    in
                    ( { model | rows = rowsNext, rescanState = stateNext }, cmd )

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

        GotSummary (Ok rows) ->
            ( { model | summary = Loaded rows }, Cmd.none )

        GotSummary (Err e) ->
            ( { model | summary = LoadFailed e }, Cmd.none )

        DeliveredSummaryTableMsg tableMsg ->
            let
                ( next, cmd ) =
                    DeliveredSummaryTable.update tableMsg model.deliveredSummaryTable
            in
            ( { model | deliveredSummaryTable = next }, Cmd.map DeliveredSummaryTableMsg cmd )

        ReportTableMsg tableMsg ->
            let
                ( next, cmd ) =
                    ReportTable.update tableMsg model.reportTable
            in
            ( { model | reportTable = next }, Cmd.map ReportTableMsg cmd )

        GotLocVelocity (Ok rows) ->
            ( { model | locVelocityRows = Loaded rows }, Cmd.none )

        GotLocVelocity (Err e) ->
            ( { model | locVelocityRows = LoadFailed e }, Cmd.none )

        LocVelocityTableMsg tableMsg ->
            let
                ( next, cmd ) =
                    LocVelocityTable.update tableMsg model.locVelocityTable
            in
            ( { model | locVelocityTable = next }, Cmd.map LocVelocityTableMsg cmd )

        GotModuleSummary (Ok rows) ->
            ( { model | moduleSummary = Loaded rows }, Cmd.none )

        GotModuleSummary (Err e) ->
            ( { model | moduleSummary = LoadFailed e }, Cmd.none )

        ModuleSummaryTableMsg tableMsg ->
            let
                ( next, cmd ) =
                    ModuleSummaryTable.update tableMsg model.moduleSummaryTable
            in
            ( { model | moduleSummaryTable = next }, Cmd.map ModuleSummaryTableMsg cmd )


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


subscriptions : Model -> Sub Msg
subscriptions model =
    Sub.batch
        [ Time.every 15000 (always CheckVersion)
        , Sub.map ScanMsg Scan.subscriptions
        , case model.report.viewer of
            Just viewer ->
                Sub.batch
                    [ Sub.map (ReportMsg << Report.ViewerMsg) (Viewer.keyboard viewer)
                    , storageResult (ReportMsg << Report.ViewerMsg << Viewer.Stored)
                    ]

            Nothing ->
                Sub.none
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
        , HA.attribute "aria-label" (editLabel "Status" row)
        , HA.value (Maybe.withDefault "" row.overlay.statusText)
        , onChangeString (EditField row.identity.repo row.identity.prId "status_text")
        ]
        []


viewColorCell : GT.DashboardPrRow -> Html Msg
viewColorCell row =
    Html.input
        [ HA.type_ "color"
        , HA.attribute "aria-label" (editLabel "Status color" row)
        , HA.value (Maybe.withDefault "#ffffff" row.overlay.statusColor)
        , onChangeString (EditField row.identity.repo row.identity.prId "status_color")
        ]
        []


viewRemarksCell : GT.DashboardPrRow -> Html Msg
viewRemarksCell row =
    Html.input
        [ HA.type_ "text"
        , HA.attribute "aria-label" (editLabel "Remarks" row)
        , HA.value (Maybe.withDefault "" row.overlay.remarks)
        , onChangeString (EditField row.identity.repo row.identity.prId "remarks")
        ]
        []


editLabel : String -> GT.DashboardPrRow -> String
editLabel field row =
    field ++ " for " ++ row.identity.repo ++ " #" ++ String.fromInt row.identity.prId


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
            Html.details [ HA.class "card dashboard-weights no-print" ]
                [ Html.summary [] [ Html.text "Scoring weights" ]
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


{-| Re-score the loaded PRs under the panel's live weights, rather than
refreshing the configured repositories.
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
                    "Re-scoring… " ++ String.fromInt progress.completed ++ " / " ++ String.fromInt progress.total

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
                            ++ " failed. See the server log for details."
    in
    Html.div [ HA.class "dashboard-actions" ]
        [ Html.button
            [ HA.type_ "button"
            , HA.class "btn"
            , HA.disabled running
            , HE.onClick ClickedApplyWeights
            ]
            [ Html.text ("Apply weights (re-score " ++ String.fromInt rowCount ++ " PRs)") ]
        , Html.span [ HA.attribute "role" "status" ] [ Html.text statusText ]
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
                        ("Saved as server defaults (by " ++ saved.updatedBy ++ " at " ++ saved.updatedAt ++ ").")

                SaveFailed e ->
                    Html.text (" Failed to save: " ++ e)
    in
    if model.saveWeightsConfirm then
        Html.div [ HA.class "callout warn" ]
            [ Html.p [] [ Html.text "This changes the defaults for future scans and reports that use this server's config file, not just the PRs on this page. Continue?" ]
            , Html.div [ HA.class "dashboard-actions" ]
                [ Html.button [ HA.type_ "button", HA.class "btn primary", HE.onClick ConfirmSaveWeights ] [ Html.text "Yes, save server defaults" ]
                , Html.button [ HA.type_ "button", HA.class "btn", HE.onClick CancelSaveWeights ] [ Html.text "Cancel" ]
                ]
            ]

    else
        Html.div [ HA.class "dashboard-actions" ]
            [ Html.button
                [ HA.type_ "button"
                , HA.class "btn"
                , HA.disabled saving
                , HE.onClick ClickedSaveWeights
                ]
                [ Html.text "Save as server defaults" ]
            , Html.span [ HA.attribute "role" "status" ] [ resultText ]
            ]


{-| `GT.DashboardPrRow` -> `GT.Row`, the one shape `WeightedBreakdownTable.view`
(shared with `Main.elm`) actually accepts -- only the fields that module's
`rowsForState`/`breakdownOf`/`applyLiveWeightsToRows` read are filled in
(`identity.rowType`/`prState`, `scan.weightedLoc`); every other `Row`
field this page has no dashboard-side source for (`summary`, `file`,
`moduleInfo`, `monthlyTrend`, `locVelocity`, `churn`, `counts.breakdown`,
`counts.lineStats`, `identity.mergedOn`/`destCommitHash`/
`sourceCommitHash`/`prs`) is `Nothing` -- harmless, since none of those
sections are what this page mounts `WeightedBreakdownTable` for.
`counts.total` is filled in anyway (cheap, and keeps this a faithful
`Row` rather than a half-populated one) even though the breakdown
section itself never reads it.
-}
toReportRow : GT.DashboardPrRow -> GT.Row
toReportRow row =
    { identity =
        { rowType = GT.Pr
        , user = row.identity.userName
        , repo = row.identity.repo
        , prId = Just row.identity.prId
        , title = Just row.identity.title
        , createdOn = Just row.lifecycle.createdOn
        , mergedOn = Nothing
        , prState = Just row.lifecycle.prState
        , prUrl = Just row.identity.prUrl
        , destCommitHash = Nothing
        , sourceCommitHash = Nothing
        , prs = Nothing
        }
    , counts =
        { total =
            { added = row.scan.linesAdded
            , removed = row.scan.linesRemoved
            , net = row.scan.linesAdded - row.scan.linesRemoved
            , totalChange = row.scan.linesAdded + row.scan.linesRemoved
            }
        , breakdown = Nothing
        , lineStats = Nothing
        }
    , summary = Nothing
    , file = Nothing
    , moduleInfo = Nothing
    , monthlyTrend = Nothing
    , locVelocity = Nothing
    , churn = Nothing
    , weightedLoc = row.scan.weightedLoc
    }


{-| History's own "Weighted Change Breakdown" section (`DASHBOARD_PARITY_PLAN.md`
Phase 1) -- the static report's `WeightedBreakdownTable.elm`, mounted
here instead of a second, independent copy of `viewWeightsPanel`'s own
panel: `panel`/`weights` are the same values already driving the main
table's Added/Removed Pts columns above (`scoredRowsFor`), so a slider
moved in here rescales both at once rather than only one of them. This
replaces `viewWeightsPanel`'s call on History specifically (`viewRows`'s
own page-mode branch) -- its "Adjust Weighted LOC Weights" `<details>` is
functionally subsumed by this section's own panel now, and the Apply/
Save controls that used to live inside it are reattached right below
this mount instead, so neither goes missing. Board keeps calling
`viewWeightsPanel` unchanged (no `WeightedBreakdownTable` mount there --
Board's weighted-loc is structurally disabled, `scan.rs:644-648`, so
every row would show "N/A" regardless).

`legendColumns`/`orientationLines` are `[]` for now -- `Legend.view`/
`Notices.bulletSection` both render nothing at all for an empty list
(see their own doc comments), so this degrades to "no Legend/How-to-read
text" rather than a crash or a misleading empty heading. Wiring the
dashboard up to the same legend/orientation content `Main.elm` gets from
`#page-data` needs a new server-side flag this phase doesn't add yet
(`DASHBOARD_PARITY_PLAN.md`'s still-open gap, tracked separately from
this panel-sharing refactor).

Renders nothing until `model.weights` has loaded, same gate
`viewWeightsPanel` already used -- a `WeightedBreakdownTable.view` call
needs a real `EffortWeights` to compute "effective" values against, same
as `Coefficients.view` does.
-}
viewHistoryWeightedBreakdown : Model -> List GT.DashboardPrRow -> List (Html Msg)
viewHistoryWeightedBreakdown model rows =
    case model.weights of
        Loaded w ->
            [ Html.map WeightedBreakdownTableMsg
                (WeightedBreakdownTable.view
                    model.weightedBreakdownTable
                    model.weightsPanel
                    []
                    []
                    (Ok w)
                    True
                    True
                    (List.map toReportRow rows)
                )
            , viewApplyWeightsControls model (List.length rows)
            , viewSaveWeightsControls model
            ]

        _ ->
            []


{-| `model.moduleSummary`'s `Module` rows (`GET /api/module-summary`), or
`[]` while still loading/on error -- unlike `model.summary` (which gates
`viewHistoryExtras`'s whole render), a slower/failed Module Summary
fetch shouldn't hold back KPI Strip/Delivered Summary/Report Table, so
this degrades silently to "no Module Summary section yet" rather than
surfacing its own loading/error state, same as how an actual CLI report
run with no `modules:` configured renders nothing for this section.
-}
moduleSummaryRowsOrEmpty : Model -> List GT.Row
moduleSummaryRowsOrEmpty model =
    case model.moduleSummary of
        Loaded rows ->
            rows

        _ ->
            []


{-| History-only (`DASHBOARD_PARITY_PLAN.md`'s KPI Strip/Delivered
Summary/Module Summary/Full PR Report Table/Table of Contents gap):
mounts five more of the static report's shared view modules --
`Toc`/`KpiStrip`/`DeliveredSummaryTable`/`ModuleSummaryTable`/
`ReportTable` -- the same way `viewHistoryWeightedBreakdown` already
mounts `WeightedBreakdownTable`.

`model.summary`'s `Total` rows (one per user, `GET /api/summary`),
`rows` mapped through `toReportRow` (`Pr` rows), and
`moduleSummaryRowsOrEmpty`'s `Module` rows (`GET /api/module-summary`)
are concatenated into one list before being handed to `Toc.view`, the
same "one combined `Row` list, every section reads only the `RowType` it
cares about" shape `Main.elm`'s own `viewApp` hands every section --
`Toc.entries` calling `Churn.tocLabel`/etc. against a list with no
`ChurnFile` rows in it just comes back `Nothing` for that one, exactly
like an actual CLI report run with that section turned off.
`ModuleSummaryTable.view`/`tocLabel` themselves already handle an empty
`Module`-row list the same way (see that module's own doc comment), so
`moduleSummaryRowsOrEmpty`'s "not loaded yet" and "no `modules:`
configured" cases render identically -- no separate loading state is
worth the complexity here.

Renders nothing until `model.summary` has loaded (same "Loading..."/
error-text gate `viewLocTrendSection` already uses) -- `KpiStrip`/
`DeliveredSummaryTable` both already degrade to nothing on an empty
`Total`-row list on their own, but `Loading`/`LoadFailed` need their own
state surfaced rather than silently rendering as "no contributors yet".
-}
viewHistoryExtras : Model -> List GT.DashboardPrRow -> Html Msg
viewHistoryExtras model rows =
    case model.summary of
        Loading ->
            Html.p [] [ Html.text "Loading..." ]

        LoadFailed e ->
            Html.p [] [ Html.text ("Failed to load summary: " ++ httpErrorToString e) ]

        Loaded summaryRows ->
            let
                reportRows : List GT.Row
                reportRows =
                    List.map toReportRow rows

                moduleRows : List GT.Row
                moduleRows =
                    moduleSummaryRowsOrEmpty model
            in
            Html.div []
                [ KpiStrip.view summaryRows
                , Toc.view (summaryRows ++ reportRows ++ moduleRows)
                , Html.map DeliveredSummaryTableMsg
                    (DeliveredSummaryTable.view model.deliveredSummaryTable [] True summaryRows)
                , Html.map ModuleSummaryTableMsg
                    (ModuleSummaryTable.view model.moduleSummaryTable [] moduleRows)
                , Html.map ReportTableMsg
                    (ReportTable.view model.reportTable [] [] True reportRows)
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

            -- Only Board and History render this table.
            _ ->
                "dashboard-pr-table"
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
        Html.p [ HA.class "callout warn", HA.attribute "role" "status" ]
            [ Html.text "A new dashboard version is available. "
            , Html.a [ HA.href "" ] [ Html.text "Reload this page" ]
            , Html.text " to use it."
            ]

    else
        Html.text ""


viewPatchError : Model -> Html Msg
viewPatchError model =
    case model.patchError of
        Nothing ->
            Html.text ""

        Just e ->
            Html.p [ HA.class "callout warn", HA.attribute "role" "alert" ] [ Html.text ("Update failed: " ++ e) ]


messageCard : String -> Html Msg
messageCard message =
    Html.p [ HA.class "card muted", HA.attribute "role" "status" ] [ Html.text message ]


viewRows : Model -> Html Msg
viewRows model =
    case model.rows of
        Loading ->
            messageCard "Loading pull requests…"

        LoadFailed e ->
            Html.p [ HA.class "callout warn", HA.attribute "role" "alert" ] [ Html.text ("Failed to load PRs: " ++ httpErrorToString e) ]

        Loaded rows ->
            Html.div [ HA.class "grid dashboard-rows" ] <|
                (if model.page == History then
                    viewHistoryWeightedBreakdown model rows ++ [ viewHistoryExtras model rows ]

                 else
                    [ viewWeightsPanel model rows ]
                )
                    ++ [ if List.isEmpty rows then
                            messageCard
                                (if model.page == Board then
                                    "No open pull requests to show."

                                 else
                                    "No pull requests to show for this history filter."
                                )

                         else
                            Html.div [ HA.class "card flush dashboard-table" ]
                                [ Table.viewModern "Pull requests" TableMsg (tableConfig model.page) model.table (scoredRowsFor model.weights model.weightsPanel rows) ]
                       ]


filterLinks : String -> selected -> List ( String, String, selected ) -> Html msg
filterLinks label selected =
    let
        link ( name, href, value ) =
            Html.a
                ([ HA.href href ]
                    ++ (if value == selected then
                            [ HA.attribute "aria-current" "page" ]

                        else
                            []
                       )
                )
                [ Html.text name ]
    in
    List.map link >> Html.nav [ HA.class "seg", HA.attribute "aria-label" label ]


viewHistoryFilter : Model -> Html Msg
viewHistoryFilter model =
    filterLinks "Pull request state"
        model.stateFilter
        [ ( "All", "/history", Nothing )
        , ( "Merged", "/history?state=merged", Just "merged" )
        , ( "Closed", "/history?state=closed", Just "closed" )
        ]


viewBucketFilter : Model -> Html Msg
viewBucketFilter model =
    Html.div [ HA.class "dashboard-actions no-print" ]
        [ filterLinks "LOC velocity time bucket"
            model.bucket
            [ ( "Month", "/trends?bucket=month", "month" )
            , ( "Week", "/trends?bucket=week", "week" )
            ]
        , Html.a [ HA.class "btn", HA.href ("/api/trends/loc.xlsx?bucket=" ++ model.bucket) ] [ Html.text "Download as XLSX" ]
        ]


viewMonthlyTrendChart : Model -> Html Msg
viewMonthlyTrendChart model =
    case model.monthlyTrend of
        Loading ->
            Html.p [ HA.class "muted", HA.attribute "role" "status" ] [ Html.text "Loading monthly trends…" ]

        LoadFailed e ->
            Html.p [ HA.class "callout warn", HA.attribute "role" "alert" ] [ Html.text ("Failed to load monthly trends: " ++ httpErrorToString e) ]

        Loaded [] ->
            Html.p [ HA.class "empty" ] [ Html.text "No dated PR data yet. Run a scan from the Board, then reload this page." ]

        Loaded infos ->
            Chart.monthlySummary (List.map .month infos)
                [ ( "Opened", "var(--opened)", List.map .openedPrs infos )
                , ( "Merged", "var(--merged)", List.map .mergedPrs infos )
                ]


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
        Html.p [ HA.class "empty" ] [ Html.text "No dated, merged PRs yet. Run a scan from the Board, then reload this page." ]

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

            cell : String -> String -> Html Msg
            cell bucket user =
                let
                    ( added, removed ) =
                        Dict.get ( bucket, user ) cells |> Maybe.withDefault ( 0, 0 )
                in
                Html.td [ HA.class "num" ]
                    [ Html.span [ HA.class "plus" ] [ Html.text ("+" ++ Format.int added) ]
                    , Html.text " / "
                    , Html.span [ HA.class "minus" ] [ Html.text ("−" ++ Format.int removed) ]
                    ]
        in
        Html.div [ HA.class "table-wrap", HA.tabindex 0, HA.attribute "role" "region", HA.attribute "aria-label" "LOC velocity by user" ]
            [ Html.table [ HA.class "data" ]
                [ Html.thead []
                    [ Html.tr []
                        (Html.th [ HA.class "first", HA.scope "col" ] [ Html.text "User" ]
                            :: List.map (\b -> Html.th [ HA.class "num", HA.scope "col" ] [ Html.text b ]) buckets
                        )
                    ]
                , Html.tbody []
                    (List.map
                        (\user ->
                            Html.tr [] (Html.th [ HA.class "first", HA.scope "row" ] [ Html.text user ] :: List.map (\b -> cell b user) buckets)
                        )
                        users
                    )
                ]
            ]


viewLocTrendSection : Model -> Html Msg
viewLocTrendSection model =
    case model.locTrend of
        Loading ->
            Html.p [ HA.class "muted", HA.attribute "role" "status" ] [ Html.text "Loading LOC velocity…" ]

        LoadFailed e ->
            Html.p [ HA.class "callout warn", HA.attribute "role" "alert" ] [ Html.text ("Failed to load LOC trends: " ++ httpErrorToString e) ]

        Loaded rows ->
            viewLocTrendTable rows


{-| `LocVelocityTable.elm`'s own `(bucket, user)` pivot over `GET
/api/trends/loc-velocity`'s `RowType::LocVelocity` `Row`s -- shares the
shared view module with the static report, same precedent as
`viewHistoryExtras`'s `ReportTable`/`DeliveredSummaryTable` mounts.
Mounted alongside, not instead of, `viewLocTrendSection`'s existing
bespoke pivot table: swapping the latter out is a follow-up once this
has been visually compared against it.
-}
viewLocVelocitySection : Model -> Html Msg
viewLocVelocitySection model =
    case model.locVelocityRows of
        Loading ->
            Html.p [] [ Html.text "Loading..." ]

        LoadFailed e ->
            Html.p [] [ Html.text ("Failed to load LOC velocity: " ++ httpErrorToString e) ]

        Loaded rows ->
            Html.map LocVelocityTableMsg (LocVelocityTable.view model.locVelocityTable [] True rows)


viewTrends : Model -> Html Msg
viewTrends model =
    Ui.grid
        [ Ui.card 12 "Opened vs. merged PRs by month" "Opened by creation month; merged by completion month." [ viewMonthlyTrendChart model ]
        , Ui.card 12 "LOC velocity by user" "Added and removed lines from merged pull requests." [ viewBucketFilter model, viewLocTrendSection model, viewLocVelocitySection model ]
        ]


navGroups : Page -> Bool -> List ( String, List (Shell.Item Msg) )
navGroups current reportLoaded =
    let
        item : Page -> String -> Icon.Icon -> String -> Shell.Item Msg
        item page label icon href =
            { label = label
            , icon = icon
            , target = Shell.Link href
            , current = page == current && (page /= ReportPage || not reportLoaded)
            }
    in
    [ ( "Dashboard"
      , [ item Board "Board" Icon.dashboard "/"
        , item ReportPage "Report" Icon.book "/report"
        , item History "History" Icon.pullRequest "/history"
        , item Trends "Trends" Icon.activity "/trends"
        ]
      )
    ]


view : Model -> Html Msg
view model =
    let
        liftViewer : Viewer.Msg -> Msg
        liftViewer =
            ReportMsg << Report.ViewerMsg

        viewer =
            model.report.viewer

        before =
            [ viewVersionBanner model ]

        heading : Html Msg
        heading =
            case model.page of
                Board ->
                    Ui.heading "Open pull requests" "Track work in progress and update PR status, color, or remarks."

                History ->
                    Ui.heading "Pull request history" "Browse merged or closed pull requests and update their notes."

                Trends ->
                    Ui.heading "Trends" "Follow pull request activity and delivered lines over time."

                ReportPage ->
                    Html.text ""

        body : List (Html Msg)
        body =
            case model.page of
                Board ->
                    [ viewPatchError model, viewRows model ]

                History ->
                    [ Html.div [ HA.class "dashboard-actions no-print" ] [ viewHistoryFilter model ], viewPatchError model, viewRows model ]

                Trends ->
                    [ viewTrends model ]

                ReportPage ->
                    []
    in
    Shell.root model.theme
        [ Shell.view
            { title = "LOC Dashboard"
            , subtitle = model.workspace
            , navLabel = "Dashboard pages"
            , groups = navGroups model.page (viewer /= Nothing) ++ (Maybe.map (Viewer.navGroups liftViewer) viewer |> Maybe.withDefault [])
            , theme = model.theme
            , toggleTheme = ToggleTheme
            , collapsed = model.sidebarCollapsed
            , toggleSidebar = ToggleSidebar
            }
            []
            { controls = Maybe.map (Viewer.controls >> Html.map liftViewer) viewer |> Maybe.withDefault (Html.text "")
            , actions = Maybe.map (Viewer.actions >> List.map (Html.map liftViewer)) viewer |> Maybe.withDefault []
            , body =
                if model.page == ReportPage then
                    Report.view ReportMsg before model.report

                else
                    Html.main_ [ HA.class "main" ]
                        (viewVersionBanner model :: heading :: body)
            }
        , Html.map ScanMsg (Scan.view (model.page == Board) model.scan)
        ]
