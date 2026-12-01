# Modern HTML report — plan and implementation

Replace the standalone report’s long, collapsed walk through every table
with a short Overview and focused pages. Keep the original UI available
so that people can compare the two with the same scan options.

## Decisions and scope

- `--html-ui modern` is the default for `.html` and `.htm`. Use
  `--html-ui legacy` for the original report. Modern charts are always enabled
  when the data is available; `--charts` still controls legacy HTML and XLSX.
- Both report variants embed the existing rows, weights, legends and notices
  in `#page-data`. Modern HTML optionally adds scored file ranges when both
  `--weighted-loc` and `--file-details` are enabled. Source text is only
  embedded if the user explicitly adds `--embed-source`.
- Navigation is in Elm, with an in-app Back button. The report does not need
  a server, URL routing or any external assets.
- The initial theme follows the OS unless the viewer previously selected
  light or dark. Browser storage for local files is browser-dependent and
  may be scoped to an individual file URL.
- What-if weights replay the existing Tier-1 scoring logic; they do not
  rerun diff detection or classification. Save, restore and forget operate
  in browser storage. The generated report, YAML and dashboard are not
  modified. Reset to report defaults always uses the scan’s original settings.
- The initial rollout left Dashboard and XLSX output unchanged. The two weighted-points
  discrepancies identified in the prototype remain separate investigations.

## Architecture

```mermaid
flowchart TD
    CLI["Rust CLI selects the HTML UI"] --> Emit["HTML emitter"]
    Emit --> Data["Existing #page-data payload"]
    Emit --> Legacy["Legacy: Main.elm and existing assets"]
    Emit --> Modern["Modern: ReportApp.elm and new stylesheet"]
    Data --> Legacy
    Data --> Modern
    Modern --> Storage["Optional browser-local theme and weights"]
```

`src/emit/html.rs` selects only the appropriate bundle and mount markup.
`ReportApp.elm` compiles to `templates/shared/report_app.js`. It wraps
`Modern.Viewer`, which also powers the dashboard Report page and its
[standalone download](./DASHBOARD_REPORT_PLAN.md). A plain Cargo
build uses the checked-in bundles without Elm; `scripts/build-elm-assets.sh`
rebuilds both static report bundles, and `--check` verifies them. The
dashboard-feature build compiles the static and dashboard bundles with the
same Elm compiler.

`report_mount.js` is the only hand-written JavaScript in the modern report.
It mounts Elm with the raw JSON and initial browser preferences. It handles
the `persist` port and reports the result via `storageResult`, including
when browser storage is blocked. Elm owns HTML, SVG, interaction and state.

| Elm module | Responsibility |
|---|---|
| `ReportApp` / `Modern.Viewer` | Shell, navigation and Back stack, theme, report filters, PR review, keyboard shortcuts, and preference ports. |
| `Modern.PageData` / `Modern.Data` | Reuse generated decoders and project rows into PRs, file details, modules and churn. Files are keyed by repository and PR number. |
| `Modern.Stats` / `Modern.Format` | Totals, time series, shares, medians, scoring compositions and display formatting. |
| `Modern.Scoring` | Preview weight changes relative to the recorded scores through `Score.previewFromReport`; `ReportApp` holds the resulting list. Encode and decode versioned local defaults without replacing report detection thresholds. |
| `Modern.Route` | Page and report drill-down destinations. |
| `Modern.Ui` / `Modern.Chart` | Shared cards, tables, grouped monthly columns, horizontal and diverging bars, stacked compositions and sparklines. CSS controls sizing and print; exact chart values are available in labels or native tooltips. |
| `Modern.Activity` | Overview, People, and individual contributor pages. |
| `Modern.PullRequests` | PR table and score overview. The shared viewer keeps file navigation and What-if weights open while reviewing files. |
| `Modern.Effort` | Scoring charts and a non-modal What-if panel using the shared `WeightsPanel`. The panel docks left of the report on wide screens and stacks above it on narrow screens. |
| `Modern.Reference` | Modules, High-churn files, and Glossary. |

## Reading the modern report

