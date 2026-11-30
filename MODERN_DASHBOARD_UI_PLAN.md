# Modern dashboard UI

Use the standalone HTML report's visual design for the live dashboard. Share
the Elm shell, theme, and presentation components, not application state or
data. `ReportApp.elm` still reads an embedded snapshot offline;
`DashboardMain.elm` still reads and writes through the Rust server. Each ships
its own Elm bundle and uses the same inline modern stylesheet. The legacy
standalone viewer and non-HTML exports are outside this change.

## Delivery

1. **Shared shell and Board (`/`).** Take the top bar, navigation, and theme
   controls from the modern report. Restyle the editable PR table, scan
   feedback, and scoring controls. The scoring panel sits beside the table on
   wide screens and stacks above it on narrow screens. Keep the open-PR Board
   as the landing page.
2. **History (`/history`) and Trends (`/trends`).** Reuse the Board's table for
   History and the report's monthly chart presentation for Trends. Keep direct
   links, history state filters, weekly/monthly LOC velocity, and its XLSX
   download. The monthly PR chart still counts openings by creation month and
   merges by completion month; the week switch only affects LOC velocity.
3. **Deferred: live Overview.** Decide separately which report analytics
   belong in the dashboard. Do not compute workspace totals from the first
   page of `/api/prs` (200 rows by default), or assume standalone-only data
   such as scored source details is available from the dashboard API.

## Workflow boundaries

- Dashboard status text, color, and remarks still save on field change.
  Refresh starts the server scan from the Board. Every dashboard page shows
  progress, even after reloading or opening another tab. The progress bar
  counts completed repository passes (merged/closed and open); setup and
  saving show activity without a percentage.
- Dashboard weight sliders preview supported changes locally. Apply still
  rescans the loaded PRs; saving server defaults still requires confirmation
  and affects future runs using that config. The standalone report's saved
  What-if weights remain browser-local and never write server settings.
- Both viewers use the existing browser theme preference, falling back to
  the OS theme when no preference is stored. A hosted dashboard and a local
  HTML file do not necessarily share a browser storage origin.
- No API, database, scoring, or export changes are required.

## Verification

- Run `cargo test --features dashboard`, `elm-test` in `frontend/elm`,
  `scripts/build-elm-assets.sh --check`, and
  `scripts/check-architecture-sync.sh`.
- Compare the two viewers in both themes at desktop and phone widths. The
  PR and LOC tables should scroll inside the page rather than widen it.
- On seeded data, check editing and reloading, scan success/failure feedback,
  the weight-save confirmation, the History filters, the Trends bucket links
  and XLSX download. Open a generated standalone report offline and confirm
  its navigation and report data still work without the dashboard.

The browser smoke test used headless Chrome, a local SQLite fixture, and a
temporary server config. It verified saved PR edits, confirmed weight saving,
real scan-failure feedback, a row refetch after a simulated successful scan,
History and Trends navigation, XLSX download, and desktop/390px layout. A
report generated from test data opened and navigated with HTTP requests
blocked. No live Bitbucket scan was run.
