# Roadmap: PR comments & review-sentiment analysis

This is a scoping document, not a commitment — it exists so a "fetch PR
comments and analyze review effectiveness" request can reliably restart
from a written plan instead of re-deriving one from scratch. **Nothing in
this document has been built yet.** It follows the same conventions as
[`ROADMAP.md`](./ROADMAP.md) (What / Why / Design sketch / Effort / Open
questions per item, 🟢/🟡/🔴 effort scale) and is a dedicated companion
to it — pulled out on its own because this feature area is large enough
(new API surface, new dependency decisions, real compliance questions
around proprietary code and individual-level profiling) to deserve its
own document rather than a few lines inside `ROADMAP.md` §6.

For what the tool does today, see [`README.md`](./README.md); for the
general roadmap/backlog, see [`ROADMAP.md`](./ROADMAP.md); for how
`--line-stats` diff classification works, see
[`LINE_STATS.md`](./LINE_STATS.md).

---

## 0. Scope and non-goals

**In scope:** fetching PR review comments and activity (approvals,
changes-requested events) via Bitbucket's existing REST API, deriving
engagement/timing metrics from them, and — as a later, separate phase —
sentiment/tone analysis of comment text.

**Explicitly out of scope for now** (call these out before anyone
assumes they're implied):
- **Individual performance scoring.** Nothing here should reduce to "this
  reviewer is harsh" or "this author ignores feedback" as a named,
  exported metric without an explicit, separate decision to build that
  — see §5 (sensitive areas) below. Default to repo/team-level
  aggregates; keep any per-person breakdown opt-in and clearly labeled.
- **Automated commenting/moderation.** This is a read-only reporting
  tool; it will not post comments, flag PRs, or take any write action
  based on sentiment.
- **Replacing human code review.** Sentiment scores are a secondary
  signal for process health (are reviews happening, are they
  substantive), not a judgment on code quality or correctness.

---

## 1. What's newly available (data already reachable, currently unused)

Both endpoints below are under the **same `pullrequest` / read-only
scope** the tool already requires (`BB_API_TOKEN` as currently
documented in `README.md`) — no new OAuth scope, no new credential.

### 1.1 PR comments — `GET /repositories/{workspace}/{repo}/pullrequests/{id}/comments`
Paginated like every other list endpoint this tool already consumes
(`client.paginate`/`BitbucketClient::paginate`). Each comment includes:
- `content.raw` — the comment text (also `content.markup`, `content.html`).
- `user` — `{uuid, display_name}` of the commenter.
- `created_on` / `updated_on`.
- `inline` — present only for code comments, gives `{path, from, to}`
  (file + line range) — absent for general PR discussion comments.
- `parent` — present for threaded replies, lets you reconstruct
  comment threads instead of a flat list.
- `deleted` — soft-deleted comments stay in the list with this flag;
  should be excluded from analysis by default.

### 1.2 PR activity log — `GET /repositories/{workspace}/{repo}/pullrequests/{id}/activity`
Also paginated. Each entry is one of: a comment (same shape as above,
nested under `comment`), an `approval` (`{user, date}`), a
`changes_requested` event, or an `update` (state transition, e.g.
merged/declined, with `date` and `author`). This is the richer source
for **timing** metrics — comments alone don't tell you when a PR was
approved, only when it was discussed.

**Cost:** one (comments) or two (comments + activity, if both wanted)
extra API calls per PR, same pattern as the existing opt-in
`--line-stats` (one extra call per PR for the full diff). Should be
gated behind a new flag for the same reason `--line-stats` is opt-in:
it multiplies API calls per PR and most runs won't want it.

### 1.3 Identifying author vs. reviewer — do not infer from comment text
This matters enough to call out on its own: **Bitbucket already tells
you who's the author and who's a reviewer at the PR level** — this is
not something to infer heuristically from comment content or position
in a thread.

Three fields, already available (two already partially read today,
one net-new):
- **`pr.author.uuid`** — the PR's author. Already read today (it's how
  `match_prs_in_repo`/`_match_prs_in_repo` matches tracked users as PR
  *authors*; see `src/scan.rs`). Any comment whose `user.uuid` equals
  this is the **author commenting on their own PR** (replying,
  explaining, pushing back) — not a review action.
