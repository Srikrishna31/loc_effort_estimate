-- Phase 7 Tier-1 (dynamic-weight-adjustment follow-up): persists each
-- PR's weighted-loc scoring result (JSON-serialized rows::WeightedLocInfo,
-- see store::PrScanStats::weighted_loc_json) now that dashboard::refresh
-- actually computes it (previously CLI-report-only). NULL for every row
-- written before this column existed, and for any PR whose score came
-- back "unavailable" -- both cases already handled as a plain absent
-- value, same "DEFAULT ''"-free optional-TEXT convention as the other
-- nullable columns in this schema (status_text/status_color/remarks).
ALTER TABLE prs ADD COLUMN weighted_loc_json TEXT;
