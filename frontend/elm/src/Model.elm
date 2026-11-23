module Model exposing
    ( BucketWeights
    , ComplexityWeights
    , ContentFactors
    , EffortWeights
    , Model(..)
    , MonthlyTrendInfo
    , NeutralContentGrid
    , RawScoringGrid
    , RawScoringGridByShape
    , Row
    , WeightedLocBreakdown
    , neutralContentGrid
    , rawScoringGrid
    , rawScoringGridByShape
    , view
    )

{-| App-facing surface over `Generated.Types` (Phase 1's `elm_rs` codegen
output -- see `src/elm_codegen.rs`): other app modules (`Score.elm`,
section views, ...) import this module instead of `Generated.Types`
directly, so `Generated.Types` stays a pure "generated, don't hand-edit"
boundary, the same role `templates/shared/app.js` plays as a build
artifact boundary on the Rust side.

`RawScoringGrid` is the one real addition here, not just a re-export:
`elm_rs` 0.2.3 can't express `#[serde(flatten)]`, so the Rust
`WeightedLocBreakdown`'s flattened `RawScoringGrid` sub-struct arrives in
`Generated.Types` inlined as 32 top-level `WeightedLocBreakdown` fields
(see `elm_codegen.rs`'s own doc comment on why). `rawScoringGrid` regroups
those 32 fields back into a dedicated record mirroring `rows::RawScoringGrid`
field-for-field, so `Score.elm`'s `points = Σ grid × weight` formula
(`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 2 task 2) can operate on an
actual grid shape instead of 32 ad hoc field names.

`RawScoringGridByShape`/`NeutralContentGrid` are the same regrouping
trick applied to the Slice 2/3 (Content-type factors, Complexity)
dynamic-weight-adjustment follow-up's own two wire-flattened structs
(`rows::RawScoringGridByShape`'s 96 fields, `rows::NeutralContentGrid`'s
24) -- `rawScoringGridByShape`/`neutralContentGrid` regroup them back for
`Score.elm`'s live Complexity/Content-type recompute the same way
`rawScoringGrid` already does for Tier-1.

-}

import Generated.Types as GT
import Html exposing (Html, div, text)


type alias Row =
    GT.Row


type alias WeightedLocBreakdown =
    GT.WeightedLocBreakdown


type alias EffortWeights =
    GT.EffortWeights


type alias BucketWeights =
    GT.BucketWeights


type alias ComplexityWeights =
    GT.ComplexityWeights


type alias ContentFactors =
    GT.ContentFactors


{-| Present only on `RowType.MonthlyTrend` rows (`Row.monthlyTrend` is
`Nothing` everywhere else) -- see `MonthlyTrends.elm`, the first section
module to consume it.
-}
type alias MonthlyTrendInfo =
    GT.MonthlyTrendInfo


{-| One (bucket, content-type) cell per field, in size-units -- mirrors
`rows::RawScoringGrid` exactly (same bucket-prefix naming:
`formatting_`/`low_`/`medium_low_`/`medium_high_`/`high_`/`move_`/
`copy_`/`new_`, each split `production`/`test`/`comment`/`doc`).
-}
type alias RawScoringGrid =
    { formattingProduction : Float
    , formattingTest : Float
    , formattingComment : Float
    , formattingDoc : Float
    , lowProduction : Float
    , lowTest : Float
    , lowComment : Float
    , lowDoc : Float
    , mediumLowProduction : Float
    , mediumLowTest : Float
    , mediumLowComment : Float
    , mediumLowDoc : Float
    , mediumHighProduction : Float
    , mediumHighTest : Float
    , mediumHighComment : Float
    , mediumHighDoc : Float
    , highProduction : Float
    , highTest : Float
    , highComment : Float
    , highDoc : Float
    , moveProduction : Float
    , moveTest : Float
    , moveComment : Float
    , moveDoc : Float
    , copyProduction : Float
    , copyTest : Float
    , copyComment : Float
    , copyDoc : Float
    , newProduction : Float
    , newTest : Float
    , newComment : Float
    , newDoc : Float
    }


rawScoringGrid : WeightedLocBreakdown -> RawScoringGrid
rawScoringGrid b =
    { formattingProduction = b.formattingProduction
    , formattingTest = b.formattingTest
    , formattingComment = b.formattingComment
    , formattingDoc = b.formattingDoc
    , lowProduction = b.lowProduction
    , lowTest = b.lowTest
    , lowComment = b.lowComment
    , lowDoc = b.lowDoc
    , mediumLowProduction = b.mediumLowProduction
    , mediumLowTest = b.mediumLowTest
    , mediumLowComment = b.mediumLowComment
    , mediumLowDoc = b.mediumLowDoc
    , mediumHighProduction = b.mediumHighProduction
    , mediumHighTest = b.mediumHighTest
    , mediumHighComment = b.mediumHighComment
    , mediumHighDoc = b.mediumHighDoc
    , highProduction = b.highProduction
    , highTest = b.highTest
    , highComment = b.highComment
    , highDoc = b.highDoc
    , moveProduction = b.moveProduction
    , moveTest = b.moveTest
    , moveComment = b.moveComment
    , moveDoc = b.moveDoc
    , copyProduction = b.copyProduction
    , copyTest = b.copyTest
    , copyComment = b.copyComment
    , copyDoc = b.copyDoc
    , newProduction = b.newProduction
    , newTest = b.newTest
    , newComment = b.newComment
    , newDoc = b.newDoc
    }


{-| `raw_grid`'s own cells, further split by Stage 3's complexity shape
(Plain/Branch/Nested) -- mirrors `rows::RawScoringGridByShape` exactly
(same bucket-prefix/content-type naming as `RawScoringGrid`, with an
extra `plain`/`branch`/`nested` shape segment in between). Backs
`Score.elm`'s live Complexity recompute: each (bucket, shape) cell's raw
units get scaled by `shape`'s own live multiplier (capped at
`complexityCap`) before being summed back into that bucket's total, the
same per-shape-then-sum arithmetic `complexity.rs`'s Stage 3 already does
per scored unit -- exact for any live `ComplexityWeights`, since every
unit within one (bucket, shape) cell always carried that same shape's
multiplier to begin with.
-}
type alias RawScoringGridByShape =
    { formattingPlainProduction : Float
    , formattingPlainTest : Float
    , formattingPlainComment : Float
    , formattingPlainDoc : Float
    , formattingBranchProduction : Float
    , formattingBranchTest : Float
    , formattingBranchComment : Float
    , formattingBranchDoc : Float
    , formattingNestedProduction : Float
    , formattingNestedTest : Float
    , formattingNestedComment : Float
    , formattingNestedDoc : Float
    , lowPlainProduction : Float
    , lowPlainTest : Float
    , lowPlainComment : Float
    , lowPlainDoc : Float
    , lowBranchProduction : Float
    , lowBranchTest : Float
    , lowBranchComment : Float
    , lowBranchDoc : Float
    , lowNestedProduction : Float
    , lowNestedTest : Float
    , lowNestedComment : Float
    , lowNestedDoc : Float
    , mediumLowPlainProduction : Float
    , mediumLowPlainTest : Float
    , mediumLowPlainComment : Float
    , mediumLowPlainDoc : Float
    , mediumLowBranchProduction : Float
    , mediumLowBranchTest : Float
    , mediumLowBranchComment : Float
    , mediumLowBranchDoc : Float
    , mediumLowNestedProduction : Float
    , mediumLowNestedTest : Float
    , mediumLowNestedComment : Float
    , mediumLowNestedDoc : Float
    , mediumHighPlainProduction : Float
    , mediumHighPlainTest : Float
    , mediumHighPlainComment : Float
    , mediumHighPlainDoc : Float
    , mediumHighBranchProduction : Float
    , mediumHighBranchTest : Float
    , mediumHighBranchComment : Float
    , mediumHighBranchDoc : Float
    , mediumHighNestedProduction : Float
    , mediumHighNestedTest : Float
    , mediumHighNestedComment : Float
    , mediumHighNestedDoc : Float
    , highPlainProduction : Float
    , highPlainTest : Float
    , highPlainComment : Float
    , highPlainDoc : Float
    , highBranchProduction : Float
    , highBranchTest : Float
    , highBranchComment : Float
    , highBranchDoc : Float
    , highNestedProduction : Float
    , highNestedTest : Float
    , highNestedComment : Float
    , highNestedDoc : Float
    , movePlainProduction : Float
    , movePlainTest : Float
    , movePlainComment : Float
    , movePlainDoc : Float
    , moveBranchProduction : Float
    , moveBranchTest : Float
    , moveBranchComment : Float
    , moveBranchDoc : Float
    , moveNestedProduction : Float
    , moveNestedTest : Float
    , moveNestedComment : Float
    , moveNestedDoc : Float
    , copyPlainProduction : Float
    , copyPlainTest : Float
    , copyPlainComment : Float
    , copyPlainDoc : Float
    , copyBranchProduction : Float
    , copyBranchTest : Float
    , copyBranchComment : Float
    , copyBranchDoc : Float
    , copyNestedProduction : Float
    , copyNestedTest : Float
    , copyNestedComment : Float
    , copyNestedDoc : Float
    , newPlainProduction : Float
    , newPlainTest : Float
    , newPlainComment : Float
    , newPlainDoc : Float
    , newBranchProduction : Float
    , newBranchTest : Float
    , newBranchComment : Float
    , newBranchDoc : Float
    , newNestedProduction : Float
    , newNestedTest : Float
    , newNestedComment : Float
    , newNestedDoc : Float
    }


rawScoringGridByShape : WeightedLocBreakdown -> RawScoringGridByShape
rawScoringGridByShape b =
    { formattingPlainProduction = b.formattingPlainProduction
    , formattingPlainTest = b.formattingPlainTest
    , formattingPlainComment = b.formattingPlainComment
    , formattingPlainDoc = b.formattingPlainDoc
    , formattingBranchProduction = b.formattingBranchProduction
    , formattingBranchTest = b.formattingBranchTest
    , formattingBranchComment = b.formattingBranchComment
    , formattingBranchDoc = b.formattingBranchDoc
    , formattingNestedProduction = b.formattingNestedProduction
    , formattingNestedTest = b.formattingNestedTest
    , formattingNestedComment = b.formattingNestedComment
    , formattingNestedDoc = b.formattingNestedDoc
    , lowPlainProduction = b.lowPlainProduction
    , lowPlainTest = b.lowPlainTest
    , lowPlainComment = b.lowPlainComment
    , lowPlainDoc = b.lowPlainDoc
    , lowBranchProduction = b.lowBranchProduction
    , lowBranchTest = b.lowBranchTest
    , lowBranchComment = b.lowBranchComment
    , lowBranchDoc = b.lowBranchDoc
    , lowNestedProduction = b.lowNestedProduction
    , lowNestedTest = b.lowNestedTest
    , lowNestedComment = b.lowNestedComment
    , lowNestedDoc = b.lowNestedDoc
    , mediumLowPlainProduction = b.mediumLowPlainProduction
    , mediumLowPlainTest = b.mediumLowPlainTest
    , mediumLowPlainComment = b.mediumLowPlainComment
    , mediumLowPlainDoc = b.mediumLowPlainDoc
    , mediumLowBranchProduction = b.mediumLowBranchProduction
    , mediumLowBranchTest = b.mediumLowBranchTest
    , mediumLowBranchComment = b.mediumLowBranchComment
    , mediumLowBranchDoc = b.mediumLowBranchDoc
    , mediumLowNestedProduction = b.mediumLowNestedProduction
    , mediumLowNestedTest = b.mediumLowNestedTest
    , mediumLowNestedComment = b.mediumLowNestedComment
    , mediumLowNestedDoc = b.mediumLowNestedDoc
    , mediumHighPlainProduction = b.mediumHighPlainProduction
    , mediumHighPlainTest = b.mediumHighPlainTest
    , mediumHighPlainComment = b.mediumHighPlainComment
    , mediumHighPlainDoc = b.mediumHighPlainDoc
    , mediumHighBranchProduction = b.mediumHighBranchProduction
    , mediumHighBranchTest = b.mediumHighBranchTest
    , mediumHighBranchComment = b.mediumHighBranchComment
    , mediumHighBranchDoc = b.mediumHighBranchDoc
    , mediumHighNestedProduction = b.mediumHighNestedProduction
    , mediumHighNestedTest = b.mediumHighNestedTest
    , mediumHighNestedComment = b.mediumHighNestedComment
    , mediumHighNestedDoc = b.mediumHighNestedDoc
    , highPlainProduction = b.highPlainProduction
    , highPlainTest = b.highPlainTest
    , highPlainComment = b.highPlainComment
    , highPlainDoc = b.highPlainDoc
    , highBranchProduction = b.highBranchProduction
    , highBranchTest = b.highBranchTest
    , highBranchComment = b.highBranchComment
    , highBranchDoc = b.highBranchDoc
    , highNestedProduction = b.highNestedProduction
    , highNestedTest = b.highNestedTest
    , highNestedComment = b.highNestedComment
    , highNestedDoc = b.highNestedDoc
    , movePlainProduction = b.movePlainProduction
    , movePlainTest = b.movePlainTest
    , movePlainComment = b.movePlainComment
    , movePlainDoc = b.movePlainDoc
    , moveBranchProduction = b.moveBranchProduction
    , moveBranchTest = b.moveBranchTest
    , moveBranchComment = b.moveBranchComment
    , moveBranchDoc = b.moveBranchDoc
    , moveNestedProduction = b.moveNestedProduction
    , moveNestedTest = b.moveNestedTest
    , moveNestedComment = b.moveNestedComment
    , moveNestedDoc = b.moveNestedDoc
    , copyPlainProduction = b.copyPlainProduction
    , copyPlainTest = b.copyPlainTest
    , copyPlainComment = b.copyPlainComment
    , copyPlainDoc = b.copyPlainDoc
    , copyBranchProduction = b.copyBranchProduction
    , copyBranchTest = b.copyBranchTest
    , copyBranchComment = b.copyBranchComment
    , copyBranchDoc = b.copyBranchDoc
    , copyNestedProduction = b.copyNestedProduction
    , copyNestedTest = b.copyNestedTest
    , copyNestedComment = b.copyNestedComment
    , copyNestedDoc = b.copyNestedDoc
    , newPlainProduction = b.newPlainProduction
    , newPlainTest = b.newPlainTest
    , newPlainComment = b.newPlainComment
    , newPlainDoc = b.newPlainDoc
    , newBranchProduction = b.newBranchProduction
    , newBranchTest = b.newBranchTest
    , newBranchComment = b.newBranchComment
    , newBranchDoc = b.newBranchDoc
    , newNestedProduction = b.newNestedProduction
    , newNestedTest = b.newNestedTest
    , newNestedComment = b.newNestedComment
    , newNestedDoc = b.newNestedDoc
    }


{-| `raw_grid`'s pre-`factor_comment`/`factor_doc` content-type split,
pooled per bucket -- mirrors `rows::NeutralContentGrid` exactly (field
names carry the same `_neutral_`/`Neutral` segment the Rust struct uses
to avoid colliding with `RawScoringGrid`'s own `{bucket}Comment`/
`{bucket}Doc` fields once both are flattened onto `WeightedLocBreakdown`
-- see `rows.rs`'s own doc). Backs `Score.elm`'s live Content-type
recompute: unlike `RawScoringGridByShape`, this is a genuine pooled
aggregate (every block routed into a bucket shares one cell, regardless
of its own individual comment/doc/code token mix), so reapplying a live
factor to it is only exact when a bucket's contributing blocks share a
uniform token-type ratio -- see `Score.elm`'s `redistributeContent` doc
comment for the full caveat.
-}
type alias NeutralContentGrid =
    { formattingNeutralComment : Float
    , formattingNeutralDoc : Float
    , formattingNeutralCode : Float
    , lowNeutralComment : Float
    , lowNeutralDoc : Float
    , lowNeutralCode : Float
    , mediumLowNeutralComment : Float
    , mediumLowNeutralDoc : Float
    , mediumLowNeutralCode : Float
    , mediumHighNeutralComment : Float
    , mediumHighNeutralDoc : Float
    , mediumHighNeutralCode : Float
    , highNeutralComment : Float
    , highNeutralDoc : Float
    , highNeutralCode : Float
    , moveNeutralComment : Float
    , moveNeutralDoc : Float
    , moveNeutralCode : Float
    , copyNeutralComment : Float
    , copyNeutralDoc : Float
    , copyNeutralCode : Float
    , newNeutralComment : Float
    , newNeutralDoc : Float
    , newNeutralCode : Float
    }


neutralContentGrid : WeightedLocBreakdown -> NeutralContentGrid
neutralContentGrid b =
    { formattingNeutralComment = b.formattingNeutralComment
    , formattingNeutralDoc = b.formattingNeutralDoc
    , formattingNeutralCode = b.formattingNeutralCode
    , lowNeutralComment = b.lowNeutralComment
    , lowNeutralDoc = b.lowNeutralDoc
    , lowNeutralCode = b.lowNeutralCode
    , mediumLowNeutralComment = b.mediumLowNeutralComment
    , mediumLowNeutralDoc = b.mediumLowNeutralDoc
    , mediumLowNeutralCode = b.mediumLowNeutralCode
    , mediumHighNeutralComment = b.mediumHighNeutralComment
    , mediumHighNeutralDoc = b.mediumHighNeutralDoc
    , mediumHighNeutralCode = b.mediumHighNeutralCode
    , highNeutralComment = b.highNeutralComment
    , highNeutralDoc = b.highNeutralDoc
    , highNeutralCode = b.highNeutralCode
    , moveNeutralComment = b.moveNeutralComment
    , moveNeutralDoc = b.moveNeutralDoc
    , moveNeutralCode = b.moveNeutralCode
    , copyNeutralComment = b.copyNeutralComment
    , copyNeutralDoc = b.copyNeutralDoc
    , copyNeutralCode = b.copyNeutralCode
    , newNeutralComment = b.newNeutralComment
    , newNeutralDoc = b.newNeutralDoc
    , newNeutralCode = b.newNeutralCode
    }


{-| Groundwork for `ELM_FRONTEND_PLAN.md` §6's safe-update mechanism
(`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 2 task 4): no real section
constructs `Loaded` yet -- that starts in Phase 3 -- but `DecodeError` has
to exist now, with somewhere to render it, so a malformed payload lands
somewhere visible instead of crashing the whole app once a real section
does start decoding.
-}
type Model
    = Loaded (List Row)
    | DecodeError String


{-| Placeholder only -- real section views replace this starting in
Phase 3. Exists now purely so `DecodeError` renders _something_ visible,
per Phase 2's exit criteria.
-}
view : Model -> Html msg
view model =
    case model of
        Loaded rows ->
            div [] [ text (String.fromInt (List.length rows) ++ " row(s) loaded.") ]

        DecodeError message ->
            div [] [ text ("Failed to load report data: " ++ message) ]
