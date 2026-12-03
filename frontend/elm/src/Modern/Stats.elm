module Modern.Stats exposing
    ( Filters
    , Monthly
    , PersonStats
    , Segment
    , ageDays
    , allFilters
    , contentSegments
    , cycleDays
    , filtersActive
    , median
    , monthly
    , monthsIn
    , noveltyBreakdowns
    , noveltySegments
    , ofState
    , personStats
    , points
    , scoped
    , share
    , sumBy
    , sumLines
    , testShare
    )

{-| Aggregations behind every page of the modern report UI. All pure and
all derived from `Report.prs`, so the global filters (people, period)
apply uniformly.

Period rule: a PR belongs to the month it was merged or closed in, or,
while open, the month it was created (`Modern.Data.scopeMonth`). Monthly
series count each event in its own month instead: opened by creation,
merged (and its lines) by merge, closed by close.

-}

import Dict exposing (Dict)
import Model exposing (WeightedLocBreakdown)
import Modern.Data as Data exposing (LineMix, Pr, PrState(..), Report)
import Modern.Format as Format
import Set exposing (Set)


type alias Filters =
    { users : Set String
    , from : String
    , to : String
    }


allFilters : Report -> Filters
allFilters report =
    { users = Set.fromList report.users
    , from = List.head report.months |> Maybe.withDefault ""
    , to = List.reverse report.months |> List.head |> Maybe.withDefault ""
    }


filtersActive : Report -> Filters -> Bool
filtersActive report filters =
    filters /= allFilters report


monthsIn : Filters -> Report -> List String
monthsIn filters report =
    List.filter (inPeriod filters) report.months


inPeriod : Filters -> String -> Bool
inPeriod filters ym =
    ym >= filters.from && ym <= filters.to


{-| PRs by a selected person whose period month is in range.
-}
scoped : Filters -> List Pr -> List Pr
scoped filters =
    List.filter (\p -> Set.member p.user filters.users && inPeriod filters (Data.scopeMonth p))


ofState : PrState -> List Pr -> List Pr
ofState state =
    List.filter (\p -> p.state == state)


sumBy : (a -> number) -> List a -> number
sumBy f =
    List.foldl (\x acc -> acc + f x) 0


{-| Sum of one `LineMix` field across the PRs that have line detail.
-}
sumLines : (LineMix -> Int) -> List Pr -> Int
sumLines f =
    sumBy (\p -> p.lines |> Maybe.map f |> Maybe.withDefault 0)


{-| `part / whole`, or `Nothing` for an empty whole.
-}
share : Int -> Int -> Maybe Float
share part whole =
    if whole == 0 then
        Nothing

    else
        Just (toFloat part / toFloat whole)


{-| Share of added lines that are test lines, over PRs with line detail.
-}
testShare : List Pr -> Maybe Float
testShare prs =
    let
        withDetail : List Pr
        withDetail =
            List.filter (\p -> p.lines /= Nothing) prs
    in
    share (sumLines .testAdded withDetail) (sumBy .added withDetail)


