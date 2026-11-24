port module DashboardMain exposing (Flags, Model, Msg, Rows, ScanState, main)

{-| Phase 6's Elm frontend for the dashboard board page (Slice 6a,
`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): `GET /` now drops an empty mount
plus `workspace`/`version`/`theme` flags (`dashboard_mount.js`) instead of
`dashboard::server::render_html`'s former server-rendered
`table.data-table` + `EDIT_SCRIPT`/`REFRESH_SCRIPT`. This is a **separate**
compiled Elm program from the CLI report's `Main.elm` (its own
`frontend/elm/src/DashboardMain.elm` -> `templates/shared/dashboard_app.js`
bundle, `build.rs`) -- the two apps share no `Model`/`Msg` (a dashboard
board row is a live, editable, server-fetched `GT.DashboardPrRow`; a CLI
report row is a static, already-computed `Model.Row`), but do share
`Table.elm`/`ThemeToggle.elm`, the only two modules with nothing
report-specific in them.

Unlike `Main.elm` (which gets its one `Row` array inlined into
`#page-data` since the CLI has no server to ask), this app fetches its
own rows from the JSON API that already exists (`GET /api/prs`) rather
than having the server inline them -- Phase 6's whole point is "JSON API
+ Elm frontend" rather than "server-rendered HTML", so the board's own
initial load is just its first API call, exactly like any refresh
after it. Only `workspace` (page title) and `version` (this page's own
"stale build" baseline, see `checkVersionInterval`) are passed as flags,
both static per-process values not worth a round trip.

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
import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as HA
import Html.Events as HE
import Http
import Json.Decode as Decode
import Json.Encode as Encode
import Table
import ThemeToggle
import Time
import Url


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
    }


{-| Mirrors `dashboard_html`'s own "always `pr_state = 'open'`" scoping --
this page is the board, not `/history`.
-}
type Rows
    = Loading
    | Loaded (List GT.DashboardPrRow)
    | LoadFailed Http.Error


{-| Mirrors `REFRESH_SCRIPT`'s own three-way `polling`/`disabled`/
`statusEl.textContent` state machine, now a real type instead of three
DOM properties read back out of the button/span.
-}
type ScanState
    = ScanIdle
    | ScanRunning
    | ScanErrored String


type alias Model =
    { workspace : String
    , startupVersion : String
    , rows : Rows
    , table : Table.State
    , themeToggle : ThemeToggle.State
    , scan : ScanState
    , patchError : Maybe String
    , staleServer : Bool
    }


init : Flags -> ( Model, Cmd Msg )
init flags =
    ( { workspace = flags.workspace
      , startupVersion = flags.version
      , rows = Loading
      , table = Table.init
      , themeToggle = ThemeToggle.init flags.theme
      , scan = ScanIdle
      , patchError = Nothing
      , staleServer = False
      }
    , fetchRows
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


{-| `GET /api/prs?state=open` -- same joined `prs LEFT JOIN pr_overrides`
rows `dashboard_html` used to query directly via `store::list_prs`, now
over the JSON API every other consumer of this data already uses
(`store.rs`'s own `DashboardPrRow` -- see this module's doc comment for
why that's the deliberate Phase 6 shape change). `?state=open` reuses
`fetch_rows`'s existing exact-match `?state=` query param, unchanged.
-}
fetchRows : Cmd Msg
fetchRows =
    Http.get
        { url = "/api/prs?state=open"
        , expect = Http.expectJson GotRows (Decode.list GT.dashboardPrRowDecoder)
        }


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
            ( { model | rows = Loaded rows }, Cmd.none )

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
                        ( { model | scan = ScanIdle }, fetchRows )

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


{-| Same ten columns as `render_table`'s own `<thead>`, Status/Remarks
now `editableColumn`s (Color split into its own column here, rather than
`render_table`'s one `<td>` holding both the text and color `<input>`s --
a cleaner fit for `Table.elm`'s one-cell-per-column model, and each
still `PATCH`es its own single field independently either way).
-}
tableConfig : Table.Config GT.DashboardPrRow Msg
tableConfig =
    { id = "dashboard-board-table"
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
            Table.view TableMsg tableConfig model.table rows


view : Model -> Html Msg
view model =
    Html.div []
        [ Html.map ThemeToggleMsg (ThemeToggle.view model.themeToggle)
        , Html.h1 [] [ Html.text ("Dashboard -- " ++ model.workspace) ]
        , viewVersionBanner model
        , Html.p []
            [ Html.a [ HA.href "/history" ] [ Html.text "View merged/closed history \u{2192}" ]
            , Html.text " | "
            , Html.a [ HA.href "/trends" ] [ Html.text "View monthly trends \u{2192}" ]
            ]
        , viewRefreshControls model
        , viewPatchError model
        , viewRows model
        ]
