port module Main exposing (AppModel, Flags, Msg, init, main, view)

{-| Phase 3's real entry point (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`),
replacing Phase 0's toolchain-proof `Browser.sandbox` click counter.

Phase 4 switched this to a **multi-mount** entry point (same compiled
`Elm.Main`, instantiated once per chart-gallery section -- see
`templates/shared/elm_mount.js`): `flags.section` tells one `Elm.Main.init()`
call which gallery it is responsible for, so e.g. `WeightedBreakdown`'s
charts (living in their own `<details>` block, structurally separate from
the Monthly Trends chart's own mount point) don't have to be forced into
one shared `view`. `flags.rows` is still the same flat JSON array of `Row`
that `--format json` emits (`Decode.decodeRows`'s own doc comment) for
every mount, regardless of which section consumes it. `LocVelocity`'s mount (Phase 4's fourth and final migration target) was the last raw-SVG chart gallery
this report had left -- every chart this app renders now goes through
`terezka/elm-charts`.

Phase 5 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`) adds a fifth kind of mount
alongside those four chart galleries: `Churn`'s `#churn-table-root`, a
sortable/filterable table (`Table.elm`) rather than a chart. It plugs into
the same per-mount `Section`/`flags.section` dispatch unchanged -- a mount
doesn't have to be a chart for this pattern to fit it.

The entire-HTML-rewrite's stage 1 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`)
later consolidated the eight mounts' once-separate JSON payloads into one
shared `#page-data` tag (`render_elm_page_data_script`): `elm_mount.js`
reads it once and passes the same `rows` string to every `Elm.Main.init()`
call's `flags.rows`, rather than each mount embedding its own identical
copy the way `render_elm_monthly_trends_mount` et al. used to.

Phase A of that rewrite's post-stage-1 work added a ninth mount,
`CoefficientsSection` (`#coefficients-root`, `Coefficients.elm`) -- the
first to need `#page-data`'s new `weights` field alongside `rows`. It is
stateless (no `State`/`Msg` of its own, see `Coefficients.elm`'s doc
comment), so `flags.weights` is decoded once in `init` and stored as a
plain `Result`, not threaded through `update` like every chart/table
section's own state.

`Browser.element` (not `sandbox`) because every chart gallery has its own
interaction state (`MonthlyTrends.State`/`WeightedBreakdown.State`/
`DeliveredCharts.State`/`LocVelocity.State` hover tracking) that a `Msg`
must flow through -- a plain sandbox has no `Cmd`/subscriptions, but it
still has `update`, which is all a chart hover needs.

The `<details>`/legend/TOC phase's pilot section, `DeliveredSummaryTableSection`,
added two more shared flags every mount now carries regardless of whether
its own section reads them (same convention as `weights`/`theme`):
`flags.legends` (one JSON object per migrated section's own "Column |
Meaning" legend, see `Legend.elm`, decoded once in `init` the same way
`weights` already was) and `flags.charts` (the `--charts` CLI flag, a
plain `Bool` rather than a JSON string since there's nothing to decode --
`DeliveredSummaryTable.elm` needs it to know whether to render its own
chart-gallery mount `<div>`s at all, now that `render_html` no longer
decides that server-side for this section).

The CLI-only theme toggle (`ThemeToggleSection`, `#theme-toggle-root`,
`ThemeToggle.elm`) is this app's first and so far only use of a port:
flipping `data-theme` on `<html>` and persisting the choice to
`localStorage` are DOM operations outside any mount's own subtree, so
`update`'s `ThemeToggleMsg` branch calls the outgoing `setTheme` port
below with the new state's string form, rather than that module owning
any `Cmd` of its own (see `ThemeToggle.elm`'s module doc comment).
`elm_mount.js`'s `app.ports.setTheme.subscribe` handler does the actual
work, a direct port-ified translation of `theme_toggle_script.js`'s
click handler body -- `ThemeToggle.elm`'s own module doc comment covers
Phase 6's later reuse of this same module from the dashboard board
page's own separate `DashboardMain.elm` program, out of scope for (and
unrelated to) this module.

The mount-collapsing phase (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`)
retired all of the above multi-mount/`Section`/`flags.section` machinery:
this is now a genuinely single-page `Browser.element`, one
`Elm.Main.init()` call into one root `<div>` (`elm_mount.js`), rendering
every section in document order from one `AppModel`. The four
once-independent chart-gallery mounts (`MonthlyTrends`/`WeightedBreakdown`/
`DeliveredCharts`/`LocVelocity`) and the once-stateless `Coefficients`
mount aren't top-level concerns of this module anymore either -- each
chart gallery is now a nested TEA child of whichever table section it
always rendered directly underneath (`DeliveredSummaryTable.elm`/
`WeightedBreakdownTable.elm`/`LocVelocityTable.elm`'s own `State`/`Msg`/
`update`), and `Coefficients.view` is called directly by
`WeightedBreakdownTable.view` using this model's own already-decoded
`weights`. `flags.rows`/`weights`/`legends`/`notices`/`charts`/`theme`
are unchanged -- every section still reads whichever of these shared
flags it always needed, just off one `AppModel` instead of being handed
them as `Elm.Main.init()` flags once per mount.

-}

import Browser
import Churn
import Decode
import DeliveredSummaryTable
import Html exposing (Html)
import Json.Decode
import KpiStrip
import Legend
import LocVelocityTable
import Model exposing (EffortWeights, Model(..))
import ModuleSummaryTable
import Notices
import OpenPrsTable
import ReportTable
import ThemeToggle
import Toc
import WeightedBreakdownTable
import WeightsPanel


{-| Outgoing: the new theme ("light"/"dark", `ThemeToggle.themeString`)
to apply to `<html data-theme>` and persist to `localStorage` -- see
module doc comment and `elm_mount.js`'s subscriber.
-}
port setTheme : String -> Cmd msg


main : Program Flags AppModel Msg
main =
    Browser.element
        { init = init
        , update = update
        , view = view
        , subscriptions = \_ -> Sub.none
        }


type alias Flags =
    { rows : String
    , weights : String
    , theme : String
    , legends : String
    , notices : String
    , charts : Bool
    }


type alias AppModel =
    { report : Model
    , weights : Result Json.Decode.Error EffortWeights
    , legends : Result Json.Decode.Error Legend.Legends
    , notices : Result Json.Decode.Error Notices.Notices
    , charts : Bool
    , churn : Churn.State
    , weightedBreakdownTable : WeightedBreakdownTable.State
    , weightsPanel : WeightsPanel.State
    , reportTable : ReportTable.State
    , openPrsTable : OpenPrsTable.State
    , deliveredSummaryTable : DeliveredSummaryTable.State
    , moduleSummaryTable : ModuleSummaryTable.State
    , locVelocityTable : LocVelocityTable.State
    , themeToggle : ThemeToggle.State
    }


init : Flags -> ( AppModel, Cmd Msg )
init flags =
    ( { report = Decode.modelFromRowsJson flags.rows
      , weights = Decode.decodeWeights flags.weights
      , legends = Decode.decodeLegends flags.legends
      , notices = Decode.decodeNotices flags.notices
      , charts = flags.charts
      , churn = Churn.init
      , weightedBreakdownTable = WeightedBreakdownTable.init
      , weightsPanel = WeightsPanel.init
      , reportTable = ReportTable.init
      , openPrsTable = OpenPrsTable.init
      , deliveredSummaryTable = DeliveredSummaryTable.init
      , moduleSummaryTable = ModuleSummaryTable.init
      , locVelocityTable = LocVelocityTable.init
      , themeToggle = ThemeToggle.init flags.theme
      }
    , Cmd.none
    )


type Msg
    = ChurnMsg Churn.Msg
    | WeightedBreakdownTableMsg WeightedBreakdownTable.Msg
    | ReportTableMsg ReportTable.Msg
    | OpenPrsTableMsg OpenPrsTable.Msg
    | DeliveredSummaryTableMsg DeliveredSummaryTable.Msg
    | ModuleSummaryTableMsg ModuleSummaryTable.Msg
    | LocVelocityTableMsg LocVelocityTable.Msg
    | ThemeToggleMsg ThemeToggle.Msg


update : Msg -> AppModel -> ( AppModel, Cmd Msg )
update msg model =
    case msg of
        ChurnMsg churnMsg ->
            let
                ( nextChurn, cmd ) =
                    Churn.update churnMsg model.churn
            in
            ( { model | churn = nextChurn }, Cmd.map ChurnMsg cmd )

        WeightedBreakdownTableMsg tableMsg ->
            let
                ( next, nextPanel, cmd ) =
                    WeightedBreakdownTable.update model.weightsPanel tableMsg model.weightedBreakdownTable
            in
            ( { model | weightedBreakdownTable = next, weightsPanel = nextPanel }, Cmd.map WeightedBreakdownTableMsg cmd )

        ReportTableMsg tableMsg ->
            let
                ( next, cmd ) =
                    ReportTable.update tableMsg model.reportTable
            in
            ( { model | reportTable = next }, Cmd.map ReportTableMsg cmd )

        OpenPrsTableMsg tableMsg ->
            let
                ( next, cmd ) =
                    OpenPrsTable.update tableMsg model.openPrsTable
            in
            ( { model | openPrsTable = next }, Cmd.map OpenPrsTableMsg cmd )

        DeliveredSummaryTableMsg tableMsg ->
            let
                ( next, cmd ) =
                    DeliveredSummaryTable.update tableMsg model.deliveredSummaryTable
            in
            ( { model | deliveredSummaryTable = next }, Cmd.map DeliveredSummaryTableMsg cmd )

        ModuleSummaryTableMsg tableMsg ->
            let
                ( next, cmd ) =
                    ModuleSummaryTable.update tableMsg model.moduleSummaryTable
            in
            ( { model | moduleSummaryTable = next }, Cmd.map ModuleSummaryTableMsg cmd )

        LocVelocityTableMsg tableMsg ->
            let
                ( next, cmd ) =
                    LocVelocityTable.update tableMsg model.locVelocityTable
            in
            ( { model | locVelocityTable = next }, Cmd.map LocVelocityTableMsg cmd )

        ThemeToggleMsg toggleMsg ->
            let
                next : ThemeToggle.State
                next =
                    ThemeToggle.toggle toggleMsg model.themeToggle
            in
            ( { model | themeToggle = next }, setTheme (ThemeToggle.themeString next) )


{-| `Model.view`'s row-count text was Phase 2's placeholder for _any_
visible content at all, back when no section had a real view yet -- now
that every section has one (`viewApp`), it only still earns its keep on
`DecodeError` (so a malformed payload still lands somewhere visible
instead of silently rendering nothing); a `Loaded` report renders every
section in document order instead.
-}
view : AppModel -> Html Msg
view model =
    case model.report of
        Loaded rows ->
            viewApp model rows

        DecodeError _ ->
            Model.view model.report


{-| The whole single-root document body, every section in the same order
`render_html`'s own former static markup always placed them in (and
`Toc.entries`' own list mirrors) -- Theme toggle and the KPI strip first
(always present, no `<details>` of their own), then "Contents", then
each migrated `<details>` section, each reading only the shared flags
(`legends`/`notices`/`charts`/`weights`) it always needed. Every section
already renders nothing (`Html.text ""`) on its own "nothing to show"
gate, so there is no additional presence check to do here -- same as
every `viewSection` branch this replaced never needed one either.
-}
viewApp : AppModel -> List Model.Row -> Html Msg
viewApp model rows =
    let
        legendFor : (Legend.Legends -> List Legend.Column) -> List Legend.Column
        legendFor pick =
            model.legends |> Result.map pick |> Result.withDefault []

        noticesFor : (Notices.Notices -> List String) -> List String
        noticesFor pick =
            model.notices |> Result.map pick |> Result.withDefault []
    in
    Html.div []
        [ Html.map ThemeToggleMsg (ThemeToggle.view model.themeToggle)
        , KpiStrip.view rows
        , Toc.view rows
        , Html.map DeliveredSummaryTableMsg
            (DeliveredSummaryTable.view model.deliveredSummaryTable (legendFor .delivered) model.charts rows)
        , Html.map ModuleSummaryTableMsg
            (ModuleSummaryTable.view model.moduleSummaryTable (legendFor .module_) rows)
        , Html.map LocVelocityTableMsg
            (LocVelocityTable.view model.locVelocityTable (legendFor .locVelocity) model.charts rows)
        , Html.map ChurnMsg (Churn.view model.churn (legendFor .churn) (noticesFor .weightedLoc) model.charts rows)
        , Html.map WeightedBreakdownTableMsg
            (WeightedBreakdownTable.view model.weightedBreakdownTable
                model.weightsPanel
                (legendFor .weightedBreakdown)
                (noticesFor .weightedBreakdownOrientation)
                model.weights
                model.charts
                {- canRescan: no server to rescan against -} False
                rows
            )
        , Html.map ReportTableMsg
            (ReportTable.view model.reportTable (legendFor .reportAndOpenPrs) (noticesFor .weightedLoc) model.charts rows)
        , Html.map OpenPrsTableMsg (OpenPrsTable.view model.openPrsTable rows)
        ]
