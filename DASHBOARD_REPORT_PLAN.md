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

Scheduled scans, dashboard **Refresh**, and CLI `--dashboard-db` publish
the Board's PR data and one versioned report snapshot in the same SQLite
transaction. The snapshot includes all matching PRs, report detail rows, range evidence,
scan time and scope, and the original scoring defaults. It does not contain
Board overrides. Neither editing a PR nor applying a per-PR rescore updates
the last full-scan report.

The dashboard always collects file rows, configured module totals, and
available scored ranges during Refresh. CLI scans with `--dashboard-db`
also keep file rows in the dashboard snapshot even when `--file-details`
is omitted from the CLI output. Optional inputs work like their
standalone equivalents:

| Dashboard flag | What the next successful Refresh adds |
|---|---|
| `--line-stats` | Source, comment, and blank line counts from diffs |
| `--file-churn` | High-churn files; may fetch pre-PR file contents |
| `--embed-source` | Changed lines and diff context for scored files when the diff matches the scored input |
| `--no-copy-detect` | Skips historical copy verification (on by default) |

`--embed-source` is **off by default**. When enabled on the dashboard
subcommand, source is saved in SQLite and included in both the served report
and the downloadable file. Only use it where every report reader may see the
source. Disabling it takes effect when the next successful scan replaces the
snapshot; it does not delete already downloaded reports. The CLI's
`--embed-source` flag applies to its explicit outfile only; CLI
`--dashboard-db` publishes ranges without source, even in the same run.
Both scheduled and manual dashboard scans discount only copy ranges
verified against the PR's historical merge base. The report and download
list matching source paths, commits, and ranges independently of
`--embed-source`. An incomplete check is
reported on the PR rather than failing Refresh. Standalone CLI scans, including
those publishing via `--dashboard-db`, follow their own feature flags.

The last published report remains readable while a scan runs or after a failed
scan. Existing snapshots still open, but omitted details cannot be recovered
from them; run **Refresh** on the Board to get the richer snapshot. A database with no snapshot
shows a prompt to run a refresh. After a successful dashboard scan the open
Report reloads automatically; after a CLI publication reload the page.

## On-demand file effort

Open a scored PR in **Report → Pull requests**, then select a file. The
**File overview** immediately shows that file's line counts, scanned score,
and What-if preview from the published report. The dashboard loads line
numbers and significant-token counts separately and shows the file's
attributed **Original**, **What-if**, and **Change** points. Use **What-if
weights** to adjust the preview without another request or changing the scan
score. Unattributed points remain separate at PR level.
Select any line score to expand its calculation. Added lines show the
scored range, the token share, and the What-if bucket and file-type
adjustments. Removed lines show the allocation of the recorded removal
charge. Refresh older snapshots to publish removal allocation inputs.
The file list stays available while reviewing lines. Switch files or select
**PR overview** without closing the weights panel or resetting its values.

The first request obtains one PR diff if needed, verifies its fingerprint
against the published scan, and caches source-free line metadata in SQLite.
Other files of the PR, browser reloads, and new scans with the same diff reuse
that cache. A matching diff already stored by dashboard rescoring can avoid
the first network request as well. If the diff no longer matches, the viewer
keeps the original scanned ranges and asks for a refresh instead of mixing
the two versions. Refresh once after upgrading to publish review fingerprints.

On-demand review does not store raw source in its cache or change what goes
into the standalone download. The existing `--embed-source` option still
embeds matching code text when explicitly enabled.

## Download

**Download standalone HTML** on the Report page returns the published snapshot
as `loc-report.html`, including inline assets so it opens offline without a
server. It does not run Bitbucket or export browser filters, temporary
What-if edits, or Board notes. The link pins the displayed scan; if it was
replaced before the download starts, reload the Report page and try again.

`GET /api/report` returns the snapshot or `null` before publication.
`GET /api/report/file-review` serves cached or fetched line metadata for a
PR in that snapshot (`scan`, `repo`, and `pr_id`).
`GET /report/download` returns the latest snapshot as an attachment, with
optional `?scan=` timestamp checking. These data routes honor the same optional
dashboard bearer token as `/api/prs`; a trusted reverse proxy can supply the
header for browser navigation.

## Verification

The browser smoke test covered the editable Board, hosted Modules, Churn,
Glossary, scored PR file details, browser-local What-if preferences, and the
390px layout. The downloaded file contained the same snapshot as the API and
opened with networking blocked. Mock Bitbucket tests exercised scored
ranges, explicit source embedding, and churn; no live scan was run.
