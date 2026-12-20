module Modern.Viewer exposing (Model, Msg(..), actions, addFileReview, controls, hasSelectedFileReview, init, keyboard, layout, navGroups, replaceData, selectedFile, snapshotContext, update)

import Browser.Dom
import Browser.Events
import Dict exposing (Dict)
import Html exposing (Html, button, div, h2, h3, main_, p, span, text)
import Html.Attributes as HA
import Html.Events exposing (onClick)
import Json.Decode as Decode
import Model as ScoreModel
import Modern.Activity as Activity
import Modern.Data as Data
import Modern.Diff as Diff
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
import WeightedBreakdown
import WeightsPanel


type alias Model =
    { data : PageData
    , route : Route
    , history : List Route
    , filters : Stats.Filters
    , review : Maybe Review
    , weightsOpen : Bool
    , justificationWeights : Dict.Dict String Float
    , search : String
    , scoredOnly : Bool
    , diffLayout : Diff.Layout
    , sourceLimit : Int
    , columns : PR.Columns
    , order : PR.Order
    , heat : Activity.Heat
    , peopleOrder : Activity.PeopleOrder
    , panel : WeightsPanel.State
    , saved : Maybe WeightsPanel.State
    , storageNote : String
    , scored : List Data.Pr
    , charts : Maybe ( ChartKey, WeightedBreakdown.State )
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
    , review = Nothing
    , weightsOpen = False
    , justificationWeights = Dict.empty
    , search = ""
    , scoredOnly = False
    , diffLayout = Diff.Integrated
    , sourceLimit = 250
    , columns = PR.Summary
    , order = PR.Latest
    , heat = Activity.Merges
    , peopleOrder = Activity.Added
    , panel = panel
    , saved = saved
    , storageNote = ""
    , scored = Scoring.score data.weights panel data.report.prs
    , charts = Nothing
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
            , review = Nothing
            , charts = Nothing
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
    | CloseReview
    | ToggleScoredLines
    | SetDiffLayout Diff.Layout
    | ShowMoreSource
    | SetJustificationWeight String String
    | ToggleCharts ChartKey
    | ChartHover WeightedBreakdown.Msg
    | HideWeights
    | ToggleWeights
    | FocusSearch
    | NoOp
    | WhatIf
    | Adjust WeightsPanel.Msg
    | Save
    | Forget
    | Restore
    | Stored { key : String, value : Maybe String, ok : Bool }


type alias Review =
    { pr : Data.Pr
    , file : Maybe String
    , search : String
    }


type ChartKey
    = ReviewCharts String Int (Maybe String)
    | ChurnCharts String (Maybe Int) String


keyboard : Model -> Sub Msg
keyboard model =
    Browser.Events.onKeyDown
        (Decode.map2 Tuple.pair (Decode.field "key" Decode.string) (Decode.at [ "target", "tagName" ] Decode.string)
            |> Decode.andThen
                (\( key, tag ) ->
                    if key == "Escape" then
                        case model.review of
                            Just review ->
                                if review.file == Nothing then
                                    Decode.succeed CloseReview

                                else
                                    Decode.succeed (SelectFile Nothing)

                            Nothing ->
                                if model.weightsOpen then
                                    Decode.succeed HideWeights

                                else
                                    Decode.fail "Nothing to close"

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
        SetJustificationWeight tool input ->
            case String.toFloat input of
                Just weight ->
                    if weight >= 0 && not (isInfinite weight) then
                        ( { model | justificationWeights = Dict.insert tool weight model.justificationWeights }, Cmd.none )

                    else
                        ( model, Cmd.none )

                Nothing ->
                    ( { model | justificationWeights = Dict.remove tool model.justificationWeights }, Cmd.none )

        Navigate route ->
            if route == model.route && model.review == Nothing then
                ( model, Cmd.none )

            else
                ( { model
                    | route = route
                    , search = ""
                    , review = Nothing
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
                    ( { model | route = previous, search = "", review = Nothing, history = rest }, Task.attempt (\_ -> NoOp) (Browser.Dom.setViewport 0 0) )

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
            ( { model | review = Maybe.map (\review -> { review | search = s }) model.review }, Cmd.none )

        SetOrder order ->
            ( { model | order = order }, Cmd.none )

        Heat metric ->
            ( { model | heat = metric }, Cmd.none )

        SortPeople order ->
            ( { model | peopleOrder = order }, Cmd.none )

        SetColumns cols ->
            ( { model | columns = cols }, Cmd.none )

        Inspect pr ->
            ( { model | review = Just { pr = pr, file = Nothing, search = "" }, scoredOnly = False, sourceLimit = 250 }
            , Task.attempt (\_ -> NoOp) (Browser.Dom.focus "pr-review-title")
            )

        SelectFile selected ->
            ( { model
                | review = Maybe.map (\review -> { review | file = selected }) model.review
                , sourceLimit = 250
              }
            , Task.attempt (\_ -> NoOp) (Browser.Dom.setViewportOf "pr-review-detail" 0 0)
            )

        CloseReview ->
            ( { model | review = Nothing }, Task.attempt (\_ -> NoOp) (Browser.Dom.focus "report-page") )

        ToggleScoredLines ->
            ( { model | scoredOnly = not model.scoredOnly, sourceLimit = 250 }, Cmd.none )

        SetDiffLayout diffLayout ->
            ( { model | diffLayout = diffLayout }, Cmd.none )

        ShowMoreSource ->
            ( { model | sourceLimit = model.sourceLimit + 250 }, Cmd.none )

        ToggleCharts key ->
            ( { model
                | charts =
                    if Maybe.map Tuple.first model.charts == Just key then
                        Nothing

                    else
                        Just ( key, WeightedBreakdown.init )
              }
            , Cmd.none
            )

        ChartHover hover ->
            ( { model | charts = Maybe.map (Tuple.mapSecond (WeightedBreakdown.update hover)) model.charts }, Cmd.none )

        WhatIf ->
            ( { model | weightsOpen = True }, Cmd.none )

        ToggleWeights ->
            ( { model | weightsOpen = not model.weightsOpen }, Cmd.none )

        HideWeights ->
            ( { model | weightsOpen = False }
            , Task.attempt (\_ -> NoOp)
                (Browser.Dom.focus
                    (if model.review == Nothing then
                        "report-page"

                     else
                        "pr-review-weights"
                    )
                )
            )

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

        FocusSearch ->
            ( model
            , Task.attempt (\_ -> NoOp)
                (Browser.Dom.focus
                    (case model.review of
                        Just _ ->
                            "pr-file-search"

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


selectedFile : Model -> Maybe ( ( String, Int ), String )
selectedFile model =
    model.review
        |> Maybe.andThen (\review -> Maybe.map (Tuple.pair ( review.pr.repo, review.pr.id )) review.file)


hasSelectedFileReview : Model -> Bool
hasSelectedFileReview model =
    case model.review of
        Just review ->
            Maybe.map (SourceReview.hasFile model.data.sourceReview review.pr) review.file |> Maybe.withDefault False

        Nothing ->
            False


addFileReview : ( String, Int ) -> Dict String SourceReview.File -> Model -> Model
addFileReview key files model =
    let
        data =
            model.data

        sourceReview =
            Dict.update key (\previous -> Just (Dict.union (Maybe.withDefault Dict.empty previous) files)) data.sourceReview
    in
    { model | data = { data | sourceReview = sourceReview } }


layout : (Msg -> msg) -> { openBoard : Maybe String, fileStatus : Html msg } -> List (Html msg) -> Model -> Html msg
layout lift context before model =
    div [ HA.classList [ ( "report-layout", True ), ( "with-weights", model.weightsOpen ) ] ]
        [ if model.weightsOpen then
            Html.map lift (weightsDock model model.data)

          else
            text ""
        , main_ [ HA.class "main", HA.id "report-page", HA.tabindex -1 ]
            (before
                ++ (case model.review of
                        Just review ->
                            [ viewReview lift context.fileStatus (context.openBoard /= Nothing) model review ]

                        Nothing ->
                            if List.isEmpty model.data.report.prs && model.data.snapshot /= Nothing && model.route == Overview then
                                [ p [ HA.class "card empty" ] [ text "No pull requests matched this scan." ] ]

                            else
                                List.map (Html.map lift) [ viewBack model, viewPage context.openBoard model model.data ]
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


viewReview : (Msg -> msg) -> Html msg -> Bool -> Model -> Review -> Html msg
viewReview lift fileStatus hosted model review =
    let
        pr : Data.Pr
        pr =
            currentPr model.scored review.pr

        paths : List Data.FileChange
        paths =
            pr.files
                |> List.sortBy (\file -> ( negate (file.added + file.removed), file.path ))
                |> List.filter (\file -> String.contains (String.toLower review.search) (String.toLower file.path))

        fileButton : Data.FileChange -> Html msg
        fileButton file =
            button
                ([ HA.class "pr-file-item", HA.type_ "button", HA.title file.path, onClick (lift (SelectFile (Just file.path))) ]
                    ++ (if review.file == Just file.path then
                            [ HA.attribute "aria-current" "true" ]

                        else
                            []
                       )
                )
                [ span [ HA.class "pr-file-path" ] [ text file.path ]
                , span [ HA.class "muted small" ] [ text ("+" ++ Format.int file.added ++ " / −" ++ Format.int file.removed) ]
                ]

        weightsButton : Html msg
        weightsButton =
            if Data.breakdownOf pr /= Nothing then
                button
                    [ HA.id "pr-review-weights"
                    , HA.class "btn"
                    , HA.type_ "button"
                    , HA.attribute "aria-pressed" (boolText model.weightsOpen)
                    , onClick (lift ToggleWeights)
                    ]
                    [ text "What-if weights" ]

            else
                text ""

        neighbors : String -> ( Maybe String, Maybe String )
        neighbors path =
            let
                split previous remaining =
                    case remaining of
                        current :: rest ->
                            if current == path then
                                ( previous, List.head rest )

                            else
                                split (Just current) rest

                        [] ->
                            ( Nothing, Nothing )
            in
            split Nothing (List.map .path paths)

        switchFile : String -> Maybe String -> Html msg
        switchFile label destination =
            case destination of
                Just path ->
                    button [ HA.class "btn", HA.type_ "button", HA.title path, onClick (lift (SelectFile (Just path))) ] [ text label ]

                Nothing ->
                    button [ HA.class "btn", HA.type_ "button", HA.disabled True ] [ text label ]
    in
    div [ HA.class "pr-review" ]
        [ div [ HA.class "crumbs" ]
            [ button [ HA.class "linklike", HA.type_ "button", onClick (lift CloseReview) ] [ text "← Back to report" ] ]
        , div [ HA.class "page-head" ]
            [ div []
                [ h2 [ HA.id "pr-review-title", HA.tabindex -1 ] [ text pr.title ]
                , p [] [ text (pr.repo ++ " #" ++ String.fromInt pr.id ++ " · " ++ pr.user) ]
                ]
            , div [ HA.class "pr-file-step" ]
                [ weightsButton
                , if model.weightsOpen then
                    Html.a [ HA.class "btn pr-review-jump", HA.href "#panel-title" ] [ text "Go to weights ↑" ]

                  else
                    text ""
                ]
            ]
        , div [ HA.class "pr-review-grid" ]
            [ Html.nav [ HA.class "card pr-file-nav", HA.attribute "aria-label" "PR files" ]
                [ button
                    [ HA.class "btn"
                    , HA.type_ "button"
                    , HA.attribute "aria-pressed" (boolText (review.file == Nothing))
                    , onClick (lift (SelectFile Nothing))
                    ]
                    [ text "PR overview" ]
                , Html.h3 [] [ text ("Files · " ++ Format.int (List.length pr.files)) ]
                , if List.isEmpty pr.files then
                    p [ HA.class "muted" ] [ text (emptyFilesMessage hosted model.data.snapshot) ]

                  else
                    div []
                        [ Ui.searchField "pr-file-search" "Filter file paths" review.search (lift << FileSearch)
                        , if List.isEmpty paths then
                            p [ HA.class "muted" ] [ text "No matching files." ]

                          else
                            div [ HA.class "pr-file-list" ] (List.map fileButton paths)
                        ]
                ]
            , Html.section [ HA.id "pr-review-detail", HA.class "pr-review-detail", HA.attribute "aria-label" "PR review detail" ]
                (case review.file of
                    Nothing ->
                        FileEvidence.viewCopyWarnings model.data.fileEvidence ( pr.repo, pr.id )
                            ++ FileEvidence.viewJustifications model.data.fileEvidence ( pr.repo, pr.id ) Nothing model.justificationWeights (\tool -> lift << SetJustificationWeight tool)
                            ++ List.map (Html.map lift) (PR.overview pr ++ reviewCharts model pr Nothing (Data.breakdownOf pr))

                    Just path ->
                        let
                            ( previous, next ) =
                                neighbors path

                            selected =
                                pr.files |> List.filter (\file -> file.path == path) |> List.head

                            score =
                                selected
                                    |> Maybe.andThen .breakdown
                                    |> Maybe.map (filePreview model)
                        in
                        [ div [ HA.class "pr-file-heading" ]
                            [ h3 [ HA.class "file-evidence-title" ] [ text path ]
                            , div [ HA.class "pr-file-step" ]
                                [ switchFile "← Previous file" previous, switchFile "Next file →" next ]
                            ]
                        , Maybe.map (\file -> PR.fileOverview file score) selected
                            |> Maybe.withDefault (text "")
                        , FileEvidence.viewMoveSource model.data.fileEvidence ( pr.repo, pr.id ) path
                        , FileEvidence.viewCopySources model.data.fileEvidence ( pr.repo, pr.id ) path
                        , div [] (FileEvidence.viewJustifications model.data.fileEvidence ( pr.repo, pr.id ) (Just path) model.justificationWeights (\tool -> lift << SetJustificationWeight tool))
                        , if hasSelectedFileReview model then
                            Html.map lift (viewSourceReview model model.data pr path)

                          else
                            div [] [ fileStatus, FileEvidence.view model.data.fileEvidence ( pr.repo, pr.id ) path ]
                        ]
                            ++ List.map (Html.map lift) (reviewCharts model pr (Just path) (Maybe.map Tuple.first score))
                )
            ]
        ]


reviewCharts : Model -> Data.Pr -> Maybe String -> Maybe ScoreModel.WeightedLocBreakdown -> List (Html Msg)
reviewCharts model pr path breakdown =
    let
        key =
            ReviewCharts pr.repo pr.id path
    in
    case breakdown of
        Nothing ->
            []

        Just value ->
            [ chartButton model key, chartGallery model key (Maybe.withDefault ("PR #" ++ String.fromInt pr.id) path) value ]


filePreview : Model -> ScoreModel.WeightedLocBreakdown -> ( ScoreModel.WeightedLocBreakdown, Data.AddedPoints )
filePreview model original =
    let
        ( preview, ( production, test, other ) ) =
            Scoring.previewBreakdown model.data.weights model.panel original

        visible =
            if Scoring.isCustom model.data.weights model.panel then
                preview

            else
                original
    in
    ( visible, Data.AddedPoints production test other )


chartButton : Model -> ChartKey -> Html Msg
chartButton model key =
    let
        expanded =
            Maybe.map Tuple.first model.charts == Just key
    in
    button [ HA.class "btn", HA.type_ "button", HA.attribute "aria-expanded" (boolText expanded), onClick (ToggleCharts key) ]
        [ text
            (if expanded then
                "Hide score charts"

             else
                "Show score charts"
            )
        ]


chartGallery : Model -> ChartKey -> String -> ScoreModel.WeightedLocBreakdown -> Html Msg
chartGallery model key label breakdown =
    case model.charts of
        Just ( active, state ) ->
            if active == key then
                div [ HA.class "score-gallery card" ]
                    [ Html.map ChartHover (WeightedBreakdown.viewFor state label WeightedBreakdown.LinearScale [ breakdown ]) ]

            else
                text ""

        Nothing ->
            text ""


boolText : Bool -> String
boolText value =
    if value then
        "true"

    else
        "false"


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
        [ SourceReview.view
            { index = data.sourceReview
            , evidence = FileEvidence.forPr data.fileEvidence ( pr.repo, pr.id )
            , removals = FileEvidence.removalsForFile data.fileEvidence ( pr.repo, pr.id ) path
            , original = original
            , live = currentPr model.scored pr
            , neutral = neutral
            , path = path
            , layout = model.diffLayout
            , scoredOnly = model.scoredOnly
            , limit = model.sourceLimit
            }
            SetDiffLayout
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
        [ div [ HA.class "panel-head" ]
            [ h2 [ HA.id "panel-title", HA.tabindex -1 ] [ text "What-if weights" ]
            , button [ HA.class "btn", HA.type_ "button", onClick HideWeights ] [ text "Hide weights" ]
            ]
        , div [ HA.class "panel-body" ]
            (p [ HA.attribute "role" "status", HA.class "storage-note" ] [ text model.storageNote ]
                :: EffortPage.panel data.weights model.panel hasCopiedLines (model.saved /= Nothing) Adjust Save Restore Forget
            )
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
            let
                key file =
                    ChurnCharts file.repo file.prId file.path

                chartCell file =
                    case file.breakdown of
                        Just _ ->
                            chartButton model (key file)

                        Nothing ->
                            text "—"

                chartPanel files =
                    case model.charts of
                        Just ( (ChurnCharts _ _ _) as active, _ ) ->
                            files
                                |> List.filter (\file -> key file == active)
                                |> List.head
                                |> Maybe.andThen (\file -> Maybe.map (filePreview model >> Tuple.first >> chartGallery model active file.path) file.breakdown)
                                |> Maybe.withDefault (text "")

                        _ ->
                            text ""
            in
            Reference.churn chartCell chartPanel model.filters report

        Effort ->
            EffortPage.view data.weights model.panel WhatIf Inspect (Stats.scoped model.filters original.prs) (Stats.scoped model.filters report.prs)


viewBack : Model -> Html Msg
viewBack model =
    if List.isEmpty model.history then
        text ""

    else
        div [ HA.class "crumbs" ]
            [ button [ HA.class "linklike", onClick Back ] [ Icon.viewSized 12 Icon.back, text " Back" ] ]
