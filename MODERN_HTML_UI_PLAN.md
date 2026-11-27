# Modern HTML Report UI — Plan & Implementation Record

Replaces the single long-scroll `--outfile *.html` report with a multi-page,
app-style report (sidebar navigation, overview dashboard, drill-down pages,
slide-over detail panels), while keeping the existing report available
behind a CLI flag for side-by-side comparison.

This document is both the plan and the running implementation record: each
phase has a **Status** line that is updated in the same commit that
completes it. The design follows the UI review and the static mockup built
from a real report (`improved_report5.html`) before this work started; the
decisions agreed in that discussion are recorded in §2.

---

## 1. Goals and non-goals

Goals:

- Present the report as **small, understandable chunks**: an Overview that
  answers "what happened this period?" on one screen, and dedicated pages
  for People, Modules, Pull requests, Effort, High-churn files and a
  Glossary — instead of ~20,000 px of collapsed sections.
- A **consistent colour system** where each colour means one thing
  everywhere (added = teal, removed = orange, merged = violet, ...),
  colour-blind-safe, with light and dark themes.
- Charts that stay legible: no rotated labels, integer ticks for counts,
  drawn at their real pixel width (text never stretches), hover tooltips.
- Everything written in **Elm**, with the smallest possible JavaScript
  glue (§4).
- Keep the existing UI reachable with `--html-ui legacy`.

Non-goals (explicitly deferred, see §9):

- Shrinking the `#page-data` payload (it stays byte-for-byte the same JSON
  as the legacy report).
- Investigating the weighted-points data inconsistencies found while
  building the mockup.
- Changing the dashboard (`DashboardMain.elm`) or the XLSX output.

## 2. Decisions

| # | Decision |
|---|---|
| D1 | New CLI flag `--html-ui <modern\|legacy>`, default `modern`. Only affects `.html`/`.htm` outfiles; ignored for every other format (same convention as `--charts`). |
| D2 | Navigation is **in-app only** (Elm state, with an in-app Back control and breadcrumbs) — no URL/hash routing, so no JavaScript bridge is needed. `Browser.application` is not an option anyway: it rejects `file://` URLs, which is how this report is opened. |
| D3 | Theme follows the OS (`prefers-color-scheme`) by default; an explicit toggle is remembered in `localStorage` (same key as the legacy report, `bb_loc_report_theme`, so both UIs share the preference). |
| D4 | The modern UI **always renders charts**; `--charts` keeps its meaning only for XLSX and `--html-ui legacy`. Charts are computed client-side, so they cost no file size. |
| D5 | What-if weights reuse the existing exact client-side rescoring (`Score.applyLiveWeights`) and slider panel (`WeightsPanel.elm`, Tier-1; Tier-2 sliders shown disabled as in the legacy static report). **"Save as my defaults"** stores the edited weights in the browser's `localStorage`, so they are restored on any report opened in that browser without server support. |
| D6 | Dashboard and XLSX are unchanged; the new palette lives only in the modern UI's stylesheet. |
| D7 | The payload stays as is (`render_elm_page_data_script`, shared by both UIs). |
| D8 | Code and workflow must be OS-neutral (Linux, macOS, Windows/Git Bash): bash scripts, `build.rs`, Elm and Cargo only. |

## 3. Packaging

```mermaid
flowchart TD
    CLI["cli.rs: --html-ui modern or legacy"] --> EMIT["emit::emit"]
    EMIT --> HTML["emit/html.rs: render_html"]
    HTML -->|legacy| L["HeadTemplate + app.js + elm_mount.js"]
    HTML -->|modern| M["ModernHeadTemplate + report_app.js + report_mount.js"]
    HTML --> P["#page-data JSON, shared by both"]
    SRC1["frontend/elm/src/Main.elm"] -->|elm make| L
    SRC2["frontend/elm/src/ReportApp.elm + Modern/*"] -->|elm make| M
```

- New Elm entry module `frontend/elm/src/ReportApp.elm`, with its modules
  under `frontend/elm/src/Modern/`. Compiled to the checked-in
  `templates/shared/report_app.js` by `build.rs` (`--features dashboard`,
  same as the other two bundles) and by `scripts/build-elm-assets.sh`
  (which also gains `--check` coverage for it). A plain `cargo build` keeps
  needing no Elm toolchain.
- New templates: `templates/shared/modern_head.html` (document head + the
  modern stylesheet; no script) and `templates/shared/report_mount.js`
  (§4). Wrapped by `ModernHeadTemplate`, `ReportAppScript` and
  `ReportMountScript` in `src/webtemplates.rs`.
