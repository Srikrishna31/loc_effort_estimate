port module ReportApp exposing (Drawer, Flags, Model, Msg, main)

{-| Entry point of the modern report UI (`--html-ui modern`, the default;
see `MODERN_HTML_UI_PLAN.md`). Compiled to `templates/shared/report_app.js`
and started by `templates/shared/report_mount.js` into `#report-root`.

The legacy UI (`Main.elm`) is a separate program and shares only the
payload decoders with this one.

JavaScript is limited to the mount script: everything here is Elm, and the
one port, `persist`, only writes browser `localStorage` entries (the
remembered theme and saved what-if weights). A storage acknowledgment lets
the report distinguish a saved preference from a session-only change.

-}

import Browser
import Browser.Dom
import Browser.Events
import Html exposing (Html, button, div, h1, h2, header, main_, nav, p, span, text)
import Html.Attributes as HA
import Html.Events exposing (onClick, onInput)
import Json.Decode as Decode
import Model as ScoreModel
import Modern.Activity as Activity
import Modern.Data as Data
import Modern.Effort as EffortPage
import Modern.FileEvidence as FileEvidence
import Modern.Format as Format
import Modern.Icon as Icon exposing (Icon)
import Modern.PageData as PageData exposing (PageData)
import Modern.PullRequests as PR
import Modern.Reference as Reference
import Modern.Route as Route exposing (Route(..), Section(..))
import Modern.Scoring as Scoring
import Modern.SourceReview as SourceReview
import Modern.Stats as Stats
import Modern.Theme as Theme exposing (Theme)
import Set
import Task
import WeightsPanel


{-| Writes (`Just`) or removes (`Nothing`) one `localStorage` entry --
served by `report_mount.js`.
-}
port persist : { key : String, value : Maybe String } -> Cmd msg


port storageResult : ({ key : String, value : Maybe String, ok : Bool } -> msg) -> Sub msg


main : Program Flags Model Msg
main =
    Browser.element
        { init = init
        , update = update
        , view = view
        , subscriptions = \m -> Sub.batch [ keyboard m, storageResult Stored ]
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
    , filters : Stats.Filters
    , drawer : Maybe Drawer
    , search : String
    , fileSearch : String
    , sourceFile : Maybe ( Data.Pr, String )
    , scoredOnly : Bool
    , sourceLimit : Int
    , columns : PR.Columns
    , order : PR.Order
    , heat : Activity.Heat
    , peopleOrder : Activity.PeopleOrder
    , panel : WeightsPanel.State
    , saved : Maybe WeightsPanel.State
    , storageNote : String
    , scored : List Data.Pr
    }


init : Flags -> ( Model, Cmd Msg )
init flags =
    let
        decoded : Result String PageData
        decoded =
            PageData.decode flags.pageData

        saved : Maybe WeightsPanel.State
        saved =
            Result.toMaybe decoded |> Maybe.andThen (\d -> Maybe.andThen (Scoring.decodeSaved d.weights.buckets) flags.savedWeights)

        panel : WeightsPanel.State
        panel =
            Maybe.withDefault WeightsPanel.init saved
    in
    ( { data = decoded
      , theme = Theme.initial flags.savedTheme flags.systemDark
      , route = Overview
      , history = []
      , sidebarCollapsed = False
      , filters = decoded |> Result.map (.report >> Stats.allFilters) |> Result.withDefault { users = Set.empty, from = "", to = "" }
      , drawer = Nothing
      , search = ""
      , fileSearch = ""
      , sourceFile = Nothing
      , scoredOnly = False
      , sourceLimit = 250
      , columns = PR.Summary
      , order = PR.Latest
      , heat = Activity.Merges
      , peopleOrder = Activity.Added
      , panel = panel
      , saved = saved
      , storageNote = ""
      , scored = Result.map (\d -> Scoring.score d.weights panel d.report.prs) decoded |> Result.withDefault []
      }
    , Cmd.none
    )


