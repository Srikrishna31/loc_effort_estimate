module Modern.PageData exposing (PageData, Snapshot, decode, decoder)

{-| Decodes the `#page-data` payload (`render_elm_page_data_script`) for
the modern report UI -- the same JSON object the legacy UI reads, decoded
with the same generated `Row`/`EffortWeights` decoders and the same
`Legend`/`Notices` decoders. `report_mount.js` hands it over as the raw
text, so there is no parse/re-stringify step in JavaScript.

`legends` and `notices` are optional on the wire (older payloads, unit
test fixtures): a missing field decodes to empty lists, never a failure.

-}

import Dict
import Generated.Types as GT
import Json.Decode as D exposing (Decoder)
import Legend
import Model exposing (EffortWeights)
import Modern.Data as Data
import Modern.FileEvidence as FileEvidence
import Modern.SourceReview as SourceReview
import Notices
import Set exposing (Set)


type alias PageData =
    { report : Data.Report
    , weights : EffortWeights
    , legends : Legend.Legends
    , notices : Notices.Notices
    , fileEvidence : Maybe FileEvidence.Index
    , sourceReview : SourceReview.Index
    , snapshot : Maybe Snapshot
    , fileReview : Set ( String, Int )
    }


type alias Snapshot =
    { scannedAt : String
    , scope : Scope
    , fileDetails : Bool
    }


type alias Scope =
    { repos : List String
    , since : Maybe String
    , until : Maybe String
    , includesOpen : Bool
    }


decode : String -> Result String PageData
decode text =
    D.decodeString decoder text
        |> Result.mapError D.errorToString


decoder : Decoder PageData
decoder =
    D.map8 PageData
        (D.field "rows" (D.map Data.fromRows (D.list GT.rowDecoder)))
        (D.field "weights" GT.effortWeightsDecoder)
        (optionalField "legends" Legend.decoder emptyLegends)
        (optionalField "notices" Notices.decoder emptyNotices)
        (optionalField "file_evidence" (D.map Just FileEvidence.decoder) Nothing)
        (optionalField "file_evidence" SourceReview.decoder Dict.empty)
        (D.maybe
            (D.map3 Snapshot
                (D.field "scanned_at" D.string)
                (D.field "scope"
                    (D.map4 Scope
                        (D.field "repos" (D.list D.string))
                        (D.field "since" (D.nullable D.string))
                        (D.field "until" (D.nullable D.string))
                        (D.field "includes_open" D.bool)
                    )
                )
                (optionalField "file_details" D.bool False)
            )
        )
        (optionalField "file_review"
            (D.list (D.map2 Tuple.pair (D.field "repo" D.string) (D.field "pr_id" D.int)) |> D.map Set.fromList)
            Set.empty
        )


optionalField : String -> Decoder a -> a -> Decoder a
optionalField name inner fallback =
    D.oneOf [ D.field name inner, D.succeed fallback ]


emptyLegends : Legend.Legends
emptyLegends =
    { delivered = []
    , module_ = []
    , locVelocity = []
    , churn = []
    , weightedBreakdown = []
    , reportAndOpenPrs = []
    }


emptyNotices : Notices.Notices
emptyNotices =
    { weightedLoc = [], weightedBreakdownOrientation = [] }
