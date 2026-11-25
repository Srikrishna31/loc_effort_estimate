module Coefficients exposing (view)

{-| Renders the "Coefficients (Weighted Change Score)" reference: one
small sub-table per weight category (Novelty Bucket Weights, Complexity
Multiplier, Content-Type Factors, Removed Points, Traceability Pts, Size
Unit), direct Elm port of `src/emit/html.rs`'s former
`html_coefficients_table`/`render_coefficients_html` (removed as of this
module's introduction, Phase A of the entire-HTML-rewrite's post-stage-1
work -- `ELM_FRONTEND_IMPLEMENTATION_PLAN.md`). Same `table.coefficients`
CSS class (`templates/shared/head.html`) and `<h4>` sub-heading per table
as the Rust version, so nothing visually changes -- only how the markup
gets produced.

Takes the actual resolved `EffortWeights` this run used (built-in
`Default` merged with any `effort_weights:` config override in
`report_settings.yaml`, decoded from `#page-data`'s `weights` field -- see
`Decode.decodeWeights`), not a hardcoded default, so the numbers shown
always match the coefficients that actually produced this report. No
interaction state of its own (no sort/filter, nothing to hover) so this
is a plain `EffortWeights -> Html msg` function, not a `Browser.element`
section with its own `State`/`Msg` -- same "a mount doesn't have to carry
state for this pattern to fit it" spirit `Main.elm`'s doc comment already
established for table mounts over chart mounts.

Deliberately stops at the same six sub-tables/rows the Rust version had
(e.g. the Novelty Bucket Weights table excludes `bucketCopy`, even though
`Generated.Types.BucketWeights` carries it) -- `bucket_copy` only matters
when `--copy-detect` is passed, same opt-in spirit as the config's own
`copy_detect` section, and the pre-Elm reference never surfaced it either.

`view`'s first three arguments are each sub-table's own source of truth
-- `WeightedBreakdownTable.elm`'s `WeightsPanel.effectiveBuckets`/
`effectiveComplexity`/`effectiveContentFactors`, the report's own
defaults merged with any in-progress slider edits -- not necessarily
`w.buckets`/`w.complexity`/`w.content` themselves, so these tables always
match whatever weights the tables/charts next to them are actually
scoring with. Removed Points/Size Unit still read straight off `w`
(unedited -- neither has a slider of its own).
-}

import Html exposing (Html, code, h3, h4, p, table, tbody, td, text, th, thead, tr)
import Html.Attributes exposing (class)
import Model exposing (BucketWeights, ComplexityWeights, ContentFactors, EffortWeights)
import Round


{-| Formats a weight/factor to 2 decimal places, matching the Rust
version's `format!("{:.2}", ...)` everywhere it was used.
-}
f2 : Float -> String
f2 =
    Round.round 2


subTable : String -> Maybe String -> List String -> List (List String) -> Html msg
subTable label leadIn headers rows =
    Html.div []
        [ h4 [] [ text label ]
        , case leadIn of
            Just p_ ->
                p [] [ text p_ ]

            Nothing ->
                text ""
        , table [ class "coefficients" ]
            [ thead [] [ tr [] (List.map (\h -> th [] [ text h ]) headers) ]
            , tbody [] (List.map (\row -> tr [] (List.map (\cell -> td [] [ text cell ]) row)) rows)
            ]
        ]


noveltyBucketWeightsTable : Bool -> BucketWeights -> Html msg
noveltyBucketWeightsTable adjusted b =
    subTable
        "Novelty Bucket Weights (Added Points)"
        (Just
            ("Keyed by edit_fraction, the share of a change unit's tokens that changed."
                ++ (if adjusted then
                        " Adjusted from the report's own defaults via the panel above."

                    else
                        ""
                   )
            )
        )
        [ "Bucket", "Weight", "Applies When" ]
        [ [ "Formatting", f2 b.bucketFormatting, "Whitespace/reflow only" ]
        , [ "Low", f2 b.bucketLow, "edit_fraction < " ++ percent b.thresholdLow ]
        , [ "Medium-Low", f2 b.bucketMediumLow, "edit_fraction < " ++ percent b.thresholdMediumLow ]
        , [ "Medium-High", f2 b.bucketMediumHigh, "edit_fraction < " ++ percent b.thresholdMediumHigh ]
        , [ "High", f2 b.bucketHigh, "edit_fraction >= " ++ percent b.thresholdMediumHigh ]
        , [ "Move", f2 b.bucketMove, "Whole-file move/rename, reused content" ]
        , [ "New", f2 b.bucketNew, "No match anywhere" ]
        ]


