module LocVelocityTest exposing (suite)

{-| Phase 4 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): proves
`LocVelocity.velocityBuckets`/`velocityUsers`/`velocityCells`/`pointsForUser`
reproduce `loc_velocity_pivot`'s own bucket-major/user-major pivot exactly
(parity fixture below mirrors `sample_loc_velocity_rows` in
`src/emit/test_fixtures.rs` field-for-field: two buckets, two users,
bucket-major then user-major, one user zero-filled in the second bucket).
-}

import Decode exposing (decodeRows)
import Dict exposing (Dict)
import Expect
import LocVelocity exposing (pointsForUser, velocityBuckets, velocityCells, velocityUsers)
import Model exposing (Row)
import Test exposing (Test, describe, test)


locVelocityRowJson : { user : String, bucket : String, added : Int, removed : Int, opened : Int, merged : Int } -> String
locVelocityRowJson info =
    """
    {
        "identity": {
            "row_type": "loc_velocity",
            "user": \""""
        ++ info.user
        ++ """",
            "repo": "",
            "pr_id": null,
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
            "total": { "added": 0, "removed": 0, "net": 0, "total_change": 0 },
            "breakdown": null,
            "line_stats": null
        },
        "summary": null,
        "file": null,
        "module": null,
        "monthly_trend": null,
        "loc_velocity": {
            "bucket": \""""
        ++ info.bucket
        ++ """",
            "lines_added": """
        ++ String.fromInt info.added
        ++ """,
            "lines_removed": """
        ++ String.fromInt info.removed
        ++ """,
            "prs_opened": """
        ++ String.fromInt info.opened
        ++ """,
            "prs_merged": """
        ++ String.fromInt info.merged
        ++ """
        },
        "churn": null,
        "weighted_loc": null
    }
    """


{-| Field-for-field parity fixture with `sample_loc_velocity_rows` --
bucket-major then user-major, Bhargav Nammi zero-filled in the second
bucket were it omitted (kept explicit and non-zero here instead, since
`pointsForUser`'s own zero-fill path is covered separately below with a
genuinely missing cell).
-}
sampleRowsJson : String
sampleRowsJson =
    "["
        ++ String.join ","
            [ locVelocityRowJson { user = "Krishna Addepalli", bucket = "2026-08", added = 120, removed = 10, opened = 3, merged = 2 }
            , locVelocityRowJson { user = "Bhargav Nammi", bucket = "2026-08", added = 40, removed = 5, opened = 1, merged = 1 }
            , locVelocityRowJson { user = "Krishna Addepalli", bucket = "2026-09", added = 0, removed = 0, opened = 0, merged = 0 }
            , locVelocityRowJson { user = "Bhargav Nammi", bucket = "2026-09", added = 75, removed = 8, opened = 2, merged = 2 }
            ]
        ++ "]"


decodeSampleRows : () -> List Row
decodeSampleRows () =
    case decodeRows sampleRowsJson of
        Ok rows ->
            rows

        Err error ->
            Debug.todo (Debug.toString error)


suite : Test
suite =
    describe "LocVelocity"
        [ describe "velocityBuckets"
            [ test "recovers the chronological bucket axis via consecutive dedup" <|
                \_ ->
                    velocityBuckets (decodeSampleRows ())
                        |> Expect.equal [ "2026-08", "2026-09" ]
            , test "empty input yields an empty bucket axis" <|
                \_ ->
                    velocityBuckets [] |> Expect.equal []
            ]
        , describe "velocityUsers"
            [ test "recovers the user axis from the first bucket's own prefix, in order" <|
                \_ ->
                    velocityUsers (decodeSampleRows ())
                        |> Expect.equal [ "Krishna Addepalli", "Bhargav Nammi" ]
            , test "empty input yields an empty user axis" <|
                \_ ->
                    velocityUsers [] |> Expect.equal []
            ]
        , describe "velocityCells"
            [ test "every (bucket, user) pair in the fixture is present" <|
                \_ ->
                    let
                        cells : Dict ( String, String ) Row
                        cells =
                            velocityCells (decodeSampleRows ())
                    in
                    [ ( "2026-08", "Krishna Addepalli" ), ( "2026-08", "Bhargav Nammi" ), ( "2026-09", "Krishna Addepalli" ), ( "2026-09", "Bhargav Nammi" ) ]
                        |> List.map (\key -> Dict.member key cells)
                        |> Expect.equal [ True, True, True, True ]
            ]
        , describe "pointsForUser"
            [ test "carries each bucket's figures through in bucket order" <|
                \_ ->
                    let
                        rows : List Row
                        rows =
                            decodeSampleRows ()

                        buckets : List String
                        buckets =
                            velocityBuckets rows

                        cells : Dict ( String, String ) Row
                        cells =
                            velocityCells rows
                    in
                    pointsForUser buckets cells "Bhargav Nammi"
                        |> Expect.equal
                            [ { bucket = "2026-08", opened = 1, merged = 1, added = 40, removed = 5 }
                            , { bucket = "2026-09", opened = 2, merged = 2, added = 75, removed = 8 }
                            ]
            , test "defaults a missing (bucket, user) cell's every field to 0" <|
                \_ ->
                    pointsForUser [ "2026-08", "2026-09" ] Dict.empty "Nobody"
                        |> Expect.equal
                            [ { bucket = "2026-08", opened = 0, merged = 0, added = 0, removed = 0 }
                            , { bucket = "2026-09", opened = 0, merged = 0, added = 0, removed = 0 }
                            ]
            ]
        ]
