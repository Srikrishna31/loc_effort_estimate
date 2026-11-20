module Main exposing (main)

{-| Phase 0 toolchain proof: a trivial `Browser.sandbox` app with no model
of its own real-world use yet. Exists only to prove `elm make` and the
`scripts/build-elm-assets.sh` pipeline work end to end; replaced by real
view modules starting in Phase 3 (see ELM\_FRONTEND\_IMPLEMENTATION\_PLAN.md).
-}

import Browser
import Html exposing (Html, button, div, text)
import Html.Events exposing (onClick)


main : Program () Model Msg
main =
    Browser.sandbox { init = init, update = update, view = view }


type alias Model =
    { clicks : Int }


init : Model
init =
    { clicks = 0 }


type Msg
    = Clicked


update : Msg -> Model -> Model
update msg model =
    case msg of
        Clicked ->
            { model | clicks = model.clicks + 1 }


view : Model -> Html Msg
view model =
    div []
        [ text "Elm toolchain OK."
        , button [ onClick Clicked ] [ text "Click me" ]
        , text (" (" ++ String.fromInt model.clicks ++ ")")
        ]
