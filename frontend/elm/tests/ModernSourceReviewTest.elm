module ModernSourceReviewTest exposing (suite)

import Dict
import Expect
import Json.Decode as D
import Modern.Data as Data
import Modern.Diff as Diff
import Modern.FileEvidence as Evidence
import Modern.SourceReview as Review
import Test exposing (Test, describe, test)
import Test.Html.Event as Event
import Test.Html.Query as Query
import Test.Html.Selector exposing (class, tag, text)


suite : Test
suite =
    describe "File diff"
        [ test "on-demand lines omit source without losing scoring inputs" <|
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
        , test "all layouts display the same scored addition and separate removal charge" <|
            \_ ->
                Expect.all
                    (List.map
                        (\layout _ ->
                            let
                                diff =
                                    rendered layout True False 250
                            in
                            Expect.all
                                [ \_ -> diff |> Query.findAll [ class "diff-added" ] |> Query.index 0 |> Query.has [ text "new()", text "1.500 → 2.500", text "Scanned: (3 ÷ 6) × 3 = 1.5" ]
                                , \_ -> diff |> Query.findAll [ class "diff-removed" ] |> Query.index 0 |> Query.has [ text "old()", text "0.500", text "Removed: (2 ÷ 4) × 1 = 0.5" ]
                                ]
                                ()
                        )
                        [ Diff.SideBySide, Diff.Integrated, Diff.OverUnder ]
                    )
                    ()
        , test "file review derives a line formula from the actual range and token counts" <|
            \_ ->
                let
                    pr =
                        Data.Pr 42 "Example" "Author" "repo" Data.Merged Nothing "" Nothing Nothing 2 1 Nothing Nothing Nothing []

                    range =
                        Evidence.Range 8 9 "New" 8 0.5 1 4 False [] 1 Nothing

                    file =
                        { isTest = False
                        , hasSourceText = True
                        , rows =
                            [ Diff.Line "-" (Just 8) Nothing "old()" 0
                            , Diff.Line "+" Nothing (Just 8) "new()" 3
                            , Diff.Line "+" Nothing (Just 9) "other()" 1
                            ]
                        }

                    removals =
                        """[{"repo":"repo","pr_id":42,"files":{},"removals":{"file.rs":{"8":[{"line_tokens":2,"range_tokens":4,"range_points":1}],"9":0.25}}}]"""
                            |> D.decodeString Evidence.decoder
                            |> Result.toMaybe
                            |> (\index -> Evidence.removalsForFile index ( "repo", 42 ) "file.rs")
                in
                Review.view
                    { index = Dict.singleton ( "repo", 42 ) (Dict.singleton "file.rs" file)
                    , evidence = Dict.singleton "file.rs" [ range ]
                    , removals = removals
                    , original = pr
                    , live = pr
                    , neutral = pr
                    , path = "file.rs"
                    , layout = Diff.Integrated
                    , scoredOnly = False
                    , limit = 250
                    }
                    identity
                    Diff.Integrated
                    Diff.Integrated
                    |> Query.fromHtml
                    |> Query.has
                        [ text "Range points: 8 size units × 0.5 effective bucket weight × 1 complexity = 4"
                        , text "Scanned contribution: (3 ÷ 4) × 4 = 3"
                        , text "Scanned contribution: (1 ÷ 4) × 4 = 1"
                        , text "What-if contribution before file-type adjustment: (3 ÷ 4) × (4 ÷ 4) × 0 = 0"
                        , text "Removal contribution: (2 ÷ 4) × 1 range points = 0.5"
                        ]
        , test "split view aligns only within change blocks and pads unequal sides" <|
            \_ ->
                let
                    diff =
                        rendered Diff.SideBySide True False 250
                in
                Expect.all
                    [ \_ -> diff |> Query.findAll [ class "diff-pair" ] |> Query.index 1 |> Query.has [ text "old()", text "new()", text "1.500 → 2.500", text "0.500" ]
                    , \_ -> diff |> Query.findAll [ class "diff-pair" ] |> Query.index 2 |> Query.has [ class "diff-empty", text "addedOnly()" ]
                    , \_ -> diff |> Query.findAll [ class "diff-pair" ] |> Query.index 3 |> Query.has [ text "keep()" ]
                    ]
                    ()
        , test "over/under groups before and after without changing scores" <|
            \_ ->
                let
                    diff =
                        rendered Diff.OverUnder True False 250
                in
                Expect.all
                    [ \_ -> diff |> Query.findAll [ class "diff-heading" ] |> Query.index 0 |> Query.has [ text "Before" ]
                    , \_ -> diff |> Query.findAll [ class "diff-heading" ] |> Query.index 1 |> Query.has [ text "After" ]
                    , \_ -> diff |> Query.findAll [ class "diff-added" ] |> Query.index 0 |> Query.has [ text "1.500 → 2.500" ]
                    ]
                    ()
        , test "layout switch dispatches the selected mode" <|
            \_ ->
                rendered Diff.Integrated True False 250
                    |> Query.find [ class "diff-layouts" ]
                    |> Query.findAll [ tag "button" ]
                    |> Query.index 0
                    |> Event.simulate Event.click
                    |> Event.expect Diff.SideBySide
        , test "metadata-only review shows attribution without rendering source" <|
            \_ ->
                rendered Diff.Integrated False True 250
                    |> Expect.all
                        [ Query.has [ text "Changed range", text "Added · 3 tokens", text "1.500 → 2.500", text "0.500" ]
                        , Query.hasNot [ text "old()" ]
                        , Query.hasNot [ text "new()" ]
                        , Query.hasNot [ class "diff-context" ]
                        ]
        , test "pagination keeps headings with their lines" <|
            \_ ->
                rendered Diff.OverUnder True False 2
                    |> Expect.all
                        [ Query.has [ text "Show more lines" ]
                        , Query.hasNot [ class "diff-hunk" ]
                        , Query.hasNot [ class "diff-heading" ]
                        ]
        ]


rendered : Diff.Layout -> Bool -> Bool -> Int -> Query.Single Diff.Layout
rendered layout hasSource scoredOnly limit =
    let
        score row =
            case ( row.kind, row.old, row.new ) of
                ( "+", _, Just 8 ) ->
                    Just { scanned = 1.5, live = 2.5, calculation = [ "Scanned: (3 ÷ 6) × 3 = 1.5" ] }

                ( "-", Just 8, _ ) ->
                    Just { scanned = 0.5, live = 0.5, calculation = [ "Removed: (2 ÷ 4) × 1 = 0.5" ] }

                _ ->
                    Nothing

        line kind old new source tokens =
            { kind = kind, old = old, new = new, source = source, tokens = tokens }
    in
    Diff.view { layout = layout, hasSource = hasSource, score = score, scoredOnly = scoredOnly, limit = limit }
        identity
        layout
        layout
        [ line "@" Nothing Nothing "@@ -8,2 +8,3 @@" 0
        , line "-" (Just 8) Nothing "old()" 0
        , line "+" Nothing (Just 8) "new()" 3
        , line "+" Nothing (Just 9) "addedOnly()" 3
        , line " " (Just 9) (Just 10) "keep()" 0
        ]
        |> Query.fromHtml
