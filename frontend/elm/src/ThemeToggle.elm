module ThemeToggle exposing (Msg, State, init, themeString, toggle, view)

{-| The dark/light switch button, direct Elm port of
`webtemplates::ThemeToggleButton`/`ThemeToggleScript` for the CLI-only
report (`src/emit/html.rs`). Phase 6 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`)
gave the dashboard board page (`src/dashboard/server.rs`'s `GET /`) its
own separate Elm program, `DashboardMain.elm`, which mounts this same
module too -- `/history`/`/trends` are still out of that migration's
scope and keep the original static `ThemeToggleButton`/`ThemeToggleScript`
pair unchanged.

This is the first mount whose effect reaches *outside* its own `Browser.
element` subtree: toggling `data-theme` on `<html>` and persisting the
choice to `localStorage` are DOM operations no Elm view can perform on
itself, so unlike every other section so far (`Coefficients.elm`/
`KpiStrip.elm` included), this module owns no `Cmd`/port of its own --
`Main.elm`'s `port setTheme : String -> Cmd msg` does that, called once
per click from `Main.update`'s own `ThemeToggleMsg` branch with this
module's `themeString` of the new state. `elm_mount.js`'s
`app.ports.setTheme.subscribe` handler is the direct port-ified
translation of `theme_toggle_script.js`'s click handler body (`apply`/
`localStorage.setItem`), so the actual side effect is identical, just
triggered from Elm's `onClick` instead of a `click` listener this module
no longer needs.

`State` starts from `flags.theme`, which `elm_mount.js` reads off
`document.documentElement`'s own `data-theme` attribute at mount time --
by then `head_theme_detect.js`'s synchronous pre-paint script has already
set it, so the button's initial label always matches what's on screen,
never a flash of the wrong one.

-}

import Html exposing (Html, button, text)
import Html.Attributes exposing (attribute, class, id, type_)
import Html.Events exposing (onClick)


type Theme
    = Light
    | Dark


type alias State =
    Theme


{-| Mirrors `theme_toggle_script.js`'s own `apply` fallback
(`document.documentElement.getAttribute('data-theme') || 'light'`): any
flag value other than the literal string "dark" resolves to `Light`.
-}
init : String -> State
init initialTheme =
    if initialTheme == "dark" then
        Dark

    else
        Light


type Msg
    = Clicked


{-| Flips the state; mirrors `theme_toggle_script.js`'s own click handler
(`current === 'dark' ? 'light' : 'dark'`). Pure -- the side effect that
reaches `<html>`/`localStorage` is `Main.update`'s responsibility (see
module doc comment), not this function's.
-}
toggle : Msg -> State -> State
toggle Clicked state =
    case state of
        Light ->
            Dark

        Dark ->
            Light


{-| The exact strings `data-theme`/`localStorage` use, and `Main.elm`'s
`setTheme` port payload -- mirrors `theme_toggle_script.js`'s own
`'dark'`/`'light'` literals.
-}
themeString : State -> String
themeString state =
    case state of
        Light ->
            "light"

        Dark ->
            "dark"


{-| Mirrors `theme_toggle_script.js`'s own `label` function exactly
(same Unicode glyphs/wording), so flipping this mount in has no visible
effect on the button beyond no longer needing a companion `<script>`
to keep its text in sync.
-}
label : State -> String
label state =
    case state of
        Light ->
            "\u{1F319} Dark mode"

        Dark ->
            "\u{2600} Light mode"


view : State -> Html Msg
view state =
    button
        [ type_ "button"
        , id "theme-toggle"
        , class "theme-toggle"
        , attribute "aria-pressed"
            (if state == Dark then
                "true"

             else
                "false"
            )
        , onClick Clicked
        ]
        [ text (label state) ]
