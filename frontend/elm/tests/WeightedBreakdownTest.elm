module WeightedBreakdownTest exposing (suite)

{-| `PR_FILE_LEVEL_CHARTS_PLAN.md` Phase A's own exit criterion: proves
`WeightedBreakdown.segmentsFor`/`totals`' single-row code path -- the
shape `viewFor` feeds them for a per-PR or per-file chart (`totals [b]`,
a one-element list, rather than the aggregate gallery's many-PR rollup)
-- reads every field into the right chart/segment, not just that the
many-row aggregate path (already exercised indirectly via `Main`'s own
decode-and-render flow) happens to work.

Reuses `ModelTest.sampleBreakdown` (every field a distinct value) as the
single `WeightedLocBreakdown` -- since `totals` folds over a one-element
list starting from an all-zero `Totals`, every segment's expected value
is just that one field read straight off the fixture, no arithmetic to
hand-verify beyond `moveLocality`'s own `max 0 (movedLines - movedLinesCrossPr)`
clamp.
-}

import Expect
import ModelTest exposing (sampleBreakdown)
import Test exposing (Test, describe, test)
import WeightedBreakdown exposing (Segment, SegmentsByChart, Totals, segmentsFor, totals)


segmentValues : List Segment -> List ( String, Float )
segmentValues segments =
    segments |> List.map (\s -> ( s.name, s.real ))


suite : Test
suite =
    describe "WeightedBreakdown.segmentsFor/totals, single-row path"
        (let
            t : Totals
            t =
                totals [ sampleBreakdown ]

            charts : SegmentsByChart
            charts =
                segmentsFor t
         in
         [ test "novelty segments read the single row's own bucket points" <|
            \_ ->
                segmentValues charts.novelty
                    |> Expect.equal
                        [ ( "Formatting", 1002.0 )
                        , ( "Low", 1003.0 )
                        , ( "Medium-Low", 1004.0 )
                        , ( "Medium-High", 1005.0 )
                        , ( "High", 1006.0 )
                        , ( "Move", 1007.0 )
                        , ( "Copy", 1008.0 )
                        , ( "New", 1009.0 )
                        ]
         , test "net direction segments read added/removed points" <|
            \_ ->
                segmentValues charts.netDirection
                    |> Expect.equal
                        [ ( "Added Points", 1000.0 )
                        , ( "Removed Points", 1001.0 )
                        ]
         , test "reuse volume segments read moved/copied line counts" <|
            \_ ->
                segmentValues charts.reuseVolume
                    |> Expect.equal
                        [ ( "Moved Lines", 2000.0 )
                        , ( "Copied Lines", 2002.0 )
                        ]
         , test "move locality segments split cross-PR vs in-PR-only moved lines" <|
            \_ ->
                segmentValues charts.moveLocality
                    |> Expect.equal
                        [ ( "Cross-PR Moved Lines", 2001.0 )
                        , ( "In-PR-only Moved Lines", 0.0 )
                        ]
         , test "artifact segments read content-type points" <|
            \_ ->
                segmentValues charts.artifact
                    |> Expect.equal
                        [ ( "Production", 1010.0 )
                        , ( "Test", 1011.0 )
                        , ( "Comment", 1012.0 )
                        , ( "Doc", 1013.0 )
                        , ( "Traceability", 1014.0 )
                        ]
         , test "production-vs-test segments read production/test points" <|
            \_ ->
                segmentValues charts.productionVsTest
                    |> Expect.equal
                        [ ( "Production Points", 1010.0 )
                        , ( "Test Points", 1011.0 )
                        ]
         ]
        )
