module Modern.Filters exposing (view)

import Html exposing (Html, button, div, text)
import Html.Attributes as A
import Html.Events exposing (onClick, onInput)
import Modern.Data exposing (Report)
import Modern.Format as Format
import Modern.Stats as Stats exposing (Filters)
import Set


view : (Filters -> msg) -> Filters -> Report -> Html msg
view change filters report =
    let
        picker : String -> String -> List ( String, String ) -> (String -> msg) -> Html msg
        picker label current choices select =
            Html.label [ A.class "chip" ]
                [ text label
                , Html.select [ onInput select ]
                    (List.map (\( key, name ) -> Html.option [ A.value key, A.selected (key == current) ] [ text name ]) choices)
                ]

        periods : List ( String, String )
        periods =
            List.map (\m -> ( m, Format.monthLong m )) report.months

        all : Filters
        all =
            Stats.allFilters report
    in
    div [ A.class "filters" ]
        [ picker "Person"
            (if filters.users == all.users then
                ""

             else
                Set.toList filters.users |> List.head |> Maybe.withDefault ""
            )
            (( "", "Everyone" ) :: List.map (\u -> ( u, u )) report.users)
            (\u ->
                change
                    { filters
                        | users =
                            if u == "" then
                                all.users

                            else
                                Set.singleton u
                    }
            )
        , picker "From" filters.from periods (\m -> change { filters | from = m, to = max m filters.to })
        , picker "To" filters.to periods (\m -> change { filters | to = m, from = min m filters.from })
        , if filters /= all then
            button [ A.class "chip", onClick (change all) ] [ text "Clear filters" ]

          else
            text ""
        ]
