port module ReportApp exposing (main)

{-| Offline entry point. The dashboard uses the same viewer with an HTTP
snapshot; this wrapper only reads the embedded payload and handles chrome.
-}

import Browser
import Html exposing (Html, div, h2, p, text)
import Html.Attributes as A
import Modern.PageData as PageData
import Modern.Shell as Shell
import Modern.Theme as Theme exposing (Theme)
import Modern.Viewer as Viewer


port persist : { key : String, value : Maybe String } -> Cmd msg


port storageResult : ({ key : String, value : Maybe String, ok : Bool } -> msg) -> Sub msg


type alias Flags =
    { pageData : String
    , savedTheme : Maybe String
    , savedWeights : Maybe String
    , systemDark : Bool
    }


type alias Model =
    { viewer : Result String Viewer.Model
    , theme : Theme
    , collapsed : Bool
    }


type Msg
    = ViewerMsg Viewer.Msg
    | ToggleTheme
    | ToggleSidebar


main : Program Flags Model Msg
main =
    Browser.element
        { init = init
        , update = update
        , view = view
        , subscriptions = subscriptions
        }


init : Flags -> ( Model, Cmd Msg )
init flags =
    ( { viewer = PageData.decode flags.pageData |> Result.map (Viewer.init flags.savedWeights)
      , theme = Theme.initial flags.savedTheme flags.systemDark
      , collapsed = False
      }
    , Cmd.none
    )


update : Msg -> Model -> ( Model, Cmd Msg )
update msg model =
    case msg of
        ToggleTheme ->
            let
                theme =
                    Theme.toggle model.theme
            in
            ( { model | theme = theme }, persist { key = Theme.storageKey, value = Just (Theme.toString theme) } )

        ToggleSidebar ->
            ( { model | collapsed = not model.collapsed }, Cmd.none )

        ViewerMsg child ->
            case model.viewer of
                Ok viewer ->
                    let
                        ( next, cmd ) =
                            Viewer.update persist child viewer
                    in
                    ( { model | viewer = Ok next }, Cmd.map ViewerMsg cmd )

                Err _ ->
                    ( model, Cmd.none )


subscriptions : Model -> Sub Msg
subscriptions model =
    case model.viewer of
        Ok viewer ->
            Sub.batch
                [ Sub.map ViewerMsg (Viewer.keyboard viewer)
                , storageResult (ViewerMsg << Viewer.Stored)
                ]

        Err _ ->
            Sub.none


view : Model -> Html Msg
view model =
    Shell.root model.theme
        (case model.viewer of
            Ok viewer ->
                [ Shell.view
                    { title = "LOC Report"
                    , subtitle = String.join ", " viewer.data.report.repos
                    , navLabel = "Report sections"
                    , groups = Viewer.navGroups ViewerMsg viewer
                    , theme = model.theme
                    , toggleTheme = ToggleTheme
                    , collapsed = model.collapsed
                    , toggleSidebar = ToggleSidebar
                    }
                    (if Viewer.modalOpen viewer then
                        [ A.attribute "inert" "" ]

                     else
                        []
                    )
                    { controls = Html.map ViewerMsg (Viewer.controls viewer)
                    , actions = List.map (Html.map ViewerMsg) (Viewer.actions viewer)
                    , body = Viewer.layout ViewerMsg Nothing [ Viewer.snapshotContext Nothing viewer.data ] viewer
                    }
                , Viewer.overlay ViewerMsg { hosted = False, fileStatus = text "" } viewer
                ]

            Err error ->
                [ div [ A.class "fatal card" ]
                    [ h2 [] [ text "This report could not be loaded" ]
                    , p [ A.class "muted" ] [ text "The embedded report data did not match what this viewer expects. Regenerate the report with the same tool version, or open it with --html-ui legacy." ]
                    , Html.pre [] [ text error ]
                    ]
                ]
        )
