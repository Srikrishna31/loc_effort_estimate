module Modern.Ui exposing (action, addedPointsTable, card, grid, heading, kpis, listTable, metric, search, searchField)

import Html exposing (Html, button, div, h2, h3, p, span, text)
import Html.Attributes as A
import Html.Events exposing (onClick, onInput)
import Modern.Data as Data exposing (AddedPoints)
import Modern.Format as Format


action : String -> msg -> Html msg
action label msg =
    button [ A.class "linklike", onClick msg ] [ text label ]


heading : String -> String -> Html msg
heading name description =
    div [ A.class "page-head" ] [ div [] [ h2 [] [ text name ], p [] [ text description ] ] ]


grid : List (Html msg) -> Html msg
grid =
    div [ A.class "grid bento" ]


card : Int -> String -> String -> List (Html msg) -> Html msg
card width title description body =
    Html.section [ A.class ("card span-" ++ String.fromInt width) ]
        (div [ A.class "card-head" ] [ div [] [ h3 [] [ text title ], div [ A.class "desc" ] [ text description ] ] ] :: body)


metric : String -> String -> String -> Maybe msg -> Html msg
metric label value foot link =
    let
        body : List (Html msg)
        body =
            [ span [ A.class "label" ] [ text label ], span [ A.class "value" ] [ text value ], span [ A.class "foot" ] [ text foot ] ]
    in
    case link of
        Just msg ->
            button [ A.class "card kpi", onClick msg ] body

        Nothing ->
            div [ A.class "card kpi" ] body


kpis : List (Html msg) -> Html msg
kpis =
    div [ A.class "grid kpis" ]


search : String -> String -> (String -> msg) -> Html msg
search =
    searchField "report-search"


searchField : String -> String -> String -> (String -> msg) -> Html msg
searchField id label value change =
    Html.input [ A.id id, A.class "search", A.type_ "search", A.placeholder label, A.attribute "aria-label" label, A.value value, onInput change ] []


addedPointsTable : AddedPoints -> Html msg
addedPointsTable split =
    let
        row : ( String, Float ) -> List (Html msg)
        row ( label, points ) =
            [ text label, span [ A.class "num" ] [ text (Format.decimal 1 points) ] ]
    in
    Html.section [ A.class "added-points-split" ]
        [ h3 [] [ text "Adjusted added points by content" ]
        , p [ A.class "muted" ] [ text "Estimated split of the What-if total. Other includes comments, documentation and points without content data. Traceability is separate; displayed values are rounded." ]
        , listTable [ "Content", "Adjusted points" ]
            (List.map row
                [ ( "Production", split.production )
                , ( "Test", split.test )
                , ( "Other", split.other )
                , ( "Total", Data.addedPointsTotal split )
                ]
            )
        ]


listTable : List String -> List (List (Html msg)) -> Html msg
listTable labels rows =
    if List.isEmpty rows then
        p [ A.class "empty" ] [ text "No matching entries." ]

    else
        div [ A.class "table-wrap" ]
            [ Html.table [ A.class "data" ]
                [ Html.thead [] [ Html.tr [] (List.map (\l -> Html.th [ A.scope "col" ] [ text l ]) labels) ]
                , Html.tbody [] (List.map (\cells -> Html.tr [] (List.map (\c -> Html.td [] [ c ]) cells)) rows)
                ]
            ]
