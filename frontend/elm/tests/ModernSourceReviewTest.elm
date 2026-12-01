module ModernSourceReviewTest exposing (suite)

import Dict
import Expect
import Json.Decode as D
import Modern.SourceReview as Review
import Test exposing (Test, test)


suite : Test
suite =
    test "on-demand lines omit source without losing scoring inputs" <|
        \_ ->
            """{"file.rs":{"is_test":true,"has_source_text":false,
                 "rows":[{"kind":"+","old":null,"new":8,"tokens":4}]}}"""
                |> D.decodeString Review.filesDecoder
                |> Result.toMaybe
                |> Maybe.andThen (Dict.get "file.rs")
                |> Expect.equal
                    (Just
                        { isTest = True
                        , hasSourceText = False
                        , rows = [ { kind = "+", old = Nothing, new = Just 8, tokens = 4, source = "" } ]
                        }
                    )
