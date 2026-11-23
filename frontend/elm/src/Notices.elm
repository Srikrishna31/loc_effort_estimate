module Notices exposing (Notices, bulletSection, decoder, paragraphs)

{-| Decodes and renders the two free-text (not column-table) notice
blocks the `<details>`/legend/TOC phase still needs client-side --
direct port of `src/emit/html.rs`'s now-deleted `html_plain_lines`/
`html_bullet_section` helpers, same "every migrated section's own
chrome moves here" rationale as `Legend.elm`.

`weightedLoc` (`legend.rs`'s `weighted_loc_legend`) is the Report
table's "N/A" + assessment-caveat disclaimer, shown as plain `<p>`
paragraphs directly under that table's "Legend" section (mirrors
`render_html`'s former `html_plain_lines(&weighted_loc_legend())`
call site) -- see `ReportTable.elm`.

`weightedBreakdownOrientation` (`legend.rs`'s
`weighted_loc_breakdown_orientation`) is the Weighted Change
Breakdown section's "How to read this table" orientation, shown as
an `<h4>`/`<ul>` bullet list ahead of that section's tables (mirrors
`render_weighted_loc_breakdown_html`'s former
`html_bullet_section("How to read this table", ...)` call site) --
see `WeightedBreakdownTable.elm`. `render_elm_page_data_script` already
sends this list with the shared vec's own leading "How to read this
table:" label stripped (same `[1..]` slice the Rust original applied),
since this module supplies its own `<h4>` heading instead, same as the
Rust original did.

-}

import Html exposing (Html)
import Json.Decode exposing (Decoder)


type alias Notices =
    { weightedLoc : List String
    , weightedBreakdownOrientation : List String
    }


decoder : Decoder Notices
decoder =
    Json.Decode.map2 Notices
        (Json.Decode.field "weighted_loc" (Json.Decode.list Json.Decode.string))
        (Json.Decode.field "weighted_breakdown_orientation" (Json.Decode.list Json.Decode.string))


{-| Direct port of `html_plain_lines`: one `<p>` per line, nothing at all
(not even a wrapper) when `lines` is empty.
-}
paragraphs : List String -> Html msg
paragraphs lines =
    if List.isEmpty lines then
        Html.text ""

    else
        Html.div [] (List.map (\line -> Html.p [] [ Html.text line ]) lines)


{-| Direct port of `html_bullet_section`: an `<h4>heading</h4>` followed
by one `<li>` per line, nothing at all when `lines` is empty.
-}
bulletSection : String -> List String -> Html msg
bulletSection heading lines =
    if List.isEmpty lines then
        Html.text ""

    else
        Html.div []
            [ Html.h4 [] [ Html.text heading ]
            , Html.ul [] (List.map (\line -> Html.li [] [ Html.text line ]) lines)
            ]
