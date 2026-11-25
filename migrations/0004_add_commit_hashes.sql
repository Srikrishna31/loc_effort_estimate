-- Phase 7 Tier 2 (ELM_FRONTEND_IMPLEMENTATION_PLAN.md Phase 7 task 2):
-- persists each PR's current source/dest commit hash (rows::PrIdentity's
-- new fields, themselves carried through from stats::PrDetail /
-- pr_state::MatchedPr) so the raw-hunk cache (dashboard::raw_hunk_cache)
-- has something to validate a cached diff/snapshot payload against
-- without an extra Bitbucket call -- see that module's doc comment.
-- `DEFAULT ''` (not nullable) matches every row written before this
-- column existed: an empty hash never matches a real one, so an old row
-- behaves exactly like a cache miss on its first Tier-2 rescan, not a
-- crash.
ALTER TABLE prs ADD COLUMN source_commit_hash TEXT NOT NULL DEFAULT '';
ALTER TABLE prs ADD COLUMN dest_commit_hash TEXT NOT NULL DEFAULT '';
