//! `GET /api/module-summary` (`DASHBOARD_PARITY_PLAN.md`'s Module Summary
//! gap, resolved as "live re-fetch per request" -- §1/§3: Phase 0 found no
//! per-file table in any dashboard migration, and `sync.rs`/`refresh.rs`
//! never persist a PR's `DiffstatFile`s, so there is nothing in SQLite to
//! build a module breakdown from. This re-fetches every merged/closed
//! PR's diffstat straight from Bitbucket on every request instead of
//! adding a new table -- the accepted cost is per-request latency/API
//! calls, same trade-off the plan's doc records.
//!
//! Builds on the exact same aggregation the static report's Module
//! Summary section uses (`module_stats::build_module_rows`), just fed
//! live-fetched `PrDetail`s instead of a completed scan's `pr_details`
//! map. Everything else about a `PrDetail` (title/dates/commit hashes/
//! line-stats/weighted-loc) is irrelevant to module classification, so
//! those fields are left at empty/`None` placeholders (see
//! `to_pr_detail`) -- `build_module_rows` only ever reads `pr.state` and
//! `pr.files`.
use std::collections::HashMap;
use std::sync::mpsc;

use anyhow::{Context, Result};
use threadpool::ThreadPool;

use crate::bitbucket::BitbucketClient;
use crate::config::ModuleRule;
use crate::filters::build_module_matchers;
use crate::module_stats::build_module_rows;
use crate::pr_state::PrState;
use crate::rows::Row;
use crate::stats::{LineDelta, PrDetail};

/// Just enough of a tracked PR's identity for a live diffstat re-fetch
/// plus `build_module_rows`'s `PrState` branch -- everything else about
/// the PR is irrelevant here.
pub(crate) struct PrRef {
    pub(crate) repo: String,
    pub(crate) pr_id: u64,
    pub(crate) state: PrState,
}

/// A minimal `PrDetail` carrying only what `build_module_rows` reads
/// (`id`, `state`, `files`) -- every other field is a placeholder, never
/// read by that function.
fn placeholder_pr_detail(pr_id: u64, state: PrState, files: Vec<crate::bitbucket::DiffstatFile>) -> PrDetail {
    PrDetail {
        id: pr_id,
        title: String::new(),
        merged_on: String::new(),
        created_on: String::new(),
        state,
        dest_commit_hash: String::new(),
        source_commit_hash: String::new(),
        url: String::new(),
        total: LineDelta::default(),
        new: LineDelta::default(),
        modified: LineDelta::default(),
        test: LineDelta::default(),
        production: LineDelta::default(),
        files,
        line_stats: None,
        weighted_loc: None,
    }
}

/// Fetches every PR in `prs`'s diffstat concurrently (`ThreadPool`, same
/// fan-out shape `fetch::fetch_weighted_loc_snapshots` uses across one
/// PR's files, here across whole PRs instead), classifies each changed
/// file into its configured module, and folds the result through
/// `module_stats::build_module_rows`. Blocking throughout
/// (`BitbucketClient` is `reqwest::blocking`) -- callers on an async
/// handler must run this inside `spawn_blocking`, same convention as
/// `rescan::rescan_blocking`.
///
/// Returns `Ok(Vec::new())` with no Bitbucket calls at all when
/// `modules` is empty (`modules:` wasn't configured) or `prs` is empty --
/// same "fully opt-in" short-circuit `build_module_rows` itself already
/// has, just applied before the network round trip rather than after.
pub(crate) fn fetch_module_summary_rows_blocking(
    client: &BitbucketClient,
    workspace: &str,
    modules: Option<&[ModuleRule]>,
    prs: &[PrRef],
) -> Result<Vec<Row>> {
    let matchers = build_module_matchers(modules)?;
    if matchers.is_empty() || prs.is_empty() {
        return Ok(Vec::new());
    }

    let pool = ThreadPool::new(crate::fetch::MAX_WORKERS);
    let (tx, rx) = mpsc::channel();
    for pr in prs {
        let client = client.clone();
        let workspace = workspace.to_string();
        let repo = pr.repo.clone();
        let pr_id = pr.pr_id;
        let state = pr.state;
        let tx = tx.clone();
        pool.execute(move || {
            let result = client.fetch_diffstat_entries(&workspace, &repo, pr_id);
            let _ = tx.send((repo, pr_id, state, result));
        });
    }
    drop(tx);

    let mut by_repo: HashMap<String, Vec<PrDetail>> = HashMap::new();
    for (repo, pr_id, state, result) in rx {
        let files = result
            .with_context(|| format!("fetching diffstat for {workspace}/{repo}/{pr_id}"))?;
        by_repo
            .entry(repo)
            .or_default()
            .push(placeholder_pr_detail(pr_id, state, files));
    }

    let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
    pr_details.insert(workspace.to_string(), by_repo);

    Ok(build_module_rows(&pr_details, &matchers))
}
