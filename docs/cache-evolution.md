# From saving totals to reusing evidence

**The story:** A cache makes a report faster only if it can tell the difference between work that is reusable and work that is stale. The cache evolved from remembering a PR’s line totals to checking the identity of the input, the kind of evidence requested, and the scoring rules that produced the answer.

Unlike the [scoring algorithm](weighted-scoring-evolution.md), the cache does not have a single algorithm-version history. The `v: 2` payload format, the scoring algorithm version, and the SQLite migration history track different things. The milestones below describe behavior, not a shared version counter. See [Automatic CLI cache](../CACHE.md) for operation and storage details.

## Act 1 — Keep the evidence, not just the answer

The legacy cache stored `[added, removed]` per PR. A total was fast to reuse, but it couldn’t explain which files contributed or support a new exclusion rule. The cache moved to **unfiltered per-file diffstat**, with separate optional payloads for line classification and weighted scores. The report can apply current filters to the raw file counts without asking Bitbucket for the same diffstat again.

### Case 1 — Turn on `--line-stats` without starting over

**Scenario:** The first scan collects file counts. On the next run, the reader wants comment, source, and blank lines broken out. The existing counts are useful, but they can’t answer that new question.

**Gap → adjustment:** A hit for `files` is not a hit for `line_stats`. Fetch and classify the missing diff, then save the classification alongside the existing diffstat. Conversely, changing which paths count as tests or which files to exclude can reuse the unfiltered file counts and apply the new rules at report time. A derived *weighted score* still has to pass its own configuration check.

## Act 2 — Prove that the answer still belongs to this input

Rust’s scan cache checks **both source and destination commits**. A PR ID identifies the conversation, not an immutable comparison. Open PR details are fetched fresh; for merged and closed PRs, a changed commit pair or missing comparison identity causes a miss. Weighted summaries also need the same **scoring configuration fingerprint and algorithm version**.

### Case 2 — The PR ID stayed the same, but the comparison changed

**Regression scenario:** A cached PR still has the same repository and PR number, but Bitbucket supplies a different source or destination commit. Reusing the old counts could show the wrong set of changed files.

**Gap → adjustment:** Require the stored commit pair to match. The [cache tests](../src/cache.rs) cover changed references and legacy entries without hashes. If the comparison changes, previously computed line stats and scores aren’t carried forward as if they were still valid.

### Case 3 — #20722’s cached zero was no longer a valid answer

**Observed:** [Eve PR #20722](https://bitbucket.org/aevainc/eve/pull-requests/20722) had an empty post-merge diff. The old scorer stored `0.00 / ok`. Fetching that same comparison again would still return an empty diff, so clearing the cache alone would not have fixed the report.

**Gap → adjustment:** Version 13 changed what the scorer does with the input: it reports the score as unavailable. The algorithm-version check makes the old weighted entry a miss even when the comparison hashes still match. The version-14 move fix for [#22102](https://bitbucket.org/aevainc/eve/pull-requests/22102) uses the same mechanism: keep eligible diffstat data, but don’t reuse a score that predates one-to-many move detection.

### Case 4 — A cached headline was correct, but the sliders showed zero

**Documented failure mode:** Older weighted entries could still deserialize after new raw scoring fields were added. Their baked headline totals might be nonzero, but missing raw inputs would default to empty or zero when the report recalculated the breakdown.

**Gap → adjustment:** Versions 6–8 required rescoring to capture the raw inputs for the new controls: bucket size units, traceability counts, complexity shape, and content mix. Version 10 did the same for per-file breakdowns. A cache entry is only usable if it has enough evidence for the current report, not merely if it can be read.

## Act 3 — Save completed work, and reuse it at the right level

The CLI moved to automatic persistence. Today Rust writes `<config>.cache.sqlite` beside the config by default and can share a SQLite database with the dashboard. The standalone Rust path can import the current workspace’s legacy JSON without deleting it. Python keeps its own JSON cache and does not compute weighted scores.

### Case 5 — A fast repository finishes while a slow one is still running

**Regression scenario:** Two repositories scan concurrently. One finishes, but the process stops while the other is still running. Waiting for the whole batch to finish would lose the fast repository’s completed work.

**Gap → adjustment:** Checkpoint each repo as it finishes, without waiting for its siblings. Rust writes changed keys in a SQLite transaction, not by replacing the entire cache. [Scan tests](../src/scan/tests.rs) cover both a slower sibling and a later repository failure. Rerunning the command still checks the current PR listing; it can reuse valid payloads that were already saved. A checkpoint is not a guarantee that a report was written.

### Case 6 — Changing weights is not the same as changing the diff

**Regression scenario:** A dashboard reviewer rescores the same PR under different weights. The previous score cannot answer the new question, but the diff and baseline snapshots can.

**Gap → adjustment:** Keep raw diff inputs separate from derived scan scores. The [per-PR rescore cache](../src/dashboard/raw_hunk_cache.rs) matches commit hashes, so it can reuse the diff and snapshots under new weights without another Bitbucket call. The [hosted report diff cache](../src/dashboard/report_diff.rs) also checks the diff fingerprint before supplying file metadata for the report. That prevents evidence from one diff being shown alongside points computed from another.

## Milestones at a glance

| Milestone | What could now be reused safely |
|---|---|
| Legacy totals | The same PR’s aggregate added/removed counts, but not a different view of its files. |
| Versioned per-file payloads | Unfiltered file counts; line stats and weighted scores only when separately available and eligible. |
| Comparison and scoring identity | The same committed comparison and, for scores, the same configuration and algorithm. |
| Automatic repo checkpoints | Work already saved even if another repository is still running or subsequently fails. |
| Shared Rust SQLite storage | Scan entries across CLI and dashboard when both point at the same database. Dashboard overrides remain separate application data. |
| Separate evidence caches | Diff inputs for rescoring and fingerprint-checked file metadata for hosted reports. |

## Five-slide presentation outline

1. **Saving the answer isn’t enough.** Contrast `[added, removed]` with per-file counts, then turn on `--line-stats`.
2. **Same PR, different input.** Draw a PR ID with two different commit pairs. Ask which one the cached result belongs to.
3. **Same input, different scoring rules.** Show #20722’s cached `0.00 / ok` becoming `N/A / unavailable`, and use #22102 to show why a new move algorithm must rescore old data.
4. **Save work when it finishes.** Show a fast repo checkpointing before a slow one. On rerun, reuse the fast repo’s valid work rather than calling it “resume from repo N.”
5. **Reuse the right layer.** Show a weight change reusing the raw diff while discarding the old score. Close with: **“Reuse the evidence when it still matches. Recompute the answer when the rules change.”**
