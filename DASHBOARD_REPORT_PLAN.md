# Report inside the dashboard

The **Board (`/`)** remains the landing page and the place to edit open PR
status, color, and remarks. **History** and **Trends** keep their URLs, filters,
and LOC XLSX download.

The **Report (`/report`)** uses the same Elm viewer as the modern standalone
HTML: Overview, People and contributor detail, Modules, Pull requests and
file inspection, Effort and What-if weights, Glossary, and High-churn files
when the scan supplies churn data. Report data is read-only. The Overview's
Open PRs tile goes to the editing Board, but the report's Pull requests
page also has a read-only Open tab. What-if preferences are saved in the
browser and never alter server weights or the published report.

## Publishing

Dashboard **Refresh** and CLI `--dashboard-db` publish the Board's PR data
and one versioned report snapshot in the same SQLite transaction. The
snapshot includes all matching PRs, report detail rows, range evidence,
scan time and scope, and the original scoring defaults. It does not contain
Board overrides. Neither editing a PR nor applying a per-PR rescore updates
the last full-scan report.

The dashboard always collects file rows, configured module totals, and
available scored ranges during Refresh. Optional inputs work like their
standalone equivalents:

| Dashboard flag | What the next successful Refresh adds |
|---|---|
| `--line-stats` | Source, comment, and blank line counts from diffs |
| `--file-churn` | High-churn files; may fetch pre-PR file contents |
| `--embed-source` | Changed lines and diff context for scored files when the diff matches the scored input |

`--embed-source` is **off by default**. When enabled on the dashboard
subcommand, source is saved in SQLite and included in both the served report
and the downloadable file. Only use it where every report reader may see the
source. Disabling it takes effect when the next successful scan replaces the
snapshot; it does not delete already downloaded reports. The CLI's
`--embed-source` flag applies to its explicit outfile only; CLI
`--dashboard-db` publishes ranges without source, even in the same run.
To publish data from the CLI's optional cross-PR move or copy detection
passes, run those with `--dashboard-db`.

The last published report remains readable while a scan runs or after a failed
scan. Existing snapshots still open, but omitted details cannot be recovered
from them; refresh to get the richer snapshot. A database with no snapshot
shows a prompt to run a refresh. After a successful dashboard scan the open
Report reloads automatically; after a CLI publication reload the page.

## Download

**Download standalone HTML** on the Report page returns the published snapshot
as `loc-report.html`, including inline assets so it opens offline without a
server. It does not run Bitbucket or export browser filters, temporary
What-if edits, or Board notes. The link pins the displayed scan; if it was
replaced before the download starts, reload the Report page and try again.

`GET /api/report` returns the snapshot or `null` before publication.
`GET /report/download` returns the latest snapshot as an attachment, with
optional `?scan=` timestamp checking. Both data routes honor the same optional
dashboard bearer token as `/api/prs`; a trusted reverse proxy can supply the
header for browser navigation.

## Verification

The browser smoke test covered the editable Board, hosted Modules, Churn,
Glossary, scored PR file details, browser-local What-if preferences, and the
390px layout. The downloaded file contained the same snapshot as the API and
opened with networking blocked. Mock Bitbucket tests exercised scored
ranges, explicit source embedding, and churn; no live scan was run.
