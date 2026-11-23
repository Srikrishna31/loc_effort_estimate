port module Main exposing (AppModel, Flags, Msg, Section, init, main, view)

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
click handler body -- the dashboard (`src/dashboard/server.rs`,
explicitly out of scope for this rewrite) keeps that original
button/script pair untouched.

-}

import Browser
import Churn
import Coefficients
import Decode
import DeliveredCharts
import DeliveredSummaryTable
import Html exposing (Html, text)
import Json.Decode
import KpiStrip
import Legend
import LocVelocity
import LocVelocityTable
import Model exposing (EffortWeights, Model(..))
import ModuleSummaryTable
import MonthlyTrends
import Notices
import OpenPrsTable
import ReportTable
import ThemeToggle
import Toc
import WeightedBreakdown
import WeightedBreakdownTable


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


{-| Which chart gallery this particular `Elm.Main.init()` call is
responsible for mounting -- see `sectionFromString`.
-}
type Section
    = MonthlyTrendsSection
    | WeightedBreakdownSection
    | DeliveredChartsSection
    | LocVelocitySection
    | ChurnSection
    | WeightedBreakdownTableSection
    | ReportTableSection
    | OpenPrsTableSection
    | CoefficientsSection
    | DeliveredSummaryTableSection
    | ModuleSummaryTableSection
    | LocVelocityTableSection
    | KpiStripSection
    | ThemeToggleSection
    | TocSection


