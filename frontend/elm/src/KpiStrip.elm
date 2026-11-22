module KpiStrip exposing (view)

{-| The headline-numbers card strip shown right under the `<h1>`, direct
Elm port of `src/emit/html.rs`'s `render_kpi_stats_html` (now a thin mount
wrapper): contributor count plus the same merged/closed PR and
delivered-LOC totals as the Delivered (Merged) Summary table's own GRAND
TOTAL row, so a reader gets the whole report's shape before scrolling to
any one section.

No interaction state of its own (no sort/filter, nothing to hover), same
"a plain `Row -> Html msg` function, not a `Browser.element` section with
its own `State`/`Msg`" spirit as `Coefficients.elm` -- `Main.elm` calls
this directly from `viewSection`, no `Msg`/`update` wiring needed.

Rather than trust a server-computed GRAND TOTAL row, this recomputes the
six numbers from `Total` rows exactly like `DeliveredSummaryTable.elm`'s
own `grandTotalCells` does (`deliveredPrs`/`deliveredAdded`/
`deliveredRemoved`/`deliveredNet`/`closedPrs`, summed over `totalRows`) --
same "wrapper stays, numbers go client-side" split, duplicated in full
here rather than imported since `DeliveredSummaryTable` doesn't expose
those helpers and the two modules' only shared need is this handful of
one-line field accessors.

-}

import Generated.Types as GT
import Html exposing (Html, div, text)
import Html.Attributes exposing (class)
import Model exposing (Row)


totalRows : List Row -> List Row
totalRows rows =
    List.filter (\r -> r.identity.rowType == GT.Total) rows


deliveredPrs : Row -> Int
deliveredPrs row =
    row.summary |> Maybe.map (.delivered >> .prs) |> Maybe.withDefault 0


deliveredAdded : Row -> Int
deliveredAdded row =
    row.summary |> Maybe.map (.delivered >> .lines >> .added) |> Maybe.withDefault 0


deliveredRemoved : Row -> Int
deliveredRemoved row =
    row.summary |> Maybe.map (.delivered >> .lines >> .removed) |> Maybe.withDefault 0


deliveredNet : Row -> Int
deliveredNet row =
    row.summary |> Maybe.map (.delivered >> .lines >> .net) |> Maybe.withDefault 0


closedPrs : Row -> Int
closedPrs row =
    row.summary |> Maybe.map (.closed >> .prs) |> Maybe.withDefault 0


card : String -> String -> Html msg
card label value =
    div [ class "kpi-card" ]
        [ div [ class "kpi-value" ] [ text value ]
        , div [ class "kpi-label" ] [ text label ]
        ]


{-| Mirrors `render_kpi_stats_html`'s own early return: no `Total` rows at
all (no contributors) renders nothing, not a strip of zeroed-out cards --
same "nothing meaningful to show" gate `DeliveredSummaryTable.view`/
`Churn.view` already use for their own `Total`-row-derived content.
-}
view : List Row -> Html msg
view rows =
    case totalRows rows of
        [] ->
            text ""

        contributors ->
            div [ class "kpi-strip" ]
                [ card "Contributors" (String.fromInt (List.length contributors))
                , card "Delivered PRs" (String.fromInt (List.sum (List.map deliveredPrs contributors)))
                , card "Lines Added" (String.fromInt (List.sum (List.map deliveredAdded contributors)))
                , card "Lines Removed" (String.fromInt (List.sum (List.map deliveredRemoved contributors)))
                , card "Net Change" (String.fromInt (List.sum (List.map deliveredNet contributors)))
                , card "Closed PRs" (String.fromInt (List.sum (List.map closedPrs contributors)))
                ]
