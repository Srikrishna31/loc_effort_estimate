module ModernShellTest exposing (suite)

import Html
import Html.Attributes as A
import Modern.Chart as Chart
import Modern.Icon as Icon
import Modern.Shell as Shell
import Modern.Theme as Theme
import Test exposing (Test, describe, test)
import Test.Html.Event as Event
import Test.Html.Query as Query
import Test.Html.Selector exposing (attribute, tag, text)


type Msg
    = OpenOverview
    | ToggleTheme
    | ToggleSidebar


suite : Test
suite =
    describe "Shared modern UI"
        [ test "dashboard navigation remains a real link with a current page" <|
            \_ ->
                shell
                    |> Query.find [ tag "a", attribute (A.href "/history?state=merged") ]
                    |> Query.has [ attribute (A.attribute "aria-current" "page"), text "History" ]
        , test "report navigation stays inside Elm" <|
            \_ ->
                shell
                    |> Query.find [ tag "button", attribute (A.attribute "aria-label" "Overview") ]
                    |> Event.simulate Event.click
                    |> Event.expect OpenOverview
        , test "theme is scoped to the app and theme controls are actionable" <|
            \_ ->
                shell
                    |> Query.find [ attribute (A.attribute "data-theme" "dark") ]
                    |> Query.find [ tag "button", attribute (A.attribute "aria-label" "Switch to light theme") ]
                    |> Event.simulate Event.click
                    |> Event.expect ToggleTheme
        , test "monthly summary labels exact values without offering drill-down" <|
            \_ ->
                Chart.monthlySummary [ "2026-01" ] [ ( "Opened", "var(--opened)", [ 4 ] ), ( "Merged", "var(--merged)", [ 0 ] ) ]
                    |> Query.fromHtml
                    |> Query.find [ attribute (A.attribute "role" "img") ]
                    |> Query.has [ text "Opened 4", text "Merged 0" ]
        ]


shell : Query.Single Msg
shell =
    Html.div []
        [ Shell.root Theme.Dark
            [ Shell.view
                { title = "LOC"
                , subtitle = "Fixture"
                , navLabel = "Sections"
                , groups =
                    [ ( "Pages"
                      , [ { label = "Overview", icon = Icon.dashboard, target = Shell.Navigate OpenOverview, current = False }
                        , { label = "History", icon = Icon.pullRequest, target = Shell.Link "/history?state=merged", current = True }
                        ]
                      )
                    ]
                , theme = Theme.Dark
                , toggleTheme = ToggleTheme
                , collapsed = False
                , toggleSidebar = ToggleSidebar
                }
                []
                { controls = Html.text "", actions = [], body = Html.main_ [] [] }
            ]
        ]
        |> Query.fromHtml
