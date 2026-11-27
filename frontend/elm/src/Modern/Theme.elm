module Modern.Theme exposing (Theme(..), initial, storageKey, toString, toggle)

{-| Light/dark theme for the modern report UI.

The starting theme is the user's saved choice if there is one, otherwise
the OS preference (`initial`). Only an explicit toggle is saved, so a user
who never toggles keeps following the OS. The storage key is shared with
the legacy report (`head_theme_detect.js`), so both UIs open in the same
theme.

-}


type Theme
    = Light
    | Dark


storageKey : String
storageKey =
    "bb_loc_report_theme"


initial : Maybe String -> Bool -> Theme
initial saved systemDark =
    case Maybe.andThen fromString saved of
        Just theme ->
            theme

        Nothing ->
            if systemDark then
                Dark

            else
                Light


fromString : String -> Maybe Theme
fromString s =
    case s of
        "light" ->
            Just Light

        "dark" ->
            Just Dark

        _ ->
            Nothing


toString : Theme -> String
toString theme =
    case theme of
        Light ->
            "light"

        Dark ->
            "dark"


toggle : Theme -> Theme
toggle theme =
    case theme of
        Light ->
            Dark

        Dark ->
            Light
