module DashboardReportTest exposing (suite)

import Dashboard.Report as Report
import Expect
import Generated.Types as GT
import Http
import Json.Decode as D
import Json.Encode as E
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


emptySnapshot : String
emptySnapshot =
    """{"version":1,"scanned_at":"2026-01-05T00:00:00Z",
        "scope":{"repos":["example"],"since":null,"until":null,"includes_open":true},
        "rows":[],"weights":"""
        ++ E.encode 0 (GT.effortWeightsEncoder baseWeights)
        ++ "}"