median : List Float -> Maybe Float
median xs =
    let
        sorted : List Float
        sorted =
            List.sort xs

        n : Int
        n =
            List.length sorted

        at : Int -> Maybe Float
        at i =
            List.head (List.drop i sorted)
    in
    if n == 0 then
        Nothing

    else if modBy 2 n == 1 then
        at (n // 2)

    else
        Maybe.map2 (\a b -> (a + b) / 2) (at (n // 2 - 1)) (at (n // 2))


{-| Days from creation to merge, for merged PRs.
-}
cycleDays : Pr -> Maybe Float
cycleDays pr =
    if pr.state == Merged then
        Maybe.map2 (-) (Maybe.andThen Format.dayNumber pr.completed) (Format.dayNumber pr.created)

    else
        Nothing


{-| Days an open PR has been open, as of the report date.
-}
ageDays : Maybe String -> Pr -> Maybe Float
ageDays asOf pr =
    if pr.state == Open then
        Maybe.map2 (-) (Maybe.andThen Format.dayNumber asOf) (Format.dayNumber pr.created)

    else
        Nothing


{-| A PR's (live-scored) weighted Added points, when it was scored.
-}
points : Pr -> Maybe Float
points pr =
    case Data.breakdownOf pr of
        Just b ->
            Just b.addedPoints

        Nothing ->
            pr.weighted |> Maybe.andThen .pointsAdded



-- MONTHLY SERIES


type alias Monthly =
    { months : List String
    , opened : List Int
    , merged : List Int
    , closed : List Int
    , added : List Int
    , removed : List Int
    }


{-| Per-month counts over `months` for `prs` (normally filtered by person
only; months outside the list are ignored).
-}
monthly : List String -> List Pr -> Monthly
monthly months prs =
    let
        bump : String -> Int -> Dict String Int -> Dict String Int
        bump ym n =
            Dict.update ym (\v -> Just (Maybe.withDefault 0 v + n))

        tally : (Pr -> Maybe ( String, Int )) -> List Int
        tally pick =
            let
                counts : Dict String Int
                counts =
                    List.foldl
                        (\p acc ->
                            case pick p of
                                Just ( ym, n ) ->
                                    bump ym n acc

                                Nothing ->
                                    acc
                        )
                        Dict.empty
                        prs
            in
            List.map (\ym -> Dict.get ym counts |> Maybe.withDefault 0) months

        whenState : PrState -> (Pr -> Int) -> Pr -> Maybe ( String, Int )
        whenState state f p =
            if p.state == state then
                Maybe.map (\c -> ( Data.month c, f p )) p.completed

            else
                Nothing
    in
    { months = months
    , opened = tally (\p -> Just ( Data.month p.created, 1 ))
    , merged = tally (whenState Merged (\_ -> 1))
    , closed = tally (whenState Closed (\_ -> 1))
    , added = tally (whenState Merged .added)
    , removed = tally (whenState Merged .removed)
    }



-- PEOPLE


type alias PersonStats =
    { user : String
    , all : List Pr
    , merged : List Pr
    , closed : List Pr
    , open : List Pr
    , added : Int
    , removed : Int
    , avgPerPr : Maybe Float
    , testShare : Maybe Float
    , cycle : Maybe Float
    , points : Float
    , monthly : Monthly
    }


{-| One person's figures in the filtered period. Lines and points count
merged PRs only ("delivered"), matching the legacy Delivered Summary.
-}
personStats : Filters -> Report -> List Pr -> String -> PersonStats
personStats filters report prs user =
    let
        mine : List Pr
        mine =
            List.filter (\p -> p.user == user) prs

        inScope : List Pr
        inScope =
            List.filter (\p -> inPeriod filters (Data.scopeMonth p)) mine

        merged : List Pr
        merged =
            ofState Merged inScope

        added : Int
        added =
            sumBy .added merged
    in
    { user = user
    , all = inScope
    , merged = merged
    , closed = ofState Closed inScope
    , open = ofState Open inScope
    , added = added
    , removed = sumBy .removed merged
    , avgPerPr = share added (List.length merged)
    , testShare = testShare merged
    , cycle = median (List.filterMap cycleDays merged)
    , points = sumBy (points >> Maybe.withDefault 0) merged
    , monthly = monthly (monthsIn filters report) mine
    }



-- COMPOSITION


{-| One slice of a composition: `key` names its colour token
(`--nv-<key>` / `--ct-<key>` in `modern_head.html`).
-}
type alias Segment =
    { key : String
    , label : String
    , value : Float
    }


{-| Weighted Added points by novelty bucket, in order from
formatting-only to brand-new code.
-}
noveltySegments : List Pr -> List Segment
noveltySegments prs =
    noveltyBreakdowns (List.filterMap Data.breakdownOf prs)


noveltyBreakdowns : List WeightedLocBreakdown -> List Segment
noveltyBreakdowns breakdowns =
    let
        total : (WeightedLocBreakdown -> Float) -> Float
        total f =
            sumBy f breakdowns
    in
    [ Segment "formatting" "Formatting" (total .formattingPoints)
    , Segment "low" "Low" (total .lowPoints)
    , Segment "medium_low" "Medium-low" (total .mediumLowPoints)
    , Segment "medium_high" "Medium-high" (total .mediumHighPoints)
    , Segment "high" "High" (total .highPoints)
    , Segment "move" "Move" (total .movePoints)
    , Segment "copy" "Copy" (total .copyPoints)
    , Segment "new" "New" (total .newPoints)
    ]


{-| Weighted points by content type. Traceability is scored separately
and is not part of these.
-}
contentSegments : List Pr -> List Segment
contentSegments prs =
    let
        total : (WeightedLocBreakdown -> Float) -> Float
        total f =
            sumBy (Data.breakdownOf >> Maybe.map f >> Maybe.withDefault 0) prs
    in
    [ Segment "production" "Production" (total .productionPoints)
    , Segment "test" "Test" (total .testPoints)
    , Segment "comment" "Comment" (total .commentPoints)
    , Segment "doc" "Doc" (total .docPoints)
    ]
