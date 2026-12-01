module Modern.Ui exposing (action, addedPointsCards, card, grid, heading, kpis, listTable, metric, metricLink, search, searchField)

import Html exposing (Html, button, div, h2, h3, p, span, text)
import Html.Attributes as A
import Html.Events exposing (onClick, onInput)
import Modern.Data exposing (AddedPoints)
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
    case link of
        Just msg ->
            button [ A.class "card kpi", onClick msg ] (metricBody label value foot)

        Nothing ->
            div [ A.class "card kpi" ] (metricBody label value foot)


metricLink : String -> String -> String -> String -> Html msg
metricLink label value foot href =
    Html.a [ A.class "card kpi", A.href href ] (metricBody label value foot)


metricBody : String -> String -> String -> List (Html msg)
metricBody label value foot =
    [ span [ A.class "label" ] [ text label ], span [ A.class "value" ] [ text value ], span [ A.class "foot" ] [ text foot ] ]


kpis : List (Html msg) -> Html msg
kpis =
    div [ A.class "grid kpis" ]


search : String -> String -> (String -> msg) -> Html msg
search =
    searchField "report-search"


searchField : String -> String -> String -> (String -> msg) -> Html msg
searchField id label value change =
    Html.input [ A.id id, A.class "search", A.type_ "search", A.placeholder label, A.attribute "aria-label" label, A.value value, onInput change ] []


addedPointsCards : AddedPoints -> Html msg
addedPointsCards split =
    let
        pointsCard : String -> Float -> Html msg
        pointsCard label points =
            metric label (Format.decimal 1 points) "What-if contribution" Nothing
    in
    Html.section [ A.class "added-points-split" ]
        [ h3 [] [ text "Adjusted added points by content" ]
        , div [ A.class "grid added-points-cards" ]
            [ pointsCard "Production added points" split.production
            , pointsCard "Test added points" split.test
            , pointsCard "Other added points" split.other
            ]
        , p [ A.class "muted" ] [ text "Other includes comments, documentation and points without content data. The estimates are rounded; traceability is separate." ]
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
