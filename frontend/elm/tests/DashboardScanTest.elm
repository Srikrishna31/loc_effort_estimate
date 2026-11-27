module DashboardScanTest exposing (suite)

import Dashboard.Scan as Scan
import Expect
import Html.Attributes as A
import Http
import Json.Decode as D
import Test exposing (Test, describe, test)
import Test.Html.Query as Query
import Test.Html.Selector exposing (attribute, disabled, tag, text)
import Time


suite : Test
suite =
    describe "Dashboard scan progress"
        [ test "a running scan is visible on first load, including its completed repository passes" <|
            \_ ->
                withStatus running 0 (Tuple.first Scan.init) <|
                    \state _ ->
                        Scan.view True state
                            |> Query.fromHtml
                            |> Query.has
                                [ text "Scanning open pull requests… 2 of 4 repository passes complete."
                                , disabled True
                                , tag "progress"
                                , attribute (A.attribute "max" "4")
                                , attribute (A.attribute "value" "2")
                                ]
        , test "setup and saving show an indeterminate bar; other pages cannot start scans" <|
            \_ ->
                withStatus saving 0 (Tuple.first Scan.init) <|
                    \state _ ->
                        Scan.view False state
                            |> Query.fromHtml
                            |> Expect.all
                                [ Query.has [ text "Saving scan results…", tag "progress" ]
                                , Query.hasNot [ attribute (A.attribute "value" "4") ]
                                , Query.hasNot [ tag "button" ]
                                ]
        , test "old responses cannot stop a newly started scan" <|
            \_ ->
                let
                    ( state, _, _ ) =
                        Scan.update Scan.Start (Tuple.first Scan.init)
                in
                withStatus done 0 state <|
                    \next refresh ->
                        Expect.all
                            [ \_ -> Expect.equal False refresh
                            , \_ -> Scan.view True next |> Query.fromHtml |> Query.has [ text "Starting scan…" ]
                            ]
                            ()
        , test "a transient status fetch failure leaves the scan in progress" <|
            \_ ->
                withStatus running 0 (Tuple.first Scan.init) <|
                    \state _ ->
                        let
                            ( next, _, _ ) =
                                Scan.update (Scan.StatusReceived 0 (Err Http.NetworkError)) state
                        in
                        Scan.view True next
                            |> Query.fromHtml
                            |> Query.has [ text "Scan status unavailable. Retrying…", disabled True, tag "progress" ]
        , test "successful completion triggers exactly one data reload" <|
            \_ ->
                withStatus running 0 (Tuple.first Scan.init) <|
                    \state _ ->
                        withStatus done 0 state <|
                            \next refresh ->
                                withStatus done 0 next <|
                                    \same refreshAgain ->
                                        Expect.all
                                            [ \_ -> Expect.equal ( True, False ) ( refresh, refreshAgain )
                                            , \_ ->
                                                Scan.view True same
                                                    |> Query.fromHtml
                                                    |> Expect.all
                                                        [ Query.has [ text "Scan complete. 12 pull requests saved.", disabled False ]
                                                        , Query.hasNot [ tag "progress" ]
                                                        ]
                                            ]
                                            ()
        , test "the completed-scan age and next scheduled scan count down without reloading" <|
            \_ ->
                withStatus scheduled 0 (Tuple.first Scan.init) <|
                    \state _ ->
                        let
                            ( next, _, refresh ) =
                                Scan.update (Scan.Tick (Time.millisToPosix 1100000)) state
                        in
                        Expect.all
                            [ \_ -> Expect.equal False refresh
                            , \_ -> Scan.view True next |> Query.fromHtml |> Query.has [ text "1m 40s ago", text "Next scheduled scan in 2m 0s" ]
                            ]
                            ()
        ]


withStatus : String -> Int -> Scan.State -> (Scan.State -> Bool -> Expect.Expectation) -> Expect.Expectation
withStatus json generation state check =
    case D.decodeString Scan.statusDecoder json of
        Ok status ->
            let
                ( next, _, refresh ) =
                    Scan.update (Scan.StatusReceived generation (Ok status)) state
            in
            check next refresh

        Err error ->
            Expect.fail (D.errorToString error)


running : String
running =
    """{"running":true,"finished_at":null,"last_result":null,"last_pr_count":null,"last_error":null,
        "progress":{"phase":"open","completed_repository_passes":2,"total_repository_passes":4}}"""


saving : String
saving =
    """{"running":true,"finished_at":null,"last_result":null,"last_pr_count":null,"last_error":null,
        "progress":{"phase":"saving","completed_repository_passes":4,"total_repository_passes":4}}"""


done : String
done =
    """{"running":false,"finished_at":"2026-01-01T10:00:00Z","last_result":"ok","last_pr_count":12,"last_error":null,"progress":null}"""


scheduled : String
scheduled =
    """{"running":false,"finished_at":"1970-01-01T00:16:40Z","last_result":"ok",
        "last_pr_count":12,"last_error":null,"progress":null,"finished_at_unix":1000,"next_scan_at_unix":1220}"""
