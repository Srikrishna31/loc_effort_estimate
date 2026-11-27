module ModernDataTest exposing (suite)

import Expect
import Generated.Types as GT
import Modern.Data as Data
import Modern.Stats as Stats
import Test exposing (Test, describe, test)


row : String -> GT.RowType -> GT.Row
row repo kind =
    { identity =
        { rowType = kind, repo = repo, prId = Just 1, user = "Reviewer", title = Just "Example", createdOn = Just "2025-12-31", mergedOn = Just "2026-01-02", prState = Just "merged", prUrl = Nothing, prs = Nothing, sourceCommitHash = Nothing, destCommitHash = Nothing }
    , counts = { total = { added = 50, removed = 3, net = 47, totalChange = 53 }, breakdown = Nothing, lineStats = Nothing }
    , file =
        if kind == GT.File then
            Just { path = repo ++ ".rs", status = "added" }

        else
            Nothing
    , summary = Nothing
    , moduleInfo = Nothing
    , churn = Nothing
    , monthlyTrend = Nothing
    , locVelocity = Nothing
    , weightedLoc = Nothing
    }


suite : Test
suite =
    describe "Modern report projection"
        [ test "PR numbers are repository-local; file rows do not contribute to delivered totals" <|
            \_ ->
                let
                    report : Data.Report
                    report =
                        Data.fromRows [ row "a" GT.Pr, row "b" GT.Pr, row "a" GT.File, row "b" GT.File, row "a" GT.GrandTotal ]
                in
                ( List.map (.files >> List.map .path) report.prs, Stats.sumBy .added report.prs )
                    |> Expect.equal ( [ [ "a.rs" ], [ "b.rs" ] ], 100 )
        , test "opening and merging belong to different periods" <|
            \_ ->
                let
                    report : Data.Report
                    report =
                        Data.fromRows [ row "a" GT.Pr ]

                    series : Stats.Monthly
                    series =
                        Stats.monthly report.months report.prs
                in
                Expect.equal ( [ 1, 0 ], [ 0, 1 ], [ 0, 50 ] ) ( series.opened, series.merged, series.added )
        ]
