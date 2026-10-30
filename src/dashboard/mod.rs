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
//! Phase 3 (`server`): a read-only `axum` server (`bb_loc_report
//! dashboard`) over the same store -- `GET /` (HTML) and `GET /api/prs`
//! (JSON), both state-filterable. Doesn't scan Bitbucket itself; the
//! database is populated separately via `--dashboard-db` (phase 2) until
//! phase 5 adds an in-app refresh button.
//!
//! `store::upsert_override` has no caller yet outside its own tests --
//! that's phase 4 (editable overrides, needs the HTTP `PATCH` endpoint).
//! Remove this `allow` once that wiring lands.
#![allow(dead_code)]

pub mod server;
pub mod store;
pub mod sync;
