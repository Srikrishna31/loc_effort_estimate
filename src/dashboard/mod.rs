//! On-demand PR tracking dashboard (see `DASHBOARD_DESIGN.md`). Entirely
//! gated behind the `dashboard` Cargo feature so the plain CLI build never
//! pulls in `sqlx`/`tokio` (§5) -- `main.rs` only references this module
//! under `#[cfg(feature = "dashboard")]`.
//!
//! Phase 1 (`store`): the persistence layer -- schema migrations, an
//! upsert for freshly scanned PR data, an upsert for user-entered
//! overrides, and the merge-on-read join query.
//!
//! Phase 2 (`sync`): feeds already-scanned `Row`s into `store::replace_prs`
//! behind a plain CLI flag (`--dashboard-db`), proving the join/merge-on-
//! read logic against real scan data.
//!
//! Phase 3 (`server`): an `axum` server (`bb_loc_report dashboard`) over
//! the same store -- `GET /` (HTML) and `GET /api/prs` (JSON), both
//! state-filterable.
//!
//! Phase 4 (`server::patch_pr`): `PATCH /api/prs/{workspace}/{repo}/
//! {pr_id}` edits one PR's `status_text`/`status_color`/`remarks`
//! override via `store::upsert_override`, plus a small vanilla-JS sprinkle
//! in the `GET /` HTML (§7) so each row is directly editable.
//!
//! Phase 5 (`refresh`): `POST /api/scan` re-runs the existing blocking
//! scan pipeline on a `spawn_blocking` thread and writes the result into
//! the store via `sync::publish_scan`, guarded by `refresh::
//! ScanHandle`'s in-process "scan in progress" flag (§5) so a second
//! click mid-scan is rejected instead of racing the DB with two
//! concurrent writers; `GET /api/scan/status` polls the same handle.
//!
//! Phase 9 (`server`'s `/trends` routes, `xlsx_export`): time-bucketed
//! trend reporting (`ROADMAP.md` §1.2/§1.2.1) -- monthly opened/merged PR
//! counts and per-user weekly/monthly LOC velocity, the latter also
//! downloadable as a pivot-shaped `.xlsx` (`xlsx_export::
//! write_loc_trends_xlsx`).
//!
//! Phase 7 Tier 2 (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`): `raw_hunk_cache`
//! caches each PR's already-fetched diff text/pre-PR snapshots so a `POST
//! /api/rescan` (`rescan`) can re-run the real Rust scorer under a
//! reviewer-adjusted `EffortWeights` without re-fetching from Bitbucket on
//! every weight tweak -- only on the first rescan for a PR, or after its
//! commits change.

pub(crate) mod module_summary;
pub(crate) mod raw_hunk_cache;
pub mod refresh;
mod report_diff;
pub(crate) mod rescan;
pub mod server;
pub mod store;
pub mod sync;
pub(crate) mod weights_patch;
pub mod xlsx_export;
