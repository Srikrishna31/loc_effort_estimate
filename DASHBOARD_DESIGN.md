# Dashboard: on-demand PR tracking & status board

This is a scoping/design document, not a commitment — it exists so a
"turn this into a live dashboard" request can restart reliably from a
written plan instead of re-deriving one from scratch each session. **It
follows the same conventions as [`ROADMAP.md`](./ROADMAP.md) and
[`REVIEW_SENTIMENT_ROADMAP.md`](./REVIEW_SENTIMENT_ROADMAP.md)** (What /
Why / Design / Effort / Open questions), pulled into its own file because
it introduces a new runtime shape (a long-running server + a database)
that the CLI tool has never had — a cross-cutting architectural change,
not an additive row/column like most of `ROADMAP.md`. **Nothing in this
document has been built yet.**

For what the tool does today, see [`README.md`](./README.md); for the
general CLI feature backlog, see [`ROADMAP.md`](./ROADMAP.md); for the
PR-comments/review-sentiment plan, see
[`REVIEW_SENTIMENT_ROADMAP.md`](./REVIEW_SENTIMENT_ROADMAP.md); for how
to build, configure, and run the dashboard server described below in a
real environment, see [`DASHBOARD_DEPLOYMENT.md`](./DASHBOARD_DEPLOYMENT.md).

**Note (later session):** [`DASHBOARD_PARITY_PLAN.md`](./DASHBOARD_PARITY_PLAN.md)
deliberately revisits and supersedes this document's "dashboard renders a
narrower set of sections than the report, by design" position (see its
§0) for the specific sections it scopes in. Read that document for the
current plan on dashboard/report section parity; nothing here about that
original scoping decision was a mistake, it was simply revisited later
with a new explicit reason.

---

## 0. Scope and non-goals

**In scope:** an on-demand (not always-on-cron) local web dashboard that
shows open/WIP PRs (and, later, merged/closed history), lets a user
attach free-form **status** (text + background color) and **remarks**
to a PR, and persists those edits across repeated scans/restarts. Built
to migrate cleanly to a centrally hosted, multi-user, SSO-fronted
deployment later, and to feed a BI tool (e.g. Grafana) without a rewrite.

