module Modern.Route exposing
    ( PrQuery
    , PrTab(..)
    , Route(..)
    , Section(..)
    , prs
    , section
    , sectionTitle
    )

{-| In-app navigation for the modern report UI.

Routes live only in the Elm model (`MODERN_HTML_UI_PLAN.md` D2): the report
is opened from `file://`, where `Browser.application` cannot run, and a
hash-routing bridge would need JavaScript. `ReportApp` keeps a history
stack of `Route`s for its own Back control instead.

-}


type Route
    = Overview
    | People
    | Person String
    | Modules
    | PullRequests PrQuery
    | Effort
    | Churn
    | Glossary


{-| Which list the Pull requests page shows, optionally narrowed to one
person and/or one month (as opened from a heatmap cell or chart point).
Months are `YYYY-MM`.
-}
type alias PrQuery =
    { tab : PrTab
    , user : Maybe String
    , month : Maybe String
    }


type PrTab
    = MergedTab
    | ClosedTab
    | OpenTab


{-| A Pull requests route for one tab with no refinements.
-}
prs : PrTab -> Route
prs tab =
    PullRequests { tab = tab, user = Nothing, month = Nothing }


{-| The sidebar entries. Every route belongs to exactly one, which is the
entry highlighted while it is shown.
-}
type Section
    = OverviewSection
    | PeopleSection
    | ModulesSection
    | PullRequestsSection
    | EffortSection
    | ChurnSection
    | GlossarySection


section : Route -> Section
section route =
    case route of
        Overview ->
            OverviewSection

        People ->
            PeopleSection

        Person _ ->
            PeopleSection

        Modules ->
            ModulesSection

        PullRequests _ ->
            PullRequestsSection

        Effort ->
            EffortSection

        Churn ->
            ChurnSection

        Glossary ->
            GlossarySection


sectionTitle : Section -> String
sectionTitle s =
    case s of
        OverviewSection ->
            "Overview"

        PeopleSection ->
            "People"

        ModulesSection ->
            "Modules"

        PullRequestsSection ->
            "Pull requests"

        EffortSection ->
            "Effort"

        ChurnSection ->
            "High-churn files"

        GlossarySection ->
            "Glossary"
