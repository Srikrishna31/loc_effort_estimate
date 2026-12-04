//! `PrState` (the two terminal PR states this tool tracks) and `MatchedPr`
//! (one matched PR awaiting a diffstat), shared by the scan/fetch/stats/
//! row-builder modules.

/// Bitbucket Cloud reports a PR's `state` as one of `OPEN`, `MERGED`,
/// `DECLINED`, `SUPERSEDED`. This tool tracks the two terminal-with-code-
/// change states (`MERGED` and `DECLINED`, surfaced to users as "closed")
/// for the main Report table, plus `OPEN` (still in progress) for the
/// separate, optional "Open/WIP PRs" table (see `open_rows.rs`) -- scanned
/// in its own pass (`scan::match_open_prs_in_repo`) and never mixed into
/// the merged+closed `results`/`pr_details` the main Report table is built
/// from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PrState {
    Merged,
    Closed,
    Open,
}

impl PrState {
    /// An empty post-merge comparison does not establish that the PR
    /// originally changed nothing: Bitbucket can resolve it against refs
    /// that no longer describe the reviewed change.
    pub(crate) fn missing_merged_diff(state: &str, diff: &str) -> bool {
        state == Self::Merged.as_str() && diff.trim().is_empty()
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            PrState::Merged => "merged",
            PrState::Closed => "closed",
            PrState::Open => "open",
        }
    }

    /// Sort key so merged PRs always list before closed ones within a
    /// user/repo, as requested: 0 sorts first. `Open` never actually
    /// shares a sort with `Merged`/`Closed` (its PRs live in a wholly
    /// separate scan pass), but needs a rank for exhaustiveness.
    pub(crate) fn sort_rank(self) -> u8 {
        match self {
            PrState::Merged => 0,
            PrState::Closed => 1,
            PrState::Open => 2,
        }
    }
}

/// A PR's identity and timeline, as known straight from the PR-list
/// response (avoids a second round trip for title/date).
#[derive(Clone)]
pub(crate) struct PrMeta {
    pub(crate) author_uuid: String,
    pub(crate) pr_id: u64,
    pub(crate) title: String,
    pub(crate) merged_on: String,
    /// The PR's true creation timestamp (Bitbucket's `created_on`), as
    /// opposed to `merged_on` above (which is actually `updated_on` --
    /// a merge-time *proxy*, see `scan::match_prs_in_repo`). Added
    /// specifically for monthly opened/merged trend reporting (see
    /// `DASHBOARD_DESIGN.md` §10 phase 9); unused elsewhere.
    pub(crate) created_on: String,
    pub(crate) state: PrState,
}

/// The two commit hashes a matched PR comes with for free (no extra API
/// call), used only by the churn/weighted-loc fetch paths -- everything
/// else only ever needs `PrMeta`.
#[derive(Clone)]
pub(crate) struct CommitRefs {
    /// The PR's `destination.commit.hash` from the list response -- the
    /// commit the destination branch pointed to when the PR was raised,
    /// i.e. the base/"pre-PR" commit the diff is computed against. Used
    /// by `churn_stats`/`fetch::fetch_file_churn_sizes` as the ref to
    /// fetch a changed file's pre-PR content from (`GET
    /// /repositories/{ws}/{repo}/src/{commit}/{path}`) when computing
    /// High-Churn Files' denominator. Empty string if Bitbucket ever
    /// omits it (defensive default, same convention as `PrMeta`'s
    /// `title`/`created_on`).
    pub(crate) dest_commit_hash: String,
    /// The PR's `source.commit.hash` from the list response -- the
    /// commit the source branch pointed to when the PR was raised, i.e.
    /// the tip `fetch_pr_diff`'s direct two-dot diff is computed from.
    /// Used only for `--weighted-loc`'s `ComparisonIdentity` provenance
    /// (`weighted_loc::DiffAnalysisInput::source_commit_hash`), never for
    /// fetching anything itself. Empty string if Bitbucket ever omits it
    /// (defensive default, same convention as `dest_commit_hash` above).
    pub(crate) source_commit_hash: String,
}

/// A matched PR (merged or closed) awaiting a diffstat.
#[derive(Clone)]
pub(crate) struct MatchedPr {
    pub(crate) meta: PrMeta,
    pub(crate) commits: CommitRefs,
}

/// Bitbucket Cloud's web (not API) URL for a pull request, so a reader can
/// click straight through to it from the report.
pub(crate) fn pr_url(workspace: &str, repo: &str, pr_id: u64) -> String {
    format!("https://bitbucket.org/{workspace}/{repo}/pull-requests/{pr_id}")
}
