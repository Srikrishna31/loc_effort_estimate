module Dashboard.Scan exposing (Msg(..), State, init, statusDecoder, subscriptions, update, view)

{-| The dashboard observes the server's scan on every page, even if the
scan was started in another tab. Only the Board can request a new one.
-}

import Html exposing (Html)
import Html.Attributes as A
import Html.Events exposing (onClick)
import Http
import Json.Decode as D
import Modern.Format as Format
import Process
import Task
import Time


type alias State =
    { phase : Phase
    , generation : Int
    , finishedAt : Maybe String
    , finishedAtUnix : Maybe Int
    , nextScanAtUnix : Maybe Int
    , now : Maybe Int
    , startError : Maybe String
    , disconnected : Bool
    }


type Phase
    = Checking
    | Idle
    | Starting
    | Running (Maybe Progress)
    | Succeeded (Maybe Int)
    | Failed String


type alias Progress =
    { phase : String
    , completed : Int
    , total : Int
    }


type alias Status =
    { running : Bool
    , progress : Maybe Progress
    , finishedAt : Maybe String
    , lastResult : Maybe String
    , lastPrCount : Maybe Int
    , lastError : Maybe String
    , finishedAtUnix : Maybe Int
    , nextScanAtUnix : Maybe Int
    }


type Msg
    = Start
    | Started (Result String ())
    | Poll Int
    | StatusReceived Int (Result Http.Error Status)
    | Tick Time.Posix


init : ( State, Cmd Msg )
init =
    ( { phase = Checking
      , generation = 0
      , finishedAt = Nothing
      , finishedAtUnix = Nothing
      , nextScanAtUnix = Nothing
      , now = Nothing
      , startError = Nothing
      , disconnected = False
      }
    , requestStatus 0
    )


statusDecoder : D.Decoder Status
statusDecoder =
    D.map8 Status
        (D.field "running" D.bool)
        (D.maybe
            (D.field "progress"
                (D.map3 Progress
                    (D.field "phase" D.string)
                    (D.field "completed_repository_passes" D.int)
                    (D.field "total_repository_passes" D.int)
                )
            )
        )
        (D.field "finished_at" (D.nullable D.string))
        (D.field "last_result" (D.nullable D.string))
        (D.field "last_pr_count" (D.nullable D.int))
        (D.field "last_error" (D.nullable D.string))
        (D.maybe (D.field "finished_at_unix" D.int))
        (D.maybe (D.field "next_scan_at_unix" D.int))


requestStatus : Int -> Cmd Msg
requestStatus generation =
    Http.request
        { method = "GET"
        , headers = []
        , url = "/api/scan/status"
        , body = Http.emptyBody
        , expect = Http.expectJson (StatusReceived generation) statusDecoder
        , timeout = Just 8000
        , tracker = Nothing
        }


requestStart : Cmd Msg
requestStart =
    Http.request
        { method = "POST"
        , headers = []
        , url = "/api/scan"
        , body = Http.emptyBody
        , expect =
            Http.expectStringResponse Started
                (\response ->
                    case response of
                        Http.GoodStatus_ _ _ ->
                            Ok ()

                        Http.BadStatus_ meta body ->
                            if meta.statusCode == 409 then
                                -- A scan started elsewhere since our last poll.
                                Ok ()

                            else
                                Err ("HTTP " ++ String.fromInt meta.statusCode ++ ": " ++ body)

                        Http.BadUrl_ url ->
                            Err ("Invalid scan URL: " ++ url)

                        Http.Timeout_ ->
                            Err "The request timed out."

                        Http.NetworkError_ ->
                            Err "Could not reach the server."
                )
        , timeout = Just 8000
        , tracker = Nothing
        }


isActive : Phase -> Bool
isActive phase =
    case phase of
        Starting ->
            True

        Running _ ->
            True

        _ ->
            False


pollAgain : State -> Cmd Msg
pollAgain state =
    Process.sleep
        (if isActive state.phase then
            1000

         else
            5000
        )
        |> Task.perform (\_ -> Poll state.generation)


