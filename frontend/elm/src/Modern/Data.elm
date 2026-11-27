module Modern.Data exposing
    ( AddedPoints
    , ChurnFile
    , FileChange
    , LineMix
    , ModuleSummary
    , Pr
    , PrState(..)
    , Report
    , SideTotals
    , addedPointsTotal
    , breakdownOf
    , fromRows
    , month
    , prStateLabel
    , scopeMonth
    )

{-| The modern UI's domain model, built once from the decoded `Row` list.

The wire format is row-oriented, in the same order as the Detailed LOC
Report table: each `Pr`/`OpenPr` row is followed by its own `File`/
`OpenFile` rows (only with `--file-details`), plus independent `Module`,
`ChurnFile` and pre-aggregated rows. This module regroups that into one
`Pr` record per pull request, with its files attached, and keeps the
generator's per-module and churn rows as they are. Everything else the
UI shows (per person, per month, team totals) is derived from `prs` in
`Modern.Stats`, so the UI's filters apply to it.

Dates stay ISO-8601 strings (`2026-11-18T11:25:05.006350+00:00`);
`Modern.Format` and `Modern.Stats` read them.

-}

import Dict exposing (Dict)
import Generated.Types as GT
import Model exposing (Row, WeightedLocBreakdown)
import Set


type alias Report =
    { prs : List Pr
    , modules : List ModuleSummary
    , churn : List ChurnFile
    , users : List String
    , repos : List String

    {- Every month (`YYYY-MM`) any PR was created or completed in, sorted. -}
    , months : List String

    {- The latest timestamp anywhere in the report: the "as of" date open
       PRs are aged against.
    -}
    , asOf : Maybe String
    }


type PrState
    = Merged
    | Closed
    | Open


type alias Pr =
    { id : Int
    , title : String
    , user : String
    , repo : String
    , state : PrState
    , url : Maybe String
    , created : String

    {- Merge date for merged PRs, close date for closed ones; `Nothing`
       while open. (The wire's `merged_on` carries the completion date for
       both, and the last update for open PRs -- see `updated`.)
    -}
    , completed : Maybe String
    , updated : Maybe String
    , added : Int
    , removed : Int
    , lines : Maybe LineMix
    , weighted : Maybe GT.WeightedLocInfo
    , adjustedAddedPoints : Maybe AddedPoints
    , files : List FileChange
    }


{-| Estimated contributions to the adjusted preview total. These are not
the artifact scores from the scan, which need not sum to Added Points.
-}
type alias AddedPoints =
    { production : Float
    , test : Float
    , other : Float
    }


addedPointsTotal : AddedPoints -> Float
addedPointsTotal split =
    split.production + split.test + split.other


{-| Lines added/removed by kind of file and kind of line. The line-kind
fields are `Nothing` unless the report was run with `--line-stats`.
-}
type alias LineMix =
    { productionAdded : Int
    , productionRemoved : Int
    , testAdded : Int
    , testRemoved : Int
    , newFilesAdded : Int
    , modifiedAdded : Int
    , modifiedRemoved : Int
    , source : Maybe ( Int, Int )
    , comment : Maybe ( Int, Int )
    , blank : Maybe ( Int, Int )
    }


type alias FileChange =
    { path : String
    , status : String
    , added : Int
    , removed : Int
    , points : Maybe Float
    , breakdown : Maybe WeightedLocBreakdown
    }


type alias ModuleSummary =
    { name : String
    , prs : Int
    , files : Int
    , noActivity : Bool
    , delivered : SideTotals
    , closed : SideTotals
    }


type alias SideTotals =
    { prs : Int
    , files : Int
    , added : Int
    , removed : Int
    , net : Int
    }


type alias ChurnFile =
    { path : String
    , churnPct : Maybe Float
    , prePrLines : Maybe Int
    , added : Int
    , removed : Int
    , prId : Maybe Int
    , prState : Maybe String
    , user : String
    , repo : String
    , breakdown : Maybe WeightedLocBreakdown
    }


fromRows : List Row -> Report
fromRows rows =
    let
        prs : List Pr
        prs =
            collectPrs rows

        stamps : List String
        stamps =
            List.concatMap (\p -> p.created :: List.filterMap identity [ p.completed, p.updated ]) prs
    in
    { prs = prs
    , modules = List.filterMap moduleOf rows
    , churn = List.filterMap churnOf rows
    , users = prs |> List.map .user |> unique
    , repos = prs |> List.map .repo |> unique
    , months =
        prs
            |> List.concatMap (\p -> month p.created :: List.filterMap (Maybe.map month) [ p.completed ])
            |> unique
    , asOf = List.maximum stamps
    }


