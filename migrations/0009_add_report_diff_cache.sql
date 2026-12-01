-- Source-free line coordinates and significant-token counts used by the
-- hosted report. One version per PR; the fingerprint must match the scan.
CREATE TABLE report_diff_cache (
  workspace   TEXT NOT NULL,
  repo        TEXT NOT NULL,
  pr_id       BIGINT NOT NULL,
  fingerprint TEXT NOT NULL,
  files_json  TEXT NOT NULL,
  PRIMARY KEY (workspace, repo, pr_id)
);