type Msg
    = Navigate Route
    | Back
    | ToggleTheme
    | ToggleSidebar
    | Filter Stats.Filters
    | SetSearch String
    | FileSearch String
    | SetColumns PR.Columns
    | SetOrder PR.Order
    | Heat Activity.Heat
    | SortPeople Activity.PeopleOrder
    | Inspect Data.Pr
    | SelectFile (Maybe String)
    | BackToFiles
    | ToggleScoredLines
    | ShowMoreSource
    | Close
    | FocusSearch
    | NoOp
    | WhatIf
    | Adjust WeightsPanel.Msg
    | Save
    | Forget
    | Restore
    | Stored { key : String, value : Maybe String, ok : Bool }


type Drawer
    = Details Data.Pr (Maybe String)
    | Weights


keyboard : Model -> Sub Msg
keyboard model =
    Browser.Events.onKeyDown
        (Decode.map2 Tuple.pair (Decode.field "key" Decode.string) (Decode.at [ "target", "tagName" ] Decode.string)
            |> Decode.andThen
                (\( key, tag ) ->
                    if key == "Escape" && model.drawer /= Nothing then
                        case model.drawer of
                            Just (Details _ (Just _)) ->
                                Decode.succeed (SelectFile Nothing)

                            _ ->
                                Decode.succeed Close

                    else if key == "Escape" && model.sourceFile /= Nothing then
                        Decode.succeed BackToFiles

                    else if key == "/" && not (List.member tag [ "INPUT", "SELECT", "TEXTAREA" ]) then
                        Decode.succeed FocusSearch

                    else
                        Decode.fail "Not a report shortcut"
                )
        )


{-| How many routes Back can step through.
-}
historyLimit : Int
historyLimit =
    50