{-| Walks the rows in order, attaching each `File`/`OpenFile` row to the
PR it belongs to (matched by repository and PR id, not just position,
so an out-of-order file row can never land on the wrong PR).
-}
collectPrs : List Row -> List Pr
collectPrs rows =
    let
        filesByPr : Dict ( String, Int ) (List FileChange)
        filesByPr =
            List.foldr
                (\row acc ->
                    case ( row.identity.rowType, row.identity.prId, row.file ) of
                        ( GT.File, Just id, Just f ) ->
                            Dict.update ( row.identity.repo, id ) (\fs -> Just (fileOf row f :: Maybe.withDefault [] fs)) acc

                        ( GT.OpenFile, Just id, Just f ) ->
                            Dict.update ( row.identity.repo, id ) (\fs -> Just (fileOf row f :: Maybe.withDefault [] fs)) acc

                        _ ->
                            acc
                )
                Dict.empty
                rows
    in
    List.filterMap
        (\row ->
            if row.identity.rowType == GT.Pr || row.identity.rowType == GT.OpenPr then
                prOf row
                    |> Maybe.map
                        (\pr ->
                            { pr | files = Dict.get ( pr.repo, pr.id ) filesByPr |> Maybe.withDefault [] }
                        )

            else
                Nothing
        )
        rows


prOf : Row -> Maybe Pr
prOf row =
    let
        ident : GT.PrIdentity
        ident =
            row.identity
    in
    Maybe.map
        (\id ->
            let
                state : PrState
                state =
                    if ident.rowType == GT.OpenPr then
                        Open

                    else if ident.prState == Just "closed" then
                        Closed

                    else
                        Merged
            in
            { id = id
            , title = Maybe.withDefault "(untitled)" ident.title
            , user = ident.user
            , repo = ident.repo
            , state = state
            , url = ident.prUrl
            , created = Maybe.withDefault "" ident.createdOn
            , completed =
                if state == Open then
                    Nothing

                else
                    ident.mergedOn
            , updated =
                if state == Open then
                    ident.mergedOn

                else
                    Nothing
            , added = row.counts.total.added
            , removed = row.counts.total.removed
            , lines = Maybe.map (lineMixOf row.counts.lineStats) row.counts.breakdown
            , weighted = row.weightedLoc
            , adjustedAddedPoints = Nothing
            , files = []
            }
        )
        ident.prId


lineMixOf : Maybe GT.LineCounts -> GT.BreakdownCounts -> LineMix
lineMixOf stats b =
    { productionAdded = b.production.added
    , productionRemoved = b.production.removed
    , testAdded = b.test.added
    , testRemoved = b.test.removed
    , newFilesAdded = b.new.added
    , modifiedAdded = b.modified.added
    , modifiedRemoved = b.modified.removed
    , source = Maybe.map (\s -> ( s.sourceAdded, s.sourceRemoved )) stats
    , comment = Maybe.map (\s -> ( s.commentAdded, s.commentRemoved )) stats
    , blank = Maybe.map (\s -> ( s.blankAdded, s.blankRemoved )) stats
    }


fileOf : Row -> GT.FileInfo -> FileChange
fileOf row f =
    { path = f.path
    , status = f.status
    , added = row.counts.total.added
    , removed = row.counts.total.removed
    , points = row.weightedLoc |> Maybe.andThen .pointsAdded
    , breakdown = row.weightedLoc |> Maybe.andThen .breakdown
    }


moduleOf : Row -> Maybe ModuleSummary
moduleOf row =
    if row.identity.rowType == GT.Module then
        row.moduleInfo
            |> Maybe.map
                (\m ->
                    { name = m.moduleInfo
                    , prs = m.prs
                    , files = m.fileCount
                    , noActivity = m.noActivity
                    , delivered = sideOf m.delivered
                    , closed = sideOf m.closed
                    }
                )

    else
        Nothing


sideOf : GT.ModuleEffortTotals -> SideTotals
sideOf t =
    { prs = t.prs, files = t.fileCount, added = t.lines.added, removed = t.lines.removed, net = t.lines.net }


churnOf : Row -> Maybe ChurnFile
churnOf row =
    case ( row.identity.rowType, row.file ) of
        ( GT.ChurnFile, Just f ) ->
            Just
                { path = f.path
                , churnPct = row.churn |> Maybe.andThen .churnPct
                , prePrLines = row.churn |> Maybe.andThen .prePrLines
                , added = row.counts.total.added
                , removed = row.counts.total.removed
                , prId = row.identity.prId
                , prState = row.identity.prState
                , user = row.identity.user
                , repo = row.identity.repo
                , breakdown = row.weightedLoc |> Maybe.andThen .breakdown
                }

        _ ->
            Nothing


{-| `YYYY-MM` of an ISO-8601 timestamp.
-}
month : String -> String
month iso =
    String.left 7 iso


{-| The month a PR counts towards for the period filter: when it was
merged or closed, or -- while still open -- when it was created.
-}
scopeMonth : Pr -> String
scopeMonth pr =
    month (Maybe.withDefault pr.created pr.completed)


breakdownOf : Pr -> Maybe WeightedLocBreakdown
breakdownOf pr =
    pr.weighted |> Maybe.andThen .breakdown


prStateLabel : PrState -> String
prStateLabel state =
    case state of
        Merged ->
            "merged"

        Closed ->
            "closed"

        Open ->
            "open"


unique : List String -> List String
unique xs =
    xs
        |> List.filter (not << String.isEmpty)
        |> Set.fromList
        |> Set.toList
