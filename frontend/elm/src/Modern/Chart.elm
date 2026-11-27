module Modern.Chart exposing (bars, composition, monthly)

{-| CSS supplies the plot dimensions; the labels remain ordinary selectable
text at every viewport width. Each chart prints its data, not just a colour key.
-}

import Html exposing (Html, button, div, span, text)
import Html.Attributes as A
import Html.Events exposing (onClick)
import Modern.Format as F
import Modern.Stats exposing (Segment)


bars : String -> List ( String, Int, Maybe msg ) -> Html msg
bars color rows =
    let
        high =
            List.map (\( _, n, _ ) -> n) rows |> List.maximum |> Maybe.withDefault 1 |> max 1

        bar ( name, n, msg ) =
            let
                label =
                    case msg of
                        Just click ->
                            button [ A.class "linklike", onClick click ] [ text name ]

                        Nothing ->
                            text name
            in
            div [ A.class "rank" ]
                [ span [] [ label ]
                , div [ A.class "track" ] [ div [ A.style "width" (percent n high), A.style "background" color ] [] ]
                , span [ A.class "num" ] [ text (F.int n) ]
                ]
    in
    div [] (List.map bar rows)


percent : Int -> Int -> String
percent value total =
    String.fromFloat (100 * toFloat value / toFloat (max 1 total)) ++ "%"


composition : String -> List Segment -> Html msg
composition prefix segments =
    let
        nonzero =
            List.filter (\s -> s.value > 0) segments

        total =
            List.sum (List.map .value nonzero)

        color s =
            "var(--" ++ prefix ++ "-" ++ s.key ++ ")"

        label s =
            s.label ++ " · " ++ F.pct (s.value / total) ++ " (" ++ F.decimal 1 s.value ++ ")"
    in
    if total <= 0 then
        div [ A.class "muted" ] [ text "No scored points in scope." ]

    else
        div []
            [ div [ A.class "stack", A.attribute "aria-hidden" "true" ] (List.map (\s -> div [ A.title (label s), A.style "flex" (String.fromFloat s.value), A.style "background" (color s) ] []) nonzero)
            , div [ A.class "legend" ] (List.map (\s -> span [ A.title (label s) ] [ span [ A.class "swatch", A.style "background" (color s) ] [], text (s.label ++ " " ++ F.pct (s.value / total)) ]) nonzero)
            ]


monthly : List String -> List ( String, String, List Int ) -> (String -> msg) -> Html msg
monthly months series drill =
    let
        maximum =
            List.concatMap (\( _, _, values ) -> values) series |> List.maximum |> Maybe.withDefault 1

        group index month =
            let
                values =
                    List.map (\( label, color, vs ) -> ( label, color, List.drop index vs |> List.head |> Maybe.withDefault 0 )) series

                description =
                    F.monthLong month ++ ": " ++ String.join ", " (List.map (\( l, _, v ) -> l ++ " " ++ F.int v) values)
            in
            button [ A.class "month-group", A.title description, A.attribute "aria-label" description, onClick (drill month) ]
                [ span [ A.class "month-bars" ] (List.map (\( _, color, v ) -> span [ A.style "height" (percent v maximum), A.style "background" color ] []) values)
                , span [] [ text (F.monthLong month) ]
                ]
    in
    div []
        [ div [ A.class "legend" ] (List.map (\( l, c, _ ) -> span [] [ span [ A.class "swatch", A.style "background" c ] [], text l ]) series)
        , div [ A.class "months-plot" ] (List.indexedMap group months)
        ]