percent : Float -> String
percent fraction =
    Round.round 0 (fraction * 100) ++ "%"


complexityMultiplierTable : Bool -> ComplexityWeights -> Html msg
complexityMultiplierTable adjusted c =
    subTable
        "Complexity Multiplier"
        (Just
            ("Stacks on the bucket weight above; result capped at "
                ++ f2 c.complexityCap
                ++ "."
                ++ (if adjusted then
                        " Adjusted from the report's own defaults via the panel above."

                    else
                        ""
                   )
            )
        )
        [ "Complexity", "Multiplier" ]
        [ [ "Plain", f2 c.complexityPlain ]
        , [ "Branching", f2 c.complexityBranch ]
        , [ "Nested", f2 c.complexityNested ]
        ]


{-| `f` is the *effective* `ContentFactors` (report default, or the
panel's live override when the user has touched any of its four
sliders) -- every row here reads from `f`, not `w.content`, including
Production/Test now that `ALGORITHM_VERSION` 9 made them a real live
multiplier rather than dead config (see `Score.applyLiveWeights`'s own
doc comment); only `Blank` (no slider at all, see `WeightsPanel.elm`'s
`contentRows`' own doc) still reads the static report default `w`.
-}
contentTypeFactorsTable : Bool -> EffortWeights -> ContentFactors -> Html msg
contentTypeFactorsTable adjusted w f =
    subTable
        "Content-Type Factors"
        (Just
            ("Stacks alongside the bucket weight and complexity multiplier (Production/Test/Comment/Doc/Traceability Pts). Production/Test away from 1.0 breaks the usual guarantee that Production + Test + Comment + Doc Pts sum to Added Points exactly -- a deliberate tradeoff, not a bug."
                ++ (if adjusted then
                        " Adjusted from the report's own defaults via the panel above."

                    else
                        ""
                   )
            )
        )
        [ "Factor", "Weight" ]
        [ [ "Production", f2 f.factorProduction ]
        , [ "Test", f2 f.factorTest ]
        , [ "Comment", f2 f.factorComment ]
        , [ "Doc", f2 f.factorDoc ]
        , [ "Blank", f2 w.content.factorBlank ]
        ]


removedPointsTable : EffortWeights -> Html msg
removedPointsTable w =
    subTable
        "Removed Points"
        Nothing
        [ "Coefficient", "Weight", "Applies To" ]
        [ [ "removed_content_weight (flat)"
          , f2 w.content.removedContentWeight
          , "Content deleted with nothing reused/moved elsewhere -- never split by bucket or content-type."
          ]
        ]


traceabilityPtsTable : Bool -> Float -> Html msg
traceabilityPtsTable adjusted effectiveTraceabilityWeight =
    subTable
        "Traceability Pts"
        (if adjusted then
            Just "Adjusted from the report's own defaults via the panel above."

         else
            Nothing
        )
        [ "Coefficient", "Weight", "Applies To" ]
        [ [ "traceability_weight (per tagged occurrence)"
          , f2 effectiveTraceabilityWeight
          , "Off by default -- empty effort_weights.traceability.traceability_tag_patterns unless your config sets it."
          ]
        ]


sizeUnitTable : EffortWeights -> Html msg
sizeUnitTable w =
    subTable
        "Size Unit"
        Nothing
        [ "Coefficient", "Value", "Meaning" ]
        [ [ "tokens_per_unit"
          , f2 w.complexity.tokensPerUnit
          , "Substantive tokens (code with whitespace/most punctuation stripped) = 1.00 size unit, the quantity every weight/factor above multiplies."
          ]
        ]


view : BucketWeights -> ComplexityWeights -> ContentFactors -> Float -> EffortWeights -> Html msg
view effectiveBuckets effectiveComplexity effectiveContentFactors effectiveTraceabilityWeight w =
    Html.div []
        [ h3 [] [ text "Coefficients (Weighted Change Score)" ]
        , p []
            [ text "These are the actual coefficients used to produce this report -- the model's built-in defaults merged with any "
            , code [] [ text "effort_weights:" ]
            , text " override from "
            , code [] [ text "report_settings.yaml" ]
            , text "."
            ]
        , noveltyBucketWeightsTable (effectiveBuckets /= w.buckets) effectiveBuckets
        , complexityMultiplierTable (effectiveComplexity /= w.complexity) effectiveComplexity
        , contentTypeFactorsTable (effectiveContentFactors /= w.content) w effectiveContentFactors
        , removedPointsTable w
        , traceabilityPtsTable (effectiveTraceabilityWeight /= w.traceability.traceabilityWeight) effectiveTraceabilityWeight
        , sizeUnitTable w
        ]