- **`pr.reviewers[]`** — the PR's *requested* reviewers, each
  `{uuid, display_name}`. Present on both the PR-list and PR-detail
  response shapes. Tells you who was asked to review, independent of
  whether they said anything.
- **`pr.participants[]`** — everyone who actually interacted with the
  PR. Each entry carries `role` (`"REVIEWER"` vs `"PARTICIPANT"`) and
  `approved: bool`/`state` (e.g. `"approved"`, `"changes_requested"`).
  This is the richer signal — it captures *actual* engagement and
  approval status, not just who was nominally assigned.

**Classification rule for a single comment:**
```
if comment.user.uuid == pr.author.uuid:
    role = "author"     # self-comment on own PR, e.g. a reply/explanation
elif comment.user.uuid in {r.uuid for r in pr.reviewers}
      or comment.user.uuid in {p.uuid for p in pr.participants}:
    role = "reviewer"
else:
    role = "other"       # bystander/bot that commented without being a
                          # requested reviewer or participant
```

**Design implication:** `CommentEntry` (§2 Phase 1) needs `author_uuid`
captured at fetch time by looking the commenter's UUID up against that
PR's `author`/`reviewers`/`participants` (all already present on the
same PR object the comments/activity calls are scoped to — no extra
API call to resolve this), not left for the analysis layer to guess
at. Store the resolved `role` directly on the cached entry, the same
way `DiffstatFile`/`LineStatsFile` store already-normalized fields
rather than raw API shapes.

**Edge cases to decide explicitly, not default silently:**
- **Bot/CI accounts** (e.g. an automated linter posting PR comments) —
  should be excluded from both the author and reviewer buckets by
  default via a configurable bot-account allowlist/denylist, the same
  shape as excluding soft-deleted comments. Left unhandled, a noisy bot
  account would skew both volume metrics (Phase 2) and sentiment
  aggregates (Phase 4).
- **Approvals with zero comments** — a reviewer who approved but never
  commented won't appear in the *comments* fetch at all; they only show
  up in the *activity log* as an `approval` event. This is precisely
  why Phase 1 fetches **both** comments and activity rather than
  comments alone — "did this PR get reviewed" needs the activity log,
  not just comment volume.
- **Thread replies from a second reviewer** — role must be computed
  **per comment** from that comment's own `user.uuid`, never inherited
  from the thread's first comment; a reply thread can easily mix
  author and multiple distinct reviewers.

---

## 2. Proposed features, by phase

### Phase 1 — Fetch + cache only (no metrics yet)
**What:** Add `fetch_pr_comments()` (and optionally
`fetch_pr_activity()`) to the Bitbucket client layer
(`src/bitbucket/prs.rs`, `python/bb_loc_report/bitbucket.py`), gated
behind a new `--review-comments` flag, with results cached the same way
diffstats/line-stats already are.

**Design sketch:**
- Cache: extend `CacheEntry::V2` (`src/cache.rs`) with an optional
  `comments: Option<Vec<CommentEntry>>` field, exactly the way
  `line_stats` was bolted onto the existing `v: 2` shape without a
  version bump — old cache files without this key just mean "not yet
  fetched for this PR" (cache miss for comments only, diffstat still
  hits). Python's `cache.py` gets matching `store_cache_comments` /
  `cached_comments` functions mirroring `store_cache_line_stats` /
  `cached_line_stats`.
