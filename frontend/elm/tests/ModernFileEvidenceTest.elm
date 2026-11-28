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
                            {"start":1,"end":2,"bucket":"New","size_units":2,"weight":1,"complexity":1,"points":2}
                        ]}},
                        {"repo":"beta","pr_id":7,"files":{"same.rs":[
                            {"start":9,"end":9,"bucket":"Formatting","size_units":1,"weight":0,"complexity":1,"points":0}
                        ]}}
                    ]
                    """

                lookup : String -> FileEvidence.Index -> Maybe (List ( Int, Float ))
                lookup repo index =
                    Dict.get ( repo, 7 ) index
                        |> Maybe.andThen (Dict.get "same.rs")
                        |> Maybe.map (List.map (\range -> ( range.start, range.points )))
            in
            Json.Decode.decodeString FileEvidence.decoder input
                |> Result.map (\index -> ( lookup "alpha" index, lookup "beta" index, lookup "unknown" index ))
                |> Expect.equal (Ok ( Just [ ( 1, 2 ) ], Just [ ( 9, 0 ) ], Nothing ))
