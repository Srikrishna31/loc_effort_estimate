//! On-demand PR tracking dashboard (see `DASHBOARD_DESIGN.md`). Entirely
//! gated behind the `dashboard` Cargo feature so the plain CLI build never
//! pulls in `sqlx`/`tokio` (§5) -- `main.rs` only references this module
//! under `#[cfg(feature = "dashboard")]`.
//!
//! Phase 1 (current): the persistence layer only (`store`) -- schema
//! migrations, an upsert for freshly scanned PR data, an upsert for
//! user-entered overrides, and the merge-on-read join query. No HTTP
//! server and no wiring to the real scan pipeline yet (see
//! `DASHBOARD_DESIGN.md` §10, phases 2+).
//!
//! `store`'s public items have no caller yet outside its own tests --
//! phase 2 (scan-to-store wiring) and phase 3 (the read-only `axum`
//! server) are what will actually call `connect`/`migrate`/`replace_prs`/
//! `list_prs`/`upsert_override` from real (non-test) code. Remove this
//! `allow` once that wiring lands.
#![allow(dead_code)]

pub mod store;