- A `CommentEntry` struct: `{commenter_uuid, role, created_on, is_inline,
  path: Option<String>, body: String, parent_id: Option<u64>, deleted:
  bool}` — a normalized subset of the raw API response, same philosophy
  as `DiffstatFile` normalizing diffstat entries. `role` is
  `author`/`reviewer`/`other`, resolved once at fetch time per the
  classification rule in §1.3 (looked up against that same PR's
  `author`/`reviewers`/`participants`) and cached pre-computed rather
  than re-derived by every downstream consumer.
- Soft-deleted comments (`deleted: true`) are fetched and cached (so a
  re-run doesn't need to re-fetch if undeleted later) but excluded from
  every derived metric by default.

**Effort:** 🟢 small — same shape as the existing `--line-stats` fetch
path, one new paginated endpoint call, no new dependency.

**Open questions:** Fetch activity log too in this phase (needed for
real approval-timing data), or defer it to Phase 3 and start with
comments-only? Recommend fetching both from the start since they're the
same API round-trip pattern and splitting them later would mean a
second cache-schema change.

---

### Phase 2 — Volume & engagement metrics (no NLP)
**What:** Pure counting/structural metrics derived from fetched
comments — no text understanding required.

Candidate columns/rows (PR-level, rollable up to subtotal/total like
existing LOC stats):
- `comment_count` (total, excluding deleted).
- `inline_comment_count` vs `general_comment_count`.
- `distinct_reviewer_count` (unique non-author commenters).
- `comments_per_100_loc` — comment volume relative to change size
  (uses the diffstat already fetched by default — no extra call).
- **"Rubber-stamp" flag**: merged PR with `comment_count == 0` and
  time-open under a configurable threshold — a cheap, high-signal
  proxy for "was this actually reviewed" without needing sentiment at
  all.

**Design sketch:** A pure function `Vec<CommentEntry> -> CommentStats`
in a new module (`src/review_stats.rs` / `review_stats.py`), unit
tested directly on constructed `Vec<CommentEntry>` fixtures — no HTTP
mocking needed, same separation of concerns already used between
`fetch.rs` (I/O) and `summarize.rs` (pure logic).

**Effort:** 🟢 small — straightforward counting/grouping, no new
dependency, reuses the diffstat total already in memory.

**Open questions:** Should `comments_per_100_loc` be computed against
*delivered* lines (post-exclude-pattern) or raw diffstat lines — should
match whatever convention `added`/`removed` already use for
consistency (recommend: delivered, same basis as every other per-PR
ratio in the tool).

---

### Phase 3 — Timing metrics
**What:** Time-to-first-comment, time-to-first-approval, and "review
rounds" (comment → author push → more comments, detected from activity
log entry ordering), as PR-level columns.