{-| The `Bool` tells the dashboard to refetch its data after a newly
successful scan. Each response schedules the next poll so requests don't
overlap. Starting a scan invalidates any idle poll already in flight.
-}
update : Msg -> State -> ( State, Cmd Msg, Bool )
update msg state =
    case msg of
        Tick instant ->
            ( { state | now = Just (Time.posixToMillis instant // 1000) }, Cmd.none, False )

        Start ->
            if isActive state.phase then
                ( state, Cmd.none, False )

            else
                ( { state | phase = Starting, generation = state.generation + 1, startError = Nothing, disconnected = False }
                , requestStart
                , False
                )

        Started result ->
            let
                next : State
                next =
                    case result of
                        Ok () ->
                            { state | phase = Running Nothing }

                        Err error ->
                            { state | phase = Idle, startError = Just error }
            in
            ( next, requestStatus next.generation, False )

        Poll generation ->
            if generation == state.generation then
                ( state, requestStatus generation, False )

            else
                ( state, Cmd.none, False )

        StatusReceived generation result ->
            if generation /= state.generation then
                ( state, Cmd.none, False )

            else
                case result of
                    Err _ ->
                        let
                            next : State
                            next =
                                { state
                                    | disconnected = True
                                    , phase =
                                        if state.phase == Checking then
                                            Idle

                                        else
                                            state.phase
                                }
                        in
                        ( next, pollAgain next, False )

                    Ok status ->
                        let
                            next : State
                            next =
                                { state
                                    | phase = phaseFromStatus status
                                    , finishedAt = status.finishedAt
                                    , finishedAtUnix = status.finishedAtUnix
                                    , nextScanAtUnix = status.nextScanAtUnix
                                    , disconnected = False
                                    , startError =
                                        if status.running || status.finishedAt /= state.finishedAt then
                                            Nothing

                                        else
                                            state.startError
                                }

                            refresh : Bool
                            refresh =
                                not status.running
                                    && status.lastResult
                                    == Just "ok"
                                    && status.finishedAt
                                    /= state.finishedAt
                        in
                        ( next, pollAgain next, refresh )


phaseFromStatus : Status -> Phase
phaseFromStatus status =
    if status.running then
        Running status.progress

    else
        case status.lastResult of
            Just "ok" ->
                Succeeded status.lastPrCount

            Just "error" ->
                Failed (Maybe.withDefault "Unknown error." status.lastError)

            _ ->
                Idle


subscriptions : Sub Msg
subscriptions =
    Time.every 1000 Tick


duration : Int -> String
duration seconds =
    if seconds < 60 then
        String.fromInt seconds ++ "s"

    else if seconds < 3600 then
        String.fromInt (seconds // 60) ++ "m " ++ String.fromInt (modBy 60 seconds) ++ "s"

    else
        String.fromInt (seconds // 3600) ++ "h " ++ String.fromInt (modBy 60 (seconds // 60)) ++ "m"


view : Bool -> State -> Html Msg
view canStart state =
    let
        ago =
            Maybe.map2 (\now finished -> " · " ++ duration (max 0 (now - finished)) ++ " ago") state.now state.finishedAtUnix
                |> Maybe.withDefault ""

        next =
            Maybe.map2 (\now scheduled -> "Next scheduled scan in " ++ duration (max 0 (scheduled - now))) state.now state.nextScanAtUnix
    in
    Html.div [ A.class "dashboard-scan no-print", A.attribute "aria-label" "Scan status", A.attribute "role" "region" ]
        ((if canStart then
            [ Html.button [ A.type_ "button", A.class "btn primary", A.disabled (isActive state.phase || state.phase == Checking), onClick Start ] [ Html.text "Refresh" ] ]

          else
            []
         )
            ++ viewPhase ago state.phase
            ++ (case next of
                    Just countdown ->
                        [ Html.p [ A.class "muted" ] [ Html.text countdown ] ]

                    Nothing ->
                        []
               )
            ++ (if state.disconnected then
                    [ Html.p [ A.class "muted", A.attribute "role" "status" ] [ Html.text "Scan status unavailable. Retrying…" ] ]

                else
                    []
               )
            ++ (case state.startError of
                    Just error ->
                        [ Html.p [ A.class "callout warn", A.attribute "role" "alert" ] [ Html.text ("Could not start scan: " ++ error) ] ]

                    Nothing ->
                        []
               )
        )


viewPhase : String -> Phase -> List (Html Msg)
viewPhase ago phase =
    case phase of
        Checking ->
            [ Html.p [] [ Html.text "Checking scan status…" ] ]

        Idle ->
            [ Html.p [] [ Html.text "No scans completed yet." ] ]

        Starting ->
            [ viewProgress "Starting scan…" Nothing ]

        Running progress ->
            [ case progress of
                Nothing ->
                    viewProgress "Scan in progress…" Nothing

                Just p ->
                    case p.phase of
                        "preparing" ->
                            viewProgress "Preparing scan…" Nothing

                        "merged_closed" ->
                            viewProgress "Scanning merged and closed pull requests…" (Just p)

                        "copy_detection" ->
                            viewProgress "Verifying historical copies…" Nothing

                        "building_history" ->
                            viewProgress "Preparing history…" Nothing

                        "open" ->
                            viewProgress "Scanning open pull requests…" (Just p)

                        "saving" ->
                            viewProgress "Saving scan results…" Nothing

                        _ ->
                            viewProgress "Scan in progress…" Nothing
            ]

        Succeeded count ->
            let
                description =
                    case count of
                        Just n ->
                            "Scan complete. " ++ Format.int n ++ " pull requests saved."

                        Nothing ->
                            "Scan complete."
            in
            [ Html.p []
                [ Html.span [ A.attribute "role" "status" ] [ Html.text description ], Html.text ago ]
            ]

        Failed error ->
            [ Html.p [ A.class "callout warn" ]
                [ Html.span [ A.attribute "role" "alert" ] [ Html.text ("Last scan failed: " ++ error) ], Html.text ago ]
            ]


viewProgress : String -> Maybe Progress -> Html Msg
viewProgress label progress =
    let
        knownTotal : Progress -> Maybe Progress
        knownTotal p =
            if p.total > 0 then
                Just p

            else
                Nothing

        ( description, barAttrs ) =
            case Maybe.andThen knownTotal progress of
                Just p ->
                    ( label ++ " " ++ Format.int p.completed ++ " of " ++ Format.int p.total ++ " repository passes complete."
                    , [ A.attribute "max" (String.fromInt p.total), A.attribute "value" (String.fromInt p.completed) ]
                    )

                Nothing ->
                    ( label, [] )
    in
    Html.div [ A.class "scan-progress" ]
        [ Html.p [ A.attribute "role" "status" ] [ Html.text description ]
        , Html.node "progress" (A.attribute "aria-label" label :: barAttrs) []
        ]
