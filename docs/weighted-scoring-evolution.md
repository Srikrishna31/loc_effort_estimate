# From counting lines to explaining change

**The story:** A large diff is not necessarily a large amount of new code, and a small diff is not necessarily a small amount of work. The Weighted Change Score evolved from pricing what was visible in a diff to showing *why* each part received its score—and when the evidence was insufficient to score it at all.

This history covers algorithm versions **1–16** for the `weighted_change_v1` model. The version is a compatibility marker, not a release count: some bumps changed how work is priced, while others changed the evidence a report needs to explain or recompute a score.

## Act 1 — A line changed is not always a line written

Version 1 started with a lexical comparison of Git diffs. It distinguished formatting, edits, moves, new content, and deletions rather than charging the same amount for every added or removed line. It used token volume, edit similarity, and a control-flow complexity multiplier to estimate the size of the visible change.

The first reality check was a file rename. A rename can show little or no line churn even when a whole file changes location. Conversely, an accompanying one-line import fix should not make the entire relocated file look new. Versions 2 and 3 made moved volume visible and priced the relocation separately from the edit.

**Takeaway:** Report how much code moved *and* what the move cost. Those numbers answer different questions.

## Act 2 — Make the score explainable and tunable

Versions 4 and 5 made Production, Test, Comment, and Doc Points explain the same Added Points headline instead of reporting a second, independent measurement. They also fixed a case where traceability-only blocks could disappear from that breakdown.

Versions 6–9 retained the evidence needed to answer “What if we use different weights?” The report could recalculate from the original bucket, content, complexity, and traceability counts instead of trying to reverse-engineer those counts from the final score. Version 10 brought the same level of explanation to individual files.

**Takeaway:** A headline score is useful only if a reader can trace it back to the changes and coefficients that produced it.

## Act 3 — Follow reused code, and say when evidence is missing

Versions 11 and 12 distinguished verified copies from verified relocations. For example, when an implementation moved to a new path and left a small forwarding header behind, the report could charge separately for the moved implementation, its adaptations, and the newly written stub.

Version 13 tackled a different failure: a successful API response is not proof that the original PR diff is available. PR #20722 opened on one source commit, but by merge time Bitbucket recorded a different source already in the destination history. The resulting comparison was empty. The report now shows `unavailable` for an empty merged-PR diff, rather than reporting a measured zero. A real diff containing only whitespace changes can still score zero. Version 13 also made artifact subtotals follow cross-PR move adjustments.

Version 14 addressed what happens when code moves from **one file into several**. The scorer can now match exact, unambiguous C-family subranges inside larger changed blocks when they land in new files. It prices those ranges once as moves and leaves the rest to ordinary scoring.

**Takeaway:** Discount reuse when the diff supports it. When it doesn’t, leave the residual charge visible—or say the score is unavailable if the comparison itself is missing.

## Case studies — What the diff hid, and what changed

### 1. Comms test renames: a small diff can move a lot of code

