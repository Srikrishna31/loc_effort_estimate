module Table exposing
    ( Column
    , ColumnOptions
    , Config
    , Msg
    , OpenFilter
    , State
    , init
    , linkColumn
    , numericColumn
    , textColumn
    , update
    , view
    )

{-| A generic sortable/filterable data table -- Phase 5's replacement for
`templates/shared/table_controls_script.js`'s vanilla-JS enhancement of every
`table.data-table` (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`). One `Table.State`/
`Table.Msg` pair is instantiated per table (see `Churn.elm`, the first
caller), each wired through its own `Config a` describing that table's
columns -- same "typed config in, plain `Html msg` out, plus a small
interaction `State`/`Msg`" shape every chart gallery in this app already
uses (`MonthlyTrends.elm`/`WeightedBreakdown.elm`/...).

Reproduces, column-for-column, the behaviors `table_controls_script.js`'s
`enhanceTable` implements:

  - **Sort**: click a column's label to sort ascending, click again for
    descending (`sortByColumn`) -- numeric columns (`numericColumn`) compare
    as numbers (stripping `,`/`%`, same `parseNumeric`), text columns compare
    with `String.toLower` (a locale-naive stand-in for `localeCompare`,
    an acceptable gap since this app has no locale-sensitive text to sort).
  - **Filter**: a per-column multi-select checkbox panel (`openFilterPanel`)
    listing every distinct value currently in the column, with a search box
    and Select All/Clear/Apply/Cancel, same as the original.
  - **Sticky column**: `Column.sticky` renders the same `class="sticky-col"`
    `head.html` already styles, so the first (row-identity) column stays
    pinned on horizontal scroll exactly as it did server-side.

Two deliberate gaps from the original, both minor UX nicety losses rather
than functional ones:

  - The filter panel is positioned via `Browser.Dom.getElement` (a `Cmd`/
    `Task` round-trip after the filter button is clicked) rather than the
    original's synchronous `getBoundingClientRect` -- Elm has no synchronous
    DOM measurement, so opening a panel takes one extra render frame
    (imperceptible in practice). Still reproduces the original's
    `position: fixed`, edge-flipping placement once that measurement lands
    (`GotFilterButtonRect`).
  - No "click outside the panel to close it" -- the original's `document`
    click listener relies on `Node.contains`, which Elm's event decoders
    can't express generically. `Cancel`/`Apply`, or clicking the same
    filter button again, close the panel instead.

`Config.grandTotal` reproduces `recomputeGrandTotals`'s own "filter-reactive
GRAND TOTAL" behavior (the Weighted Change Breakdown table's first caller
needing one, see `WeightedBreakdownTable.elm`): a `Just fn` renders one
extra `<tr class="grand-total">` after the body, with `fn` given exactly
the rows currently passing every active filter (same `visible` list the
body itself renders, so toggling a filter recomputes both at once, no
separate recompute step the way the JS original needs one). Unlike
`recomputeGrandTotals`'s three `data-agg` text-parsing grammars
("sum"/"sum2"/"ratio"/"avg:N:D"), `fn` works directly off the strongly-
typed `a` rows themselves -- `WeightedBreakdownTable.elm` sums
`WeightedLocBreakdown` fields directly rather than re-parsing its own
already-`{:.2}`-formatted cell text back into a number.

-}

import Browser.Dom as Dom
import Dict exposing (Dict)
import Html exposing (Html)
import Html.Attributes as HA
import Html.Events as HE
import Json.Decode as Decode
import Set exposing (Set)
import Task


{-| One column's display/sort behavior. Build with `textColumn`/
`numericColumn`/`linkColumn` rather than this record directly -- `numeric`
isn't meant to vary independently of which constructor built the column.
`render` is `Html Never` (never `Html Msg`) because a cell's own markup
never needs to send a `Table.Msg` of its own -- `linkColumn`'s anchor is
plain navigation, same as `render_churn_html`'s own `<a class="pr-link">`
it replaces; `viewRow` lifts it into `Html Msg` with `Html.map never`.
-}
type alias Column a =
    { label : String
    , sticky : Bool
    , toText : a -> String
    , numeric : Bool
    , render : Maybe (a -> Html Never)
    }


type alias ColumnOptions a =
    { label : String, sticky : Bool, toText : a -> String }


{-| A plain, `String.toLower`-compared column (file paths, users, PR state,
...).
-}
textColumn : ColumnOptions a -> Column a
textColumn opts =
    { label = opts.label, sticky = opts.sticky, toText = opts.toText, numeric = False, render = Nothing }


{-| A column sorted as a number (`,`/`%` stripped first, same as
`parseNumeric`) -- churn %, line counts, PR #, ...
-}
numericColumn : ColumnOptions a -> Column a
numericColumn opts =
    { label = opts.label, sticky = opts.sticky, toText = opts.toText, numeric = True, render = Nothing }


{-| A text column whose cell is a clickable link when `href` returns
`Just url` for that row (falling back to plain text otherwise) -- mirrors
`render_churn_html`'s own "`<a class="pr-link">` when `pr_url` is present,
else plain escaped text" cell. Sorts/filters on `toText` exactly like
`textColumn`, same as the original (`cellText` reads an anchor's
`textContent`, never its `href`).
-}
linkColumn : { label : String, sticky : Bool, toText : a -> String, href : a -> Maybe String } -> Column a
linkColumn opts =
    { label = opts.label
    , sticky = opts.sticky
    , toText = opts.toText
    , numeric = False
    , render =
        Just
            (\row ->
                case opts.href row of
                    Just url ->
                        Html.a [ HA.class "pr-link", HA.href url ] [ Html.text (opts.toText row) ]

                    Nothing ->
                        Html.text (opts.toText row)
            )
    }


{-| One table instance's full column set, plus its DOM id prefix -- every
filter-button id this module generates is namespaced under it, so two
`Table.view` calls on the same page never collide. `grandTotal` is `Nothing`
for a table with no such row (`Churn.elm`, this module's first caller) --
see the module doc comment for `Just`'s behavior. `rowClass` mirrors
`shared::row_style_class`'s own per-row CSS class (subtotal/total/
grand-total/file-row shading) -- `ReportTable.elm`/`OpenPrsTable.elm`'s
first real caller (every earlier table either had no such row-type mix,
`Churn.elm`, or built its own single always-"grand-total" trailing row
directly, `WeightedBreakdownTable.elm`'s `grandTotal`); `always Nothing`
for a table with no row-level shading of its own.
-}
type alias Config a =
    { id : String
    , columns : List (Column a)
    , grandTotal : Maybe (List a -> List String)
    , rowClass : a -> Maybe String
    }


{-| The filter panel currently open, if any -- `rect` is `Nothing` until its
`Browser.Dom.getElement` round-trip lands, during which the panel doesn't
render at all (see `viewOpenPanel`) rather than flashing at the wrong
position.
-}
type alias OpenFilter =
    { col : Int
    , allValues : List String
    , selected : Set String
    , search : String
    , rect : Maybe { left : Float, top : Float }
    }


type alias State =
    { sortCol : Maybe Int
    , ascending : Bool
    , filters : Dict Int (Set String)
    , openFilter : Maybe OpenFilter
    }


init : State
init =
    { sortCol = Nothing, ascending = True, filters = Dict.empty, openFilter = Nothing }


type Msg
    = SortBy Int
    | ToggleFilterPanel Int String (List String)
    | GotFilterButtonRect Int (List String) (Result Dom.Error Dom.Element)
    | SetSearch String
    | ToggleValue String
    | SelectAllVisible
    | ClearAllVisible
    | ApplyFilter
    | CancelFilter


filterButtonId : String -> Int -> String
filterButtonId tableId col =
    tableId ++ "-filter-btn-" ++ String.fromInt col


update : Msg -> State -> ( State, Cmd Msg )
update msg state =
    case msg of
        SortBy col ->
            let
                ascending : Bool
                ascending =
                    if state.sortCol == Just col then
                        not state.ascending

                    else
                        True
            in
            ( { state | sortCol = Just col, ascending = ascending }, Cmd.none )

        ToggleFilterPanel col domId values ->
            case state.openFilter of
                Just f ->
                    if f.col == col then
                        ( { state | openFilter = Nothing }, Cmd.none )

                    else
                        ( state, Task.attempt (GotFilterButtonRect col values) (Dom.getElement domId) )

                Nothing ->
                    ( state, Task.attempt (GotFilterButtonRect col values) (Dom.getElement domId) )

        GotFilterButtonRect col values (Ok el) ->
            let
                current : Set String
                current =
                    Dict.get col state.filters |> Maybe.withDefault (Set.fromList values)

                left : Float
                left =
                    el.element.x - el.viewport.x

                top : Float
                top =
                    el.element.y - el.viewport.y + el.element.height + 4

                -- Same edge-flip the original's `openFilterPanel` does,
                -- approximated with a fixed panel footprint (288/320px --
                -- `.filter-panel`'s own `max-width`/typical rendered
                -- height, see `head.html`) since Elm can't measure the
                -- not-yet-rendered panel itself the way the original
                -- measures its already-appended one.
                clampedLeft : Float
                clampedLeft =
                    min left (el.viewport.width - 288) |> max 8

                clampedTop : Float
                clampedTop =
                    if top + 320 > el.viewport.height then
                        max 8 (el.element.y - el.viewport.y - 320 - 4)

                    else
                        top
            in
            ( { state
                | openFilter =
                    Just
                        { col = col
                        , allValues = values
                        , selected = current
                        , search = ""
                        , rect = Just { left = clampedLeft, top = clampedTop }
                        }
              }
            , Cmd.none
            )

        GotFilterButtonRect _ _ (Err _) ->
            ( state, Cmd.none )

        SetSearch s ->
            ( mapOpenFilter (\f -> { f | search = s }) state, Cmd.none )

        ToggleValue v ->
            ( mapOpenFilter (toggleValue v) state, Cmd.none )

        SelectAllVisible ->
            ( mapOpenFilter selectAllVisible state, Cmd.none )

        ClearAllVisible ->
            ( mapOpenFilter clearAllVisible state, Cmd.none )

        ApplyFilter ->
            case state.openFilter of
                Just f ->
                    let
                        filters : Dict Int (Set String)
                        filters =
                            if Set.size f.selected == List.length f.allValues then
                                Dict.remove f.col state.filters

                            else
                                Dict.insert f.col f.selected state.filters
                    in
                    ( { state | filters = filters, openFilter = Nothing }, Cmd.none )

                Nothing ->
                    ( state, Cmd.none )

        CancelFilter ->
            ( { state | openFilter = Nothing }, Cmd.none )


mapOpenFilter : (OpenFilter -> OpenFilter) -> State -> State
mapOpenFilter f state =
    { state | openFilter = Maybe.map f state.openFilter }


visibleValues : OpenFilter -> List String
visibleValues f =
    List.filter (\v -> String.contains (String.toLower f.search) (String.toLower v)) f.allValues


toggleValue : String -> OpenFilter -> OpenFilter
toggleValue v f =
    { f
        | selected =
            if Set.member v f.selected then
                Set.remove v f.selected

            else
                Set.insert v f.selected
    }


selectAllVisible : OpenFilter -> OpenFilter
selectAllVisible f =
    { f | selected = List.foldl Set.insert f.selected (visibleValues f) }


clearAllVisible : OpenFilter -> OpenFilter
clearAllVisible f =
    { f | selected = List.foldl Set.remove f.selected (visibleValues f) }


{-| `,`/`%`-stripped numeric parse, mirroring `parseNumeric` exactly (empty
or bare "-" is "not a number", same as the original).
-}
parseNumeric : String -> Maybe Float
parseNumeric s =
    let
        cleaned : String
        cleaned =
            s
                |> String.replace "," ""
                |> String.replace "%" ""
                |> String.trim
    in
    if cleaned == "" || cleaned == "-" then
        Nothing

    else
        String.toFloat cleaned


compareText : String -> String -> Order
compareText a b =
    compare (String.toLower a) (String.toLower b)


compareNumeric : String -> String -> Order
compareNumeric a b =
    let
        na : Float
        na =
            parseNumeric a |> Maybe.withDefault (negate (1 / 0))

        nb : Float
        nb =
            parseNumeric b |> Maybe.withDefault (negate (1 / 0))
    in
    compare na nb


sortRows : Config a -> State -> List a -> List a
sortRows config state rows =
    case state.sortCol |> Maybe.andThen (\c -> nth c config.columns) of
        Nothing ->
            rows

        Just col ->
            let
                cmp : a -> a -> Order
                cmp ra rb =
                    let
                        order : Order
                        order =
                            if col.numeric then
                                compareNumeric (col.toText ra) (col.toText rb)

                            else
                                compareText (col.toText ra) (col.toText rb)
                    in
                    if state.ascending then
                        order

                    else
                        flipOrder order
            in
            List.sortWith cmp rows


flipOrder : Order -> Order
flipOrder order =
    case order of
        LT ->
            GT

        GT ->
            LT

        EQ ->
            EQ


nth : Int -> List b -> Maybe b
nth n xs =
    xs |> List.drop n |> List.head


passesFilters : Config a -> State -> a -> Bool
passesFilters config state row =
    config.columns
        |> List.indexedMap Tuple.pair
        |> List.all
            (\( i, col ) ->
                case Dict.get i state.filters of
                    Nothing ->
                        True

                    Just allowed ->
                        Set.member (col.toText row) allowed
            )


filteredAndSorted : Config a -> State -> List a -> List a
filteredAndSorted config state rows =
    rows
        |> List.filter (passesFilters config state)
        |> sortRows config state


uniqueColumnValues : Column a -> List a -> List String
uniqueColumnValues col rows =
    rows
        |> List.map col.toText
        |> uniqueOrdered
        |> List.sortWith compareText


uniqueOrdered : List String -> List String
uniqueOrdered values =
    values
        |> List.foldl
            (\v acc ->
                if List.member v acc then
                    acc

                else
                    v :: acc
            )
            []
        |> List.reverse


view : Config a -> State -> List a -> Html Msg
view config state allRows =
    let
        visible : List a
        visible =
            filteredAndSorted config state allRows

        grandTotalRow : List (Html Msg)
        grandTotalRow =
            case config.grandTotal of
                Nothing ->
                    []

                Just fn ->
                    [ viewGrandTotalRow config (fn visible) ]
    in
    Html.div []
        [ Html.table [ HA.class "data-table" ]
            [ Html.thead []
                [ viewHeaderRow config state
                , viewFilterRow config state allRows
                ]
            , Html.tbody [] (List.map (viewRow config) visible ++ grandTotalRow)
            ]
        , viewOpenPanel state
        ]


{-| Same "always shown, one `<tr class=\"grand-total\">`, cell text per
column from `grandTotal`'s own function" rendering as `recomputeGrandTotals`
writes into -- `cells` is assumed to line up 1:1 with `config.columns` (a
`grandTotal` function with a differently-sized result is a caller bug, not
guarded against here, same as the original leaving an extra/missing
`data-agg` `<th>` unhandled).
-}
viewGrandTotalRow : Config a -> List String -> Html Msg
viewGrandTotalRow config cells =
    Html.tr [ HA.class "grand-total" ]
        (List.map2
            (\col text ->
                Html.td (stickyAttrs col) [ Html.text text ]
            )
            config.columns
            cells
        )


viewHeaderRow : Config a -> State -> Html Msg
viewHeaderRow config state =
    Html.tr []
        (config.columns
            |> List.indexedMap
                (\i col ->
                    let
                        arrow : String
                        arrow =
                            if state.sortCol == Just i then
                                if state.ascending then
                                    " \u{25B2}"

                                else
                                    " \u{25BC}"

                            else
                                ""
                    in
                    Html.th
                        (stickyAttrs col)
                        [ Html.span
                            [ HA.class "col-label", HE.onClick (SortBy i) ]
                            [ Html.text col.label ]
                        , Html.span [ HA.class "sort-arrow" ] [ Html.text arrow ]
                        ]
                )
        )


viewFilterRow : Config a -> State -> List a -> Html Msg
viewFilterRow config state allRows =
    Html.tr [ HA.class "filter-row" ]
        (config.columns
            |> List.indexedMap
                (\i col ->
                    let
                        active : Bool
                        active =
                            Dict.member i state.filters

                        btnClass : String
                        btnClass =
                            if active then
                                "filter-btn filter-active"

                            else
                                "filter-btn"

                        values : List String
                        values =
                            uniqueColumnValues col allRows

                        domId : String
                        domId =
                            filterButtonId config.id i

                        expanded : Bool
                        expanded =
                            state.openFilter |> Maybe.map .col |> (==) (Just i)
                    in
                    Html.th
                        (stickyAttrs col)
                        [ Html.button
                            [ HA.type_ "button"
                            , HA.class btnClass
                            , HA.id domId
                            , HA.attribute "aria-expanded"
                                (if expanded then
                                    "true"

                                 else
                                    "false"
                                )
                            , stopPropagationClick (ToggleFilterPanel i domId values)
                            ]
                            [ Html.text "\u{25BC} Filter" ]
                        ]
                )
        )


stickyAttrs : Column a -> List (Html.Attribute msg)
stickyAttrs col =
    if col.sticky then
        [ HA.class "sticky-col" ]

    else
        []


{-| `config.rowClass row`'s CSS class, if any, as a `<tr>` attribute list
-- mirrors `row_style_class`'s own `.map(|c| format!(" class=\"{c}\""))`.
-}
rowClassAttrs : Config a -> a -> List (Html.Attribute msg)
rowClassAttrs config row =
    case config.rowClass row of
        Just c ->
            [ HA.class c ]

        Nothing ->
            []


viewRow : Config a -> a -> Html Msg
viewRow config row =
    Html.tr (rowClassAttrs config row)
        (List.map
            (\col ->
                Html.td (stickyAttrs col)
                    [ case col.render of
                        Just render ->
                            Html.map never (render row)

                        Nothing ->
                            Html.text (col.toText row)
                    ]
            )
            config.columns
        )


viewOpenPanel : State -> Html Msg
viewOpenPanel state =
    case state.openFilter of
        Nothing ->
            Html.text ""

        Just f ->
            case f.rect of
                Nothing ->
                    -- The `Browser.Dom.getElement` round-trip for this
                    -- panel hasn't landed yet -- render nothing for this one
                    -- frame rather than flash at the top-left corner.
                    Html.text ""

                Just rect ->
                    Html.div
                        [ HA.class "filter-panel"
                        , HA.style "left" (String.fromFloat rect.left ++ "px")
                        , HA.style "top" (String.fromFloat rect.top ++ "px")
                        ]
                        [ Html.input
                            [ HA.type_ "text"
                            , HA.placeholder "Search values..."
                            , HA.value f.search
                            , HE.onInput SetSearch
                            ]
                            []
                        , Html.div [ HA.class "filter-controls" ]
                            [ Html.a [ HE.onClick SelectAllVisible ] [ Html.text "Select all" ]
                            , Html.a [ HE.onClick ClearAllVisible ] [ Html.text "Clear" ]
                            ]
                        , Html.div [ HA.class "filter-list" ]
                            (List.map (viewFilterValue f) (visibleValues f))
                        , Html.div [ HA.class "filter-actions" ]
                            [ Html.button [ HA.type_ "button", HE.onClick CancelFilter ] [ Html.text "Cancel" ]
                            , Html.button [ HA.type_ "button", HE.onClick ApplyFilter ] [ Html.text "Apply" ]
                            ]
                        ]


viewFilterValue : OpenFilter -> String -> Html Msg
viewFilterValue f v =
    Html.label []
        [ Html.input
            [ HA.type_ "checkbox"
            , HA.checked (Set.member v f.selected)
            , HE.onClick (ToggleValue v)
            ]
            []
        , Html.text
            (" "
                ++ (if v == "" then
                        "(blank)"

                    else
                        v
                   )
            )
        ]


{-| A plain `HE.onClick` on this button would also be free to bubble past
the button into any ancestor click handling -- there is none today (no
"click outside to close" listener, see the module doc comment), but
`stopPropagation` costs nothing and keeps this button inert to whatever
wraps it, matching the original's own `ev.stopPropagation()` in its filter
button handler.
-}
stopPropagationClick : msg -> Html.Attribute msg
stopPropagationClick msg =
    HE.custom "click"
        (Decode.succeed { message = msg, stopPropagation = True, preventDefault = False })