- `src/emit/html.rs` dispatches on the flag. The legacy path is the
  current `render_html` body, unchanged. Each output embeds only its own
  bundle.
- `Main.elm`, `app.js`, `head.html`, `elm_mount.js` and every legacy
  section module stay untouched.

## 4. JavaScript budget

The only JavaScript in a modern report besides the compiled Elm bundle is
`report_mount.js` (~30 lines), which:

1. reads the `#page-data` text and passes it to Elm unparsed (Elm decodes
   it, reusing the existing generated decoders);
2. reads the saved theme and saved weights from `localStorage`, and the
   OS colour-scheme preference (`matchMedia`), and passes them as flags;
3. calls `Elm.ReportApp.init`;
4. subscribes to one outgoing port, `persist : { key, value }`, that
   writes (or, for a `null` value, removes) a `localStorage` entry.

Everything else — navigation, filters, sorting, search, tooltips, side
panels, keyboard shortcuts (`/` focuses search, `Esc` closes a panel),
chart sizing (`Browser.Dom.getElement` + `Browser.Events.onResize`) — is
Elm. There is no print button: Ctrl+P uses a print stylesheet.

## 5. Elm architecture

Modules (`frontend/elm/src/`):

| Module | Responsibility |
|---|---|
| `ReportApp` | Entry point: flags, `Model`, `update`, subscriptions, `persist` port, app shell (top bar, sidebar, drawer host, tooltip). |
| `Modern.Data` | Turns decoded `Row`s into the UI's domain: `Pr` (with its files), `ModuleSummary`, `ChurnFile`, the month list and report date. Pure. |
| `Modern.Scoring` | Applies live weights to every PR's breakdown via `Score.applyLiveWeights`; encodes/decodes saved weights. Pure. |
| `Modern.Stats` | Aggregations: monthly series, per-person stats, medians, novelty/content mixes, insights. Pure. |
| `Modern.Format` | Number, percent, duration, month and date formatting. Pure. |
| `Modern.Route` | `Route` type, page titles, PR-list query (tab, person, month, column set). |
| `Modern.Chart` | SVG chart kit drawn at a given pixel width: line, grouped columns, diverging columns, horizontal bars, butterfly bars, heatmap, sparkline, 100% stacked bar. Hover reports a tooltip payload. |
| `Modern.Table` | Generic sortable table with sticky header, data bars, footer totals and ⓘ column help. |
| `Modern.Ui` | Shared view atoms: cards, KPI tiles, pills, avatars, legends, icons. |
| `Modern.Page.*` | One module per page: `Overview`, `People`, `Person`, `Modules`, `PullRequests`, `Effort`, `Churn`, `Glossary`. |
| `Modern.Drawer` | PR detail panel and the What-if panel (wrapping `WeightsPanel.view`). |

State that matters:

- `route : Route` and a `history : List Route` stack for in-app Back.
- `drawer : Maybe Drawer` (`PrDetail prId` or `WhatIf`), independent of the
  page underneath.
- Global filters: selected people, month range. Page-local state: table
  sort keys, search text, heatmap metric, PR column set, density.
- `weights : WeightsPanel.State`, plus whether saved defaults were loaded.
  Scored PRs are recomputed only when weights change (stored in the model),
  not on every render.
- `chartWidths : Dict String Float`, refreshed after navigation, sidebar
  toggle and window resize; charts render at a default width until
  measured.
- `tooltip : Maybe Tooltip`, rendered outside the page view. Page views go
  through `Html.Lazy` so hover updates don't recompute page statistics.

## 6. Pages

| Page | Contents |
|---|---|
| Overview | 8 KPI tiles with sparklines; PR flow by month (opened/merged/closed); generated insights; delivered lines by person (butterfly); effort mix by novelty and content type; delivered lines by module; oldest open PRs. Every tile/card links to its page. |
| People | Sortable team table (merged/closed/open, lines, net, avg per PR, test share, cycle time, trend sparkline, share) with team footer; activity heatmap (merged PRs / lines added / opened PRs); share of delivered lines. |
| Person | KPI tiles vs team; opened vs merged per month; added vs removed per month; production/test, new/modified, source/comment/blank mixes; effort mix; their PRs. Previous/next person. |
| Modules | Delivered lines per module (butterfly); lines from closed PRs; inactive modules; module table. Notes that the generator's module totals ignore UI filters. |
| Pull requests | Merged/Closed/Open tabs with counts; column sets Summary / Line types / Weighted; search; person and month refinements as removable chips; one row per PR, click opens the PR panel. |
| PR panel | State, links, dates and cycle time; line KPIs; production/test and new/modified mixes; effort mix; files sorted by size with a filter box. |
| Effort | Explanatory callout; KPI tiles (added/removed points, new code, substantial edits, reuse, partial scores); novelty mix overall and per person; points by content type; reuse detected; top PRs by points. What-if button. |
| What-if panel | `WeightsPanel` sliders; "Custom weights" chip in the top bar while edited; Reset to report defaults; Save as my defaults / Forget saved defaults. |
| High-churn files | Shown only when churn rows exist: ranked files by churn %, with pre-PR size and lines changed. |
| Glossary | Every legend, notice and coefficient, searchable. |

