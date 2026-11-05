-- Phase 9 (DASHBOARD_DESIGN.md §10): adds the PR's true creation
-- timestamp, needed to bucket "opened" counts by creation month rather
-- than by scan/last-activity time (see store::monthly_trends). ANSI-
-- portable (no SQLite-only pragma), consistent with 0001_init.sql.
-- Existing rows (from before this column existed) get '' , same
-- "DEFAULT ''" placeholder convention already used for optional TEXT
-- columns in this schema; they're simply excluded from monthly_trends'
-- bucketing (see its WHERE created_on != '') until the next refresh
-- repopulates them with a real value.
ALTER TABLE prs ADD COLUMN created_on TEXT NOT NULL DEFAULT '';
