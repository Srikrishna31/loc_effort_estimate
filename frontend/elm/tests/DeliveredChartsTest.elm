module DeliveredChartsTest exposing (suite)

{-| Phase 4 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): proves
`DeliveredCharts.userEntries` extracts exactly the rows
`shared::delivered_summary_rows` would chart (every `RowType.Total` row,
defaulting a missing `summary`/`counts.breakdown` to `0`, no synthetic
"GRAND TOTAL" entry) and that `DeliveredCharts.paretoPoints` reproduces
`shared::pareto_sort_and_accumulate`'s own sort-descending/cumulative-%
behavior field-for-field (parity cases below mirror that function's own
`pareto_sort_and_accumulate_*` unit tests in `src/emit/shared.rs`).
-}

import DeliveredCharts exposing (paretoPoints, userEntries)
import Decode exposing (decodeRows)
import Expect
import Test exposing (Test, describe, test)


totalRowJson : { user : String, prs : Int, added : Int, removed : Int, totalChange : Int, closedPrs : Int } -> String
totalRowJson info =
    """
    {
        "identity": {
            "row_type": "total",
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
            "breakdown": {
                "new": { "added": 30, "removed": 5 },
                "modified": { "added": 20, "removed": 5 },
                "test": { "added": 10, "removed": 2 },
                "production": { "added": 40, "removed": 8 }
            },
            "line_stats": null
        },
        "summary": {
            "delivered": { "prs": """
        ++ String.fromInt info.prs
        ++ """, "lines": { "added": """
        ++ String.fromInt info.added
        ++ """, "removed": """
        ++ String.fromInt info.removed
        ++ """, "net": 0, "total_change": """
        ++ String.fromInt info.totalChange
        ++ """ } },
            "closed": { "prs": """
        ++ String.fromInt info.closedPrs
        ++ """, "lines": { "added": 0, "removed": 0, "net": 0, "total_change": 0 } }
        },
        "file": null,
        "module": null,
        "monthly_trend": null,
        "loc_velocity": null,
        "churn": null,
        "weighted_loc": null
    }
    """


nonTotalRowJson : String
nonTotalRowJson =
    """
    {
        "identity": {
            "row_type": "pr",
            "user": "Alice",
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


{-| A bare-minimum `RowType.Total` row with no `summary`/`counts.breakdown`
at all -- `toEntry`'s "default every optional field to 0" fallback path.
-}
emptyTotalRowJson : String
emptyTotalRowJson =
    """
    {
        "identity": {
            "row_type": "total",
            "user": "Bob",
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
        "loc_velocity": null,
        "churn": null,
        "weighted_loc": null
    }
    """


suite : Test
suite =
    describe "DeliveredCharts"
        [ describe "userEntries"
            [ test "excludes rows that aren't RowType.Total" <|
                \_ ->
                    case decodeRows ("[" ++ nonTotalRowJson ++ "]") of
                        Ok rows ->
                            userEntries rows |> Expect.equal []

                        Err error ->
                            Expect.fail (Debug.toString error)
            , test "carries a Total row's figures through, computing avgPerPr" <|
                \_ ->
                    case
                        decodeRows
                            ("[" ++ totalRowJson { user = "Alice", prs = 5, added = 50, removed = 10, totalChange = 60, closedPrs = 1 } ++ "]")
                    of
                        Ok rows ->
                            case userEntries rows of
                                [ entry ] ->
                                    Expect.all
                                        [ \e -> Expect.equal "Alice" e.user
                                        , \e -> Expect.equal 5 e.prs
                                        , \e -> Expect.equal 50 e.added
                                        , \e -> Expect.equal 10 e.removed
                                        , \e -> Expect.equal 60 e.totalChange
                                        , \e -> Expect.equal 10 e.avgPerPr
                                        , \e -> Expect.equal 1 e.closed
                                        , \e -> Expect.equal 30 e.newAdded
                                        , \e -> Expect.equal 20 e.modifiedAdded
                                        , \e -> Expect.equal 10 e.testAdded
                                        , \e -> Expect.equal 40 e.productionAdded
                                        ]
                                        entry

                                other ->
                                    Expect.fail ("expected exactly one entry, got " ++ Debug.toString other)

                        Err error ->
                            Expect.fail (Debug.toString error)
            , test "defaults every field to 0 (not a crash) when summary/breakdown are absent, and avgPerPr guards divide-by-zero" <|
                \_ ->
                    case decodeRows ("[" ++ emptyTotalRowJson ++ "]") of
                        Ok rows ->
                            case userEntries rows of
                                [ entry ] ->
                                    Expect.all
                                        [ \e -> Expect.equal "Bob" e.user
                                        , \e -> Expect.equal 0 e.prs
                                        , \e -> Expect.equal 0 e.added
                                        , \e -> Expect.equal 0 e.avgPerPr
                                        ]
                                        entry

                                other ->
                                    Expect.fail ("expected exactly one entry, got " ++ Debug.toString other)

                        Err error ->
                            Expect.fail (Debug.toString error)
            , test "never synthesizes a GRAND TOTAL entry (unlike shared::delivered_summary_rows, no row is appended)" <|
                \_ ->
                    case
                        decodeRows
                            ("[" ++ totalRowJson { user = "Alice", prs = 1, added = 1, removed = 0, totalChange = 1, closedPrs = 0 } ++ "]")
                    of
                        Ok rows ->
                            userEntries rows
                                |> List.map .user
                                |> Expect.equal [ "Alice" ]

                        Err error ->
                            Expect.fail (Debug.toString error)
            ]
        , describe "paretoPoints (parity with Rust's pareto_sort_and_accumulate)"
            [ test "sorts descending and reaches exactly 100% on the last point" <|
                \_ ->
                    paretoPoints [ ( "A", 10.0 ), ( "B", 50.0 ), ( "C", 40.0 ) ]
                        |> List.map (\p -> ( p.category, p.value, p.pct ))
                        |> Expect.equal [ ( "B", 50.0, 50.0 ), ( "C", 40.0, 90.0 ), ( "A", 10.0, 100.0 ) ]
            , test "is stable for ties, keeping their original relative order" <|
                \_ ->
                    paretoPoints [ ( "A", 10.0 ), ( "B", 10.0 ), ( "C", 5.0 ) ]
                        |> List.map .category
                        |> Expect.equal [ "A", "B", "C" ]
            , test "guards divide-by-zero when every value is 0" <|
                \_ ->
                    paretoPoints [ ( "A", 0.0 ), ( "B", 0.0 ) ]
                        |> List.map .pct
                        |> Expect.equal [ 0.0, 0.0 ]
            , test "empty input yields empty output" <|
                \_ ->
                    paretoPoints [] |> Expect.equal []
            ]
        ]
