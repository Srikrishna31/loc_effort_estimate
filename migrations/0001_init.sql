-- Dashboard schema (see DASHBOARD_DESIGN.md §4). ANSI-portable SQL only
-- (no AUTOINCREMENT/SQLite-only pragmas or types) so this runs unchanged
-- against sqlite:// or postgres:// -- natural composite primary keys
-- (workspace, repo, pr_id) instead of a surrogate autoincrement id avoid
-- the one usual per-backend wrinkle (AUTOINCREMENT vs SERIAL).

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
  updated_by   TEXT,                 -- SSO hook, see DASHBOARD_DESIGN.md §8; "unknown" until then
  updated_at   TEXT NOT NULL,
  PRIMARY KEY (workspace, repo, pr_id)
);
