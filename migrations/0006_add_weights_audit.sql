-- Phase 7 Tier 2 (ELM_FRONTEND_IMPLEMENTATION_PLAN.md decision 13 /
-- "save as defaults"): an append-only audit trail of every time a
-- reviewer's edited EffortWeights got written back into the project's
-- config.yml `effort_weights:` block via the surgical YAML patch
-- (dashboard::weights_patch), alongside who did it (`updated_by`, same
-- `X-Forwarded-User` convention as `pr_overrides.updated_by` --
-- DASHBOARD_DEPLOYMENT.md §5b) and the full weights payload actually
-- applied, so a later "who changed this and when" question never
-- requires digging through the config.yml file's own git history.
-- Never updated in place, never deleted from -- a confirmation-gated
-- write adds exactly one row.
--
-- `(workspace, updated_at)` is the natural key (no surrogate
-- AUTOINCREMENT id, same portability-to-Postgres rationale as
-- `prs`/`pr_overrides` -- store.rs's module doc): `updated_at` is an
-- RFC 3339 timestamp with sub-second precision (`chrono::Utc::now()`),
-- unique enough in practice that two saves for the same workspace in
-- the same instant is not a real-world case worth guarding against here.
CREATE TABLE weights_audit (
    workspace TEXT NOT NULL,
    updated_by TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    weights_json TEXT NOT NULL,
    PRIMARY KEY (workspace, updated_at)
);
