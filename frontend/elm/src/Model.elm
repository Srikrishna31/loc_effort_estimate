module Model exposing
    ( BucketWeights
    , EffortWeights
    , Model(..)
    , MonthlyTrendInfo
    , RawScoringGrid
    , Row
    , WeightedLocBreakdown
    , rawScoringGrid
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
