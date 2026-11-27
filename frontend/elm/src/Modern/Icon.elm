module Modern.Icon exposing
    ( Icon
    , activity
    , alert
    , back
    , book
    , box
    , chevronDown
    , chevronLeft
    , chevronRight
    , close
    , compass
    , dashboard
    , external
    , file
    , flask
    , moon
    , panel
    , pullRequest
    , rows
    , sliders
    , sun
    , trend
    , user
    , users
    , view
    , viewSized
    )

{-| Stroke icons on a 24px grid for the modern report UI. Each icon is
plain SVG path data; `view` renders it at the size its CSS context gives
it, `viewSized` at an explicit pixel size.
-}

import Html exposing (Html)
import Svg exposing (Svg)
import Svg.Attributes as SA


type Icon
    = Icon (List (Svg Never))


view : Icon -> Html msg
view icon =
    render [] icon


viewSized : Int -> Icon -> Html msg
viewSized px icon =
    render [ SA.width (String.fromInt px), SA.height (String.fromInt px) ] icon


render : List (Svg.Attribute Never) -> Icon -> Html msg
render extra (Icon children) =
    Html.map never <|
        Svg.svg
            ([ SA.viewBox "0 0 24 24"
             , SA.fill "none"
             , SA.stroke "currentColor"
             , SA.strokeWidth "2"
             , SA.strokeLinecap "round"
             , SA.strokeLinejoin "round"
             ]
                ++ extra
            )
            children


paths : List String -> Icon
paths ds =
    Icon (List.map (\d -> Svg.path [ SA.d d ] []) ds)


dashboard : Icon
dashboard =
    Icon
        [ Svg.rect [ SA.x "3", SA.y "3", SA.width "7", SA.height "9", SA.rx "1" ] []
        , Svg.rect [ SA.x "14", SA.y "3", SA.width "7", SA.height "5", SA.rx "1" ] []
        , Svg.rect [ SA.x "14", SA.y "12", SA.width "7", SA.height "9", SA.rx "1" ] []
        , Svg.rect [ SA.x "3", SA.y "16", SA.width "7", SA.height "5", SA.rx "1" ] []
        ]


users : Icon
users =
    Icon
        [ Svg.path [ SA.d "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" ] []
        , Svg.circle [ SA.cx "9", SA.cy "7", SA.r "4" ] []
        , Svg.path [ SA.d "M22 21v-2a4 4 0 0 0-3-3.87" ] []
        , Svg.path [ SA.d "M16 3.13a4 4 0 0 1 0 7.75" ] []
        ]


user : Icon
user =
    Icon
        [ Svg.circle [ SA.cx "12", SA.cy "8", SA.r "4" ] []
        , Svg.path [ SA.d "M4 21a8 8 0 0 1 16 0" ] []
        ]


box : Icon
box =
    paths [ "M21 8 12 3 3 8v8l9 5 9-5z", "m3 8 9 5 9-5", "M12 13v8" ]


pullRequest : Icon
pullRequest =
    Icon
        [ Svg.circle [ SA.cx "18", SA.cy "18", SA.r "3" ] []
        , Svg.circle [ SA.cx "6", SA.cy "6", SA.r "3" ] []
        , Svg.path [ SA.d "M13 6h3a2 2 0 0 1 2 2v7" ] []
        , Svg.path [ SA.d "M6 9v12" ] []
        ]


activity : Icon
activity =
    paths [ "M22 12h-4l-3 9L9 3l-3 9H2" ]


file : Icon
file =
    paths [ "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z", "M14 2v6h6", "M9 15h6", "M9 18h4" ]


book : Icon
book =
    paths [ "M4 19.5A2.5 2.5 0 0 1 6.5 17H20V3H6.5A2.5 2.5 0 0 0 4 5.5z", "M4 19.5V21h16" ]


moon : Icon
moon =
    paths [ "M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" ]


sun : Icon
sun =
    Icon
        [ Svg.circle [ SA.cx "12", SA.cy "12", SA.r "4" ] []
        , Svg.path [ SA.d "M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" ] []
        ]


sliders : Icon
sliders =
    paths [ "M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6" ]


panel : Icon
panel =
    Icon
        [ Svg.rect [ SA.x "3", SA.y "3", SA.width "18", SA.height "18", SA.rx "2" ] []
        , Svg.path [ SA.d "M9 3v18" ] []
        ]


close : Icon
close =
    paths [ "M18 6 6 18M6 6l12 12" ]


external : Icon
external =
    paths [ "M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" ]


chevronDown : Icon
chevronDown =
    paths [ "m6 9 6 6 6-6" ]


chevronLeft : Icon
chevronLeft =
    paths [ "m15 18-6-6 6-6" ]


chevronRight : Icon
chevronRight =
    paths [ "m9 18 6-6-6-6" ]


back : Icon
back =
    paths [ "M19 12H5", "m12 19-7-7 7-7" ]


trend : Icon
trend =
    paths [ "M3 17l6-6 4 4 8-8", "M14 7h7v7" ]


flask : Icon
flask =
    paths [ "M9 3h6M10 3v6L4 20h16L14 9V3" ]


compass : Icon
compass =
    Icon
        [ Svg.circle [ SA.cx "12", SA.cy "12", SA.r "9" ] []
        , Svg.path [ SA.d "m15.5 8.5-2 5-5 2 2-5z" ] []
        ]


alert : Icon
alert =
    paths [ "M12 3 2 20h20z", "M12 10v4M12 17h.01" ]


rows : Icon
rows =
    paths [ "M3 6h18M3 12h18M3 18h18" ]
