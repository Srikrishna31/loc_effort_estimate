module ReviewConfig exposing (config)

{-| Do not rename the ReviewConfig module or the config function, because
`elm-review` will look for these.

To add packages that contain rules, add them to this review project using

    `elm install author/packagename`

when inside the directory containing this file.

-}

import Docs.ReviewAtDocs
import NoConfusingPrefixOperator
import NoDebug.Log
import NoDebug.TodoOrToString
import NoExposingEverything
import NoImportingEverything
import NoMissingTypeAnnotation
import NoMissingTypeAnnotationInLetIn
import NoMissingTypeExpose
import NoPrematureLetComputation
import NoSimpleLetBody
import NoUnused.CustomTypeConstructorArgs
import NoUnused.CustomTypeConstructors
import NoUnused.Dependencies
import NoUnused.Exports
import NoUnused.Parameters
import NoUnused.Patterns
import NoUnused.Variables
import Review.Rule as Rule exposing (Rule)
import Simplify


{-| `src/Generated/` is `elm_rs` codegen output (`src/elm_codegen.rs`), the
same "generated, don't hand-edit" boundary `Model.elm`'s own doc comment
describes -- regenerated on every `cargo build --features dashboard`, so
hand-fixing its style here would just be overwritten. Every rule is
exempted for that directory rather than picking rules one by one, since
the point is "don't review generated code," not "these specific rules
happen not to apply to it."
-}
ignoreGenerated : Rule -> Rule
ignoreGenerated =
    Rule.ignoreErrorsForDirectories [ "src/Generated/" ]


config : List Rule
config =
    [ Docs.ReviewAtDocs.rule
    , NoConfusingPrefixOperator.rule
    , NoDebug.Log.rule
    , NoDebug.TodoOrToString.rule
        |> Rule.ignoreErrorsForDirectories [ "tests/" ]
    , NoExposingEverything.rule
    , NoImportingEverything.rule []
    , NoMissingTypeAnnotation.rule
    , NoMissingTypeAnnotationInLetIn.rule
    , NoMissingTypeExpose.rule
    , NoSimpleLetBody.rule
    , NoPrematureLetComputation.rule
    , NoUnused.CustomTypeConstructors.rule []
    , NoUnused.CustomTypeConstructorArgs.rule
    , NoUnused.Dependencies.rule

    -- `Model.view` (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 2 task 4):
    -- deliberately unused until Phase 3 wires a real section into it --
    -- exists now only so `DecodeError` has somewhere to render. Drop this
    -- exemption once Phase 3 calls it from `Main.elm`.
    , NoUnused.Exports.rule
        |> Rule.ignoreErrorsForFiles [ "src/Model.elm" ]
    , NoUnused.Parameters.rule
    , NoUnused.Patterns.rule
    , NoUnused.Variables.rule
    , Simplify.rule Simplify.defaults
    ]
        |> List.map ignoreGenerated
