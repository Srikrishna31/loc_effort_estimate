module Dashboard.Report exposing (Msg(..), State, init, load, snapshotDecoder, update, view)

import Generated.Types as GT
import Html exposing (Html)
import Html.Attributes as A
import Html.Events exposing (onClick)
import Http
import Json.Decode as D
import Modern.Activity as Activity
import Modern.Data as Data
import Modern.Filters as Filters
import Modern.Stats as Stats
import Modern.Ui as Ui
import Set


type alias Snapshot =
    { scannedAt : String
    , scope : Scope
    , report : Data.Report
    }


type alias Scope =
    { repos : List String
    , since : Maybe String
    , until : Maybe String
    , includesOpen : Bool
    }


type Page
    = Overview
    | People
    | Contributor String


type alias State =
    { snapshot : Maybe Snapshot
    , filters : Maybe Stats.Filters
    , loading : Bool
    , error : Maybe Http.Error
    , request : Int
    , page : Page
    , heat : Activity.Heat
    , order : Activity.PeopleOrder
    }


init : State
init =
    { snapshot = Nothing
    , filters = Nothing
    , loading = False
    , error = Nothing
    , request = 0
    , page = Overview
    , heat = Activity.Merges
    , order = Activity.Added
    }


type Msg
    = Loaded Int (Result Http.Error (Maybe Snapshot))
    | Navigate Page
    | Filter Stats.Filters
    | Heat Activity.Heat
    | Order Activity.PeopleOrder
    | Retry


snapshotDecoder : D.Decoder (Maybe Snapshot)
snapshotDecoder =
    D.nullable
        (D.field "version" D.int
            |> D.andThen
                (\version ->
                    if version == 1 then
                        D.map3 Snapshot
                            (D.field "scanned_at" D.string)
                            (D.field "scope"
                                (D.map4 Scope
                                    (D.field "repos" (D.list D.string))
                                    (D.field "since" (D.nullable D.string))
                                    (D.field "until" (D.nullable D.string))
                                    (D.field "includes_open" D.bool)
                                )
                            )
                            (D.field "rows" (D.map Data.fromRows (D.list GT.rowDecoder)))

                    else
                        D.fail "Unsupported report snapshot version"
                )
        )


load : State -> ( State, Cmd Msg )
load state =
    let
        request : Int
        request =
            state.request + 1
    in
    ( { state | loading = True, error = Nothing, request = request }
    , Http.get { url = "/api/report", expect = Http.expectJson (Loaded request) snapshotDecoder }
    )


update : Msg -> State -> ( State, Cmd Msg )
update msg state =
    case msg of
        Loaded request result ->
            if request /= state.request then
                ( state, Cmd.none )

            else
                case result of
                    Err error ->
                        ( { state | loading = False, error = Just error }, Cmd.none )

                    Ok snapshot ->
                        let
                            unchanged : Bool
                            unchanged =
                                Maybe.map .scannedAt snapshot == Maybe.map .scannedAt state.snapshot

                            next : State
                            next =
                                { state | snapshot = snapshot, loading = False, error = Nothing }
                        in
                        if unchanged then
                            ( next, Cmd.none )

                        else
                            ( { next
                                | filters = Maybe.map (.report >> Stats.allFilters) snapshot
                                , page =
                                    case state.page of
                                        Contributor name ->
                                            if Maybe.map (.report >> .users >> List.member name) snapshot == Just True then
                                                state.page

                                            else
                                                People

                                        _ ->
                                            state.page
                              }
                            , Cmd.none
                            )

        Navigate page ->
            ( { state | page = page }, Cmd.none )

        Filter filters ->
            let
                page : Page
                page =
                    case state.page of
                        Contributor name ->
                            if Set.member name filters.users then
                                state.page

                            else
                                People

                        _ ->
                            state.page
            in
            ( { state | filters = Just filters, page = page }, Cmd.none )

        Heat heat ->
            ( { state | heat = heat }, Cmd.none )

        Order order ->
            ( { state | order = order }, Cmd.none )

        Retry ->
            load state