update : Msg -> Model -> ( Model, Cmd Msg )
update msg model =
    case msg of
        Navigate route ->
            if route == model.route && model.sourceFile == Nothing then
                ( model, Cmd.none )

            else
                ( { model
                    | route = route
                    , search = ""
                    , drawer = Nothing
                    , sourceFile = Nothing
                    , history =
                        if route == model.route then
                            model.history

                        else
                            List.take historyLimit (model.route :: model.history)
                  }
                , Task.attempt (\_ -> NoOp) (Browser.Dom.setViewport 0 0)
                )

        Back ->
            case model.history of
                previous :: rest ->
                    ( { model | route = previous, search = "", drawer = Nothing, sourceFile = Nothing, history = rest }, Task.attempt (\_ -> NoOp) (Browser.Dom.setViewport 0 0) )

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

        Filter filters ->
            ( { model
                | filters = filters
                , route =
                    case model.route of
                        Person u ->
                            if Set.member u filters.users then
                                model.route

                            else
                                People

                        _ ->
                            model.route
                , history = []
              }
            , Cmd.none
            )

        SetSearch s ->
            ( { model | search = s }, Cmd.none )

        FileSearch s ->
            ( { model | fileSearch = s }, Cmd.none )

        SetOrder order ->
            ( { model | order = order }, Cmd.none )

        Heat metric ->
            ( { model | heat = metric }, Cmd.none )

        SortPeople order ->
            ( { model | peopleOrder = order }, Cmd.none )

        SetColumns cols ->
            ( { model | columns = cols }, Cmd.none )

        Inspect pr ->
            ( { model | drawer = Just (Details pr Nothing), fileSearch = "" }, Task.attempt (\_ -> NoOp) (Browser.Dom.focus "close-drawer") )

        SelectFile selected ->
            case model.drawer of
                Just (Details pr _) ->
                    let
                        review : Maybe ( Data.Pr, String )
                        review =
                            Maybe.map2 Tuple.pair
                                (Just pr)
                                (Maybe.andThen
                                    (\path ->
                                        if Result.map (\d -> SourceReview.hasFile d.sourceReview pr path) model.data |> Result.withDefault False then
                                            Just path

                                        else
                                            Nothing
                                    )
                                    selected
                                )
                    in
                    ( if review == Nothing then
                        { model | drawer = Just (Details pr selected) }

                      else
                        { model | drawer = Nothing, sourceFile = review, scoredOnly = False, sourceLimit = 250 }
                    , Task.attempt (\_ -> NoOp)
                        (Browser.Dom.focus
                            (case selected of
                                Just _ ->
                                    "file-evidence-title"

                                Nothing ->
                                    "drawer-search"
                            )
                        )
                    )

                _ ->
                    ( model, Cmd.none )

        BackToFiles ->
            case model.sourceFile of
                Just ( pr, _ ) ->
                    ( { model | sourceFile = Nothing, drawer = Just (Details (currentPr model.scored pr) Nothing) }
                    , Task.attempt (\_ -> NoOp) (Browser.Dom.focus "drawer-search")
                    )

                Nothing ->
                    ( model, Cmd.none )

        ToggleScoredLines ->
            ( { model | scoredOnly = not model.scoredOnly, sourceLimit = 250 }, Cmd.none )

        ShowMoreSource ->
            ( { model | sourceLimit = model.sourceLimit + 250 }, Cmd.none )

        WhatIf ->
            ( { model | drawer = Just Weights }, Task.attempt (\_ -> NoOp) (Browser.Dom.focus "close-drawer") )

        Adjust change ->
            ( usePanel (WeightsPanel.update change model.panel) model, Cmd.none )

        Save ->
            ( model, persist { key = Scoring.savedKey, value = Just (Scoring.encodeSaved model.panel) } )

        Forget ->
            ( model, persist { key = Scoring.savedKey, value = Nothing } )

        Restore ->
            ( Maybe.map (\panel -> usePanel panel model) model.saved |> Maybe.withDefault model, Cmd.none )

        Stored result ->
            if not result.ok then
                ( { model | storageNote = "Browser storage is unavailable. Changes apply only to this session." }, Cmd.none )

            else if result.key == Scoring.savedKey then
                let
                    saved : Maybe WeightsPanel.State
                    saved =
                        Result.toMaybe model.data |> Maybe.andThen (\d -> Maybe.andThen (Scoring.decodeSaved d.weights.buckets) result.value)
                in
                ( { model
                    | saved = saved
                    , storageNote =
                        if saved == Nothing then
                            "Saved defaults removed."

                        else
                            "Defaults saved in this browser."
                  }
                , Cmd.none
                )

            else
                ( model, Cmd.none )

        Close ->
            ( { model | drawer = Nothing }, Task.attempt (\_ -> NoOp) (Browser.Dom.focus "report-page") )

        FocusSearch ->
            ( model
            , Task.attempt (\_ -> NoOp)
                (Browser.Dom.focus
                    (case model.drawer of
                        Just (Details _ _) ->
                            "drawer-search"

                        _ ->
                            "report-search"
                    )
                )
            )

        NoOp ->
            ( model, Cmd.none )


usePanel : WeightsPanel.State -> Model -> Model
usePanel panel model =
    { model | panel = panel, storageNote = "", scored = Result.map (\d -> Scoring.score d.weights panel d.report.prs) model.data |> Result.withDefault [] }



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
    div []
        [ div
            (HA.classList [ ( "shell", True ), ( "collapsed", model.sidebarCollapsed ) ]
                :: (case model.drawer of
                        Just (Details _ _) ->
                            [ HA.attribute "inert" "" ]

                        _ ->
                            []
                   )
            )
            [ viewTopBar model data.report
            , viewSidebar model data.report
            , div [ HA.classList [ ( "report-layout", True ), ( "with-weights", model.drawer == Just Weights ) ] ]
                [ case model.drawer of
                    Just Weights ->
                        weightsDock model data

                    _ ->
                        text ""
                , main_ [ HA.class "main", HA.id "report-page", HA.tabindex -1 ]
                    (case model.sourceFile of
                        Just ( pr, path ) ->
                            [ viewSourceReview model data pr path ]

                        Nothing ->
                            [ viewBack model, viewPage model data ]
                    )
                ]
            ]
        , case model.drawer of
            Just (Details pr selected) ->
                drawerView pr.title
                    (case selected of
                        Nothing ->
                            PR.drawer pr model.fileSearch FileSearch (SelectFile << Just)

                        Just path ->
                            [ button [ HA.class "linklike", onClick (SelectFile Nothing) ] [ text "← Back to PR files" ]
                            , Html.h3 [ HA.id "file-evidence-title", HA.tabindex -1, HA.class "file-evidence-title" ] [ text path ]
                            , FileEvidence.view data.fileEvidence ( pr.repo, pr.id ) path
                            ]
                    )

            _ ->
                text ""
        ]


