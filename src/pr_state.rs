//! `PrState` (the two terminal PR states this tool tracks) and `MatchedPr`
//! (one matched PR awaiting a diffstat), shared by the scan/fetch/stats/
//! row-builder modules.

/// Bitbucket Cloud reports a PR's `state` as one of `OPEN`, `MERGED`,
/// `DECLINED`, `SUPERSEDED`. This tool tracks the two terminal-with-code-
/// change states: `MERGED` and `DECLINED` (surfaced to users as "closed").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PrState {
    Merged,
    Closed,
}

impl PrState {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            PrState::Merged => "merged",
            PrState::Closed => "closed",
        }
    }

    /// Sort key so merged PRs always list before closed ones within a
    /// user/repo, as requested: 0 sorts first.
    pub(crate) fn sort_rank(self) -> u8 {
        match self {
            PrState::Merged => 0,
            PrState::Closed => 1,
        }
    }
}

/// A matched PR (merged or closed) awaiting a diffstat, with the data
/// already known from the PR-list response (avoids a second round trip for
/// title/date).
#[derive(Clone)]
pub(crate) struct MatchedPr {
    pub(crate) author_uuid: String,
    pub(crate) pr_id: u64,
    pub(crate) title: String,
    pub(crate) merged_on: String,
    pub(crate) state: PrState,
}

/// Bitbucket Cloud's web (not API) URL for a pull request, so a reader can
/// click straight through to it from the report.
pub(crate) fn pr_url(workspace: &str, repo: &str, pr_id: u64) -> String {
    format!("https://bitbucket.org/{workspace}/{repo}/pull-requests/{pr_id}")
}
