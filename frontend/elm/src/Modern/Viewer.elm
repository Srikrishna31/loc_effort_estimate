module Modern.Viewer exposing (Model, Msg(..), actions, addFileReview, controls, init, keyboard, layout, modalOpen, navGroups, overlay, replaceData, selectedFile, snapshotContext, update)

import Browser.Dom
import Browser.Events
import Dict exposing (Dict)
import Html exposing (Html, button, div, h2, main_, p, span, text)
import Html.Attributes as HA
import Html.Events exposing (onClick)
import Json.Decode as Decode
import Model as ScoreModel
import Modern.Activity as Activity
import Modern.Data as Data
import Modern.Effort as EffortPage
import Modern.FileEvidence as FileEvidence
import Modern.Filters as Filters
import Modern.Format as Format
import Modern.Icon as Icon exposing (Icon)
import Modern.PageData exposing (PageData, Snapshot)
import Modern.PullRequests as PR
import Modern.Reference as Reference
import Modern.Route as Route exposing (Route(..), Section(..))
import Modern.Scoring as Scoring
import Modern.Shell as Shell
import Modern.SourceReview as SourceReview
import Modern.Stats as Stats
import Modern.Ui as Ui
import Set
import Task
import WeightsPanel


type alias Model =
    { data : PageData
    , route : Route
    , history : List Route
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


init : Maybe String -> PageData -> Model
init savedWeights data =
    let
        saved : Maybe WeightsPanel.State
        saved =
            Maybe.andThen (Scoring.decodeSaved data.weights.buckets) savedWeights

        panel : WeightsPanel.State
        panel =
            Maybe.withDefault WeightsPanel.init saved
    in
    { data = data
    , route = Overview
    , history = []
    , filters = Stats.allFilters data.report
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
    , scored = Scoring.score data.weights panel data.report.prs
    }


replaceData : PageData -> Model -> Model
replaceData data model =
    let
        route : Route
        route =
            case model.route of
                Person user ->
                    if List.member user data.report.users then
                        model.route

                    else
                        People

                Churn ->
                    if List.isEmpty data.report.churn then
                        Overview

                    else
                        Churn

                _ ->
                    model.route

        rebase : WeightsPanel.State -> Maybe WeightsPanel.State
        rebase =
            Scoring.encodeSaved >> Scoring.decodeSaved data.weights.buckets
    in
    usePanel (Maybe.withDefault WeightsPanel.init (rebase model.panel))
        { model
            | data = data
            , route = route
            , filters = Stats.allFilters data.report
            , history = []
            , drawer = Nothing
            , sourceFile = Nothing
            , saved = Maybe.andThen rebase model.saved
        }


type Msg
    = Navigate Route
    | Back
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


update : ({ key : String, value : Maybe String } -> Cmd Msg) -> Msg -> Model -> ( Model, Cmd Msg )
update persist msg model =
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
                                        if SourceReview.hasFile model.data.sourceReview pr path then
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
                        Maybe.andThen (Scoring.decodeSaved model.data.weights.buckets) result.value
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
    { model | panel = panel, storageNote = "", scored = Scoring.score model.data.weights panel model.data.report.prs }



-- VIEW


controls : Model -> Html Msg
controls model =
    Filters.view Filter model.filters model.data.report


actions : Model -> List (Html Msg)
actions model =
    if Scoring.isCustom model.data.weights model.panel then
        [ button [ HA.class "chip warn", onClick WhatIf ] [ text "Custom weights" ] ]

    else
        []


modalOpen : Model -> Bool
modalOpen model =
    case model.drawer of
        Just (Details _ _) ->
            True

        _ ->
            False


selectedFile : Model -> Maybe ( ( String, Int ), String )
selectedFile model =
    case model.drawer of
        Just (Details pr (Just path)) ->
            Just ( ( pr.repo, pr.id ), path )

        _ ->
            Nothing


addFileReview : ( String, Int ) -> Dict String SourceReview.File -> Model -> Model
addFileReview key files model =
    let
        data =
            model.data

        sourceReview =
            Dict.update key (\previous -> Just (Dict.union (Maybe.withDefault Dict.empty previous) files)) data.sourceReview
    in
    { model | data = { data | sourceReview = sourceReview } }


layout : (Msg -> msg) -> Maybe String -> List (Html msg) -> Model -> Html msg
layout lift openBoard before model =
    div [ HA.classList [ ( "report-layout", True ), ( "with-weights", model.drawer == Just Weights ) ] ]
        [ case model.drawer of
            Just Weights ->
                Html.map lift (weightsDock model model.data)

            _ ->
                text ""
        , main_ [ HA.class "main", HA.id "report-page", HA.tabindex -1 ]
            (before
                ++ (case model.sourceFile of
                        Just ( pr, path ) ->
                            [ Html.map lift (viewSourceReview model model.data pr path) ]

                        Nothing ->
                            if List.isEmpty model.data.report.prs && model.data.snapshot /= Nothing && model.route == Overview then
                                [ p [ HA.class "card empty" ] [ text "No pull requests matched this scan." ] ]

                            else
                                List.map (Html.map lift) [ viewBack model, viewPage openBoard model model.data ]
                   )
            )
        ]


snapshotContext : Maybe String -> PageData -> Html msg
snapshotContext download data =
    case data.snapshot of
        Nothing ->
            text ""

        Just snapshot ->
            let
                scope =
                    snapshot.scope

                utcLabel timestamp =
                    String.replace "T" " " (String.left 19 timestamp) ++ " UTC"

                bounds =
                    case ( scope.since, scope.until ) of
                        ( Nothing, Nothing ) ->
                            "None"

                        ( since, until ) ->
                            Maybe.withDefault "No lower bound" (Maybe.map utcLabel since)
                                ++ " to "
                                ++ Maybe.withDefault "no upper bound" (Maybe.map utcLabel until)
            in
            div [ HA.class "hosted-report-context callout" ]
                [ div []
                    [ Html.strong [] [ text "Last full scan: " ]
                    , Html.time [ HA.attribute "datetime" snapshot.scannedAt ] [ text (utcLabel snapshot.scannedAt) ]
                    , div [] [ text ("Repositories: " ++ String.join ", " scope.repos) ]
                    , div [] [ text ("Scan date bounds: " ++ bounds) ]
                    , if scope.includesOpen then
                        text ""

                      else
                        div [] [ text "This scan excluded open pull requests." ]
                    ]
                , case download of
                    Just href ->
                        Html.a [ HA.class "btn no-print", HA.href href ] [ text "Download standalone HTML" ]

                    Nothing ->
                        text ""
                ]


overlay : (Msg -> msg) -> { hosted : Bool, fileStatus : Html msg } -> Model -> Html msg
overlay lift context model =
    case model.drawer of
        Just (Details pr selected) ->
            drawerView lift
                pr.title
                (case selected of
                    Nothing ->
                        List.map (Html.map lift) (PR.drawer (emptyFilesMessage context.hosted model.data.snapshot) pr model.fileSearch FileSearch (SelectFile << Just))

                    Just path ->
                        [ button [ HA.class "linklike", onClick (lift (SelectFile Nothing)) ] [ text "← Back to PR files" ]
                        , Html.h3 [ HA.id "file-evidence-title", HA.tabindex -1, HA.class "file-evidence-title" ] [ text path ]
                        , context.fileStatus
                        , FileEvidence.view model.data.fileEvidence ( pr.repo, pr.id ) path
                        ]
                )

        _ ->
            text ""


emptyFilesMessage : Bool -> Maybe Snapshot -> String
emptyFilesMessage hosted snapshot =
    case snapshot of
        Just saved ->
            if saved.fileDetails then
                "No changed files were included for this PR in the scan."

            else if hosted then
                "This saved report has no file details for this PR. Run Refresh on the Board to record them. No --file-details flag is needed."

            else
                "This downloaded snapshot has no file details for this PR. Refresh the dashboard and download the new report."

        Nothing ->
            "No file rows supplied. Generate with --file-details for file-level changes."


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
        (panelContents Close
            "What-if weights"
            (p [ HA.attribute "role" "status", HA.class "storage-note" ] [ text model.storageNote ]
                :: EffortPage.panel data.weights model.panel hasCopiedLines (model.saved /= Nothing) Adjust Save Restore Forget
            )
        )


drawerView : (Msg -> msg) -> String -> List (Html msg) -> Html msg
drawerView lift title content =
    div []
        [ div [ HA.class "scrim", onClick (lift Close) ] []
        , Html.aside [ HA.class "drawer", HA.attribute "role" "dialog", HA.attribute "aria-modal" "true", HA.attribute "aria-labelledby" "panel-title" ]
            (panelContents (lift Close) title content)
        ]


panelContents : msg -> String -> List (Html msg) -> List (Html msg)
panelContents close title content =
    [ div [ HA.class "panel-head" ]
        [ h2 [ HA.id "panel-title" ] [ text title ]
        , button [ HA.id "close-drawer", HA.class "btn", onClick close ] [ text "Close" ]
        ]
    , div [ HA.class "panel-body" ] content
    ]


navEntries : List ( Section, Route, Icon )
navEntries =
    [ ( OverviewSection, Overview, Icon.dashboard )
    , ( PeopleSection, People, Icon.users )
    , ( ModulesSection, Modules, Icon.box )
    , ( PullRequestsSection, Route.prs Route.MergedTab, Icon.pullRequest )
    , ( EffortSection, Effort, Icon.activity )
    , ( ChurnSection, Churn, Icon.file )
    ]


navGroups : (Msg -> msg) -> Model -> List ( String, List (Shell.Item msg) )
navGroups lift model =
    let
        current : Section
        current =
            Route.section model.route

        item : ( Section, Route, Icon ) -> Shell.Item msg
        item ( section, destination, icon ) =
            { label = Route.sectionTitle section, icon = icon, target = Shell.Navigate (lift (Navigate destination)), current = section == current }
    in
    [ ( "Report", List.map item (List.filter (\( s, _, _ ) -> s /= ChurnSection || not (List.isEmpty model.data.report.churn)) navEntries) )
    , ( "Reference", [ item ( GlossarySection, Glossary, Icon.book ) ] )
    ]


viewPage : Maybe String -> Model -> PageData -> Html Msg
viewPage openBoard model data =
    let
        original : Data.Report
        original =
            data.report

        report : Data.Report
        report =
            { original | prs = model.scored }

        navigation : Activity.Navigation Msg
        navigation =
            { people = Navigate People
            , person = Navigate << Person
            , pullRequests = Navigate << PullRequests
            , openBoard = openBoard
            , includesOpen = Maybe.map (.scope >> .includesOpen) data.snapshot |> Maybe.withDefault True
            , effort = Navigate Effort
            , modules = Navigate Modules
            , prLink = \p -> Ui.action ("#" ++ String.fromInt p.id ++ " " ++ p.title) (Inspect p)
            }
    in
    case model.route of
        Overview ->
            Activity.overview navigation model.filters report

        People ->
            Activity.people navigation model.heat Heat model.peopleOrder SortPeople model.filters report

        Person u ->
            Activity.person navigation model.filters report u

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
