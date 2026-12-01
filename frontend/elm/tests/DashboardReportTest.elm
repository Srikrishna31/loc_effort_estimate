module DashboardReportTest exposing (suite)

import Dashboard.Report as Report
import Expect
import Generated.Types as GT
import Http
import Json.Decode as D
import Json.Encode as E
import Modern.Viewer as Viewer
import ScoreTest exposing (baseWeights)
import Test exposing (Test, describe, test)
import Test.Html.Query as Query
import Test.Html.Selector exposing (text)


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
                openDrawer oldPrSnapshot
                    |> Query.has [ text "This saved report has no file details for this PR. Run Refresh on the Board to record them. No --file-details flag is needed." ]
        , test "a scan that included files can report a PR with none" <|
            \_ ->
                openDrawer (String.replace "\"version\":1" "\"version\":1,\"file_details\":true" oldPrSnapshot)
                    |> Query.has [ text "No changed files were included for this PR in the scan." ]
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


openDrawer : String -> Query.Single Report.Msg
openDrawer payload =
    let
        state : Report.State
        state =
            loaded payload
    in
    state.viewer
        |> Maybe.andThen (.data >> .report >> .prs >> List.head)
        |> Maybe.map
            (\pr ->
                Report.update (\_ -> Cmd.none) (Report.ViewerMsg (Viewer.Inspect pr)) state
                    |> Tuple.first
            )
        |> Maybe.withDefault state
        |> Report.overlay identity
        |> Query.fromHtml


oldPrSnapshot : String
oldPrSnapshot =
    String.replace "\"rows\":[]"
        (""" "rows":[{"identity":{"row_type":"pr","user":"Alice","repo":"example","pr_id":1,
            "title":"Example","created_on":"2026-01-01","merged_on":"2026-01-02","pr_state":"merged",
            "pr_url":null,"prs":null},
            "counts":{"total":{"added":4,"removed":0,"net":4,"total_change":4},"breakdown":null,"line_stats":null},
            "summary":null,"file":null,"module":null,"monthly_trend":null,"loc_velocity":null,
            "churn":null,"weighted_loc":null}]""")
        emptySnapshot


emptySnapshot : String
emptySnapshot =
    """{"version":1,"scanned_at":"2026-01-05T00:00:00Z",
        "scope":{"repos":["example"],"since":null,"until":null,"includes_open":true},
        "rows":[],"weights":"""
        ++ E.encode 0 (GT.effortWeightsEncoder baseWeights)
        ++ "}"