view : State -> Html Msg
view state =
    Html.div [ A.class "hosted-report" ]
        [ case state.error of
            Just error ->
                Html.div [ A.class "callout warn", A.attribute "role" "alert" ]
                    [ Html.p []
                        [ Html.text
                            (case error of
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
        , if state.loading then
            Html.p [ A.class "muted", A.attribute "role" "status" ] [ Html.text "Loading report snapshot…" ]

          else
            Html.text ""
        , case state.snapshot of
            Just snapshot ->
                viewSnapshot state snapshot

            Nothing ->
                if state.loading || state.error /= Nothing then
                    Html.text ""

                else
                    Ui.card 12 "No report snapshot yet" "Run a refresh from the Board to generate the report." [ Html.a [ A.href "/" ] [ Html.text "Go to Board →" ] ]
        ]


viewSnapshot : State -> Snapshot -> Html Msg
viewSnapshot state snapshot =
    let
        report : Data.Report
        report =
            snapshot.report

        filters : Stats.Filters
        filters =
            Maybe.withDefault (Stats.allFilters report) state.filters

        nav : Activity.Navigation Msg
        nav =
            { people = Navigate People
            , person = Navigate << Contributor
            , pullRequests = Nothing
            , openBoard = Just "/"
            , includesOpen = snapshot.scope.includesOpen
            , effort = Nothing
            , modules = Nothing
            , prLink = prLink
            }

        scope : Scope
        scope =
            snapshot.scope

        repos : String
        repos =
            if List.isEmpty scope.repos then
                "None"

            else
                String.join ", " scope.repos

        tab : String -> Page -> Bool -> Html Msg
        tab label page active =
            Html.button
                [ A.type_ "button"
                , A.attribute "aria-pressed"
                    (if active then
                        "true"

                     else
                        "false"
                    )
                , onClick (Navigate page)
                ]
                [ Html.text label ]
    in
    Html.div []
        [ Html.div [ A.class "hosted-report-context callout" ]
            [ Html.strong [] [ Html.text "Last full scan: " ]
            , Html.time [ A.attribute "datetime" snapshot.scannedAt ] [ Html.text (utcLabel snapshot.scannedAt) ]
            , Html.div [] [ Html.text ("Repositories: " ++ repos) ]
            , Html.div [] [ Html.text ("Scan date bounds: " ++ boundsLabel scope) ]
            , if scope.includesOpen then
                Html.text ""

              else
                Html.div [] [ Html.text "This scan excluded open pull requests." ]
            ]
        , Html.div [ A.class "hosted-report-controls" ]
            [ Html.nav [ A.class "seg", A.attribute "aria-label" "Report pages" ]
                [ tab "Overview" Overview (state.page == Overview)
                , tab "People" People (state.page /= Overview)
                ]
            , if List.isEmpty report.prs then
                Html.text ""

              else
                Filters.view Filter filters report
            ]
        , if List.isEmpty report.prs then
            Html.p [ A.class "card empty" ] [ Html.text "No pull requests matched this scan." ]

          else
            case state.page of
                Overview ->
                    Activity.overview nav filters report

                People ->
                    Activity.people nav state.heat Heat state.order Order filters report

                Contributor name ->
                    Html.div []
                        [ Html.div [ A.class "crumbs" ] [ Ui.action "← Back to People" (Navigate People) ]
                        , Activity.person nav filters report name
                        ]
        ]


boundsLabel : Scope -> String
boundsLabel scope =
    case ( scope.since, scope.until ) of
        ( Nothing, Nothing ) ->
            "None"

        ( since, until ) ->
            Maybe.withDefault "No lower bound" (Maybe.map utcLabel since)
                ++ " to "
                ++ Maybe.withDefault "no upper bound" (Maybe.map utcLabel until)


utcLabel : String -> String
utcLabel timestamp =
    String.replace "T" " " (String.left 19 timestamp) ++ " UTC"


prLink : Data.Pr -> Html Msg
prLink pr =
    let
        label : String
        label =
            pr.repo ++ " #" ++ String.fromInt pr.id ++ " " ++ pr.title
    in
    case pr.url of
        Just url ->
            Html.a [ A.href url, A.target "_blank", A.rel "noopener noreferrer" ] [ Html.text label ]

        Nothing ->
            Html.text label
