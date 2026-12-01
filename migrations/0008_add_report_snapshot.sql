-- Last successful full scan for each dashboard workspace. This is
-- published in the same transaction as the editable board's PR projection.
CREATE TABLE report_snapshots (
  workspace    TEXT PRIMARY KEY NOT NULL,
  payload_json TEXT NOT NULL
);
