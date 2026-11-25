-- Phase 7 Tier 2 (ELM_FRONTEND_IMPLEMENTATION_PLAN.md Phase 7 task 2):
-- one row per PR, holding the already-fetched diff text + pre-PR file
-- snapshots a Tier-2 rescan needs to re-run `score_pr_diff` under a
-- different `EffortWeights` without a fresh Bitbucket round-trip every
-- time a reviewer nudges a slider -- see dashboard::raw_hunk_cache's own
-- module doc for the full invalidation story (compared against `prs`.
-- source_commit_hash/dest_commit_hash, not re-fetched to check staleness).
--
-- No eviction policy yet (known, explicitly-flagged gap -- Phase 7 Tier 2
-- design decision: "exact threshold to be set once this table is
-- populated with real data"); this table only ever grows for now.
CREATE TABLE raw_hunk_cache (
    workspace TEXT NOT NULL,
    repo TEXT NOT NULL,
    pr_id INTEGER NOT NULL,
    source_commit_hash TEXT NOT NULL,
    dest_commit_hash TEXT NOT NULL,
    diff_text TEXT NOT NULL,
    original_snapshots_json TEXT NOT NULL,
    cached_at TEXT NOT NULL,
    PRIMARY KEY (workspace, repo, pr_id)
);
