module Legend exposing (Column, Legends, decoder, view)

{-| Decodes and renders a table's own "Column | Meaning" legend --
client-side port of `src/emit/legend.rs`/`html.rs`'s `html_legend_section`,
the entire-HTML-rewrite's `<details>`/legend/TOC phase: every migrated
section's legend lives here instead of staying a server-rendered
`<h3>Legend</h3><table class="legend">`.

The wire shape is one JSON object nested under `#page-data`'s own
`legends` field, keyed by section name -- `delivered` (the pilot
section, `DeliveredSummaryTable.elm`), `module` (`ModuleSummaryTable.elm`),
`loc_velocity` (`LocVelocityTable.elm`), `churn` (`Churn.elm`),
`weighted_breakdown` (`WeightedBreakdownTable.elm`), and
`report_and_open_prs` (`ReportTable.elm` -- the one legend shared by both
the Detailed LOC Report and Open/WIP PRs tables, see that module's own
doc comment). Each key's value is a flat `[[label, description], ...]`
array, a direct JSON encoding of `legend.rs`'s own
`Vec<(&'static str, &'static str)>` (serde's default tuple encoding), not
a `{label, description}` object -- cheaper to encode and exactly the
shape this module's `columnDecoder` expects.

-}

import Html exposing (Html)
import Html.Attributes as HA
import Json.Decode exposing (Decoder)


{-| One legend row: `(label, description)`, decoded straight off
`legend.rs`'s own `(&'static str, &'static str)` tuples -- see this
module's doc comment on the wire shape.
-}
type alias Column =
    ( String, String )


{-| One field per migrated section's own legend -- see this module's doc
comment for which Elm component reads each field.
-}
type alias Legends =
    { delivered : List Column
    , module_ : List Column
    , locVelocity : List Column
    , churn : List Column
    , weightedBreakdown : List Column
    , reportAndOpenPrs : List Column
    }


columnDecoder : Decoder Column
columnDecoder =
    Json.Decode.map2 Tuple.pair
        (Json.Decode.index 0 Json.Decode.string)
        (Json.Decode.index 1 Json.Decode.string)


decoder : Decoder Legends
decoder =
    Json.Decode.map6 Legends
        (Json.Decode.field "delivered" (Json.Decode.list columnDecoder))
        (Json.Decode.field "module" (Json.Decode.list columnDecoder))
        (Json.Decode.field "loc_velocity" (Json.Decode.list columnDecoder))
        (Json.Decode.field "churn" (Json.Decode.list columnDecoder))
        (Json.Decode.field "weighted_breakdown" (Json.Decode.list columnDecoder))
        (Json.Decode.field "report_and_open_prs" (Json.Decode.list columnDecoder))


{-| Direct port of `html_legend_section`'s markup: an `<h3>Legend</h3>`
followed by a `table.legend` with a `Column | Meaning` header row, one
`<tr>` per column -- renders nothing (not even the heading) when `columns`
is empty, so a mount given a `Legends` decode failure (treated as "no
legend data", see `Main.elm`'s own `Result.withDefault []`) degrades to
"table with no legend" rather than an empty, misleading heading.
-}
view : List Column -> Html msg
view columns =
    if List.isEmpty columns then
        Html.text ""

    else
        Html.div []
            [ Html.h3 [] [ Html.text "Legend" ]
            , Html.table [ HA.class "legend" ]
                [ Html.thead []
                    [ Html.tr []
                        [ Html.th [] [ Html.text "Column" ]
                        , Html.th [] [ Html.text "Meaning" ]
                        ]
                    ]
                , Html.tbody []
                    (List.map
                        (\( label, desc ) ->
                            Html.tr []
                                [ Html.td [] [ Html.text label ]
                                , Html.td [] [ Html.text desc ]
                                ]
                        )
                        columns
                    )
                ]
            ]