**Explicitly out of scope for v1** (call these out before anyone assumes
they're implied):
- **Not a replacement for the existing CLI report.** `--outfile
  report.xlsx/.html/.md` keeps working exactly as today, untouched — see
  §2 of the clarifying answers this doc is built from. The dashboard is
  a new, additive mode.
- **Not always-on.** No cron/daemon/scheduled re-scan in v1 — refresh is
  a manual button click that re-runs the existing scan pipeline
  on demand (confirmed design decision, not left open).
- **No authentication/authorization logic in v1.** Single local user or
  a small trusted team on an open intranet URL; the schema and request
  plumbing are shaped so a reverse-proxy-based identity (SSO) can be
  bolted on later without a schema change (§6), but nothing enforces it
  yet.
- **No Grafana wiring built yet.** The design keeps the door open
  (plain-SQL schema, a JSON read endpoint) but no Grafana dashboard/data
  source config is part of this phase.
- **Not multi-workspace/multi-tenant.** Same `report_settings.yaml`
  config scoping as today (one workspace, a fixed repo/user list).

---

## 1. Decisions already made

These were confirmed directly with the user and should not be
re-litigated without a new, explicit reason — treat this table as the
starting constraint set for every phase below.

| Decision | Choice | Why |
|---|---|---|
| Deployment model | Local on-demand server now; schema/stack chosen so it can move to a centrally managed server later | "run on demand" today, team-shared later |
| Edit persistence | A separate **overrides** store, merged with freshly scanned data on every read | Bitbucket-sourced fields always refresh; user-entered fields (status/remarks) always survive a rescan |
| Access control | Small team today; design must not block adding SSO/larger audience later | No auth code now, but `updated_by`-shaped schema from day one |
| Backend language | **Rust**, in the existing crate | One language, reuses `scan.rs`/`stats.rs`/`rows.rs`/`open_rows.rs` directly; also the user's stated preference |
| Data refresh model | **Manual refresh button**, on-demand scan via the existing scan pipeline | Matches "run on demand" directly; no background job infra needed yet |
| Status field taxonomy | **Free-form text + user-picked color**, not a fixed enum | Maximum flexibility requested; no fixed list to maintain in code or config |
| Storage engine | **SQLite now, Postgres-ready schema** (ANSI-portable SQL, no SQLite-only pragmas/types) | Keeps the door open for a Grafana/Postgres data source later with a connection-string swap, zero ops burden now |
| Frontend approach | Server-rendered HTML + small vanilla JS (`fetch()` on edit), no SPA/build pipeline | Matches the existing low-dependency, no-JS-toolchain philosophy (`html.rs` already hand-emits HTML) |
| Relationship to CLI | **New mode alongside** existing `--outfile` output, not a replacement | Zero risk to the already-shipped, tested report paths |

**Python parity note:** every other feature in this codebase lands in
both Rust and Python (see `README.md`'s parity table and `ROADMAP.md`
§8). The dashboard is a **deliberate, scoped exception**: it's a new
runtime (HTTP server + SQL database), not a new output renderer, and the
user explicitly chose Rust for it. `python/bb_loc_report/` is not
expected to gain a dashboard mode — call this out again at phase-1 kickoff
so it isn't silently assumed to be a parity gap/bug.

---

## 2. What the existing architecture already gives us

No rework needed for any of the following — the dashboard's job is to
add a thin, new layer on top, not to touch these:

- **`src/open_rows.rs`** (`build_open_rows`) already isolates "still
  open" PRs into their own scan pass and flat `Vec<Row>`, independent of
  the merged/closed Report path. This is the dashboard's primary data
  source for v1 — no new aggregation logic required.
- **`src/pr_state.rs`** (`PrState`, `pr_url()`) already models exactly
  the join key (`workspace`/`repo`/`pr_id`) and the Bitbucket web-link
  builder the dashboard needs for "open in Bitbucket".
- **`src/stats.rs`** (`PrDetail`) already carries `id`, `title`,
  `merged_on`/updated timestamp, `state`, `url`, and the full LOC
  breakdown per PR — the exact row shape a dashboard table wants.
- **`src/rows.rs`** (`Row`) is already the common flat shape every
  renderer consumes; the dashboard's JSON API is simply one more
  consumer of the same `Row`/`PrDetail` data, not a new data model.
- **`src/cache.rs`** already establishes the precise *fetched vs.
  user-durable* split this feature needs (§3 below is a second instance
  of the same idea, just backed by SQL instead of a JSON blob).
- **`src/config.rs`** (workspace/repos/users/modules) stays the single
  source of scan configuration — the dashboard's "Refresh" reuses it
  unchanged.
- **`src/scan.rs`** already does threaded, cached, resumable Bitbucket
  fetching (including the per-repo cache-flush-on-failure behavior from
  `ROADMAP.md` §4.3). "Refresh" = invoke this exact pipeline on a
  background thread, not a new fetch engine.

---

## 3. What's genuinely new

| Gap | Why it doesn't exist today |
|---|---|
| A persistence layer (SQL store) | Today's tool is pure file-in/file-out; no database anywhere in the crate |
| A long-running HTTP server + routing | Today's binary is a one-shot CLI process that exits after one scan |
| Overrides upsert + merge-on-read (scanned data LEFT JOIN overrides) | No concept of "edit something and keep it across reruns" exists anywhere today |
| A non-blocking "refresh while serving" flow | The scan pipeline is synchronous/blocking by design (`reqwest::blocking` + `threadpool`); a server must stay responsive while a scan runs |
| An editable HTML frontend | `src/emit/html.rs` is deliberately a static, read-only renderer today |
| An identity hook for future SSO | Nothing like `updated_by`/request-identity handling exists today |

---

## 4. Data model

Two tables, deliberately mirroring the cache/override split already
established by `cache.rs`, using only ANSI-portable SQL (no
`AUTOINCREMENT`/SQLite-only pragmas, no Postgres-only types) so the exact
same schema and queries run against `sqlite://` or `postgres://` with a
connection-string change only:

```sql
-- Refreshed wholesale on every "Refresh" click; always safe to
-- truncate+reinsert, same spirit as cache.rs's CacheEntry.
CREATE TABLE prs (
  workspace     TEXT NOT NULL,
  repo          TEXT NOT NULL,
  pr_id         BIGINT NOT NULL,
  user_name     TEXT NOT NULL,
  title         TEXT NOT NULL,
  pr_state      TEXT NOT NULL,       -- 'open' | 'merged' | 'closed' (see PrState)
  updated_on    TEXT NOT NULL,       -- ISO 8601, as already carried on PrDetail
  pr_url        TEXT NOT NULL,       -- from pr_state::pr_url()
  lines_added   BIGINT NOT NULL,
  lines_removed BIGINT NOT NULL,
  scanned_at    TEXT NOT NULL,       -- when this row was last (re)written
  PRIMARY KEY (workspace, repo, pr_id)
);

-- Never touched by a scan/refresh. User-entered, durable across reruns
-- and across a PR changing state (e.g. open -> merged keeps its remarks).
CREATE TABLE pr_overrides (
  workspace    TEXT NOT NULL,
  repo         TEXT NOT NULL,
  pr_id        BIGINT NOT NULL,
  status_text  TEXT,                 -- free-form, e.g. "Blocked", "In Review"
  status_color TEXT,                 -- e.g. "#e53935"; user-picked, not an enum
  remarks      TEXT,
  updated_by   TEXT,                 -- SSO hook, see §6; "unknown" until then
  updated_at   TEXT NOT NULL,
  PRIMARY KEY (workspace, repo, pr_id)
);
```

A read is always:

```sql
SELECT * FROM prs
LEFT JOIN pr_overrides USING (workspace, repo, pr_id);
```

— scanned fields always reflect the last Bitbucket refresh; `status_*`/
`remarks` always survive, including across a PR's state transition
(open → merged/closed), since the override row is keyed by PR identity,
not by state.

**Migrations** are kept as plain `.sql` files (e.g. via `sqlx migrate`)
from the start, even though there's only one today — this is the
cheapest point to establish the habit, and avoids a "we should've done
migrations from day one" retrofit once a second table/column is needed.
Phase 9 (§10) is the first to actually need a second migration file:
`prs` gains a `created_on TEXT NOT NULL` column (PR creation timestamp,
the same field the CLI side gains on `MatchedPr`/`PrDetail`), additive
and backward-compatible, not folded into `0001_init.sql`.

---

## 5. Process/runtime architecture

A new subcommand on the **same binary, same crate** —
`bb_loc_report dashboard --config report_settings.yaml --bind
127.0.0.1:8080 --db dashboard.sqlite` — leaving `cli.rs`'s existing
`OutputFormat`/`--outfile` machinery completely untouched (§1, "new mode
alongside").

The one real architectural wrinkle: today's scan pipeline is
synchronous/blocking (`reqwest::blocking` + `threadpool`, see
`bitbucket.rs`/`scan.rs`), but a web server wants an async runtime for
request handling. Resolution: **don't rewrite `scan.rs` to async.** Run
it unchanged on a dedicated blocking thread (`tokio::task::spawn_blocking`)
invoked from the async HTTP handler — the scan/cache/fetch code is
reused byte-for-byte, only the thing that *calls* it changes.

Suggested new dependencies (only pulled in for the `dashboard`
subcommand; consider gating them behind a Cargo feature flag so the
plain CLI build doesn't gain a `tokio` dependency for users who never
touch the dashboard):
- **`axum`** + **`tokio`** — HTTP server/routing.
- **`sqlx`** (not `rusqlite`) — specifically *because* of the
  Postgres-migration goal: the same runtime queries work against
  `sqlite://` or `postgres://` connection strings with no code change,
  which a SQLite-only crate can't offer.

**Refresh semantics:** `POST /api/scan` spawns the existing blocking scan
pipeline via `spawn_blocking`, guarded by a single in-process "scan in
progress" flag so a second click mid-scan is rejected with a clear
"already refreshing" response rather than racing the DB with two
concurrent writers. Small-team scale makes a real job queue unnecessary
for now (see §9 if that stops being true).

**Background scheduling:** `run_background_scan_loop`
(`src/dashboard/server.rs`) drives that exact same guarded path
(`try_trigger_scan`) on a `tokio::time::interval` timer
(`--scan-interval-mins`, default 60 minutes, `0` disables it), so the
board stays warm on its own between manual refreshes instead of only
updating when someone clicks "Refresh". It fires once immediately on
startup, then every `N` minutes after that, for as long as the server
process is up -- there's no graceful-shutdown path (see `serve`'s doc
comment), so this detached task just dies with the process like every
other spawned task here. Because it goes through the same `ScanHandle`
guard as a manual click, a scheduled tick and a manual click can never
run concurrently; whichever gets there first wins the lock and the
other side is simply skipped (the background loop logs the skip and
tries again next tick; a manual click gets the usual `409`).

---

## 6. API surface (v1)

| Method & path | Purpose |
|---|---|
| `GET /` | Dashboard HTML shell (server-rendered table) |
| `GET /api/prs?state=open` | Joined `prs ⋈ pr_overrides` rows as JSON — doubles as a future Grafana JSON-datasource feed without a new endpoint |
| `PATCH /api/prs/{workspace}/{repo}/{pr_id}` | Upsert `status_text`/`status_color`/`remarks` for one PR |
| `POST /api/scan` | Trigger a refresh (rejected with a clear error if one is already running) |
| `GET /api/scan/status` | Poll whether a refresh is in progress / when it last completed |
| `GET /api/trends/monthly` | Phase 9 (§10): per-month `opened_count`/`merged_count`/`closed_count`, bucketed by `created_on`/`updated_on` |

`PATCH` payload shape (example): `{"status_text": "Blocked", "status_color": "#e53935", "remarks": "waiting on infra ticket INFRA-123"}` — any subset of fields may be sent; omitted fields are left unchanged (a true partial update, not a full-row overwrite).

---

## 7. Frontend

Server-rendered HTML with a small vanilla-JS sprinkle (plain `fetch()`
calls on blur/change — no htmx dependency even needed, though it would
also fit), **not** a SPA. Reasoning, not just preference: the repo has
zero JS build tooling today (`html.rs` hand-emits HTML + inline SVG
directly, per `ROADMAP.md`/`README.md`'s existing design philosophy), and
a React/Vite pipeline would be the single biggest new dependency surface
added for what is fundamentally "an editable table." Each status cell is
a small `<input>`/color-swatch pair, `PATCH`ed on change; this can be
upgraded to a richer client later if the editing UX genuinely outgrows
it — nothing in the API/data layer (§4, §6) depends on which frontend
renders it.

---

## 8. SSO/multi-user readiness (without building it now)

`pr_overrides.updated_by` plus trusting an identity header
(`X-Forwarded-User` or equivalent) **when present**, falling back to
`"unknown"` otherwise, is the standard way to bolt SSO onto an app later
via a reverse proxy (oauth2-proxy, nginx+SAML/OIDC) — this needs **zero
app-side auth code today**, and slots in without a schema change when
the team grows past "small, trusted" (§1). Nothing in v1 blocks adding a
dedicated `users`/session table later if header-trust ever isn't enough
(e.g. a need for in-app login) — that would be a genuinely new phase,
not a retrofit of this one.

---

## 9. Migration path to a shared/Postgres deployment

Because the schema avoids SQLite-only features and `sqlx` abstracts the
backend behind a connection string, moving `sqlite://dashboard.db` →
`postgres://host/db` is intended to be a **connection-string change, not
a rewrite**. The one likely per-backend wrinkle is primary-key
generation (`AUTOINCREMENT` vs `SERIAL`) — avoided entirely here by using
natural composite keys (`workspace, repo, pr_id`) instead of a surrogate
autoincrementing id, so there's nothing to reconcile when moving
backends.

Once centralized, `GET /api/prs` is already Grafana's simplest on-ramp
(its JSON API / infinity datasource plugin can read it directly) —
phase 6 (§10) hardens that same endpoint with pagination and an
optional bearer token ahead of the migration, since both are useful
regardless of backend; a native Postgres data source is the more
idiomatic path once the DB itself is centralized, and needs no schema
change to adopt — just a Grafana-side data source + query, which is
out of scope for this document (§0).

If/when the team outgrows "manual refresh, single in-process guard"
(§5), revisit with a real job queue (e.g. a `scan_runs` table tracking
start/end/status) before adding a second server instance — a second
instance against the same SQLite file is the first thing that would
actually force the Postgres move, not just "it'd be nice."

---

## 10. Phased implementation plan

Each phase is meant to be independently mergeable and testable —
matching this codebase's existing small-PR convention (see
`ROADMAP.md` §8's backward-compatibility note) — and to leave every
earlier phase's tests green.

1. **🟢 Schema + data layer — ✅ implemented.** `src/dashboard/store.rs`:
   `sqlx` migrations (`migrations/0001_init.sql`) for `prs`/
   `pr_overrides`, `replace_prs` (wholesale per-workspace upsert of scan
   results), `upsert_override` (partial-update upsert of a PR's status/
   remarks, `COALESCE`-based so an omitted field keeps its existing
   value), and `list_prs` (the joined read, optionally filtered by
   `pr_state`). Unit-tested standalone against an in-memory SQLite DB (9
   tests, incl. override survival across a PR's merged/open state
   change) — no HTTP yet. Gated behind a new `dashboard` Cargo feature
   (`dep:sqlx` + `dep:tokio`, `cargo build --features dashboard`); the
   default CLI build is unaffected. `src/dashboard/mod.rs` carries a
   module-level `#![allow(dead_code)]` until phase 2/3 add a real caller.
2. **🟢 Scan → store wiring — ✅ implemented.** `src/dashboard/sync.rs`:
   new `--dashboard-db PATH` CLI flag (gated behind the `dashboard`
   feature, see `cli.rs`), accepting a plain file path or a full `sqlx`
   URL. After both scan passes and row-building finish, `main.rs` filters
   the already-built `Vec<Row>` down to `Pr`/`OpenPr` rows (every other
   row kind — `File`/`Subtotal`/`Total`/`GrandTotal`/`Module` — is
   skipped), maps each to a `PrRecord`, and calls phase 1's
   `store::replace_prs` for the configured workspace. `pr_overrides` is
   never touched by this path. Runs via a throwaway current-thread Tokio
   runtime spun up just for the call (`sync_rows_blocking`), since
   `main.rs` itself stays synchronous — confirms the join/merge-on-read
   logic against real scan data before any web code exists. 4 new unit
   tests (row filtering/mapping + a round-trip through a real SQLite
   file), no HTTP yet.
3. **🟢 Read-only server — ✅ implemented.** New `bb_loc_report dashboard`
   subcommand (`cli.rs::Command::Dashboard`/`DashboardArgs`: `--config`,
   `--bind` default `127.0.0.1:8080` loopback-only, `--db` default
   `dashboard.sqlite`), wired in `main.rs::run_dashboard_server` via a
   multi-thread Tokio runtime calling `dashboard::server::serve`.
   `src/dashboard/server.rs`: `axum` router serving `GET /api/prs` (JSON,
   reusing `DashboardPrRow`, now also `Deserialize` for round-trip tests)
   and `GET /` (a plain, non-editable, escaped HTML table), both
   `?state=open|merged|closed`-filterable against `store::list_prs`. Does
   not scan Bitbucket or touch `pr_overrides` — serves whatever the store
   already has, populated separately via phase 2's `--dashboard-db`. 4 new
   unit tests (JSON shape, state filter, HTML escaping) plus a manual
   end-to-end smoke test (binary start → `GET /` 200, `GET /api/prs`
   `[]`). Proves the async-wrapping-blocking-scan shape (§5) without the
   added complexity of mutation/concurrency handling yet.
4. **🟢 Editable overrides — ✅ implemented.** `src/dashboard/store.rs`:
   new `get_pr` (phase 1's joined query narrowed to one PR, used to
   reject edits on a PR the store has never seen and to return the
   merged row after a write). `src/dashboard/server.rs`: `PATCH
   /api/prs/{workspace}/{repo}/{pr_id}` (any subset of `status_text`/
   `status_color`/`remarks`, matching §6's partial-update contract;
   trusts `X-Forwarded-User` when present else `"unknown"`, per §8) calls
   `store::upsert_override` then `get_pr`, returning the updated row as
   JSON (404 if the PR was never scanned). `GET /`'s HTML table (§7) is
   now editable: each row carries `data-workspace`/`data-repo`/
   `data-pr-id`, status/color/remarks render as `<input>`s, and a small
   delegated-event `<script>` block `fetch()`es the `PATCH` on change
   (`alert()` on failure) — no SPA/build step added. 3 new unit tests
   (partial-update semantics, header-vs-default attribution, 404 for an
   unscanned PR) plus a manual end-to-end smoke test against the real
   binary (seeded SQLite row → `PATCH` with a `#rrggbb` color and a
   remark → `GET /api/prs` reflects it → `PATCH` on an unknown PR → 404).
   This is the phase that actually delivers the user's ask.
5. **🟢 Manual refresh — ✅ implemented.** `src/dashboard/refresh.rs`:
   `run_scan_with_client` re-runs `scan_all_repos`/`scan_all_open_repos`
   and `build_rows`/`build_open_rows` against an already-built
   `BitbucketClient`, off the async runtime via `tokio::task::spawn_blocking`
   (§5) — the client is now built in `main.rs::run_dashboard_server`
   *before* the Tokio runtime exists, since `reqwest::blocking` panics if
   driven from a thread that already has a runtime entered. `ScanHandle`
   (`try_start`/`finish_ok`/`finish_err`/`snapshot`) is a `Mutex`-backed
   in-progress guard plus last-result snapshot, exposed via
   `AppState.scan`. `src/dashboard/server.rs`: `POST /api/scan` returns
   `202 Accepted` and kicks off the scan in the background, or `409
   Conflict` if one is already running; on success it writes results back
   via `sync::sync_rows_on_pool` (reused directly, avoiding a nested Tokio
   runtime). `GET /api/scan/status` returns a point-in-time `ScanStatus`
   snapshot. `GET /`'s HTML table gained a Refresh button that POSTs
   `/api/scan` and polls `/api/scan/status` every second, reloading on
   success or showing the error on failure/409. 6 new unit/integration
   tests (`ScanHandle` start/finish-ok/finish-err, idle status, 409 on a
   concurrent request, and a `mockito`-backed end-to-end scan writing rows
   into the store).
6. **🟢 Harden `GET /api/prs` for Grafana use — ✅ implemented.** Rather
   than a dedicated Grafana-only endpoint (which §9 explicitly calls out
   of scope until a Postgres migration), this phase hardens the existing
   `GET /api/prs` feed that §9 already identified as Grafana's on-ramp
   (its JSON API/Infinity datasource plugin reads arbitrary JSON arrays
   directly): `src/dashboard/store.rs`'s new `list_prs_page` adds
   `LIMIT`/`OFFSET` slicing plus an unsliced total-row count, exposed via
   `GET /api/prs?limit=&offset=` (`server.rs`, default limit 200, hard
   cap 1000) and an `X-Total-Count` response header so a paging BI client
   doesn't need a second request to know when it has reached the end.
   Field shape is already uniform JSON (every `DashboardPrRow` field is
   always present, `null` rather than omitted, so column auto-detection
   sees the same keys on every row). A new optional `DASHBOARD_API_TOKEN`
   env var gates `GET /api/prs` only (`Authorization: Bearer <token>`,
   `401` if configured and missing/wrong) now that this feed may be hit
   by something other than the single trusted browser session the rest
   of the app assumes (§8); unset (the default) skips the check, same
   zero-config posture as everywhere else. `GET /`, `PATCH`, and `POST
   /api/scan` are unaffected. 7 new tests (pagination slicing + total
   count at the store layer; `X-Total-Count` header, `limit`/`offset`
   behavior, and all three token-gate outcomes at the HTTP layer).
7. **🟢 Dedicated merged/closed PR history page — ✅ implemented.** The
   data was already there from phase 3 (`store::list_prs`/`list_prs_page`
   carry all three `pr_state`s, `GET /api/prs` is `?state=`-filterable to
   any of them), but it was surfaced as same-page filter links on the
   live-edit board, mixing in-flight and historical PRs in one table.
   This phase splits that into two pages: `GET /` (the board, §0's
   original ask) now always queries `pr_state = 'open'` only, dropping
   its own `?state=` filter entirely; a new `GET /history` route shows
   merged + closed PRs instead, `?state=merged`/`?state=closed`-narrowable
   (unfiltered means "merged or closed", i.e. everything except open --
   filtered client-side in `server.rs` from the same unfiltered
   `store::list_prs` query rather than adding a second SQL shape, since
   result sets here are small). Both pages share the same row-rendering/
   edit-script code (`render_table`, `EDIT_SCRIPT` consts in
   `server.rs`), so `PATCH` editing works identically on either -- a PR's
   override still survives its own state transition either way (existing
   `override_survives_a_prs_state_transition` coverage, phase 2). Each
   page links to the other (board → "View merged/closed history →",
   history → "← Back to board"); only the board keeps the Refresh button,
   since one scan refreshes every state at once. `GET /api/prs` is
   unaffected (all states, as before) -- Grafana and other API consumers
   still see everything regardless of the HTML split. 3 new tests (board
   excludes merged/closed even when present; history excludes open by
   default; `?state=` narrows history to one state).
8. **Later, only if/when needed:** SSO header-trust wiring (§8), a real
   job queue if refresh needs to run concurrently with itself, a native
   Postgres-backed Grafana data source once the store itself moves off
   SQLite (§9).
9. **Monthly merged/opened PR trends (CLI + dashboard).** Scoped
   2026-10-30: builds on `ROADMAP.md` §1.2.1, confirmed as both surfaces
   (not dashboard-only), with "opened" meaning the PR's true creation
   month (`created_on`), not its first-seen-by-scan month. The one real
   gap is that `created_on` has never been read anywhere in this
   codebase — only `updated_on` is, as a merge-time proxy — so it has to
   be threaded through before any bucketing can happen:
   `src/pr_state.rs`'s `MatchedPr` gains `created_on`, both
   `match_prs_in_repo`/`match_open_prs_in_repo` (`src/scan.rs`) parse it
   from the same already-fetched PR payload (no new API call), and it
   flows into `PrDetail` (`src/stats.rs`) and `Row`/`RowType`
   (`src/rows.rs`/`row_builders.rs`, `Some` on `Pr`/`OpenPr` rows only,
   same shape as the existing `Module` row fields). **CLI side, done:** a
   new `src/monthly_stats.rs` (mirroring `module_stats.rs`) buckets by
   `created_on[..7]` ("YYYY-MM") into `build_monthly_trend_rows`, zero-
   filling every month in the `--since`/`--until` window (a month with no
   PRs either way still appears, as an explicit zero row, so a chart's X
   axis never gaps). It produces exactly two counts per month —
   `monthly_opened_prs` (from `created_on`, across merged + closed +
   still-open PRs; a PR opened in month N counts there even if still open
   today) and `monthly_merged_prs` (merged-only; a still-open PR never
   counts here, and neither does a declined/closed one) — on a new
   `RowType::MonthlyTrend`/`Row` fields `month`/`monthly_opened_prs`/
   `monthly_merged_prs` (no separate `closed_count` column, unlike the
   original sketch above). Wired into every emitter, but **chart-only in
   the two formats that can draw one, 2026-10-30:** a "MONTHLY TRENDS"
   table section (plain text), a "## Monthly Trends" Markdown section,
   and a CSV header/rows still render it as flat data, each with its own
   legend (no chart primitive available in those three formats). HTML
   and XLSX instead drop the data table/grid entirely and show only the
   chart — and, per a follow-up 2026-10-30 request, that chart is folded
   into each format's one existing chart gallery rather than getting a
   section/sheet of its own, and carries no legend at all (its own
   inline per-series legend is enough; a Column/Meaning legend block
   would only be needed to explain a visible table, and there isn't
   one). HTML's `render_charts_html` (renamed from
   `render_delivered_charts_html`) appends the grouped Opened-vs-Merged
   bar chart as an eighth tile in the same `<h3>Charts</h3>` gallery as
   the seven per-user charts (via the existing `svg_bar_chart`
   primitive — chronological/multi-series, unlike the sorted-by-value +
   cumulative `svg_pareto_chart`), gated on `--charts` plus at least one
   `MonthlyTrend` row; there is no separate "Monthly Trends" heading or
   legend left in the HTML output at all. XLSX has no "Monthly Trends"
   sheet either: `write_delivered_sheet` writes the Month/Opened/Merged
   grid into three more trailing *hidden* columns on "Delivered" itself
   (same convention as its Pareto helper columns), and
   `write_monthly_trends_chart` floats the native grouped column chart
   in the same vertical stack as `write_delivered_charts`' seven charts,
   one slot below the last of them — both the grid and the chart are
   gated on `--charts` plus at least one real month row, same as before,
   just relocated onto the Delivered sheet instead of a dedicated one.
   Every new row type is still excluded from the other sections'
   row-type filters so it never leaks into the main Report/Open-WIP
   tables. **Dashboard side, not yet
   implemented:** a new
   migration adds `created_on` to `prs` (§4); `store.rs` gets it on
   `PrRecord`/`DashboardPrRow` plus a `monthly_trends(pool, workspace)`
   query using the ANSI-portable `substr(created_on, 1, 7)` (not
   SQLite-only `strftime`, keeping the Postgres-migration path intact per
   §9); `sync.rs` populates it from scan results; `server.rs` adds
   `GET /api/trends/monthly` (§6) and a board panel rendered the same
   hand-rolled-HTML way as the rest of the dashboard.

**Draft PRs are already included, no code change needed.** Bitbucket
Cloud reports a draft pull request's `state` as `OPEN`, identical to a
regular in-review PR — `draft` is a separate boolean on the PR resource
that this tool has never read. Since the open-PR scan
(`scan::match_open_prs_in_repo`) filters only on `state=OPEN`, draft PRs
already flow through unchanged into both the CLI's "Open/WIP PRs" table
and the dashboard board's counts/totals today. There is no `is_draft`
flag or `[draft]` tag anywhere in the row/render pipeline to visually
tell a draft apart from a regular open PR — confirmed, during the
2026-10-30 session, to be intentionally out of scope rather than a gap.

---

## 11. Open questions for phase-1 kickoff

Not blocking the design above, but worth a explicit answer before or
during phase 1/2:

- **Which PR set, v1:** open/WIP only (matches the original request and
  `open_rows.rs`'s existing scope most directly), or open + merged/closed
  history in one view from the start? Recommend open-only first (§0);
  expand later as its own phase.
- **One DB file per config, or one shared DB across configs?** If
  someone runs the dashboard against two different `report_settings.yaml`
  files, should they get two separate SQLite files (simplest, matches
  "one CLI cache file per config" precedent) or one DB with a
  workspace-scoped view? Recommend one file per config to start,
  consistent with how the automatic CLI cache works.
- **`--bind` default and exposure.** Default to loopback-only
  (`127.0.0.1`) so "local on-demand" doesn't accidentally become
  network-exposed before anyone's thought about auth (§0/§8) — require
  an explicit `--bind 0.0.0.0:...` (or similar) to widen it.