{-| Unrecognized/missing `section` strings fall back to
`MonthlyTrendsSection` (Phase 3's original, single-section behavior) rather
than failing `init` outright -- `flags.section` is plain JS-authored config
(`elm_mount.js`), not user input, so a typo there is a bug to notice via a
wrong-looking page, not a crash.
-}
sectionFromString : String -> Section
sectionFromString raw =
    case raw of
        "weighted_breakdown" ->
            WeightedBreakdownSection

        "delivered_charts" ->
            DeliveredChartsSection

        "loc_velocity" ->
            LocVelocitySection

        "churn" ->
            ChurnSection

        "weighted_breakdown_table" ->
            WeightedBreakdownTableSection

        "report_table" ->
            ReportTableSection

        "open_prs_table" ->
            OpenPrsTableSection

        "coefficients" ->
            CoefficientsSection

        "delivered_summary_table" ->
            DeliveredSummaryTableSection

        "module_summary_table" ->
            ModuleSummaryTableSection

        "loc_velocity_table" ->
            LocVelocityTableSection

        "kpi_strip" ->
            KpiStripSection

        "theme_toggle" ->
            ThemeToggleSection

        "toc" ->
            TocSection

        _ ->
            MonthlyTrendsSection


type alias Flags =
    { section : String
    , rows : String
    , weights : String
    , theme : String
    , legends : String
    , notices : String
    , charts : Bool
    }


type alias AppModel =
    { section : Section
    , report : Model
    , weights : Result Json.Decode.Error EffortWeights
    , legends : Result Json.Decode.Error Legend.Legends
    , notices : Result Json.Decode.Error Notices.Notices
    , charts : Bool
    , trend : MonthlyTrends.State
    , weightedBreakdown : WeightedBreakdown.State
    , deliveredCharts : DeliveredCharts.State
    , locVelocity : LocVelocity.State
    , churn : Churn.State
    , weightedBreakdownTable : WeightedBreakdownTable.State
    , reportTable : ReportTable.State
    , openPrsTable : OpenPrsTable.State
    , deliveredSummaryTable : DeliveredSummaryTable.State
    , moduleSummaryTable : ModuleSummaryTable.State
    , locVelocityTable : LocVelocityTable.State
    , themeToggle : ThemeToggle.State
    }


init : Flags -> ( AppModel, Cmd Msg )
init flags =
    ( { section = sectionFromString flags.section
      , report = Decode.modelFromRowsJson flags.rows
      , weights = Decode.decodeWeights flags.weights
      , legends = Decode.decodeLegends flags.legends
      , notices = Decode.decodeNotices flags.notices
      , charts = flags.charts
      , trend = MonthlyTrends.init
      , weightedBreakdown = WeightedBreakdown.init
      , deliveredCharts = DeliveredCharts.init
      , locVelocity = LocVelocity.init
      , churn = Churn.init
      , weightedBreakdownTable = WeightedBreakdownTable.init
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
    = TrendMsg MonthlyTrends.Msg
    | WeightedBreakdownMsg WeightedBreakdown.Msg
    | DeliveredChartsMsg DeliveredCharts.Msg
    | LocVelocityMsg LocVelocity.Msg
    | ChurnMsg Churn.Msg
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
        TrendMsg trendMsg ->
            ( { model | trend = MonthlyTrends.update trendMsg model.trend }, Cmd.none )

        WeightedBreakdownMsg weightedMsg ->
            ( { model | weightedBreakdown = WeightedBreakdown.update weightedMsg model.weightedBreakdown }, Cmd.none )

        DeliveredChartsMsg deliveredMsg ->
            ( { model | deliveredCharts = DeliveredCharts.update deliveredMsg model.deliveredCharts }, Cmd.none )

        LocVelocityMsg locVelocityMsg ->
            ( { model | locVelocity = LocVelocity.update locVelocityMsg model.locVelocity }, Cmd.none )

        ChurnMsg churnMsg ->
            let
                ( nextChurn, cmd ) =
                    Churn.update churnMsg model.churn
            in
            ( { model | churn = nextChurn }, Cmd.map ChurnMsg cmd )

        WeightedBreakdownTableMsg tableMsg ->
            let
                ( next, cmd ) =
                    WeightedBreakdownTable.update tableMsg model.weightedBreakdownTable
            in
            ( { model | weightedBreakdownTable = next }, Cmd.map WeightedBreakdownTableMsg cmd )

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
that every mount has one (`viewSection`), it only still earns its keep on
`DecodeError` (so a malformed payload still lands somewhere visible instead
of silently rendering nothing); a `Loaded` report renders only whichever
chart gallery `flags.section` asked for, not that debug text as well.
-}
view : AppModel -> Html Msg
view model =
    case model.report of
        Loaded rows ->
            viewSection model rows

        DecodeError _ ->
            Model.view model.report


viewSection : AppModel -> List Model.Row -> Html Msg
viewSection model rows =
    case model.section of
        MonthlyTrendsSection ->
            Html.map TrendMsg (MonthlyTrends.view model.trend rows)

        WeightedBreakdownSection ->
            Html.map WeightedBreakdownMsg (WeightedBreakdown.view model.weightedBreakdown rows)

        DeliveredChartsSection ->
            Html.map DeliveredChartsMsg (DeliveredCharts.view model.deliveredCharts rows)

        LocVelocitySection ->
            Html.map LocVelocityMsg (LocVelocity.view model.locVelocity rows)

        ChurnSection ->
            let
                legendColumns : List Legend.Column
                legendColumns =
                    model.legends |> Result.map .churn |> Result.withDefault []
            in
            Html.map ChurnMsg (Churn.view model.churn legendColumns rows)

        WeightedBreakdownTableSection ->
            let
                legendColumns : List Legend.Column
                legendColumns =
                    model.legends |> Result.map .weightedBreakdown |> Result.withDefault []

                orientationLines : List String
                orientationLines =
                    model.notices |> Result.map .weightedBreakdownOrientation |> Result.withDefault []
            in
            Html.map WeightedBreakdownTableMsg
                (WeightedBreakdownTable.view model.weightedBreakdownTable legendColumns orientationLines model.charts rows)

        ReportTableSection ->
            let
                legendColumns : List Legend.Column
                legendColumns =
                    model.legends |> Result.map .reportAndOpenPrs |> Result.withDefault []

                weightedLocNotices : List String
                weightedLocNotices =
                    model.notices |> Result.map .weightedLoc |> Result.withDefault []
            in
            Html.map ReportTableMsg (ReportTable.view model.reportTable legendColumns weightedLocNotices rows)

        OpenPrsTableSection ->
            Html.map OpenPrsTableMsg (OpenPrsTable.view model.openPrsTable rows)

        CoefficientsSection ->
            case model.weights of
                Ok w ->
                    Coefficients.view w

                Err err ->
                    text ("Failed to load coefficients: " ++ Json.Decode.errorToString err)

        DeliveredSummaryTableSection ->
            let
                legendColumns : List Legend.Column
                legendColumns =
                    model.legends |> Result.map .delivered |> Result.withDefault []
            in
            Html.map DeliveredSummaryTableMsg
                (DeliveredSummaryTable.view model.deliveredSummaryTable legendColumns model.charts rows)

        ModuleSummaryTableSection ->
            let
                legendColumns : List Legend.Column
                legendColumns =
                    model.legends |> Result.map .module_ |> Result.withDefault []
            in
            Html.map ModuleSummaryTableMsg (ModuleSummaryTable.view model.moduleSummaryTable legendColumns rows)

        LocVelocityTableSection ->
            let
                legendColumns : List Legend.Column
                legendColumns =
                    model.legends |> Result.map .locVelocity |> Result.withDefault []
            in
            Html.map LocVelocityTableMsg (LocVelocityTable.view model.locVelocityTable legendColumns model.charts rows)

        KpiStripSection ->
            KpiStrip.view rows

        ThemeToggleSection ->
            Html.map ThemeToggleMsg (ThemeToggle.view model.themeToggle)

        TocSection ->
            Toc.view rows
