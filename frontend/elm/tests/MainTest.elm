module MainTest exposing (suite)

{-| Phase 3 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): replaces the Phase 0
toolchain-proof smoke test now that `Main.elm` has real behavior --
`init`'s `DecodeError`/`Loaded` branching on its `String` flags, and
`view`'s own branching on top of that (`Model.view` only vs. `Model.view`
plus the mounted `MonthlyTrends.view`, told apart here via
`Test.Html.Query`'s `tag "svg"` -- `Model.view` never renders one,
`MonthlyTrends.view`'s `C.chart` always does once it has data).
`update`/`TrendMsg` plumbing itself is a one-line pass-through to
`MonthlyTrends.update` with nothing `Main`-specific to assert beyond what
compiling it already proves, so it isn't separately tested here.
-}

import Expect
import Main exposing (init, view)
import Model exposing (Model(..))
import Test exposing (Test, describe, test)
import Test.Html.Query as Query
import Test.Html.Selector exposing (tag)


oneRowJson : String
oneRowJson =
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
        "monthly_trend": { "month": "2026-08", "opened_prs": 3, "merged_prs": 2 },
        "loc_velocity": null,
        "churn": null,
        "weighted_loc": null
    }
    """


suite : Test
suite =
    describe "Main"
        [ test "init on malformed flags yields a DecodeError report" <|
            \_ ->
                let
                    ( model, _ ) =
                        init "{ not valid Row JSON }"
                in
                case model.report of
                    DecodeError _ ->
                        Expect.pass

                    Loaded _ ->
                        Expect.fail "expected DecodeError from malformed flags"
        , test "init on valid flags yields Loaded with the right row count" <|
            \_ ->
                let
                    ( model, _ ) =
                        init ("[" ++ oneRowJson ++ "]")
                in
                case model.report of
                    Loaded rows ->
                        Expect.equal 1 (List.length rows)

                    DecodeError message ->
                        Expect.fail ("expected Loaded, got DecodeError " ++ message)
        , test "view on DecodeError renders no SVG chart" <|
            \_ ->
                let
                    ( model, _ ) =
                        init "{ not valid Row JSON }"
                in
                view model
                    |> Query.fromHtml
                    |> Query.hasNot [ tag "svg" ]
        , test "view on Loaded additionally mounts MonthlyTrends.view's SVG chart" <|
            \_ ->
                let
                    ( model, _ ) =
                        init ("[" ++ oneRowJson ++ "]")
                in
                view model
                    |> Query.fromHtml
                    |> Query.has [ tag "svg" ]
        ]
