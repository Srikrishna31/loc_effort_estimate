module Toc exposing (view)

{-| The "Contents" jump nav -- the entire-HTML-rewrite's last remaining
server-side capability (`src/emit/html.rs`'s former `inject_heading_anchors`/
`render_toc_html` pair) to move client-side. Every section's own heading
now only exists inside that section's own Elm-rendered output (see
`html.rs`'s module doc comment), so a static scan of the server-rendered
body can never find anything to list anymore -- this module instead asks
each migrated section's own `tocLabel : List Row -> Maybe String`
directly (`Nothing` when that section's own presence gate says it has
nothing to show, `Just heading text` otherwise, e.g. `Churn.tocLabel`'s
dynamic "High-Churn Files (N files)" count) and pairs each present one
with a fixed, stable anchor id -- not derived from that label text, so a
later wording/count change can never silently break a jump link the way
re-slugifying per render would.

Each target anchor itself (`<a id="...">`) is each section's own `view`'s
responsibility, placed as the first element of its `<details>`'s
*content* (immediately after `</summary>`, never inside it) -- same
"ancestor revealing algorithm" placement rule `html.rs`'s own
`inject_heading_anchors` doc comment described for the server-rendered
version this replaces: a browser's fragment navigation only force-opens
a closed `<details>` for a navigation target in that second slot, never
one inside `<summary>` itself (always visible regardless of `open`).

Stateless (a pure `List Row -> Html msg`, no `Msg`/`State` of its own),
same shape as `KpiStrip.elm` -- this nav never changes once rendered, so
there is nothing for it to react to.
-}

import Churn
import DeliveredSummaryTable
import Html exposing (Html)
import Html.Attributes as HA
import LocVelocityTable
import Model exposing (Row)
import ModuleSummaryTable
import OpenPrsTable
import ReportTable
import WeightedBreakdownTable


{-| One present section's own `(anchor id, heading text)` pair -- see this
module's own doc comment for why the id is fixed per section rather than
derived from the (possibly dynamic) heading text.
-}
entries : List Row -> List ( String, String )
entries rows =
    List.filterMap identity
        [ DeliveredSummaryTable.tocLabel rows |> Maybe.map (Tuple.pair "delivered-summary")
        , ModuleSummaryTable.tocLabel rows |> Maybe.map (Tuple.pair "module-summary")
        , LocVelocityTable.tocLabel rows |> Maybe.map (Tuple.pair "loc-velocity")
        , Churn.tocLabel rows |> Maybe.map (Tuple.pair "churn")
        , WeightedBreakdownTable.tocLabel rows |> Maybe.map (Tuple.pair "weighted-breakdown")
        , ReportTable.tocLabel rows |> Maybe.map (Tuple.pair "report-table")
        , OpenPrsTable.tocLabel rows |> Maybe.map (Tuple.pair "open-prs")
        ]


{-| Mirrors `render_toc_html`'s own "fewer than two sections -> nothing"
gate exactly: a report with zero or one section has nothing worth
jumping between.
-}
view : List Row -> Html msg
view rows =
    let
        toc : List ( String, String )
        toc =
            entries rows
    in
    if List.length toc < 2 then
        Html.text ""

    else
        Html.div []
            [ Html.nav [ HA.class "toc", HA.id "contents" ]
                [ Html.strong [] [ Html.text "Contents" ]
                , Html.ul [] (List.map tocItem toc)
                ]
            , Html.a [ HA.class "back-to-contents", HA.href "#contents" ]
                [ Html.text "\u{2191} Back to Contents" ]
            ]


tocItem : ( String, String ) -> Html msg
tocItem ( id, label ) =
    Html.li [] [ Html.a [ HA.href ("#" ++ id) ] [ Html.text label ] ]
