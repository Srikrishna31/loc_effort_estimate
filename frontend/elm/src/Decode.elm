module Decode exposing (decodeLegends, decodeNotices, decodeRows, decodeWeights, modelFromRowsJson)

{-| Application-level decode entry point, built entirely on
`Generated.Types`'s machine-generated `rowDecoder` (Phase 1 exit
criteria: no hand-maintained decoder for any `RawScoringGrid`-adjacent
type -- this module calls the generated decoder, it never writes one).
The wire format decoded here is the same flat JSON array of `Row` that
`--format json` emits (see `src/emit/mod.rs`'s
`serde_json::to_string_pretty(rows)`), not a wrapped object.
-}

import Generated.Types as GT
import Json.Decode
import Legend
import Model exposing (EffortWeights, Model(..), Row)
import Notices


decodeRows : String -> Result Json.Decode.Error (List Row)
decodeRows json =
    Json.Decode.decodeString (Json.Decode.list GT.rowDecoder) json


{-| Decodes `#page-data`'s `weights` field (see `Coefficients.elm`'s own
doc comment) -- same generated decoder the dashboard's weight-editing
panel already uses, applied to the entire-HTML-rewrite's own payload
instead.
-}
decodeWeights : String -> Result Json.Decode.Error EffortWeights
decodeWeights json =
    Json.Decode.decodeString GT.effortWeightsDecoder json


{-| Decodes `#page-data`'s `legends` field (`render_elm_page_data_script`'s
new object, one key per migrated section's own legend) -- see `Legend.elm`'s
own doc comment on the wire shape.
-}
decodeLegends : String -> Result Json.Decode.Error Legend.Legends
decodeLegends json =
    Json.Decode.decodeString Legend.decoder json


{-| Decodes `#page-data`'s `notices` field (one key per free-text notice
block, see `Notices.elm`'s own doc comment on the wire shape) -- same
"decode once in `init`, read via `model.notices`" convention as
`decodeLegends`.
-}
decodeNotices : String -> Result Json.Decode.Error Notices.Notices
decodeNotices json =
    Json.Decode.decodeString Notices.decoder json


{-| Decodes a `--format json` payload straight into a `Model`, turning a
decode failure into `DecodeError` instead of a `Result` a caller could
forget to handle -- the mechanism `ELM_FRONTEND_PLAN.md` §6 relies on for
safe updates later.
-}
modelFromRowsJson : String -> Model
modelFromRowsJson json =
    case decodeRows json of
        Ok rows ->
            Loaded rows

        Err error ->
            DecodeError (Json.Decode.errorToString error)
