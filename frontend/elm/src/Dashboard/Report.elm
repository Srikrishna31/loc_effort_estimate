module Dashboard.Report exposing (Msg(..), State, init, load, overlay, snapshotDecoder, update, view)

{-| Loads a published report without losing the previous one while a
refresh is underway. All report navigation and interactions are shared
with the offline viewer.
-}

import Dict exposing (Dict)
import Html exposing (Html)
import Html.Attributes as A
import Html.Events exposing (onClick)
import Http
import Json.Decode as D
import Modern.PageData as PageData exposing (PageData)
import Modern.SourceReview as SourceReview
import Modern.Ui as Ui
import Modern.Viewer as Viewer
import Set
import Url
import Url.Builder


type alias State =
    { viewer : Maybe Viewer.Model
    , savedWeights : Maybe String
    , loading : Bool
    , error : Maybe Http.Error
    , request : Int
    , fileReviews : Dict ( String, Int ) FileReviewStatus
    }


init : Maybe String -> State
init savedWeights =
    { viewer = Nothing, savedWeights = savedWeights, loading = False, error = Nothing, request = 0, fileReviews = Dict.empty }


type FileReviewStatus
    = Fetching
    | Ready
    | Failed Http.Error


type Msg
    = Loaded Int (Result Http.Error (Maybe PageData))
    | ViewerMsg Viewer.Msg
    | Retry
    | RetryFileReview
    | FileReviewLoaded String ( String, Int ) (Result Http.Error (Dict String SourceReview.File))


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
                        let
                            next =
                                Maybe.map (viewerFor state) data

                            reviews =
                                if Maybe.andThen (.data >> .snapshot) next == Maybe.andThen (.data >> .snapshot) state.viewer then
                                    state.fileReviews

                                else
                                    Dict.empty
                        in
                        ( { state | viewer = next, loading = False, error = Nothing, fileReviews = reviews }, Cmd.none )

        ViewerMsg child ->
            case state.viewer of
                Just viewer ->
                    let
                        ( next, cmd ) =
                            Viewer.update persist child viewer
                    in
                    case child of
                        Viewer.SelectFile (Just _) ->
                            let
                                ( updated, fetch ) =
                                    requestFileReview False { state | viewer = Just next }
                            in
                            ( updated, Cmd.batch [ Cmd.map ViewerMsg cmd, fetch ] )

                        _ ->
                            ( { state | viewer = Just next }, Cmd.map ViewerMsg cmd )

                Nothing ->
                    ( state, Cmd.none )

        Retry ->
            load state

        RetryFileReview ->
            requestFileReview True state

        FileReviewLoaded scan key result ->
            case state.viewer of
                Just viewer ->
                    if Maybe.map .scannedAt viewer.data.snapshot /= Just scan then
                        ( state, Cmd.none )

                    else
                        case result of
                            Err error ->
                                ( { state | fileReviews = Dict.insert key (Failed error) state.fileReviews }, Cmd.none )

                            Ok files ->
                                let
                                    next =
                                        Viewer.addFileReview key files viewer

                                    ( selected, cmd ) =
                                        case Viewer.selectedFile viewer of
                                            Just ( selectedKey, path ) ->
                                                if selectedKey == key && Dict.member path files then
                                                    Viewer.update persist (Viewer.SelectFile (Just path)) next

                                                else
                                                    ( next, Cmd.none )

                                            Nothing ->
                                                ( next, Cmd.none )
                                in
                                ( { state | viewer = Just selected, fileReviews = Dict.insert key Ready state.fileReviews }
                                , Cmd.map ViewerMsg cmd
                                )

                Nothing ->
                    ( state, Cmd.none )


requestFileReview : Bool -> State -> ( State, Cmd Msg )
requestFileReview retry state =
    case state.viewer |> Maybe.andThen (\viewer -> Maybe.map2 Tuple.pair (Viewer.selectedFile viewer) viewer.data.snapshot) of
        Just ( ( key, _ ), snapshot ) ->
            let
                available =
                    state.viewer |> Maybe.map (.data >> .fileReview >> Set.member key) |> Maybe.withDefault False

                fetch =
                    case Dict.get key state.fileReviews of
                        Nothing ->
                            True

                        Just (Failed _) ->
                            retry

                        _ ->
                            False
            in
            if available && fetch then
                ( { state | fileReviews = Dict.insert key Fetching state.fileReviews }
                , Http.get
                    { url =
                        Url.Builder.absolute [ "api", "report", "file-review" ]
                            [ Url.Builder.string "scan" snapshot.scannedAt
                            , Url.Builder.string "repo" (Tuple.first key)
                            , Url.Builder.int "pr_id" (Tuple.second key)
                            ]
                    , expect = Http.expectJson (FileReviewLoaded snapshot.scannedAt key) SourceReview.filesDecoder
                    }
                )

            else
                ( state, Cmd.none )

        Nothing ->
            ( state, Cmd.none )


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


overlay : (Msg -> msg) -> State -> Html msg
overlay lift state =
    case state.viewer of
        Just viewer ->
            let
                status =
                    case Viewer.selectedFile viewer |> Maybe.andThen (\( key, _ ) -> Dict.get key state.fileReviews) of
                        Just Fetching ->
                            Html.p [ A.attribute "role" "status" ] [ Html.text "Loading line-level effort details…" ]

                        Just Ready ->
                            Html.p [ A.class "muted" ] [ Html.text "No matched diff lines are available for this file. The original scored ranges are shown below when available." ]

                        Just (Failed (Http.BadStatus 409)) ->
                            Html.p [ A.class "callout warn", A.attribute "role" "alert" ] [ Html.text "The published scan or PR diff has changed. Refresh the dashboard to review matching lines." ]

                        Just (Failed _) ->
                            Html.div [ A.class "callout warn", A.attribute "role" "alert" ]
                                [ Html.p [] [ Html.text "Could not load line-level effort details. The original ranges are still available below." ]
                                , Html.button [ A.class "btn", A.type_ "button", onClick (lift RetryFileReview) ] [ Html.text "Retry file review" ]
                                ]

                        Nothing ->
                            Html.text ""
            in
            Viewer.overlay (lift << ViewerMsg) { hosted = True, fileStatus = status } viewer

        Nothing ->
            Html.text ""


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
