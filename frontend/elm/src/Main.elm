module Main exposing (AppModel, Msg, init, main, view)

{-| Phase 3's real entry point (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`),
replacing Phase 0's toolchain-proof `Browser.sandbox` click counter.

Flags are the same flat JSON array of `Row` that `--format json` emits
(`Decode.decodeRows`'s own doc comment), handed in by whatever HTML page
mounts `templates/shared/app.js` (see `webtemplates.rs`'s `ElmAppMount`).
`Browser.element` (not `sandbox`) because the Monthly Trends chart has its
own interaction state (`MonthlyTrends.State`/hover tracking) that a `Msg`
must flow through -- a plain sandbox has no `Cmd`/subscriptions, but it
still has `update`, which is all a chart hover needs; no HTTP or ports are
involved anywhere in this app yet.

-}

import Browser
import Decode
import Html exposing (Html, div)
import Model exposing (Model(..))
import MonthlyTrends


main : Program String AppModel Msg
main =
    Browser.element
        { init = init
        , update = update
        , view = view
        , subscriptions = \_ -> Sub.none
        }


type alias AppModel =
    { report : Model
    , trend : MonthlyTrends.State
    }


init : String -> ( AppModel, Cmd Msg )
init rowsJson =
    ( { report = Decode.modelFromRowsJson rowsJson
      , trend = MonthlyTrends.init
      }
    , Cmd.none
    )


type Msg
    = TrendMsg MonthlyTrends.Msg


update : Msg -> AppModel -> ( AppModel, Cmd Msg )
update msg model =
    case msg of
        TrendMsg trendMsg ->
            ( { model | trend = MonthlyTrends.update trendMsg model.trend }, Cmd.none )


{-| `Model.view` renders the `DecodeError`/row-count fallback in both
branches (dropping `ReviewConfig.elm`'s "unused until Phase 3 wires a real
section into it" exemption); the `Loaded` branch additionally mounts the
real Monthly Trends chart underneath it.
-}
view : AppModel -> Html Msg
view model =
    case model.report of
        Loaded rows ->
            div []
                [ Model.view model.report
                , Html.map TrendMsg (MonthlyTrends.view model.trend rows)
                ]

        DecodeError _ ->
            Model.view model.report
