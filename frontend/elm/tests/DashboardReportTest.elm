module DashboardReportTest exposing (suite)

import Dashboard.Report as Report
import Dict
import Expect
import Generated.Types as GT
import Html.Attributes as A
import Http
import Json.Decode as D
import Json.Encode as E
import ModelTest exposing (sampleBreakdown)
import Modern.Viewer as Viewer
import ScoreTest exposing (baseWeights)
import Test exposing (Test, describe, test)
import Test.Html.Event as Event
import Test.Html.Query as Query
import Test.Html.Selector exposing (attribute, class, containing, tag, text)


suite : Test
suite =
    describe "Hosted report snapshot"
        [ test "distinguishes no snapshot from a published scan with no matching PRs" <|
            \_ ->
                Expect.all
                    [ \_ -> render "null" |> Query.has [ text "No report snapshot yet" ]
                    , \_ -> render emptySnapshot |> Query.has [ text "No pull requests matched this scan.", text "Repositories: example" ]
                    ]
                    ()
        , test "rejects a snapshot version the client does not understand" <|
            \_ ->
                D.decodeString Report.snapshotDecoder """{"version":2}"""
                    |> Expect.err
        , test "keeps the previous report visible when a reload fails" <|
            \_ ->
                let
                    state : Report.State
                    state =
                        Tuple.first (Report.load (loaded emptySnapshot))
                in
                Report.update (\_ -> Cmd.none) (Report.Loaded 2 (Err Http.NetworkError)) state
                    |> Tuple.first
                    |> Report.view identity []
                    |> Query.fromHtml
                    |> Query.has [ text "Could not load the latest report snapshot.", text "Repositories: example" ]
        , test "a PR in an older snapshot points to the Board, not the CLI flag" <|
            \_ ->
                review oldPrSnapshot
                    |> renderReview
                    |> Query.has [ text "This saved report has no file details for this PR. Run Refresh on the Board to record them. No --file-details flag is needed." ]
        , test "a scan that included files can report a PR with none" <|
            \_ ->
                review (String.replace "\"version\":1" "\"version\":1,\"file_details\":true" oldPrSnapshot)
                    |> renderReview
                    |> Query.has [ text "No changed files were included for this PR in the scan." ]
        , test "file navigation and PR overview leave the same weights and file filter in place" <|
            \_ ->
                let
                    reviewing =
                        review reviewSnapshot
                            |> send Viewer.WhatIf

                    adjustment =
                        renderReview reviewing
                            |> Query.find [ tag "input", attribute (A.id "traceability-weight") ]
                            |> Event.simulate (Event.input "2.5")
                            |> Event.toResult
                in
                case adjustment of
                    Err error ->
                        Expect.fail error

                    Ok msg ->
                        let
                            adjusted =
                                Report.update (\_ -> Cmd.none) msg reviewing
                                    |> Tuple.first
                                    |> send (Viewer.FileSearch ".rs")
                                    |> send (Viewer.SelectFile (Just "first.rs"))

                            overview =
                                send (Viewer.SelectFile Nothing) adjusted

                            second =
                                send (Viewer.SelectFile (Just "second.rs")) overview
                        in
                        Expect.all
                            [ \_ -> renderReview adjusted |> Query.has [ class "weights-dock" ]
                            , \_ -> renderReview overview |> Query.has [ class "weights-dock", text "Lines added" ]
                            , \_ ->
                                renderReview second
                                    |> Query.find [ class "pr-file-item", attribute (A.attribute "aria-current" "true") ]
                                    |> Query.has [ text "second.rs" ]
                            , \_ -> renderReview second |> Query.has [ class "weights-dock", attribute (A.value ".rs") ]
                            , \_ -> Expect.equal (Just (Just 2.5)) (Maybe.map (.panel >> .liveTraceabilityWeight) second.viewer)
                            ]
                            ()
        , test "file overview follows next and previous without showing PR-wide scores" <|
            \_ ->
                let
                    initial =
                        review reviewSnapshot

                    attachScores viewer =
                        { viewer
                            | scored =
                                List.map
                                    (\pr ->
                                        { pr
                                            | files =
                                                List.map
                                                    (\file ->
                                                        if file.path == "first.rs" then
                                                            { file | added = 25, removed = 2, breakdown = Just { sampleBreakdown | addedPoints = 7.5 } }

                                                        else
                                                            { file | added = 11, removed = 3, points = Just 0 }
                                                    )
                                                    pr.files
                                        }
                                    )
                                    viewer.scored
                        }

                    first =
                        { initial | viewer = Maybe.map attachScores initial.viewer }
                            |> send (Viewer.SelectFile (Just "first.rs"))

                    navigate label state =
                        renderReview state
                            |> Query.find [ tag "button", containing [ text label ] ]
                            |> Event.simulate Event.click
                            |> Event.toResult
                            |> Result.map (\msg -> Report.update (\_ -> Cmd.none) msg state |> Tuple.first)

                    overview state =
                        renderReview state |> Query.find [ class "file-overview" ]

                    card label value =
                        Query.find [ class "kpi", containing [ text label ] ] >> Query.has [ class "value", containing [ text value ] ]
                in
                case navigate "Next file →" first of
                    Err message ->
                        Expect.fail message

                    Ok second ->
                        case navigate "← Previous file" second of
                            Err message ->
                                Expect.fail message

                            Ok previous ->
                                Expect.all
                                    [ \_ -> overview first |> card "Lines added" "25"
                                    , \_ -> overview first |> card "Lines removed" "2"
                                    , \_ -> overview first |> card "Added points" "7.5"
                                    , \_ -> overview first |> Query.has [ text "Adjusted added points" ]
                                    , \_ -> overview second |> card "Lines added" "11"
                                    , \_ -> overview second |> card "Lines removed" "3"
                                    , \_ -> overview second |> card "Added points" "0.0"
                                    , \_ -> overview second |> Query.hasNot [ text "Adjusted added points" ]
                                    , \_ -> overview previous |> card "Added points" "7.5"
                                    , \_ -> send (Viewer.SelectFile Nothing) previous |> renderReview |> Query.hasNot [ class "file-overview" ]
                                    ]
                                    ()
        , test "a lazy response fills the active file without moving to the original selection or hiding weights" <|
            \_ ->
                let
                    state =
                        review reviewSnapshot
                            |> send Viewer.WhatIf
                            |> send (Viewer.SelectFile (Just "first.rs"))
                            |> send (Viewer.SelectFile (Just "second.rs"))
                            |> Report.update (\_ -> Cmd.none)
                                (Report.FileReviewLoaded "2026-01-05T00:00:00Z"
                                    ( "example", 1 )
                                    (Ok (Dict.singleton "second.rs" { isTest = False, hasSourceText = False, rows = [] }))
                                )
                            |> Tuple.first
                in
                Expect.all
                    [ \_ -> renderReview state |> Query.has [ class "weights-dock", class "source-review" ]
                    , \_ ->
                        renderReview state
                            |> Query.find [ class "file-overview" ]
                            |> Query.has [ text "No file-level score was recorded for this file." ]
                    , \_ -> Expect.equal (Just ( ( "example", 1 ), "second.rs" )) (Maybe.andThen Viewer.selectedFile state.viewer)
                    ]
                    ()
        , test "the modern viewer expands the selected file's charts without replacing source review" <|
            \_ ->
                let
                    initial =
                        review reviewSnapshot

                    attachScore viewer =
                        { viewer
                            | scored =
                                List.map
                                    (\pr ->
                                        { pr
                                            | files =
                                                List.map
                                                    (\file ->
                                                        if file.path == "first.rs" then
                                                            { file | breakdown = Just sampleBreakdown }

                                                        else
                                                            file
                                                    )
                                                    pr.files
                                        }
                                    )
                                    viewer.scored
                        }

                    first =
                        { initial | viewer = Maybe.map attachScore initial.viewer }
                            |> send (Viewer.SelectFile (Just "first.rs"))

                    click =
                        renderReview first
                            |> Query.find [ tag "button", attribute (A.attribute "aria-expanded" "false") ]
                            |> Event.simulate Event.click
                            |> Event.toResult
                in
                case click of
                    Err message ->
                        Expect.fail message

                    Ok msg ->
                        let
                            opened =
                                Report.update (\_ -> Cmd.none) msg first |> Tuple.first
                        in
                        Expect.all
                            [ \_ -> renderReview opened |> Query.has [ class "score-gallery", class "file-evidence-title", text "Hide score charts" ]
                            , \_ -> send (Viewer.SelectFile (Just "second.rs")) opened |> renderReview |> Query.hasNot [ class "score-gallery" ]
                            ]
                            ()
        ]