**Why this is its own phase, not folded into Phase 2:** it depends on
the **activity log**, not just comments (approvals/changes-requested
events aren't comments), and ties directly into the already-scoped
[`ROADMAP.md` §1.3 "Review/PR turnaround metrics"](./ROADMAP.md) — that
item today only reads `created_on`/`updated_on` as a coarse proxy;
fetching the activity log makes an actual first-response and
first-approval timestamp available instead of inferring from the PR's
overall merge time. **Recommend implementing §1.3 and this phase
together** rather than twice.

**Effort:** 🟡 medium — needs activity-log event-type parsing
(comment/approval/changes-requested/update discrimination) and ordered
timestamp extraction, more bookkeeping than Phase 2's flat counts but
still no new dependency.

**Open questions:** At subtotal/total level, average or median
turnaround (same open question already flagged in `ROADMAP.md` §1.3 —
don't re-litigate, just reuse that decision once made).

---

### Phase 4 — Sentiment / tone analysis
**What:** Classify each comment's sentiment (and/or a more
review-specific category — see tiering below), then aggregate to
PR/reviewer/author level.

**Why sentiment on code-review text is a harder problem than generic
sentiment:** review comments are short, jargon-heavy, and often
technical-negative-but-constructive ("this leaks memory on the error
path", "nit: rename this") — generic sentiment lexicons/models tuned on
product reviews or social media routinely mis-score legitimate,
*useful* critical feedback as "negative" in a way that's misleading if
reported at face value. A **review-specific category** (praise / nit /
question / blocking-issue) is often more actionable than a raw
positive/negative polarity score.

**Three implementation tiers — pick one to start, not all three:**

| Tier | Approach | Pros | Cons | Data leaves the machine? |
|---|---|---|---|---|
| **A — Lexicon-based** | `vaderSentiment` / `TextBlob` or similar, pure Python, rule-based | Zero new infra, deterministic, fast, trivially offline | Weakest accuracy on technical text; needs a validation pass against real comments before trusting the numbers | No |
| **B — Local transformer model** | Small sentiment model (e.g. a DistilBERT/RoBERTa sentiment checkpoint) via `transformers`, run fully on-prem/offline after one-time download | Meaningfully better accuracy than lexicons, still fully offline once the model is local | New heavy dependency (`torch` + `transformers`), slower per-comment, needs an approved internal model mirror if public model hubs aren't reachable from KPIT's network | No (after download) |
| **C — LLM-based** | Batched prompt per PR against an LLM, asking for category (praise/nit/question/blocker) + brief justification | Best nuance, can directly answer "was this a blocking concern or a nitpick" instead of just polarity | Review comments are proprietary source-code discussion — sending them to any **third-party** LLM API needs an explicit compliance/data-handling sign-off first; only acceptable if routed through an **already-approved internal/on-prem LLM gateway** | Yes, unless routed internally |

**Recommendation:** start with **Tier A** (ship something safe and
useful immediately, zero compliance risk, validate whether the signal
is even useful before investing further), treat **Tier B** as an opt-in
upgrade once Tier A's accuracy is checked against a real sample of this
org's PR comments, and only consider **Tier C** if there is already an
approved internal LLM endpoint — do not default to calling an external
LLM API with proprietary code-review text.

**Design sketch:** A pure function `&str -> SentimentResult` (score +
optional category) behind a small trait/interface so the tier is
swappable without touching the fetch/cache/row-building layers —
mirrors how `CommentStyleTable` is injected into diff classification
today rather than hard-coded. Given Rust's comparatively immature
sentiment-NLP ecosystem versus Python's, **recommend Python-only for
this specific analysis step initially** — nothing in the project's
existing Python/Rust parity convention requires every feature to
reimplement an NLP model in both languages (that convention is about
matching CLI behavior and output shape, not forcing model-level parity);
Rust can either shell out to the Python analysis step or simply not
support `--sentiment` initially, documented as a known gap.

**Effort:** 🟡 medium for Tier A (new dependency, new column, but
otherwise a contained addition), 🔴 large if Tier B/C is attempted
immediately (new heavy dependency or new compliance-gated
integration before any validation that the simpler tier is
insufficient).

**Open questions:** Which tier to start with needs a go/no-go decision
before any code lands (flagged as the key decision point for this
whole phase — see §6). Also: per-comment sentiment, or per-PR
(averaged)? Per-PR is simpler to surface as a report column; per-comment
detail would only make sense in a drill-down view this tool doesn't
have today (no comment-level output format currently exists).

---

### Phase 5 — Derived "review effectiveness" signals
**What:** Correlate review activity against *outcomes*, not just
volume/tone in isolation. Candidates:
- **Rework correlation**: did a critical/negative comment's timestamp
  precede a later commit that touched the same file/line range (would
  need commit-level diff data beyond what's fetched today — a real new
  API surface, see Open questions)?
- **Resolution tracking**: ratio of comments that got a reply/were
  marked resolved (Bitbucket's inline comments have a `resolved` field
  in some API versions) versus left hanging.
- **Review latency vs PR size**: does turnaround scale with LOC, or is
  it flat regardless of change size (a process-health question, not a
  people one)?

**Design sketch:** Deliberately vaguer than earlier phases — this is
the genuinely open-ended part of the roadmap and shouldn't be scoped in
detail until Phases 1–4 are built and there's a real sample of output
to validate against. Rework correlation in particular needs commit
history data this tool doesn't fetch today (PR comments/diffstat are
scoped to the PR's final diff, not its commit-by-commit history) —
likely a 🔴 item on its own.

**Effort:** 🔴 large (open scope, likely new API surface for commit
history) — **do not start this phase until Phases 1–4 are built and
validated**; it's included here only so the roadmap has an answer when
asked "what's next after sentiment".

**Open questions:** Is commit-level history fetching (needed for rework
correlation) worth the added API cost and complexity, or is "time
between last critical comment and merge" a good-enough proxy that
avoids needing it at all? Recommend the proxy first.

---

### Phase 6 — Output integration
**What:** Surface Phases 1–4's metrics in the existing output formats,
following the project's established opt-in-column convention
(`--file-details`, `--line-stats` both add columns only when their flag
is set).

**Design sketch:**
- New optional columns on `pr` rows: `comment_count`,
  `distinct_reviewers`, `time_to_first_comment`, `time_to_first_approval`,
  `sentiment_score`/`sentiment_category` (whichever Phase 4 tier is
  chosen) — all `None`/absent unless `--review-comments` (and
  `--sentiment`, if separately gated) is passed, same backward-compatible
  pattern as every prior additive column in `ROADMAP.md` §8's
  cross-cutting notes.
- Given the number of new columns, consider a **dedicated "Review
  Health" sheet/section** in XLSX/HTML output rather than widening the
  already-busy main LOC table — same reasoning that led the XLSX
  Delivered-Summary charts to live on their own sheet rather than
  crowd the per-PR table (see `ROADMAP.md` §5.3).
- CSV/JSON: new columns/keys are additive, so no format break for
  existing consumers (`ROADMAP.md` §8's backward-compatibility note
  applies unchanged here).

**Effort:** 🟡 medium — touches every emitter (table/CSV/JSON/XLSX),
but it's "more columns on an existing row shape," not a new output
format.

---

## 3. Architecture summary (how this plugs into the existing codebase)

| Layer | Existing precedent | New piece |
|---|---|---|
| Fetch (I/O) | `fetch_diffstats`/`fetch_line_stats` (`src/fetch.rs`), `BitbucketClient::fetch_diffstat_entries`/`fetch_pr_diff` (`src/bitbucket/prs.rs`) | `fetch_pr_comments`/`fetch_pr_activity` in `bitbucket/prs.rs`; a `fetch_comments`-equivalent to `fetch_line_stats` in `fetch.rs` wiring it into the concurrent per-PR fetch pool |
| Cache | `CacheEntry::V2 { v, files, line_stats }` (`src/cache.rs`) | Add `comments: Option<Vec<CommentEntry>>` (and optionally `activity`) to the same struct, same additive-field precedent `line_stats` set |
| Pure analysis | `summarize.rs` (diffstat → `Stats`) | New `review_stats.rs`/`review_stats.py`: `Vec<CommentEntry> -> CommentStats`, independently unit-testable without HTTP mocking |
| Sentiment (Phase 4 only) | *(no precedent — genuinely new)* | A small trait/interface (`trait SentimentClassifier { fn classify(&self, text: &str) -> SentimentResult; }` or Python equivalent) so Tier A/B/C are swappable; Python-only initially (see Phase 4 design sketch) |
| CLI flag | `--line-stats`, `--file-details` (`src/cli.rs`) | New `--review-comments` (Phase 1–3) and `--sentiment` (Phase 4, likely requiring `--review-comments` as a prerequisite) |
| Output | Opt-in columns per `ROADMAP.md` §8 | New columns on `pr` rows; possible new XLSX/HTML "Review Health" sheet (Phase 6) |

---

## 4. Compliance / sensitivity considerations (read before implementing Phase 4–5)

- **Proprietary code in comment text.** PR comments routinely quote or
  reference proprietary source code (variable names, logic snippets,
  file paths). Any Tier C (external LLM) approach must go through
  whatever KPIT data-handling approval process applies before any
  comment text is sent off-premises — do not treat this as a mere
  implementation detail.
- **Individual-level profiling is sensitive.** "Reviewer X's comments
  skew negative" or "Author Y rarely addresses feedback" edges into
  HR-adjacent territory even if unintentional. Default all sentiment
  aggregates to **repo/team level**; if per-person breakdowns are ever
  requested, treat that as a distinct, explicitly-approved feature
  decision, not an automatic byproduct of having the per-comment data
  available.
- **ASPICE/ISO 26262 angle (where this *is* legitimately useful):**
  "was this PR reviewed at all" (Phase 2's rubber-stamp flag) and
  "how long did review take" (Phase 3, dovetailing with `ROADMAP.md`
  §1.3) are defensible process-traceability metrics in a safety context
  — reviewers are an ASPICE-mandated control, and evidence that review
  actually happened is a legitimate audit artifact. Frame Phases 1–3 as
  process-compliance tooling; keep Phase 4 (sentiment) and Phase 5
  framed as a separate, more exploratory process-health signal, not
  compliance evidence.

---

## 5. Effort summary

| Phase | Feature | Effort | New API calls? | New dependency? |
|---|---|---|---|---|
| 1 | Fetch + cache comments/activity | 🟢 | Yes (1–2 per PR, opt-in) | No |
| 2 | Volume & engagement metrics | 🟢 | No (reuses Phase 1 fetch) | No |
| 3 | Timing metrics (+ ties into `ROADMAP.md` §1.3) | 🟡 | No (reuses Phase 1 fetch) | No |
| 4 | Sentiment analysis (Tier A) | 🟡 | No (reuses Phase 1 fetch) | Yes (lexicon library) |
| 4 | Sentiment analysis (Tier B/C) | 🔴 | Maybe (Tier C only, if external) | Yes (heavy: ML runtime, or compliance-gated API) |
| 5 | Review-effectiveness correlation | 🔴 | Likely yes (commit history) | Unclear — needs scoping after 1–4 ship |
| 6 | Output integration | 🟡 | No | No |

---

## 6. Suggested order and the one decision that gates everything

1. **Phase 1** (fetch + cache) — no decisions needed, purely additive,
   start here regardless of what's decided below.
2. **Phase 2** (volume/engagement) — ships useful signal (rubber-stamp
   detection alone is valuable) before any NLP work starts.
3. **Phase 3** (timing) — do together with `ROADMAP.md` §1.3 rather
   than as two separate efforts.
4. **Decision point:** which sentiment tier (§Phase 4 table) to start
   with — this is the one open question that should be answered
   explicitly (via `AskUserQuestion` or direct instruction) before any
   Phase 4 code is written, since it determines a new dependency and,
   for Tier C, a compliance conversation that has its own lead time.
5. **Phase 4** (sentiment, chosen tier) — validate accuracy against a
   real sample of this org's PR comments before trusting the numbers in
   a report.
6. **Phase 6** (output integration) — fold in alongside or immediately
   after whichever of Phases 2–4 are complete; don't wait for every
   phase to land before surfacing *anything*.
7. **Phase 5** (effectiveness correlation) — explicitly deferred until
   1–4 are built and validated; revisit scope at that point rather than
   designing it now.

---

## 7. Running periodically as a standalone add-on module

**Short answer: yes, and it should be built this way from the start** —
not bolted onto the existing single-shot `bb_loc_report` run as an
afterthought. The LOC report and review-sentiment analysis have
genuinely different operating rhythms: the LOC report is typically run
on demand for a specific since/until window and overwrites one output
file; review-sentiment data is more valuable **accumulated over time**
("how did review health trend over the last two quarters"), which
argues for a different output model, not just a different flag.

This section is deliberately more opinionated than the rest of this
document about *how* to build for periodic/unattended execution,
because getting the fetch-idempotency and output-accumulation decisions
right from Phase 1 avoids a painful rework later — these two decisions
are structural, not additive, unlike everything else in this roadmap.

### 7.1 Entry point: reuse the core as a library, don't duplicate it
- **Rust:** add this as a **subcommand** on the existing binary (clap
  supports derive-based subcommands) rather than a second binary target
  — e.g. `bb_loc_report review-sentiment --config ... --store
  reviews.db`. This keeps one binary to build/distribute/version and
  reuses `config.rs`/`cache.rs`/`bitbucket/` as-is. Only split into a
  genuinely separate binary if a later sentiment tier (B/C) pulls in a
  dependency heavy or slow enough to make it worth *not* bundling into
  every install of the base LOC-report tool (unlikely for Tier A).
- **Python:** a new `bb_loc_report.review` submodule with its own
  console-script entry point (`bb-review-sentiment =
  "bb_loc_report.review:main"` in `pyproject.toml`, alongside the
  existing `bb-loc-report` entry), and its sentiment dependency
  (`vaderSentiment` or whatever Tier A lands on) declared as a new
  **optional extra** (`[project.optional-dependencies] sentiment =
  [...]`) — mirrors how `xlsx` is already an optional extra today, so
  installing the base package for routine LOC reports never pulls in
  NLP dependencies unless this module is explicitly requested.
- Either way, this module is a **consumer** of the existing
  fetch/cache/config layers (`BitbucketClient`, `load_config`,
  `load_cache`/`save_cache`), not a fork of them — no duplicated auth or
  pagination logic.

### 7.2 Fetching must become incremental, not "re-scan everything"
This is the one correctness trap specific to running periodically: the
existing cache treats a merged PR's diffstat as **immutable** (correct —
merged code doesn't change), but **comments are not immutable after
merge** — a reviewer can leave a late note, or someone can reply to a
closed PR days later. A naive "skip PRs already in the cache" rule
(fine for diffstats) would silently miss that late activity on every
subsequent scheduled run.

- **Recommended:** track a `comments_fetched_through: DateTime` per PR
  in the cache entry (not just a boolean). On each run, treat a PR as
  needing a comment re-fetch if the PR's `updated_on` (already read
  today from the cheap PR-list response, no extra call) is newer than
  that stored timestamp — reusing the same "is there new activity"
  signal the tool already reads, just applied to "needs a comment
  re-check" instead of "needs scanning at all."
- **Simpler fallback if that's too much bookkeeping for a first cut:**
  always re-fetch comments (not diffstats) for any PR whose
  `updated_on` falls within a trailing window (e.g. last N days)
  regardless of merge state. Bounded re-fetch cost, correctness over
  cleverness — a reasonable Phase 1 starting point, with the
  timestamp-tracked version as a later refinement once the module is
  proven out.
- Either approach is **idempotent by construction**: re-fetching and
  re-caching a PR's comment list just overwrites that PR's cache entry
  with current data. The output layer (next section) is what has to
  avoid double-counting across runs, not the fetch layer.

### 7.3 Output needs to accumulate, not overwrite
The existing tool's mental model — `--outfile report.xlsx` regenerates
one snapshot, fully replacing the previous file — is wrong for a
periodic job whose whole value is trend-over-time. Recommended shape:

- **An accumulating store, written by the fetch/scan step**, keyed by
  PR id with an upsert (not append-and-dedup-later): a single-file
  SQLite database is the pragmatic choice here — `rusqlite` is a small,
  well-established Rust dependency; Python's `sqlite3` needs **no new
  dependency at all** (stdlib). `INSERT OR REPLACE` keyed by
  `(workspace, repo, pr_id)` makes re-running the fetch step for an
  already-seen PR a correct no-op/update rather than a duplicate row —
  far simpler to reason about than hand-rolled CSV/JSONL append +
  dedup.
- **A separate, read-only reporting step** that queries the
  accumulated store to produce the human-facing output (XLSX/HTML/
  Markdown summary, trend charts over time) — decoupled from the fetch
  step's cadence. This also means fetch and report don't have to run on
  the same schedule (e.g. fetch hourly to stay cheap/incremental,
  report weekly) if that's ever useful, though they can just as well
  run back-to-back in one invocation for a simpler first cut.
- This is a bigger architectural fork than anything else in this
  document — flagged explicitly rather than drifted into. See the open
  question below before Phase 1 code is written for this module.

### 7.4 Scheduling itself is an ops decision, not a code one
The module only needs to be **safe to run unattended and repeatedly**;
it doesn't need to know *how* it's triggered. Concretely that means,
all of which the existing tool already does or trivially extends:
- No interactive prompts anywhere in this path.
- Meaningful exit codes on failure (already true — `anyhow::Result`/
  `sys.exit(1)` propagate) so a scheduler can alert.
- Safe to re-run if a scheduled run is skipped, retried, or doubled up
  (covered by §7.2/§7.3's idempotency).
- `BB_API_TOKEN` (and, if Tier C sentiment is ever used, an LLM API
  key) needs to come from whatever secret store the chosen scheduler
  uses (a protected `.env` for cron, a CI secret variable, etc.) — no
  code change, just a rollout prerequisite worth naming explicitly.

The actual trigger — `cron`/Windows Task Scheduler on a long-lived
host, a scheduled Bitbucket Pipeline, a Jenkins cron trigger — is
equally valid from the tool's point of view; pick whichever matches
where this will actually run and document one concrete example once
that's known, rather than building speculative scheduling
infrastructure now.

**Open questions (decide before Phase 1 code lands for this module,
since §7.2/§7.3 are structural, not additive):**
1. Subcommand-on-existing-binary vs. a fully separate module/binary —
   leaning subcommand (§7.1), but confirm before scaffolding.
2. Accumulating SQLite store vs. staying with flat-file output and
   solving trends some other way (e.g. one timestamped file per run,
   diffed externally) — leaning SQLite (§7.3) for the upsert semantics,
   but this is the single biggest architecture call in this whole
   document and should be made deliberately, not by default.
3. What schedules this, in practice, in KPIT's actual environment
   (cron on a VM? a CI scheduled pipeline? something else?) — doesn't
   block writing the code, but affects how deployment is documented.

---

## 8. Cross-references

- Ties into [`ROADMAP.md` §1.3](./ROADMAP.md) (review turnaround) —
  implement together, don't duplicate the "average vs median" design
  decision in two places.
- Follows the additive/backward-compatible output convention from
  [`ROADMAP.md` §8](./ROADMAP.md) (cross-cutting notes) — every new
  column here is opt-in and absent unless its flag is set.
- Follows the cache-schema-extension precedent set by `line_stats` in
  [`src/cache.rs`](./src/cache.rs) / [`python/bb_loc_report/cache.py`](./python/bb_loc_report/cache.py)
  — no cache version bump needed, just new optional fields — **with one
  exception**: §7.2 notes that unlike diffstats, comments aren't
  immutable once a PR is merged, so the simple "present in cache = never
  re-fetch" rule from `cached_files`/`cached_line_stats` needs a
  freshness check added on top for this data specifically, not reused
  verbatim.
- §7 (periodic execution) is the one place in this document that
  proposes a genuinely new architectural piece (an accumulating SQLite
  store) rather than an additive extension of something that exists
  today — read it before scaffolding Phase 1's cache/fetch code, since
  the fetch-freshness design (§7.2) affects the `CommentEntry`/cache
  shape introduced back in Phase 1 (§2).
