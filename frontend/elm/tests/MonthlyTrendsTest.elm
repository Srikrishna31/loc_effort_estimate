module MonthlyTrendsTest exposing (suite)

{-| Phase 3 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): proves `MonthlyTrends.points`
extracts exactly the rows `render_delivered_charts_html`'s own `month_rows`
would chart -- every `monthlyTrend`-bearing row except the trailing
`"TOTAL"` row -- and converts `Int` PR counts to `Float` without transposing
opened/merged.
-}

import Decode exposing (decodeRows)
import Expect
import MonthlyTrends exposing (points)
import Test exposing (Test, describe, test)


rowJson : { month : String, opened : Int, merged : Int } -> String
rowJson info =
    """
    {
        "identity": {
            "row_type": "monthly_trend",
            "user": "",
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
        "monthly_trend": { "month": \""""
        ++ info.month
        ++ """", "opened_prs": """
        ++ String.fromInt info.opened
        ++ """, "merged_prs": """
        ++ String.fromInt info.merged
        ++ """ },
        "loc_velocity": null,
        "churn": null,
        "weighted_loc": null
    }
    """


nonTrendRowJson : String
nonTrendRowJson =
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
    describe "MonthlyTrends.points"
        [ test "excludes the trailing TOTAL row and rows with no monthlyTrend at all" <|
            \_ ->
                let
                    json : String
                    json =
                        "["
                            ++ rowJson { month = "2026-08", opened = 3, merged = 2 }
                            ++ ", "
                            ++ rowJson { month = "2026-09", opened = 0, merged = 1 }
                            ++ ", "
                            ++ rowJson { month = "TOTAL", opened = 3, merged = 3 }
                            ++ ", "
                            ++ nonTrendRowJson
                            ++ "]"
                in
                case decodeRows json of
                    Ok rows ->
                        points rows
                            |> List.map .month
                            |> Expect.equal [ "2026-08", "2026-09" ]

                    Err error ->
                        Expect.fail (Debug.toString error)
        , test "carries opened/merged through as Float, un-transposed" <|
            \_ ->
                case decodeRows ("[" ++ rowJson { month = "2026-08", opened = 3, merged = 2 } ++ "]") of
                    Ok rows ->
                        points rows
                            |> Expect.equal [ { month = "2026-08", opened = 3.0, merged = 2.0 } ]

                    Err error ->
                        Expect.fail (Debug.toString error)
        , test "returns an empty list when there's no monthly trend data at all" <|
            \_ ->
                case decodeRows ("[" ++ nonTrendRowJson ++ "]") of
                    Ok rows ->
                        Expect.equal [] (points rows)

                    Err error ->
                        Expect.fail (Debug.toString error)
        ]