currentPr : List Data.Pr -> Data.Pr -> Data.Pr
currentPr prs pr =
    prs
        |> List.filter (\candidate -> candidate.repo == pr.repo && candidate.id == pr.id)
        |> List.head
        |> Maybe.withDefault pr


viewSourceReview : Model -> PageData -> Data.Pr -> String -> Html Msg
viewSourceReview model data pr path =
    let
        original : Data.Pr
        original =
            currentPr data.report.prs pr

        factors : ScoreModel.ContentFactors
        factors =
            WeightsPanel.effectiveContentFactors data.weights.content model.panel

        panel : WeightsPanel.State
        panel =
            model.panel

        neutral : Data.Pr
        neutral =
            if factors.factorProduction == 1 && factors.factorTest == 1 then
                currentPr model.scored pr

            else
                Scoring.score data.weights
                    { panel | liveContentFactors_ = Just { factors | factorProduction = 1, factorTest = 1 } }
                    [ original ]
                    |> List.head
                    |> Maybe.withDefault original
    in
    div []
        [ button [ HA.class "linklike", onClick BackToFiles ] [ text "← Back to PR files" ]
        , h2 [ HA.id "file-evidence-title", HA.tabindex -1, HA.class "file-evidence-title" ] [ text path ]
        , p [ HA.class "muted" ] [ text (pr.repo ++ " #" ++ String.fromInt pr.id ++ " · " ++ pr.title) ]
        , button [ HA.class "btn primary", onClick WhatIf ] [ text "What-if weights" ]
        , SourceReview.view
            { index = data.sourceReview
            , evidence = FileEvidence.forPr data.fileEvidence ( pr.repo, pr.id )
            , original = original
            , live = currentPr model.scored pr
            , neutral = neutral
            , path = path
            , scoredOnly = model.scoredOnly
            , limit = model.sourceLimit
            }
            ToggleScoredLines
            ShowMoreSource
        , Html.details [ HA.class "source-range-details" ]
            [ Html.summary [] [ text "Original scoring ranges" ]
            , FileEvidence.view data.fileEvidence ( pr.repo, pr.id ) path
            ]
        ]


weightsDock : Model -> PageData -> Html Msg
weightsDock model data =
    let
        hasCopiedLines : Bool
        hasCopiedLines =
            List.any (Data.breakdownOf >> Maybe.map (\b -> b.copiedLines > 0) >> Maybe.withDefault False) model.scored
    in
    Html.aside [ HA.class "weights-dock", HA.attribute "aria-labelledby" "panel-title" ]
        (panelContents "What-if weights"
            (p [ HA.attribute "role" "status", HA.class "storage-note" ] [ text model.storageNote ]
                :: EffortPage.panel data.weights model.panel hasCopiedLines (model.saved /= Nothing) Adjust Save Restore Forget
            )
        )


drawerView : String -> List (Html Msg) -> Html Msg
drawerView title content =
    div []
        [ div [ HA.class "scrim", onClick Close ] []
        , Html.aside [ HA.class "drawer", HA.attribute "role" "dialog", HA.attribute "aria-modal" "true", HA.attribute "aria-labelledby" "panel-title" ]
            (panelContents title content)
        ]


panelContents : String -> List (Html Msg) -> List (Html Msg)
panelContents title content =
    [ div [ HA.class "panel-head" ]
        [ h2 [ HA.id "panel-title" ] [ text title ]
        , button [ HA.id "close-drawer", HA.class "btn", onClick Close ] [ text "Close" ]
        ]
    , div [ HA.class "panel-body" ] content
    ]


