module DecodeTest exposing (suite)

{-| Phase 2 task 1/4 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): proves
`Decode.elm` actually reads the real `--format json` wire shape via
`Generated.Types`'s machine-generated `rowDecoder`, and proves the
`DecodeError` `Model` variant (task 4's exit criteria) is reachable from
a deliberately malformed payload.
-}

import Decode exposing (decodeRows, modelFromRowsJson)
import Expect
import Generated.Types as GT
import Json.Decode as D
import Model exposing (Model(..))
import Test exposing (Test, describe, test)


minimalRowJson : String
minimalRowJson =
    """
    {
        "identity": {
            "row_type": "pr",
            "user": "alice",
            "repo": "repo1",
            "pr_id": 1,
            "title": null,
            "created_on": null,
            "merged_on": null,
            "pr_state": null,
            "pr_url": null,
            "dest_commit_hash": null,
            "source_commit_hash": null,
            "prs": null
        },
        "counts": {
            "total": { "added": 10, "removed": 2, "net": 8, "total_change": 12 },
            "breakdown": null,
            "line_stats": null
        },
        "summary": null,
        "file": null,
        "module": null,
        "monthly_trend": null,
        "loc_velocity": null,
        "churn": null,
        "weighted_loc": null
    }
    """


suite : Test
suite =
    describe "Decode"
        [ test "decodeRows reads a minimal real-shaped Row (including the `module` wire key)" <|
            \_ ->
                case decodeRows ("[" ++ minimalRowJson ++ "]") of
                    Ok rows ->
                        Expect.equal 1 (List.length rows)

                    Err error ->
                        Expect.fail (Debug.toString error)
        , test "a saved score without per-file data still decodes" <|
            \_ ->
                D.decodeString GT.weightedLocInfoDecoder
                    """{"status":"ok","points_added":10,"points_removed":null,"breakdown":null}"""
                    |> Result.map .perFile
                    |> Expect.equal (Ok [])
        , test "present but invalid per-file data is not treated as an older snapshot" <|
            \_ ->
                case D.decodeString GT.weightedLocInfoDecoder
                    """{"status":"ok","points_added":10,"points_removed":null,"breakdown":null,"per_file":false}""" of
                    Ok _ ->
                        Expect.fail "expected invalid per-file data to fail decoding"

                    Err _ ->
                        Expect.pass
        , test "modelFromRowsJson on valid JSON yields Loaded with the right row count" <|
            \_ ->
                case modelFromRowsJson ("[" ++ minimalRowJson ++ ", " ++ minimalRowJson ++ "]") of
                    Loaded rows ->
                        Expect.equal 2 (List.length rows)

                    DecodeError message ->
                        Expect.fail ("expected Loaded, got DecodeError " ++ message)
        , test "decodeRows on malformed JSON fails" <|
            \_ ->
                case decodeRows "{ not valid Row JSON }" of
                    Ok _ ->
                        Expect.fail "expected a decode failure on malformed JSON"

                    Err _ ->
                        Expect.pass
        , test "modelFromRowsJson on malformed JSON yields a non-empty DecodeError message" <|
            \_ ->
                case modelFromRowsJson "{ not valid Row JSON }" of
                    DecodeError message ->
                        Expect.notEqual "" message

                    Loaded _ ->
                        Expect.fail "expected DecodeError, got Loaded"
        ]
