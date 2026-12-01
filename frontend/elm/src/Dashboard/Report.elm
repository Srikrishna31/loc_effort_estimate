module Dashboard.Report exposing (Msg(..), State, init, load, snapshotDecoder, update, view)

{-| Loads a published report without losing the previous one while a
refresh is underway. All report navigation and interactions are shared
with the offline viewer.
-}

import Html exposing (Html)
import Html.Attributes as A
import Html.Events exposing (onClick)
import Http
import Json.Decode as D
import Modern.PageData as PageData exposing (PageData)
import Modern.Ui as Ui
import Modern.Viewer as Viewer
import Url


type alias State =
    { viewer : Maybe Viewer.Model
    , savedWeights : Maybe String
    , loading : Bool
    , error : Maybe Http.Error
    , request : Int
    }


init : Maybe String -> State
init savedWeights =
    { viewer = Nothing, savedWeights = savedWeights, loading = False, error = Nothing, request = 0 }


type Msg
    = Loaded Int (Result Http.Error (Maybe PageData))
    | ViewerMsg Viewer.Msg
    | Retry


snapshotDecoder : D.Decoder (Maybe PageData)
snapshotDecoder =
    D.nullable
        (D.field "version" D.int
            |> D.andThen
                (\version ->
                    if version == 1 then
                        PageData.decoder
                            |> D.andThen
                                (\data ->
                                    case data.snapshot of
                                        Just _ ->
                                            D.succeed data

                                        Nothing ->
                                            D.fail "Missing report snapshot metadata"
                                )

                    else
                        D.fail "Unsupported report snapshot version"
                )
        )


load : State -> ( State, Cmd Msg )
load state =
    let
        request =
            state.request + 1
    in
    ( { state | loading = True, error = Nothing, request = request }
    , Http.get { url = "/api/report", expect = Http.expectJson (Loaded request) snapshotDecoder }
    )


update : ({ key : String, value : Maybe String } -> Cmd Viewer.Msg) -> Msg -> State -> ( State, Cmd Msg )
update persist msg state =
    case msg of
        Loaded request result ->
            if request /= state.request then
                ( state, Cmd.none )

            else
                case result of
                    Err error ->
                        ( { state | loading = False, error = Just error }, Cmd.none )

                    Ok data ->
                        ( { state | viewer = Maybe.map (viewerFor state) data, loading = False, error = Nothing }, Cmd.none )

        ViewerMsg child ->
            case state.viewer of
                Just viewer ->
                    let
                        ( next, cmd ) =
                            Viewer.update persist child viewer
                    in
                    ( { state | viewer = Just next }, Cmd.map ViewerMsg cmd )

                Nothing ->
                    ( state, Cmd.none )

        Retry ->
            load state


viewerFor : State -> PageData -> Viewer.Model
viewerFor state data =
    case state.viewer of
        Just previous ->
            if Maybe.map .scannedAt previous.data.snapshot == Maybe.map .scannedAt data.snapshot then
                previous

            else
                Viewer.replaceData data previous

        Nothing ->
            Viewer.init state.savedWeights data


view : (Msg -> msg) -> List (Html msg) -> State -> Html msg
view lift before state =
    let
        messages =
            before
                ++ [ Html.map lift (viewError state.error)
                   , if state.loading then
                        Html.p [ A.class "muted", A.attribute "role" "status" ] [ Html.text "Loading report snapshot…" ]

                     else
                        Html.text ""
                   ]
    in
    case state.viewer of
        Just viewer ->
            let
                download =
                    viewer.data.snapshot
                        |> Maybe.map (\s -> "/report/download?scan=" ++ Url.percentEncode s.scannedAt)
            in
            Viewer.layout (lift << ViewerMsg)
                (Just "/")
                (messages ++ [ Viewer.snapshotContext download viewer.data ])
                viewer

        Nothing ->
            Html.main_ [ A.class "main" ]
                (messages
                    ++ [ Ui.heading "Report" "Read-only analytics from the last successful full scan."
                       , if state.loading || state.error /= Nothing then
                            Html.text ""

                         else
                            Ui.card 12 "No report snapshot yet" "Run a refresh from the Board to generate the report." [ Html.a [ A.href "/" ] [ Html.text "Go to Board →" ] ]
                       ]
                )


viewError : Maybe Http.Error -> Html Msg
viewError error =
    case error of
        Just reason ->
            Html.div [ A.class "callout warn", A.attribute "role" "alert" ]
                [ Html.p []
                    [ Html.text
                        (case reason of
                            Http.BadStatus 401 ->
                                "The report requires dashboard authorization."

                            Http.BadBody _ ->
                                "This report snapshot cannot be read. Run a refresh from the Board to regenerate it."

                            _ ->
                                "Could not load the latest report snapshot."
                        )
                    ]
                , Html.button [ A.type_ "button", A.class "btn", onClick Retry ] [ Html.text "Retry" ]
                ]

        Nothing ->
            Html.text ""
