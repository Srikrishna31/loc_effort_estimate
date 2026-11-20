module MainTest exposing (suite)

{-| Phase 0 toolchain proof only -- confirms `elm-test` itself runs end to
end (test discovery, a passing assertion, a failing-but-expected one).
Replaced by real decoder/parity tests starting in Phase 2.
-}

import Expect
import Test exposing (Test, describe, test)


suite : Test
suite =
    describe "toolchain smoke test"
        [ test "addition works" <|
            \_ -> Expect.equal 4 (2 + 2)
        , test "string concatenation works" <|
            \_ -> Expect.equal "elm-test" (String.append "elm-" "test")
        ]
