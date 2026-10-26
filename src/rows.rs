use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RowType {
    Pr,
    File,
    Subtotal,
    Total,
    #[serde(rename = "grand_total")]
    GrandTotal,
}

/// A single output row: one matched PR, optionally one changed file within
/// that PR (only emitted with `--file-details`), a per-repo subtotal, or a
/// per-user grand total, mirroring the Python script's flat `rows` list
/// with a `row_type` discriminant.
#[derive(Debug, Clone, Serialize)]
pub struct Row {
    pub row_type: RowType,
    pub user: String,
    pub repo: String,
    pub pr_id: Option<u64>,
    pub title: Option<String>,
    pub merged_on: Option<String>,
    /// "merged" or "closed", set only on `Pr` rows (and their nested `File`
    /// rows carry it too, for filtering convenience) — `None` on
    /// subtotal/total/grand_total rows, which span both.
    pub pr_state: Option<String>,
    /// Bitbucket Cloud's web (not API) URL for the PR, set only on `Pr`
    /// rows, so a reader can click straight through from the report.
    pub pr_url: Option<String>,
    pub file_path: Option<String>,
    pub file_status: Option<String>,
    pub prs: Option<u64>,
    pub lines_added: i64,
    pub lines_removed: i64,
    pub lines_net: i64,
    /// Lines added plus lines removed (not net) — a measure of total diff
    /// volume regardless of direction.
    pub lines_total_change: i64,
    pub lines_added_new: Option<i64>,
    pub lines_removed_new: Option<i64>,
    pub lines_added_modified: Option<i64>,
    pub lines_removed_modified: Option<i64>,
    /// Lines added/removed in files matching a test-file pattern (see
    /// `filters::DEFAULT_TEST_FILE_PATTERNS`/`test_file_patterns` config),
    /// vs. everything else ("production"). Independent of, and not nested
    /// under, the New/Modified split above — both are computed from the
    /// same diffstat file list. Set on `Pr` rows and, merged-only, on
    /// subtotal/total/grand_total rows; `None` on `File` rows, matching
    /// the New/Modified split above.
    pub lines_added_test: Option<i64>,
    pub lines_removed_test: Option<i64>,
    pub lines_added_production: Option<i64>,
    pub lines_removed_production: Option<i64>,
    /// Comment/source/blank added/removed counts (--line-stats); `None`
    /// when --line-stats wasn't requested, or on `File` rows (never
    /// computed per-file, only per-PR/subtotal/total). On subtotal/total/
    /// grand_total rows these are total-effort (merged + closed) figures,
    /// matching the headline fields above.
    pub comment_lines_added: Option<i64>,
    pub comment_lines_removed: Option<i64>,
    pub source_lines_added: Option<i64>,
    pub source_lines_removed: Option<i64>,
    pub blank_lines_added: Option<i64>,
    pub blank_lines_removed: Option<i64>,
    /// On subtotal/total/grand_total rows, `prs`/`lines_added`/
    /// `lines_removed`/`lines_net`/`lines_total_change` above are total
    /// effort: merged + closed combined, so declined work is counted too.
    /// `delivered_*` breaks out the merged-only subset (code that actually
    /// shipped) and `closed_*` the closed-only subset; the two always sum
    /// to the headline. Both are `None` on `Pr`/`File` rows (see `pr_state`
    /// there instead).
    pub delivered_prs: Option<u64>,
    pub delivered_lines_added: Option<i64>,
    pub delivered_lines_removed: Option<i64>,
    pub delivered_lines_net: Option<i64>,
    pub delivered_lines_total_change: Option<i64>,
    pub closed_prs: Option<u64>,
    pub closed_lines_added: Option<i64>,
    pub closed_lines_removed: Option<i64>,
    pub closed_lines_net: Option<i64>,
    pub closed_lines_total_change: Option<i64>,
}