Visual system (CSS custom properties in `modern_head.html`, light and
dark):

- Semantic: added `#0D9488`, removed `#EA580C`, net `#475569`, opened
  `#2563EB`, merged `#7C3AED`, closed `#94A3B8`, open/WIP `#D97706`.
- People: Okabe-Ito categorical palette, one stable colour per person.
- Novelty buckets: light→dark blue ramp for formatting→high; grey for
  move/copy (reuse); violet for new.
- Heatmap: six-step blue ramp, quantile-binned.

## 7. Testing strategy

- **Elm unit tests** (`frontend/elm/tests/Modern*Test.elm`, `elm-test`) for
  the pure modules: data extraction, scoring/saved-weights round trip,
  aggregations, formatting.
- **`elm-review`** clean, same config as the rest of the frontend.
- **Rust tests**: flag parsing/default, modern vs legacy output (bundle,
  mount script and head selection; payload unchanged), webtemplate
  rendering.
- **End-to-end**: regenerate a modern report from a real report's payload
  and check each page in a browser, in both themes, against the numbers in
  the legacy report.

Commands (each phase ends with all of these green):

```sh
cargo build && cargo test && cargo clippy --all-targets
(cd frontend/elm && elm make src/ReportApp.elm --output=/dev/null && elm-test && elm-review)
scripts/build-elm-assets.sh --check
```

## 8. Phases

Each phase is one commit (or a small series), builds, and passes §7.

### Phase 1 — Plan

This document. **Status: ✅ Done.**

### Phase 2 — Flag, packaging and app shell

- `--html-ui` flag and `HtmlUi` enum; `emit` dispatch; legacy path
  unchanged.
- `modern_head.html`, `report_mount.js`, webtemplate structs, `build.rs`
  and `build-elm-assets.sh` wiring for `report_app.js`.
- `ReportApp.elm`: flags/decoding, shell (top bar, sidebar, theme toggle
  with persistence), routing with history, placeholder pages.

Exit criteria: `--html-ui legacy` output identical to before; default
output opens offline and navigates between placeholder pages; theme choice
survives a reload. **Status: ✅ Done.** Verified against a real 17 MB
report payload in headless Chrome: decodes, navigates, Back works, the
toggled theme survives a reload. `legacy_html_is_unchanged_by_the_dispatch`
pins the legacy output. `scripts/build-elm-assets.sh --check` now covers
both bundles and ignores CRLF-only differences (Windows `core.autocrlf`).

### Phase 3 — Data layer

`Modern.Data`, `Modern.Format`, `Modern.Stats`, `Modern.Scoring` with unit
tests; global person/period filters in the top bar.
**Status: implemented.** Tests cover repository-local PR identities, exclusion of file/total rows from delivered figures, and creation vs. completion months.

### Phase 4 — Chart kit, table and Overview

`Modern.Chart` (with width measurement and tooltips), `Modern.Table`,
`Modern.Ui`, and the Overview page. **Status: ⏳ Not started.**

### Phase 5 — People and Person pages

**Status: ⏳ Not started.**

### Phase 6 — Pull requests page and PR panel

Includes keyboard shortcuts. **Status: ⏳ Not started.**

### Phase 7 — Effort page and What-if panel

Includes "Save as my defaults" via the `persist` port.
**Status: ⏳ Not started.**

### Phase 8 — Modules, High-churn files and Glossary pages

**Status: ⏳ Not started.**

### Phase 9 — Documentation and polish

README (`--html-ui`, modern UI overview), architecture docs and
`diagram-manifest.json`, print stylesheet, responsive pass, final
end-to-end check in both themes. **Status: ⏳ Not started.**

## 9. Follow-ups (out of scope)

- Slim the `#page-data` payload (the modern UI does not need most of the
  per-shape breakdown fields or per-file breakdowns).
- Investigate the weighted-points inconsistencies: per-person point totals
  differ from the sum of their merged PRs; Production + Test points
  sometimes exceed Added Points at default factors.
- Consider adopting the modern visual system in the dashboard and the XLSX
  chart palette.
