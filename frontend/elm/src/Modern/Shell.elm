module Modern.Shell exposing (Item, Target(..), root, view)

{-| Shared chrome for the offline report and the live dashboard. Each app
supplies its own navigation targets, page contents, and theme persistence.
-}

import Html exposing (Attribute, Html, a, button, div, h1, header, nav, span, text)
import Html.Attributes as A
import Html.Events exposing (onClick)
import Modern.Icon as Icon exposing (Icon)
import Modern.Theme as Theme exposing (Theme)


type Target msg
    = Navigate msg
    | Link String


type alias Item msg =
    { label : String
    , icon : Icon
    , target : Target msg
    , current : Bool
    }


type alias Config msg =
    { title : String
    , subtitle : String
    , navLabel : String
    , groups : List ( String, List (Item msg) )
    , theme : Theme
    , toggleTheme : msg
    , collapsed : Bool
    , toggleSidebar : msg
    }


root : Theme -> List (Html msg) -> Html msg
root theme =
    div [ A.class "app", A.attribute "data-theme" (Theme.toString theme) ]


view : Config msg -> List (Attribute msg) -> { controls : Html msg, actions : List (Html msg), body : Html msg } -> Html msg
view config attrs content =
    div (A.classList [ ( "shell", True ), ( "collapsed", config.collapsed ) ] :: attrs)
        [ header [ A.class "topbar" ]
            [ div [ A.class "brand" ]
                [ div [ A.class "brand-mark" ] []
                , div [ A.class "brand-text" ] [ h1 [] [ text config.title ], div [ A.class "sub" ] [ text config.subtitle ] ]
                ]
            , content.controls
            , div [ A.class "top-actions" ] (content.actions ++ [ themeButton config.theme config.toggleTheme ])
            ]
        , sidebar config
        , content.body
        ]


themeButton : Theme -> msg -> Html msg
themeButton theme toggle =
    let
        ( icon, label ) =
            case theme of
                Theme.Dark ->
                    ( Icon.sun, "Switch to light theme" )

                Theme.Light ->
                    ( Icon.moon, "Switch to dark theme" )
    in
    button [ A.type_ "button", A.class "btn icon ghost", A.title label, A.attribute "aria-label" label, onClick toggle ] [ Icon.view icon ]


sidebar : Config msg -> Html msg
sidebar config =
    let
        toggleLabel : String
        toggleLabel =
            if config.collapsed then
                "Expand sidebar"

            else
                "Collapse sidebar"
    in
    nav [ A.class "sidebar", A.attribute "aria-label" config.navLabel ]
        (List.concatMap (\( label, items ) -> div [ A.class "nav-section" ] [ text label ] :: List.map navItem items) config.groups
            ++ [ div [ A.class "spacer" ] []
               , button [ A.type_ "button", A.class "nav-item sidebar-toggle", A.title toggleLabel, A.attribute "aria-label" toggleLabel, onClick config.toggleSidebar ]
                    [ Icon.view Icon.panel, span [ A.class "nav-label" ] [ text toggleLabel ] ]
               ]
        )


navItem : Item msg -> Html msg
navItem item =
    let
        attrs : List (Attribute msg)
        attrs =
            [ A.class "nav-item", A.title item.label, A.attribute "aria-label" item.label ]
                ++ (if item.current then
                        [ A.attribute "aria-current" "page" ]

                    else
                        []
                   )

        contents : List (Html msg)
        contents =
            [ Icon.view item.icon, span [ A.class "nav-label" ] [ text item.label ] ]
    in
    case item.target of
        Navigate msg ->
            button (A.type_ "button" :: onClick msg :: attrs) contents

        Link href ->
            a (A.href href :: attrs) contents
