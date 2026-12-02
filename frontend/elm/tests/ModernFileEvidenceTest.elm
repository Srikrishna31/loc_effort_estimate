module ModernFileEvidenceTest exposing (suite)

import Dict
import Expect
import Json.Decode
import Modern.FileEvidence as FileEvidence
import Test exposing (Test, test)


suite : Test
suite =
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
                            {"start":9,"end":9,"bucket":"Formatting","size_units":1,"weight":0,"complexity":1,"points":0}
                        ]}}
                    ]
                    """

                lookup : String -> FileEvidence.Index -> Maybe (List ( Int, Float, List String ))
                lookup repo index =
                    FileEvidence.forPr (Just index) ( repo, 7 )
                        |> Dict.get "same.rs"
                        |> Maybe.map (List.map (\range -> ( range.start, range.points, List.map .path range.copySources )))
            in
            Json.Decode.decodeString FileEvidence.decoder input
                |> Result.map (\index -> ( lookup "alpha" index, lookup "beta" index, lookup "unknown" index ))
                |> Expect.equal (Ok ( Just [ ( 1, 1, [ "original.rs" ] ) ], Just [ ( 9, 0, [] ) ], Nothing ))