viewTopBar : Model -> Data.Report -> Html Msg
viewTopBar model report =
    header [ HA.class "topbar" ]
        [ div [ HA.class "brand" ]
            [ div [ HA.class "brand-mark" ] []
            , div [ HA.class "brand-text" ] [ h1 [] [ text "LOC Report" ], div [ HA.class "sub" ] [ text (String.join ", " report.repos) ] ]
            ]
        , viewFilters model.filters report
        , div [ HA.class "top-actions" ]
            [ if model.data |> Result.map (\d -> Scoring.isCustom d.weights model.panel) |> Result.withDefault False then
                button [ HA.class "chip warn", onClick WhatIf ] [ text "Custom weights" ]

              else
                text ""
            , iconButton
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


viewFilters : Stats.Filters -> Data.Report -> Html Msg
viewFilters filters report =
    let
        picker : String -> String -> List ( String, String ) -> (String -> Msg) -> Html Msg
        picker label current choices change =
            Html.label [ HA.class "chip" ]
                [ text label
                , Html.select [ onInput change ]
                    (List.map (\( key, name ) -> Html.option [ HA.value key, HA.selected (key == current) ] [ text name ]) choices)
                ]

        periods : List ( String, String )
        periods =
            List.map (\m -> ( m, Format.monthLong m )) report.months

        all : Stats.Filters
        all =
            Stats.allFilters report
    in
    div [ HA.class "filters" ]
        [ picker "Person"
            (if filters.users == all.users then
                ""

             else
                Set.toList filters.users |> List.head |> Maybe.withDefault ""
            )
            (( "", "Everyone" ) :: List.map (\u -> ( u, u )) report.users)
            (\u ->
                Filter
                    { filters
                        | users =
                            if u == "" then
                                all.users

                            else
                                Set.singleton u
                    }
            )
        , picker "From" filters.from periods (\m -> Filter { filters | from = m, to = max m filters.to })
        , picker "To" filters.to periods (\m -> Filter { filters | to = m, from = min m filters.from })
        , if filters /= all then
            button [ HA.class "chip", onClick (Filter all) ] [ text "Clear filters" ]

          else
            text ""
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


viewSidebar : Model -> Data.Report -> Html Msg
viewSidebar model report =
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
            :: List.map item (List.filter (\( s, _, _ ) -> s /= ChurnSection || not (List.isEmpty report.churn)) navEntries)
            ++ [ div [ HA.class "nav-section" ] [ text "Reference" ]
               , item ( GlossarySection, Glossary, Icon.book )
               , div [ HA.class "spacer" ] []
               , button [ HA.class "nav-item", onClick ToggleSidebar, HA.attribute "aria-label" "Toggle sidebar" ]
                    [ Icon.view Icon.panel, span [ HA.class "nav-label" ] [ text "Collapse" ] ]
               ]
        )


viewPage : Model -> PageData -> Html Msg
viewPage model data =
    let
        original : Data.Report
        original =
            data.report

        report : Data.Report
        report =
            { original | prs = model.scored }
    in
    case model.route of
        Overview ->
            Activity.overview Navigate Inspect model.filters report

        People ->
            Activity.people Navigate model.heat Heat model.peopleOrder SortPeople model.filters report

        Person u ->
            Activity.person Navigate Inspect model.filters report u

        PullRequests query ->
            PR.view { navigate = Navigate << PullRequests, inspect = Inspect, columns = model.columns, changeColumns = SetColumns, order = model.order, changeOrder = SetOrder, search = model.search, changeSearch = SetSearch } query (Stats.scoped model.filters report.prs)

        Modules ->
            Reference.modules report

        Glossary ->
            Reference.glossary model.search SetSearch data

        Churn ->
            Reference.churn model.filters report

        Effort ->
            EffortPage.view data.weights model.panel WhatIf Inspect (Stats.scoped model.filters original.prs) (Stats.scoped model.filters report.prs)


viewBack : Model -> Html Msg
viewBack model =
    if List.isEmpty model.history then
        text ""

    else
        div [ HA.class "crumbs" ]
            [ button [ HA.class "linklike", onClick Back ] [ Icon.viewSized 12 Icon.back, text " Back" ] ]