render : String -> Query.Single Report.Msg
render =
    loaded >> Report.view identity [] >> Query.fromHtml


loaded : String -> Report.State
loaded payload =
    Report.load (Report.init Nothing)
        |> Tuple.first
        |> Report.update (\_ -> Cmd.none) (Report.Loaded 1 (D.decodeString Report.snapshotDecoder payload |> Result.mapError (D.errorToString >> Http.BadBody)))
        |> Tuple.first


review : String -> Report.State
review payload =
    let
        state : Report.State
        state =
            loaded payload
    in
    state.viewer
        |> Maybe.andThen (.data >> .report >> .prs >> List.head)
        |> Maybe.map
            (\pr ->
                send (Viewer.Inspect pr) state
            )
        |> Maybe.withDefault state


send : Viewer.Msg -> Report.State -> Report.State
send msg =
    Report.update (\_ -> Cmd.none) (Report.ViewerMsg msg) >> Tuple.first


renderReview : Report.State -> Query.Single Report.Msg
renderReview =
    Report.view identity [] >> Query.fromHtml


reviewSnapshot : String
reviewSnapshot =
    let
        file path =
            """{"identity":{"row_type":"file","user":"Alice","repo":"example","pr_id":1,
                "title":null,"created_on":null,"merged_on":null,"pr_state":"merged","pr_url":null,
                "source_commit_hash":null,"dest_commit_hash":null,"prs":null},
                "counts":{"total":{"added":4,"removed":0,"net":4,"total_change":4},"breakdown":null,"line_stats":null},
                "summary":null,"file":{"path":"""
                ++ E.encode 0 (E.string path)
                ++ ""","status":"added"},"module":null,"monthly_trend":null,"loc_velocity":null,
                    "churn":null,"weighted_loc":null}"""
    in
    oldPrSnapshot
        |> String.replace "\"weighted_loc\":null}]" ("\"weighted_loc\":null}," ++ file "first.rs" ++ "," ++ file "second.rs" ++ "]")
        |> String.replace "\"version\":1" "\"version\":1,\"file_details\":true,\"file_review\":[{\"repo\":\"example\",\"pr_id\":1}]"


oldPrSnapshot : String
oldPrSnapshot =
    String.replace "\"rows\":[]"
        """ "rows":[{"identity":{"row_type":"pr","user":"Alice","repo":"example","pr_id":1,
            "title":"Example","created_on":"2026-01-01","merged_on":"2026-01-02","pr_state":"merged",
            "pr_url":null,"source_commit_hash":null,"dest_commit_hash":null,"prs":null},
            "counts":{"total":{"added":4,"removed":0,"net":4,"total_change":4},"breakdown":null,"line_stats":null},
            "summary":null,"file":null,"module":null,"monthly_trend":null,"loc_velocity":null,
            "churn":null,"weighted_loc":null}]"""
        emptySnapshot


emptySnapshot : String
emptySnapshot =
    """{"version":1,"scanned_at":"2026-01-05T00:00:00Z",
        "scope":{"repos":["example"],"since":null,"until":null,"includes_open":true},
        "rows":[],"weights":"""
        ++ E.encode 0 (GT.effortWeightsEncoder baseWeights)
        ++ "}"
