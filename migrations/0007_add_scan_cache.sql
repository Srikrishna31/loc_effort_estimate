-- Durable checkpoints for the CLI and dashboard's shared scan pipeline.
-- This is derived scan data, distinct from raw_hunk_cache (Tier-2 inputs)
-- and prs (dashboard read model).
CREATE TABLE scan_cache (
    workspace TEXT NOT NULL,
    cache_key TEXT NOT NULL,
    entry_json TEXT NOT NULL,
    PRIMARY KEY (workspace, cache_key)
);
