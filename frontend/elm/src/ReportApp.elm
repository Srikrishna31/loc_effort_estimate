port module ReportApp exposing (Flags, Model, Msg, init, main, update, view)

{-| Entry point of the modern report UI (`--html-ui modern`, the default;
see `MODERN_HTML_UI_PLAN.md`). Compiled to `templates/shared/report_app.js`
and started by `templates/shared/report_mount.js` into `#report-root`.

The legacy UI (`Main.elm`) is a separate program and shares only the
payload decoders with this one.

JavaScript is limited to the mount script: everything here is Elm, and the
one port, `persist`, only writes browser `localStorage` entries (the
remembered theme, and later the saved what-if weights).

-}

import Browser
import Html exposing (Html, button, div, h1, h2, header, main_, nav, p, span, text)
import Html.Attributes as HA
import Html.Events exposing (onClick)
import Modern.Icon as Icon exposing (Icon)
import Modern.PageData as PageData exposing (PageData)
import Modern.Route as Route exposing (Route(..), Section(..))
import Modern.Theme as Theme exposing (Theme)


{-| Writes (`Just`) or removes (`Nothing`) one `localStorage` entry --
served by `report_mount.js`.
-}
port persist : { key : String, value : Maybe String } -> Cmd msg


main : Program Flags Model Msg
main =
    Browser.element
        { init = init
        , update = update
        , view = view
        , subscriptions = \_ -> Sub.none
        }


{-| `pageData` is the raw `#page-data` text; the rest are browser-side
preferences `report_mount.js` reads (each `Nothing` when unset or when
storage is unavailable).
-}
type alias Flags =
    { pageData : String
    , savedTheme : Maybe String
    , savedWeights : Maybe String
    , systemDark : Bool
    }


type alias Model =
    { data : Result String PageData
    , theme : Theme
    , route : Route
    , history : List Route
    , sidebarCollapsed : Bool
    }


init : Flags -> ( Model, Cmd Msg )
init flags =
    ( { data = PageData.decode flags.pageData
      , theme = Theme.initial flags.savedTheme flags.systemDark
      , route = Overview
      , history = []
      , sidebarCollapsed = False
      }
    , Cmd.none
    )


type Msg
    = Navigate Route
    | Back
    | ToggleTheme
    | ToggleSidebar


{-| How many routes Back can step through.
-}
historyLimit : Int
historyLimit =
    50


update : Msg -> Model -> ( Model, Cmd Msg )
update msg model =
    case msg of
        Navigate route ->
            if route == model.route then
                ( model, Cmd.none )

            else
                ( { model | route = route, history = List.take historyLimit (model.route :: model.history) }
                , Cmd.none
                )

        Back ->
            case model.history of
                previous :: rest ->
                    ( { model | route = previous, history = rest }, Cmd.none )

                [] ->
                    ( model, Cmd.none )

        ToggleTheme ->
            let
                next : Theme
                next =
                    Theme.toggle model.theme
            in
            ( { model | theme = next }
            , persist { key = Theme.storageKey, value = Just (Theme.toString next) }
            )

        ToggleSidebar ->
            ( { model | sidebarCollapsed = not model.sidebarCollapsed }, Cmd.none )



-- VIEW


view : Model -> Html Msg
view model =
    div [ HA.class "app", HA.attribute "data-theme" (Theme.toString model.theme) ]
        [ case model.data of
            Ok data ->
                viewShell model data

            Err error ->
                viewFatal error
        ]


viewFatal : String -> Html Msg
viewFatal error =
    div [ HA.class "fatal card" ]
        [ h2 [] [ text "This report could not be loaded" ]
        , p [ HA.class "muted" ] [ text "The embedded report data did not match what this viewer expects. Regenerate the report with the same tool version, or open it with --html-ui legacy." ]
        , Html.pre [] [ text error ]
        ]


viewShell : Model -> PageData -> Html Msg
viewShell model data =
    div
        [ HA.classList [ ( "shell", True ), ( "collapsed", model.sidebarCollapsed ) ] ]
        [ viewTopBar model
        , viewSidebar model
        , main_ [ HA.class "main" ] [ viewPage model data ]
        ]


viewTopBar : Model -> Html Msg
viewTopBar model =
    header [ HA.class "topbar" ]
        [ div [ HA.class "brand" ]
            [ div [ HA.class "brand-mark" ] []
            , div [ HA.class "brand-text" ] [ h1 [] [ text "LOC Report" ] ]
            ]
        , div [ HA.class "filters" ] []
        , div [ HA.class "top-actions" ]
            [ iconButton
                (case model.theme of
                    Theme.Dark ->
                        Icon.sun

                    Theme.Light ->
                        Icon.moon
                )
                "Toggle light/dark theme"
                ToggleTheme
            ]
        ]


iconButton : Icon -> String -> msg -> Html msg
iconButton icon label msg =
    button [ HA.class "btn icon ghost", HA.title label, HA.attribute "aria-label" label, onClick msg ] [ Icon.view icon ]


navEntries : List ( Section, Route, Icon )
navEntries =
    [ ( OverviewSection, Overview, Icon.dashboard )
    , ( PeopleSection, People, Icon.users )
    , ( ModulesSection, Modules, Icon.box )
    , ( PullRequestsSection, Route.prs Route.MergedTab, Icon.pullRequest )
    , ( EffortSection, Effort, Icon.activity )
    , ( ChurnSection, Churn, Icon.file )
    ]


viewSidebar : Model -> Html Msg
viewSidebar model =
    let
        current : Section
        current =
            Route.section model.route

        item : ( Section, Route, Icon ) -> Html Msg
        item ( s, route, icon ) =
            button
                ([ HA.class "nav-item", onClick (Navigate route), HA.title (Route.sectionTitle s) ]
                    ++ (if s == current then
                            [ HA.attribute "aria-current" "page" ]

                        else
                            []
                       )
                )
                [ Icon.view icon, span [ HA.class "nav-label" ] [ text (Route.sectionTitle s) ] ]
    in
    nav [ HA.class "sidebar", HA.attribute "aria-label" "Report sections" ]
        (div [ HA.class "nav-section" ] [ text "Report" ]
            :: List.map item navEntries
            ++ [ div [ HA.class "nav-section" ] [ text "Reference" ]
               , item ( GlossarySection, Glossary, Icon.book )
               , div [ HA.class "spacer" ] []
               , button [ HA.class "nav-item", onClick ToggleSidebar, HA.attribute "aria-label" "Toggle sidebar" ]
                    [ Icon.view Icon.panel, span [ HA.class "nav-label" ] [ text "Collapse" ] ]
               ]
        )


viewPage : Model -> PageData -> Html Msg
viewPage model data =
    div []
        [ viewBack model
        , div [ HA.class "page-head" ]
            [ div []
                [ h2 [] [ text (Route.sectionTitle (Route.section model.route)) ]
                , p [] [ text (String.fromInt (List.length data.rows) ++ " report rows loaded. This page is built in a later phase.") ]
                ]
            ]
        ]


viewBack : Model -> Html Msg
viewBack model =
    if List.isEmpty model.history then
        text ""

    else
        div [ HA.class "crumbs" ]
            [ button [ HA.class "linklike", onClick Back ] [ Icon.viewSized 12 Icon.back, text " Back" ] ]
