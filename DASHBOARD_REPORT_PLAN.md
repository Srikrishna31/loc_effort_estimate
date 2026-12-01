# Report inside the dashboard

The dashboard stays the place to triage open PRs; the offline HTML stays a
portable export. This milestone adds **Report** at `/report` without moving the
landing page or replacing the Board, History, or Trends.

## First milestone

- **Board (`/`)** keeps its existing editable status text, status color, and
  remarks, and is still where you start a full scan.
- **Report (`/report`)** adds Overview, People, and contributor detail in the
  same dashboard shell. The hosted views reuse the standalone report's data
  projection, filters, charts, and calculations. They are read-only: the
  Open PRs tile goes to the Board, and links in contributor PR lists go to
  Bitbucket. Month-level PR drill-downs are not yet available in the hosted
  report.
- **History and Trends** keep their URLs, filters, and LOC XLSX download.
- The report identifies the last full scan, the configured repositories, and
  effective date bounds. It distinguishes a scan with no matching PRs from
  a database that has never published a snapshot.

## Data and publishing

`publish_scan` writes the dashboard PR projection and one versioned report
snapshot per workspace in the **same SQLite transaction**. Both the dashboard
Refresh action and the CLI's explicit `--dashboard-db` option use that path.
The snapshot holds all PR rows from the scan, not just the first 200 results
from `/api/prs`. It includes the scan's scoring defaults and scope, and does
not include user overrides, file evidence, or raw source. No additional
Bitbucket request is made to load Report.

`GET /api/report` returns the published snapshot, or JSON `null` before one
has been published. It respects the same optional bearer token as
`GET /api/prs` and is not browser-cacheable. If a browser deployment uses the
token, apply it through the trusted reverse proxy, not in frontend code.

While a scan runs, the last published report stays readable. A successful
dashboard scan reloads the Report page's data without navigating; a failed
scan leaves the snapshot and saved overrides intact. Overrides and per-PR
rescoring do not rewrite the snapshot. CLI publications don't have an
in-process dashboard scan status event; reload the page to see them.

## Later milestones

1. Add read-only PR analysis and Effort, including browser-local What-if.
   Keep that distinct from server rescoring and saving dashboard defaults.
2. Add Modules, churn, or file-level evidence only when the scan supplies
   the necessary data. Keep raw source out of the hosted report by default.
3. Offer download of the same published snapshot as standalone HTML, without
   triggering a scan. The existing CLI export continues to work offline
   throughout the rollout.

## Verification

Compare hosted Overview and People totals with standalone HTML generated from
the same rows, using more than 200 PRs. Verify that Board edits survive an
open-to-merged transition, a failed publication leaves both old views intact,
an existing database without a snapshot has a useful empty state, and
navigation and filters still work at phone width.

Headless Chrome matched Overview KPIs and People totals against the offline
report for 241 PRs, and covered the empty state, contributor drill-down, a
person filter, 390px layout, persisted Board remarks, and report retention after
a failed scan. Rust tests use mock Bitbucket responses and cover publication,
rollback, and the open-to-merged transition. No live Bitbucket scan was run.
