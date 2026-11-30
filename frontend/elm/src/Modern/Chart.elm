module Modern.Chart exposing (Change, bars, changes, composition, monthly, monthlySummary, spark)

{-| CSS supplies the plot dimensions; the labels remain ordinary selectable
text at every viewport width. Each chart prints its data, not just a colour key.
-}

import Html exposing (Html, button, div, span, text)
import Html.Attributes as A
import Html.Events exposing (onClick)
import Modern.Format as F
import Modern.Stats exposing (Segment)
import Svg
import Svg.Attributes as S


{-| Show the direction of a short series; exact monthly values remain
available in the tooltip and on the contributor detail page.
-}
spark : String -> List Int -> Html msg
spark color values =
    let
        lo : Int
        lo =
            min 0 (List.minimum values |> Maybe.withDefault 0)

        hi : Int
        hi =
            max (lo + 1) (List.maximum values |> Maybe.withDefault 0)

        point : Int -> Int -> String
        point i n =
            String.fromFloat (90 * toFloat i / toFloat (max 1 (List.length values - 1))) ++ "," ++ String.fromFloat (22 - 20 * toFloat (n - lo) / toFloat (hi - lo))
    in
    Svg.svg [ S.class "spark", S.viewBox "0 0 92 26", S.width "92", S.height "26" ]
        [ Svg.title [] [ Svg.text (String.join " → " (List.map F.int values)) ]
        , Svg.polyline [ S.fill "none", S.stroke color, S.strokeWidth "2", S.points (String.join " " (List.indexedMap point values)) ] []
        ]


type alias Change msg =
    { label : String, added : Int, removed : Int, select : Maybe msg }


changes : List (Change msg) -> Html msg
changes rows =
    let
        maxRemoved : Int
        maxRemoved =
            List.maximum (List.map .removed rows) |> Maybe.withDefault 0

        maxAdded : Int
        maxAdded =
            List.maximum (List.map .added rows) |> Maybe.withDefault 0

        scale : Int
        scale =
            max 1 (maxRemoved + maxAdded)

        mark : String -> Int -> Int -> Html msg
        mark color left length =
            span [ A.style "left" (percent left scale), A.style "width" (percent length scale), A.style "background" color ] []

        row : Change msg -> Html msg
        row item =
            div [ A.class "delta-row" ]
                [ case item.select of
                    Just msg ->
                        button [ A.class "linklike", onClick msg ] [ text item.label ]

                    Nothing ->
                        text item.label
                , span [ A.class "num" ] [ text ("−" ++ F.int item.removed) ]
                , div [ A.class "delta-track" ] [ mark "var(--removed)" (maxRemoved - item.removed) item.removed, mark "var(--added)" maxRemoved item.added ]
                , span [ A.class "num" ] [ text ("+" ++ F.int item.added) ]
                ]
    in
    div [] (List.map row rows)


bars : String -> List ( String, Int, Maybe msg ) -> Html msg
bars color rows =
    let
        high : Int
        high =
            List.map (\( _, n, _ ) -> n) rows |> List.maximum |> Maybe.withDefault 1 |> max 1

        bar : ( String, Int, Maybe msg ) -> Html msg
        bar ( name, n, msg ) =
            let
                label : Html msg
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
        nonzero : List Segment
        nonzero =
            List.filter (\s -> s.value > 0) segments

        total : Float
        total =
            List.sum (List.map .value nonzero)

        color : Segment -> String
        color s =
            "var(--" ++ prefix ++ "-" ++ s.key ++ ")"

        label : Segment -> String
        label s =
            s.label ++ " · " ++ F.pct (s.value / total) ++ " (" ++ F.decimal 1 s.value ++ ")"
    in
    if total <= 0 then
        div [ A.class "muted" ] [ text "No values to chart." ]

    else
        div []
            [ div [ A.class "stack", A.attribute "aria-hidden" "true" ] (List.map (\s -> div [ A.title (label s), A.style "flex" (String.fromFloat s.value), A.style "background" (color s) ] []) nonzero)
            , div [ A.class "legend" ] (List.map (\s -> span [ A.title (label s) ] [ span [ A.class "swatch", A.style "background" (color s) ] [], text (s.label ++ " " ++ F.pct (s.value / total)) ]) nonzero)
            ]


monthly : List String -> List ( String, String, List Int ) -> (String -> msg) -> Html msg
monthly months series drill =
    monthlyWith months series (Just drill)


monthlySummary : List String -> List ( String, String, List Int ) -> Html msg
monthlySummary months series =
    monthlyWith months series Nothing


monthlyWith : List String -> List ( String, String, List Int ) -> Maybe (String -> msg) -> Html msg
monthlyWith months series drill =
    let
        maximum : Int
        maximum =
            List.concatMap (\( _, _, values ) -> values) series |> List.maximum |> Maybe.withDefault 1

        group : Int -> String -> Html msg
        group index month =
            let
                values : List ( String, String, Int )
                values =
                    List.map (\( label, color, vs ) -> ( label, color, List.drop index vs |> List.head |> Maybe.withDefault 0 )) series

                description : String
                description =
                    F.monthLong month ++ ": " ++ String.join ", " (List.map (\( l, _, v ) -> l ++ " " ++ F.int v) values)

                attrs : List (Html.Attribute msg)
                attrs =
                    [ A.class "month-group", A.title description, A.attribute "aria-label" description ]

                body : List (Html msg)
                body =
                    [ span [ A.class "month-bars" ] (List.map (\( _, color, v ) -> span [ A.style "height" (percent v maximum), A.style "background" color ] []) values)
                    , span [] [ text (F.monthLong month) ]
                    ]
            in
            case drill of
                Just select ->
                    button (onClick (select month) :: attrs) body

                Nothing ->
                    div (A.attribute "role" "img" :: attrs)
                        (body ++ List.map (\( label, _, value ) -> div [] [ text (label ++ " " ++ F.int value) ]) values)
    in
    div []
        [ div [ A.class "legend" ] (List.map (\( l, c, _ ) -> span [] [ span [ A.class "swatch", A.style "background" c ] [], text l ]) series)
        , div [ A.class "months-plot" ] (List.indexedMap group months)
        ]