| Page | What it answers |
|---|---|
| Overview | What landed, what is still open, how activity changed by month, and which contributors and modules account for the changes. KPI tiles and monthly bars lead to detail. |
| People | How contributors compare, with a sortable summary and heatmap for merged PRs, delivered lines, or opened PRs. Merged-work cells lead to the corresponding PRs; contributor details show trends, mixes and PRs. |
| Modules | Which modules saw delivered and unmerged work. These are scan-time totals and do not change with UI filters. |
| Pull requests | Merged, closed and open PRs, one row per PR, with search, sorting, and Summary / Line types / Weighted column groups. Files appear in a side panel only when a PR is selected. With weighted scoring and file details enabled, clicking a file shows the scan's scored ranges and Added Points. |
| Effort | Novelty and content breakdowns, partial scores and top PRs. The What-if comparison shows original, adjusted and change in points. The top bar marks custom weights. Points are not hours or a productivity measure. |
| High-churn files | Changed lines relative to the prior file size; shown only if churn data was generated. |
| Glossary | Searchable definitions, caveats and the original report coefficients. |

For activity totals, a merged or closed PR is counted in its completion
month and a still-open PR in its creation month. Opened events in the
monthly charts always use the creation month regardless of current state.
The chart palette uses teal for added lines, orange for removed lines,
blue for opened, violet for merged, and slate for closed. Weight mixtures
use a blue ramp for novelty, gray for move/copy, and violet for new content.
Chart labels and heatmap counts do not rely on color alone.

## Implementation record

1. **Plan** — recorded the CLI, offline and scope decisions.
2. **Flag and packaging** — introduced separate compiled Elm viewers and
   tested the Rust dispatcher and shared payload.
3. **Data model** — added repository-local file grouping, person and period
   filters, and tests for creation vs. completion semantics.
4. **Activity and PR views** — built the Overview, contributor drill-down
   and PR search/file panel; added heatmap measures and chart refinements.
5. **Scoring and reference** — wired existing local rescoring, browser save /
   restore / forget, conditional churn, Modules and Glossary.
6. **Polish** — responsive navigation, keyboard and print affordances,
   build portability and report documentation.

## Verification and follow-ups

Run `cargo build`, `cargo test`, `cargo test --features dashboard`,
`scripts/build-elm-assets.sh --check`, and `elm-test` from `frontend/elm`.
`elm-review` checks the new modules; existing diagnostics in the dashboard
and shared scoring/panel modules are outside this change. The architecture
manifest is checked with `scripts/check-architecture-sync.sh`.

For a fidelity check, open both viewers using the same inputs. The modern
browser check used the embedded payload from `improved_report5.html`
without rerunning the Bitbucket scan. Compare the 52 merged PRs, 125,309
added lines and +91,470 net lines; test person/month drill-down, search and
the file drawer, dark/light persistence, and save/restore of weights. Use
a report with churn enabled to see the optional High-churn files page.

Verified on Windows: 77 Elm tests, 524 default Rust tests and 617 Rust
tests with the dashboard feature passed (one existing ignored test in
each Rust run). Headless Chromium checks covered the supplied payload,
including desktop and 390 px layouts, both themes, contributor drill-down
and browser-local weight persistence. No live Bitbucket scan was run.

Deferred: shrinking the payload, resolving generator-level score
discrepancies, and adopting the modern palette in XLSX. Dashboard adoption
is tracked in [Modern dashboard UI](./MODERN_DASHBOARD_UI_PLAN.md).

### File score review

1. Keep the range-only report as the default. An opt-in source report pairs
   retained ranges with changed lines and context from a matching diff.
   The scan-cache entry retains a SHA-256 fingerprint, not source text.
2. Allocate each fully matched range to its added lines by significant
   token count. Never allocate an ambiguous whole-file move or partial
   range over an arbitrary subset of its lines.
3. Use the PR preview's novelty totals per bucket to update line weights,
   then allocate Production/Test adjustments to available lines of that type.
   Display the difference between attributed lines and the authoritative
   PR total as a separate remainder.
4. Render a full-width diff review in Elm with the existing docked weights
   panel, a scored-lines filter, and batched row rendering for large files.

The What-if preview keeps the recorded novelty scores as its baseline. In
particular, raising a zero-weight bucket uses the report's complexity-adjusted
size units for that bucket without replacing other scanned points. The
content-type preview still estimates changes from the embedded scoring grid.

The **Adjusted added points** preview applies the Production and Test factor
deltas to their estimated shares of each PR's live novelty total, at a neutral
reference of `1.0`. It does not sum the separate content columns or change
the original scan score. The comparison shows the formula, effective shape
multipliers after Cap, a worked example, and the current novelty-to-adjusted
total. Separate cards show the adjusted total's estimated Production, Test
and Other contributions (including comments, documentation and points without
content data), both on Effort and in scored PR details. These contributions
sum to the preview total; the separate scanned artifact scores are unchanged.
Saved defaults store slider values, not scores:
reopening the report recalculates the preview from that report's data wherever
the browser makes the saved preferences available. No CLI settings, future
scan scores, dashboard scores or XLSX outputs change.