[Eve PR #21138](https://bitbucket.org/aevainc/eve/pull-requests/21138) renamed Comms test files and adjusted some of their contents. The report showed only **10 lines added and 24 removed** after exclusions, but recognized **2,205 moved lines**, priced at **26.38 Move Points**.

**Gap → adjustment:** The original scorer could miss a pure rename because there was no text hunk, or count only the small edit when a renamed file did have a hunk. Versions 2–3 used Git’s rename metadata to recognize the relocation and score the edited lines separately. The #21138 figures illustrate the resulting behavior; they are not a replay of the PR under version 1.

### 2. A test file disappears and comes back: the discount must reach the breakdown

[Eve PR #20732](https://bitbucket.org/aevainc/eve/pull-requests/20732) removed a 117-line test file. [PR #20927](https://bitbucket.org/aevainc/eve/pull-requests/20927) added it back. The optional cross-PR pass reported **105 moved lines** and reduced the receiving PR’s Added Points from **143.52 to 14.35**. But its Test Points still showed **143.52**, as if the discount had never happened.

**Gap → adjustment:** Version 13 made the cross-PR pass update the artifact breakdown and the raw inputs used by the report’s weight controls, at both PR and file level. The change wasn’t about increasing the move discount; it was about showing the same discount everywhere.

### 3. Math and Core reuse: not every copy is a move

[Eve PR #19128](https://bitbucket.org/aevainc/eve/pull-requests/19128) originally scored **32,933.98 Added Points**, all in `New`. The first theory was that earlier PRs deleted the code and this one restored it. [The investigation corrected that theory](../CROSS_PR_MOVE_DETECTION_PLAN.md#correction-found-once-steps-1-5-were-built-and-run-against-real-data): the code had been copied and adapted, and an old path inspected during the investigation still existed as a compatibility shim. Expanding the scan window did not produce the missing deletion match.

**Gap → adjustment:** A move detector looks for a removal paired with an addition. Reuse without that deletion needs a different source of evidence: matching the added ranges against repository history. The [historical-copy work](../COPY_FROM_UNTOUCHED_CODE_DETECTION_PLAN.md) introduced that distinction, and version 11 retained the scoring data needed to reflect verified copy discounts consistently. The original score is documented; there’s no verified post-fix score for this PR in this case study.

### 4. Two zeros that meant different things

[Eve PR #20722](https://bitbucket.org/aevainc/eve/pull-requests/20722), a Comms coverage PR, showed **`0.00 / ok`** because Bitbucket’s post-merge comparison was empty. The PR opened on a different source commit, and the original diff could not be recovered in the audit. [PR #20782](https://bitbucket.org/aevainc/eve/pull-requests/20782) also scored **`0.00 / ok`**, but its diff was available: the only change was a trailing space.

**Gap → adjustment:** Version 13 now reports an empty merged-PR comparison as **`N/A / unavailable`**. The formatting-only diff still earns **`0.00 / ok`**. Zero should mean “we saw the change and it scored zero,” not “the API gave us nothing to score.”

### 5. Traceability in test names: the rule missed where the team recorded the IDs

[Eve PR #20185](https://bitbucket.org/aevainc/eve/pull-requests/20185) changed eight requirement IDs embedded in test names and adjusted a validation script. The audit showed **2.28 Added Points and 0 Traceability Points**. The lexical score picked up the edits, but the configured regexes did not recognize `MPB_SWUnitVerTest_…`.

**Gap → adjustment:** The shipped configuration now recognizes that ID family. A regression test verifies that replacing one ID in a test name counts as **one traceability update**, not a separate removal and addition. Traceability remains a separate column; it doesn’t inflate Added Points. This was a configuration coverage gap, not a change to the traceability formula.

### 6. The ICSM file split: one old block can become several new files

[Eve PR #22102](https://bitbucket.org/aevainc/eve/pull-requests/22102) split a monolithic controller into a dispatcher and subsystem files. Version 13 looked for whole matching spans and missed the extracted ranges: the destinations largely scored as `New`, and a large replacement in the old file scored as `High`. Version 14 found exact matches inside both the source and destination blocks.

| Same diff and weights | Version 13 | Version 14 |
|---|---:|---:|
| Added Points | 22,949.73 | **15,352.85** |
| Lines recognized as moved | 0 | **3,087** |
| Move Points, included in Added Points | 0.00 | **317.04** |

That is a **33.1% reduction** in Added Points. The old controller file dropped from 6,837.95 to 3,592.07 points; `icsm_control_roi_fov_sms.c` dropped from 1,887.68 to 364.19 points, with 1,070 lines recognized as moved into it. These are single-PR scores from the same Bitbucket diff and scoring settings, without the optional cross-PR move and historical-copy passes.

**What the number does not say:** The remaining 15,352.85 points are not all newly authored code. Edited, short, or ambiguous extractions may still score as ordinary changes. Nor does the reduction mean the refactor took 33.1% less effort. The score does not measure the work of choosing boundaries, reasoning about ownership, proving behavior preservation, or coordinating review. Use recorded or explicitly estimated engineering effort separately if that is the question.

## Version-by-version reference

| Version | Change | Why it mattered |
|---|---|---|
| **1** | Introduced the token-based weighted-change model: in-place edits, move matching, complexity, artifact breakdown, and separate deletion points. | Replaced the assumption that every changed line represents the same kind of work. |
| **2** | Scored pure Git renames as moves and added raw moved-line volume. | A rename was no longer invisible just because Git emitted no text hunk. |
| **3** | Credited the untouched portion of a renamed file that also had edits. | A local touch-up no longer hid the relocation of the rest of the file. |
| **4** | Allocated each block’s already-weighted Added Points to Production, Test, Comment, and Doc. | The artifact breakdown explained the headline and respected the same discounts. |
| **5** | Kept a traceability-only block’s share in the artifact breakdown while avoiding a second Comment/Doc charge. | Fixed a case where the artifact columns did not sum back to Added Points. |
| **6** | Stored raw size units by novelty bucket and content type. | Enabled live bucket-weight adjustments without interpreting stale or missing inputs as zero. |
| **7** | Stored raw counts for changed and relocated traceability tags. | Enabled live recalculation of Traceability Points, which remain separate from Added Points. |
| **8** | Stored raw units by complexity shape and retained a content split before content weighting. | Enabled live complexity and content-factor adjustments. |
| **9** | Made the Production and Test multipliers effective again, after allocating Comment and Doc shares. | Defaults still reconcile to Added Points; custom multipliers intentionally can change that relationship. |
| **10** | Required cached scores to include per-file breakdowns. | Made it possible to trace a PR total to the files responsible for it. |
| **11** | Retained the original shape and content mix for verified copy ranges. | A copy discount could be reflected consistently in points, artifact subtotals, and what-if calculations. |
| **12** | Gave verified relocations a cheaper move rate and separated forwarding stubs from the relocated implementation. | Reuse, real adaptations, and compatibility code received different charges. |
| **13** | Made empty merged-PR comparisons unavailable and synchronized artifact breakdowns with cross-PR move adjustments. The shipped config also added test-name traceability IDs. | Distinguished missing evidence from measured zero and kept the discounted headline consistent with the breakdown. |
| **14** | Detected exact, unambiguous subrange moves into new C-family files inside the same PR. | Recognized a common refactor pattern that whole-span matching missed: one implementation split across many files. |
| **15** | Split Polyspace and CTC justifications into independently weighted categories. | Tool annotations no longer look like ordinary code or documentation, and wrapping code in a justification does not reclassify the code. |
| **16** | Matched verified relocations after separating tool justifications. | Relocation indexes now refer to the same tokens used for scoring, preventing stale indexes from aborting a scan. |

The [source version history](../src/weighted_loc/version.rs) is the authoritative record of version bumps. The version and scoring configuration fingerprint govern which cached scores can be reused. For a fair comparison across PRs or reporting periods, rescore with the same version, weights, and optional passes rather than mixing old and new reports.

## Five-slide presentation outline

1. **The problem:** Put a large refactor next to a small behavior change. Ask which one a raw line counter would call more work.
2. **A line moved is not a line written:** Use #21138 to contrast the small text diff with the 2,205 lines recognized as moved. Use #19128 if the audience asks how a copy differs from a move.
3. **The breakdown must agree with the headline:** Use #20927’s stale Test Points subtotal to show why a discount has to be reflected wherever the score is explained.
4. **Not all zeros are real zeros:** Put #20722 next to #20782. One had no reliable diff to score; the other really was a whitespace-only edit. Use #20185 as an optional example of missing classification rather than missing input.
5. **The result and the boundary:** Show #22102’s before/after numbers. Close with: **“Measure the visible change. Show the evidence. Keep engineering effort separate.”**
