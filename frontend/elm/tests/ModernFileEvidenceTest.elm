module ModernFileEvidenceTest exposing (suite)

import Dict
import Expect
import Html
import Json.Decode
import Modern.FileEvidence as FileEvidence
import Test exposing (Test, describe, test)
import Test.Html.Query as Query
import Test.Html.Selector exposing (text)


suite : Test
suite =
    describe "File evidence" [ repositoryScope, justificationPreview ]


justificationPreview : Test
justificationPreview =
    test "adjusting Polyspace leaves CTC at its scanned weight" <|
        \_ ->
            """[{"repo":"alpha","pr_id":7,"files":{},"justifications":{"a.cc":{"polyspace_lines":3,"ctc_lines":2,"polyspace_points":3,"ctc_points":1}}}]"""
                |> Json.Decode.decodeString FileEvidence.decoder
                |> Result.toMaybe
                |> (\index -> FileEvidence.viewJustifications index ( "alpha", 7 ) (Just "a.cc") (Dict.singleton "Polyspace" 2) Tuple.pair)
                |> Html.div []
                |> Query.fromHtml
                |> Query.has
                    [ text " · 3 changed lines · Scanned: 3.00 · What-if: 6.00"
                    , text " · 2 changed lines · Scanned: 1.00 · What-if: 1.00"
                    ]


repositoryScope : Test
repositoryScope =
    test "file evidence for the same PR number and path stays scoped to the repository" <|
        \_ ->
            let
                input : String
                input =
                    """
                    [
                        {"repo":"alpha","pr_id":7,"files":{"same.rs":[
                            {"start":1,"end":2,"bucket":"Copy","size_units":2,"weight":0.5,"complexity":1,"points":1,
                             "copy_sources":[{"path":"original.rs","commit":"base","line_range":[4,5],"kind":"exact_tokens","url":"https://bitbucket.org/ws/alpha/src/base/original.rs"}]}
                        ]}},
                        {"repo":"beta","pr_id":7,"files":{"same.rs":[
                            {"start":9,"end":9,"bucket":"Move","size_units":1,"weight":0.01,"complexity":1,"points":0.01,
                             "move_weight_scale":0.1,"moved_from":"previous.rs"}
                        ]}}
                    ]
                    """

                lookup : String -> FileEvidence.Index -> Maybe (List ( ( Int, Float ), List String, ( Float, Maybe String ) ))
                lookup repo index =
                    FileEvidence.forPr (Just index) ( repo, 7 )
                        |> Dict.get "same.rs"
                        |> Maybe.map
                            (List.map
                                (\range ->
                                    ( ( range.start, range.points )
                                    , List.map .path range.copySources
                                    , ( range.moveWeightScale, range.movedFrom )
                                    )
                                )
                            )
            in
            Json.Decode.decodeString FileEvidence.decoder input
                |> (\decoded ->
                        Expect.all
                            [ Result.map (\index -> ( lookup "alpha" index, lookup "beta" index, lookup "unknown" index ))
                                >> Expect.equal (Ok ( Just [ ( ( 1, 1 ), [ "original.rs" ], ( 1, Nothing ) ) ], Just [ ( ( 9, 0.01 ), [], ( 0.1, Just "previous.rs" ) ) ], Nothing ))
                            , Result.toMaybe
                                >> (\index -> FileEvidence.viewMoveSource index ( "beta", 7 ) "same.rs")
                                >> Query.fromHtml
                                >> Query.has [ text "Moved from:", text "previous.rs" ]
                            ]
                            decoded
                   )
