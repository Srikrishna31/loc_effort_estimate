# Elm Frontend & Dynamic Weights — Brainstorm / Design Discussion

The original bundle packaging decision below has been superseded; see the
[README](./README.md#elm-frontend) for the current build workflow.

Status: **brainstorm/design record, nothing implemented.** This document is
a Q&A transcript of the design discussion that produced the decisions
below; it is the "why" companion to
[`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`](./ELM_FRONTEND_IMPLEMENTATION_PLAN.md)
(the "how", phased, with validation per phase) — same split as
`WEIGHTED_LOC_PLAN_UPDATED.md` / `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md`.
Read this first for rationale; the implementation plan does not re-argue
any of it.

This captures one continuous discussion, in order. Each section is a
question asked, the architecture facts gathered to answer it, and the
decision reached — including every clarifying question that was asked
back and its answer.

---

## 1. Dynamic, user-adjustable effort weights

**Question asked:** "Say we want to enable the user to dynamically adjust
the weights of the model, and then update the table as well as the
charts — how can we go about implementing it? Chalk out the changes
needed."

### Facts gathered
- Charts are static, server-rendered SVG (`src/emit/charts_svg.rs`) — no
  JSON data payload today for a client to redraw from.
- The table already shows **two independent partitions of the same
  total**, not a joint breakdown: `NoveltyBucketPoints` (`src/rows.rs:339-356`)
  and `ArtifactBucketPoints` (`src/rows.rs:361-368`) both sum to the same
  `added_points`, but there is no stored cross-tab of "how many of this
  PR's *Low-bucket* points were *Production* vs *Test*". Rescaling one
  visible column in isolation would make the two tables' totals disagree
  the moment more than one weight group is touched.
- Changing weights today is a full cache miss: `WeightedLocCacheEntry
  .config_fingerprint = hash_weights(weights)` (`src/cache.rs:63-65`,
  `src/weighted_loc/mod.rs:138`); re-scoring needs the actual diff hunks,
  not just diffstat counts.
- Some fields are already raw/unweighted and reusable as-is: `moved_lines`,
  `copied_lines`, `pr_touched_lines` (`src/rows.rs:391-413`).
- `src/weighted_loc/types.rs:497` `EffortWeights` contains two genuinely
  different kinds of knob:
  - **Scalar weights** — `buckets.bucket_*`, `content.*`, `complexity.*`,
    `traceability.*` — pure post-hoc multipliers on already-classified
    units.
  - **Classification weights** — `buckets.threshold_low/medium_low/
    medium_high` (edit-fraction cutoffs) and `move_detect
    .move_match_threshold/move_min_tokens/move_min_distinct_tokens` (plus
    `copy_detect`'s own threshold) — these change *which bucket a hunk
    falls into, or whether a block counts as moved/copied at all*, which
    needs the real diff hunk tokens to re-decide, not a linear rescale.

### Options considered
- **A — client-side JS, exact fidelity.** Extend the scoring accumulator
  to retain a raw (pre-weight) joint-distribution grid per PR — size
  units cross-tabbed by (novelty bucket × content-type) — embed it as
  JSON in the HTML, add a weights panel, recompute `points = Σ grid ×
  weight` in JS, redraw charts from the same JSON.
- **B — dashboard server round-trip.** POST new weights to
  `src/dashboard/server.rs`, rerun the real Rust scorer, return updated
  markup. Exact and low-duplication-risk, but needs live Bitbucket diff
  access per change (seconds-to-minutes, not a draggable slider) since
  today's cache only stores the *final* summary, not raw hunks.
- **C — XLSX-native.** Raw per-category units in a hidden range, visible
  points columns as formulas, native Excel charts bound to the same
  cells. Cheap, but a different, unrelated surface.
- **Rejected:** independent per-column rescaling without the joint grid —
  cheapest, but breaks table/chart consistency the moment more than one
  weight axis is touched. A correctness bug, not an acceptable shortcut.

### Clarifying questions asked → answers
| Question | Answer |
|---|---|
| Which weights should be adjustable? | **Everything in `EffortWeights`** — including classification-affecting thresholds, not just scalars. |
| Which surface(s) get live reweighting? | **Both** — static HTML report and the dashboard server. |
| How should chart redraw be handled? | **Make chart rendering fully data-driven** (one layout implementation, not two). |

### Resulting design: two tiers
- **Tier 1 (scalar weights)** — instant, both surfaces. Recomputed from a
  retained raw joint-distribution grid; no diff refetch needed.
- **Tier 2 (classification weights — thresholds, move/copy-detection
  params)** — requires re-running the real classifier over diff hunk
  tokens. Not instant anywhere. Disabled/grayed in the static single-file
  report (no network to fall back to); in the dashboard, an explicit
  "Apply"/spinner action that reruns Rust's scorer.

This two-tier split (not a contradiction of "everything + both surfaces",
but its natural consequence) is the one architectural judgment call made
without a dedicated question — flagged at the time, not re-litigated
since.

---

## 2. Introducing Elm as the frontend language

**Question asked:** "If we want to introduce Elm as frontend language and
do all of the rendering with Elm, how will the stack change, and what
all would need to be changed?"

### Current stack (grounding facts)
- `src/emit/html.rs` builds every table/row/cell via Rust string
  formatting; `src/webtemplates.rs` uses **Askama** (compile-time embedded
  templates) for page chrome.
- `src/emit/charts_svg.rs` bakes static `<svg>`/`<rect>` coordinates
  directly into the HTML — no client-side chart library.
- `templates/shared/table_controls_script.js` is hand-written vanilla JS
  doing imperative DOM mutation (sort/filter/sticky-col/grand-total
  recompute) — the exact bug class that produced this session's
  filter-row-forgot-to-mirror-`sticky-col` fix.
- `src/dashboard/server.rs` is **Axum**, already a mix: some `GET` routes
  return server-rendered `Html<String>` (`render_html`, `server.rs:641`),
  some `patch`/`post` routes already return `Json` (`server.rs:26`).
- Hard constraint, unchanged: the static report stays a single portable
  HTML file, zero network dependency.

### What doesn't change
- CSV/XLSX/Markdown emitters — zero overlap, untouched.
- Rust scoring stays the only source of truth; Elm only *replays* Tier‑1
  math (tested against Rust) or calls the server for Tier‑2.
- The single-file packaging constraint is achievable: Elm compiles to one
  `.js` file, embedded the same way `table_controls_script.js` is today.

### What changes
1. **Build toolchain** — the Elm compiler must run at build time; a new
   dependency category for this repo (today: Rust + optional Python
   fallback only).
2. **Data boundary flips** — Rust stops emitting finished markup and
   starts emitting JSON (`Vec<Row>` + the Tier‑1 raw grid +
   `EffortWeights`); Elm's `view` becomes the only thing that turns that
   into markup.
3. **Charts become one implementation, not two** — `charts_svg.rs`
   becomes redundant; Elm (`elm/svg` or `terezka/elm-charts`) owns layout
   end to end, for both initial render and recompute.
4. **The Elm Architecture (Model/Update/View) fits this feature
   structurally** — `Msg = WeightChanged … | SortColumn … | FilterChanged
   …`; `view` is a pure function of `Model`, which *eliminates by
   construction* the "two places to update, forgot one" bug class (the
   exact sticky-col/filter-row bug fixed by hand this session).
5. **Tier‑2 maps onto Elm's `Http` effects** — idiomatic POST-and-subscribe,
   same idea either way; the static-report "disabled, no server" case is
   unaffected by the choice of frontend language.
6. **Dashboard server shifts further toward a JSON API** — extends the
   `GET /api/prs`-style routes that already exist, rather than inventing
   a new pattern.
7. **Second test suite** (`elm-test`/`elm-test-rs`) alongside `cargo
   test`; upside is Elm's type system removes a class of runtime
   mismatch hand-written JS can't guarantee at compile time.
8. **Org/maintenance cost** — smaller Elm hiring/skill pool than JS/TS;
   named explicitly as a non-technical but real cost.

### Clarifying questions asked → answers
| Question | Answer |
|---|---|
| How much rendering should move to Elm? | **Full takeover** — all tables and all charts, not just the new weights panel. |
| Should Elm also take over the dashboard, or just the static report? | **Both** — dashboard becomes a JSON API too. |

### Consequence: supersedes the Tier‑1/Tier‑2 vanilla-JS plan
Given full takeover was chosen, building the weights panel on the
*current* stack first (vanilla JS, per §1's Option A) would be thrown
away the moment Elm replaces `html.rs`'s row-render functions and
`table_controls_script.js`.

**Question asked:** "Given full Elm takeover is the direction, how should
the earlier vanilla-JS weights-panel plan be treated?"
**Answer: superseded** — build it in Elm only, as the final phase of the
Elm migration, not before.

---

## 3. Dev environment setup

### Grounding facts
- No `build.rs`, no `package.json`/npm anywhere in the repo today.
- `rust-toolchain.toml` pins `stable` + `rustfmt`/`clippy` — the existing
  precedent for pinning a toolchain version explicitly.
- `python/` exists specifically as a fallback for environments without a
  Rust toolchain — precedent for "minimal footprint per use case".
- `scripts/render-diagrams.sh` already shells out to mermaid-cli via
  **`npx`** ("no global install required") — i.e. Node is *already*
  tolerated in this exact repo as a dev-only tool, with no committed
  `package.json`.
- `docs/architecture/diagram-manifest.json` + `scripts/check-
  architecture-sync.sh` already implement "pre-rendered artifact, checked
  for staleness, not regenerated on every build" — the pattern to mirror
  for a compiled Elm bundle.
- No `.github/` CI config exists in this checkout to extend.

### Toolchain breakdown
| Tool | Needs Node? |
|---|---|
| `elm make` (compiler) | No — standalone binary, pin-and-download like `rust-toolchain.toml` |
| `elm-format` | No — standalone binary |
| Production artifact (compiled `.js` embedded in the HTML/binary) | No, ever — browsers just run plain JS |
| Official `elm-test` | **Yes** — compiles tests to JS, runs under `node` |
| `elm-test-rs` (Rust-native reimplementation, same test files) | No |

### Clarifying question asked → answer
**Question asked:** "Do we need Node.js as well, or can we get away
without it?"
**Answer given:** only for the official test runner, which is dev/CI-only,
never shipped; recommended `elm-test-rs` to avoid Node *entirely*, given
the repo is otherwise Rust+Python only.
**User's decision:** "I can live with Node for dev/CI, if it is not
needed for production." — i.e. Node-for-dev/CI is accepted; `elm-test-rs`
remains the default pick in the implementation plan to avoid even that,
but is explicitly swappable for official `elm-test` if `elm-test-rs`'s
maintenance status doesn't hold up (see implementation plan Phase 0).

### Build integration decision
Mirror the diagrams pattern, not `cargo build` wiring: a
`scripts/build-elm-assets.sh` compiles Elm to a checked-in
`templates/shared/app.js`; a sync-check (extending
`check-architecture-sync.sh` or a sibling script) fails if the committed
artifact doesn't match its Elm sources. Keeps `cargo build` Elm-toolchain-
free for anyone not touching the frontend — same reasoning as the
Rust-toolchain-free `python/` fallback.

---

## 4. Architecture split between Elm and Rust

**Question asked:** "How does the architecture split happen between Elm
and Rust?"

### Rust keeps (unchanged in kind)
| Area | Why it stays in Rust |
|---|---|
| Bitbucket fetch, `cache.rs` | Network/IO, not rendering |
| `weighted_loc/*` scoring (classification, content/complexity/traceability, move/copy detection) | Single source of truth — never duplicated |
| `rows.rs`/`row_builders.rs`/`monthly_stats.rs`/`churn_stats.rs` | Row/summary assembly |
| CSV/XLSX/Markdown emitters | Zero overlap — untouched |
| `dashboard/server.rs` (Axum) | HTTP routing, auth, JSON API, static-asset serving of the compiled Elm bundle |
| Tier‑2 rescan endpoint | Only Rust can re-run real classification against diff hunks |

### Elm owns (everything downstream of "here is the JSON")
| Area | Owned by Elm |
|---|---|
| All table/chart rendering (sort, filter, sticky-col, bars/axes) | `view` functions over `Model` |
| Weights panel UI | Sliders bound to `Model.weights` |
| Tier‑1 recompute | Pure `Score.elm`, instant, no round-trip |
| Tier‑2 requests | `Http` effect → Rust's rescan endpoint → replaces `Model` with the response |
| In-dashboard navigation between sections | `Browser.application` routing (static report: single mount, no routing needed) |

### Boundary rule held throughout
Elm is never allowed to become a second source of truth. Tier‑1 math in
Elm is a tested *replay* of Rust's own formula (parity tests against
fixed weight sets); anything that changes classification always
round-trips through Rust.

---

## 5. Deployment model

**Question asked:** "How is the deployment done? Even for a report what
is generated now, would it need a frontend and backend? Should the
backend be running all the time?"

### Answer: two completely different deployment stories, unaffected by Elm
- **Plain CLI report** (`bb_loc_report --outfile report.html`) — one-shot
  process, writes a single self-contained file, exits. No server at view
  time, before or after Elm. The compiled Elm bundle + the `Vec<Row>` JSON
  blob get inlined into that same file (same mechanism as today's
  `table_controls_script.js`). Tier‑2 reweighting genuinely can't work
  here — correctly disabled by design, not a limitation Elm introduces.
- **Dashboard** (`bb_loc_report dashboard`) — already a persistent Axum
  process today, independent of Elm: `axum::serve` runs until killed
  (`server.rs:87`), SQLite-backed, `--bind 127.0.0.1:8080` by default
  (`DASHBOARD_DEPLOYMENT.md` §5), meant to run under a process supervisor
  (`systemd` example given in that doc), with a documented reverse-proxy
  + `X-Forwarded-User` SSO pattern for growing beyond a single trusted
  team (§5b).
- **What Elm actually changes in the dashboard's deployment:** nothing
  about the deployment shape — same binary, same systemd unit, same
  SQLite file, same `--bind`/reverse-proxy story. Only *what the existing
  routes return* changes: `GET /` switches from server-rendered HTML to
  the static Elm bundle + shell; routes become pure JSON, extending the
  `GET /api/prs` pattern that already exists today. Frontend and backend
  are not two separately deployed services — one binary, one process.

**User's confirmation:** "Okay, so basically, you are saying that backend
is only needed for dashboard." — confirmed correct, as above.

---

## 6. Keeping backend and frontend updated without breaking either

**Question asked:** "Once I deploy and start the dashboard, how can I
keep updating the backend and frontend without breaking either of them?"

### The simplifying fact
Because the Elm bundle is compiled into the *same* Rust binary (not
hosted separately, not fetched from a CDN), there is no "deploy frontend"
and "deploy backend" as two operations that can drift apart. One release
= one binary = frontend and backend always match, by construction — as
long as nobody manually serves the HTML/JS from a different binary than
the one that produced it.

### The one real remaining risk: an already-open browser tab
A tab opened *before* a restart keeps running the **old** Elm bundle in
memory; the new server doesn't know about it, and it doesn't know about
the new server, until it reloads.

### Mitigations agreed
1. **Elm decoders fail loud, not silently** — a breaking JSON shape
   change surfaces as `Json.Decode`'s `Err`, handled in `Main.elm` as a
   dedicated "app is out of sync with the server — please refresh" UI
   state, instead of a silent crash or stale display.
2. **Liveness/version-check endpoint — new, agreed addition.**
   `GET /api/version` (doesn't exist today — confirmed via grep, no
   `/api/version|health` route found) returning the running binary's
   version/build hash, polled periodically by an Elm subscription;
   mismatch shows a "new version available, refresh" banner.
   **User's decision: "Okay, adding a liveness check is a good
   suggestion. Keep it in plan."** — carried into
   `ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 6.
3. Because `GET /` returns fresh server-rendered HTML on every request
   (not a long-cached static asset), any *new* page load already picks up
   the current bundle automatically — no CDN cache-invalidation step
   needed, unlike a typical decoupled SPA deployment.

### DB schema discipline, extended to the JSON contract too
`sqlx::migrate!("./migrations")` already runs automatically and
idempotently at startup (`src/dashboard/store.rs:133`, verified by
`migrate_is_idempotent` in `store/tests.rs`). Safe rollout still means
**expand-then-contract**: add new fields/columns as optional with
defaults first, migrate usage, remove the old ones only in a later
release once no stale tab/version could still reference them. This now
also applies to the Elm↔Rust JSON payload shape, not just the DB schema.

### Concrete deploy playbook
1. `cargo test --features dashboard` + `elm-test`/`elm-test-rs` + the
   Tier‑1 Elm/Rust parity test, before cutting a release.
2. Back up the SQLite file (`DASHBOARD_DEPLOYMENT.md` §4: stop, copy,
   resume) — rollback path if a migration is wrong.
3. Build the release binary, let `systemd` stop the old process and start
   the new one (migrations run automatically on that startup).
4. Accept a few seconds of downtime during the swap — there is no
   graceful shutdown or rolling restart today (`server.rs:87`), an
   accepted characteristic of this deployment model for its
   small-trusted-team scope, unrelated to Elm. Zero-downtime deploy is a
   separate, bigger piece of work (two instances + proxy-level draining),
   out of scope unless asked for later.

---

## 7. Final clarifying round before implementation

**Request made:** "Ask as many questions as possible to make things
clear" — to close out every item §1–§6 had left open before Phase 0 of
the implementation plan starts. Seven questions asked, in order:

| # | Question | Answer |
|---|---|---|
| 1 | How should Tier‑2 (classification-changing) weight changes be recomputed in the dashboard? | **Add a raw-hunk cache layer first** — build the cache before Tier‑2's backend, rather than accepting a live Bitbucket refetch per "Apply" or deferring Tier‑2 entirely. |
| 2 | How should the Rust struct ↔ Elm type/decoder pair stay in sync? | **Codegen** (`elm-rs` or equivalent) generating Elm types/decoders directly from the Serde structs — no hand-written decoders. |
| 3 | Should adjusted weights be saved anywhere, or stay session-only? | **Explicit "save as defaults"** — a button writes adjusted weights back through `EffortWeightsOverride`/`report_settings.yaml`, affecting future runs for everyone using that config. |
| 4 | `elm-test-rs` vs. official `elm-test` — how should this be decided? | **Just use official `elm-test`** — skip the maintenance-status evaluation; Node for dev/CI was already accepted (§3), so there's nothing left to gain from avoiding it there too. |
| 5 | What data should back the Phase 1/2 golden fixture? | **Synthetic/anonymized fixture** — hand-built fake diff data exercising the real code paths, no real client/project code. Raised explicitly because fixtures get committed permanently into this repo's git history and this tool scans multiple OEM/client codebases — a real fixture risks crossing a client-confidentiality boundary, not just a generic "don't leak code" concern. Matches the existing fabricated-data pattern already in `src/emit/test_fixtures.rs`. |
| 6 | What CI system should the plan's CI steps target? | **Keep it generic for now** — no `.github/` config exists in this checkout to extend; document required steps (`elm make`, `elm-format --validate`, `elm-test`) without committing to a specific CI product yet. |
| 7 | Should concurrent Tier‑2 rescan requests in the dashboard be serialized, given SQLite is single-writer? | **Allow concurrent rescans** — no single-flight queue. Each request runs independently; the raw-hunk cache from question 1 removes the main shared-resource risk (repeated Bitbucket calls for the same PR), so the remaining SQLite contention risk was judged acceptable without added queuing complexity. |

These seven answers are carried into
`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`'s Phase 0, Phase 1, and Phase 7 —
see that document for exactly which tasks changed.

---

## Decisions log (quick reference)

| # | Decision |
|---|---|
| 1 | Weight adjustability scope: everything in `EffortWeights` (scalar + classification), split into Tier 1 (instant) / Tier 2 (requires re-score). |
| 2 | Weight adjustment surfaces: both the static HTML report and the dashboard. |
| 3 | Charts: fully data-driven rendering (one layout implementation), not two kept in sync. |
| 4 | Elm scope: full takeover of all table and chart rendering, not just the weights panel. |
| 5 | Elm surface: both static report and dashboard; dashboard becomes a JSON API. |
| 6 | The earlier vanilla-JS weights-panel plan is superseded — build it in Elm only, as the final phase. |
| 7 | Node.js accepted for dev/CI only, never production. |
| 8 | Elm build artifact is precompiled and checked in, verified for staleness — mirrors the diagrams pattern — not wired into `cargo build`. |
| 9 | Add a `GET /api/version` liveness/version-check endpoint, polled by an Elm subscription, to catch stale-open-tab version skew. |
| 10 | Documents: `ELM_FRONTEND_PLAN.md` (this file) + `ELM_FRONTEND_IMPLEMENTATION_PLAN.md`, root-level, mirroring the `WEIGHTED_LOC_PLAN_UPDATED.md`/`WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` naming pair. |
| 11 | Tier‑2 recompute: build a raw-hunk cache layer before Tier‑2's backend, rather than accept live Bitbucket refetches or defer Tier‑2 entirely. |
| 12 | Schema sync: codegen (`elm-rs` or equivalent) from the Serde structs, not hand-written Elm decoders. |
| 13 | Weight persistence: explicit "save as defaults", writing back through `EffortWeightsOverride`/`report_settings.yaml`. |
| 14 | Test runner: official `elm-test` (Node-based), no `elm-test-rs` evaluation. |
| 15 | Golden/test fixtures: synthetic/anonymized data only — never real client/project diff content, to avoid committing proprietary code across confidentiality boundaries into this repo's git history. |
| 16 | CI steps documented generically (no specific CI product targeted yet — no `.github/` config exists in this checkout). |
| 17 | Tier‑2 dashboard rescans run concurrently, no single-flight queue. |

## Deferred implementation details (not blocking, to resolve during their own phase)

- **Raw-hunk cache design** (decision 11): storage location (new table in
  the dashboard's SQLite DB vs. an extension of `src/cache.rs`'s on-disk
  cache), cache key (PR id + source/destination commit hash, so it
  survives weight changes but still invalidates if the underlying diff
  itself changes upstream), and eviction/size policy (raw hunks are much
  larger than diffstat counts) — all to be worked out in
  `ELM_FRONTEND_IMPLEMENTATION_PLAN.md` Phase 7, not before.
- **"Save as defaults" confirmation/audit UX** (decision 13): this
  changes shared config for everyone using that `report_settings.yaml` —
  needs a confirmation step given the blast radius, and likely an
  `updated_by` audit trail reusing the `X-Forwarded-User` pattern already
  in `server.rs` (`DASHBOARD_DEPLOYMENT.md` §5b) for consistency. Detailed
  in Phase 7.
