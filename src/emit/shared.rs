//! Row-formatting helpers and constants shared across every renderer
//! (table/CSV/Markdown/HTML/XLSX): the main report table's header/cell
//! layout, the row-type -> CSS/fill-color mapping, the Delivered (Merged)
//! Summary table rows, and generic `Option<i64/u64>` cell formatting.
use crate::rows::{Row, RowType};

/// True if `rows` contains at least one `File` row (i.e. `--file-details`
/// was used). The main report table's "File Status" column is only ever
/// populated on `File` rows, so when this is `false` every row would show
/// an empty cell for it — noise with no meaning. Renderers use this to
/// decide whether to include the column at all.
pub(super) fn has_file_rows(rows: &[Row]) -> bool {
    rows.iter()
        .any(|r| matches!(r.identity.row_type, RowType::File))
}

/// Same as `has_file_rows`, but for the separate Open/WIP PRs table's
/// `OpenFile` rows (its own, independent `--file-details` presence check,
/// since the Report and Open/WIP PRs tables are rendered from the same
/// `rows` vector but are otherwise unrelated sections).
pub(super) fn has_open_file_rows(rows: &[Row]) -> bool {
    rows.iter()
        .any(|r| matches!(r.identity.row_type, RowType::OpenFile))
}

/// True if `rows` contains at least one row with a computed weighted
/// change score (i.e. `--weighted-loc` was used). The main report table's
/// "Weighted Change Score" columns are only ever populated on Pr/Subtotal/
/// Total/GrandTotal rows when that flag was set, so when this is `false`
/// every row would show an empty/"N/A" cell for them — noise with no
/// meaning. Renderers use this to decide whether to include the columns
/// at all, mirroring `has_file_rows`'s "File Status" gating. Open/WIP PRs
/// never score weighted-loc (see `row_builders::open_pr_row`), so callers
/// rendering that table pass `false` outright rather than calling this.
pub(super) fn has_weighted_loc_rows(rows: &[Row]) -> bool {
    rows.iter()
        .any(|r| r.weighted_loc.as_ref().is_some_and(|w| w.points_added.is_some()))
}

/// Every `Pr` row carrying a computed `weighted_loc.breakdown` (see
/// `WeightedLocInfo`'s doc): the source list for the XLSX "Weighted
/// Change Breakdown" sheet and the HTML collapsible breakdown section
/// (Phase 11's "corrected scope" -- XLSX + HTML only, see
/// `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md`). Empty whenever `--weighted-loc`
/// wasn't requested, or every covered PR's score came back `"unavailable"`
/// (no breakdown to show either way), same "no rows -> no section" rule
/// `churn_rows`'s equivalent filter in `html.rs`/`xlsx/mod.rs` already
/// follows.
pub(super) fn weighted_loc_breakdown_rows(rows: &[Row]) -> Vec<&Row> {
    rows.iter()
        .filter(|r| {
            matches!(r.identity.row_type, RowType::Pr)
                && r.weighted_loc.as_ref().is_some_and(|w| w.breakdown.is_some())
        })
        .collect()
}

/// `weighted_loc_breakdown_rows`, further split by `pr_state` -- the
/// source lists behind the "Weighted Change Breakdown" sheet/section's
/// two separate tables (merged PRs, then closed PRs), per the user's
/// request to report delivered and declined effort separately rather
/// than mixed in one table, mirroring how `delivered_*`/`closed_*`
/// already split everywhere else in this report. `state` is `"merged"`
/// or `"closed"` (`PrIdentity::pr_state`'s own values); preserves `rows`'
/// original relative order within the subset.
pub(super) fn weighted_loc_breakdown_rows_for_state<'a>(
    rows: &'a [Row],
    state: &str,
) -> Vec<&'a Row> {
    weighted_loc_breakdown_rows(rows)
        .into_iter()
        .filter(|r| r.identity.pr_state.as_deref() == Some(state))
        .collect()
}

/// Column-wise sum of `rows` -- a trailing GRAND TOTAL row, same "every
/// flat per-item table ends in one" convention as the Delivered/Module
/// Summary tables' own synthesized GRAND TOTAL entries. Takes an
/// already-filtered slice (e.g. `weighted_loc_breakdown_rows_for_state`'s
/// output) rather than re-deriving it, so the same helper sums either one
/// state's subset or (by passing `weighted_loc_breakdown_rows(rows)`
/// itself) every breakdown row at once. Computed once here so the XLSX
/// and HTML renderers can't drift apart. Returns
/// `WeightedLocBreakdown::default()` (all zeros) for an empty slice --
/// callers already skip a table/section with no rows, so this is never
/// actually rendered empty.
pub(super) fn weighted_loc_breakdown_grand_total(
    rows: &[&Row],
) -> crate::rows::WeightedLocBreakdown {
    let mut total = crate::rows::WeightedLocBreakdown::default();
    for r in rows {
        let Some(b) = r.weighted_loc.as_ref().and_then(|w| w.breakdown.as_ref()) else {
            continue;
        };
        total.rollup.added_points += b.rollup.added_points;
        total.rollup.removed_points += b.rollup.removed_points;
        total.novelty.formatting_points += b.novelty.formatting_points;
        total.novelty.low_points += b.novelty.low_points;
        total.novelty.medium_low_points += b.novelty.medium_low_points;
        total.novelty.medium_high_points += b.novelty.medium_high_points;
        total.novelty.high_points += b.novelty.high_points;
        total.novelty.move_points += b.novelty.move_points;
        total.novelty.copy_points += b.novelty.copy_points;
        total.novelty.new_points += b.novelty.new_points;
        total.artifact.production_points += b.artifact.production_points;
        total.artifact.test_points += b.artifact.test_points;
        total.artifact.comment_points += b.artifact.comment_points;
        total.artifact.doc_points += b.artifact.doc_points;
        total.artifact.traceability_points += b.artifact.traceability_points;
        total.artifact.traceability_added_removed_count += b.artifact.traceability_added_removed_count;
        total.artifact.traceability_relocated_count += b.artifact.traceability_relocated_count;
        total.raw_grid.formatting_production += b.raw_grid.formatting_production;
        total.raw_grid.formatting_test += b.raw_grid.formatting_test;
        total.raw_grid.formatting_comment += b.raw_grid.formatting_comment;
        total.raw_grid.formatting_doc += b.raw_grid.formatting_doc;
        total.raw_grid.low_production += b.raw_grid.low_production;
        total.raw_grid.low_test += b.raw_grid.low_test;
        total.raw_grid.low_comment += b.raw_grid.low_comment;
        total.raw_grid.low_doc += b.raw_grid.low_doc;
        total.raw_grid.medium_low_production += b.raw_grid.medium_low_production;
        total.raw_grid.medium_low_test += b.raw_grid.medium_low_test;
        total.raw_grid.medium_low_comment += b.raw_grid.medium_low_comment;
        total.raw_grid.medium_low_doc += b.raw_grid.medium_low_doc;
        total.raw_grid.medium_high_production += b.raw_grid.medium_high_production;
        total.raw_grid.medium_high_test += b.raw_grid.medium_high_test;
        total.raw_grid.medium_high_comment += b.raw_grid.medium_high_comment;
        total.raw_grid.medium_high_doc += b.raw_grid.medium_high_doc;
        total.raw_grid.high_production += b.raw_grid.high_production;
        total.raw_grid.high_test += b.raw_grid.high_test;
        total.raw_grid.high_comment += b.raw_grid.high_comment;
        total.raw_grid.high_doc += b.raw_grid.high_doc;
        total.raw_grid.move_production += b.raw_grid.move_production;
        total.raw_grid.move_test += b.raw_grid.move_test;
        total.raw_grid.move_comment += b.raw_grid.move_comment;
        total.raw_grid.move_doc += b.raw_grid.move_doc;
        total.raw_grid.copy_production += b.raw_grid.copy_production;
        total.raw_grid.copy_test += b.raw_grid.copy_test;
        total.raw_grid.copy_comment += b.raw_grid.copy_comment;
        total.raw_grid.copy_doc += b.raw_grid.copy_doc;
        total.raw_grid.new_production += b.raw_grid.new_production;
        total.raw_grid.new_test += b.raw_grid.new_test;
        total.raw_grid.new_comment += b.raw_grid.new_comment;
        total.raw_grid.new_doc += b.raw_grid.new_doc;
        total.raw_grid_by_shape.formatting_plain_production += b.raw_grid_by_shape.formatting_plain_production;
        total.raw_grid_by_shape.formatting_plain_test += b.raw_grid_by_shape.formatting_plain_test;
        total.raw_grid_by_shape.formatting_plain_comment += b.raw_grid_by_shape.formatting_plain_comment;
        total.raw_grid_by_shape.formatting_plain_doc += b.raw_grid_by_shape.formatting_plain_doc;
        total.raw_grid_by_shape.formatting_branch_production += b.raw_grid_by_shape.formatting_branch_production;
        total.raw_grid_by_shape.formatting_branch_test += b.raw_grid_by_shape.formatting_branch_test;
        total.raw_grid_by_shape.formatting_branch_comment += b.raw_grid_by_shape.formatting_branch_comment;
        total.raw_grid_by_shape.formatting_branch_doc += b.raw_grid_by_shape.formatting_branch_doc;
        total.raw_grid_by_shape.formatting_nested_production += b.raw_grid_by_shape.formatting_nested_production;
        total.raw_grid_by_shape.formatting_nested_test += b.raw_grid_by_shape.formatting_nested_test;
        total.raw_grid_by_shape.formatting_nested_comment += b.raw_grid_by_shape.formatting_nested_comment;
        total.raw_grid_by_shape.formatting_nested_doc += b.raw_grid_by_shape.formatting_nested_doc;
        total.raw_grid_by_shape.low_plain_production += b.raw_grid_by_shape.low_plain_production;
        total.raw_grid_by_shape.low_plain_test += b.raw_grid_by_shape.low_plain_test;
        total.raw_grid_by_shape.low_plain_comment += b.raw_grid_by_shape.low_plain_comment;
        total.raw_grid_by_shape.low_plain_doc += b.raw_grid_by_shape.low_plain_doc;
        total.raw_grid_by_shape.low_branch_production += b.raw_grid_by_shape.low_branch_production;
        total.raw_grid_by_shape.low_branch_test += b.raw_grid_by_shape.low_branch_test;
        total.raw_grid_by_shape.low_branch_comment += b.raw_grid_by_shape.low_branch_comment;
        total.raw_grid_by_shape.low_branch_doc += b.raw_grid_by_shape.low_branch_doc;
        total.raw_grid_by_shape.low_nested_production += b.raw_grid_by_shape.low_nested_production;
        total.raw_grid_by_shape.low_nested_test += b.raw_grid_by_shape.low_nested_test;
        total.raw_grid_by_shape.low_nested_comment += b.raw_grid_by_shape.low_nested_comment;
        total.raw_grid_by_shape.low_nested_doc += b.raw_grid_by_shape.low_nested_doc;
        total.raw_grid_by_shape.medium_low_plain_production += b.raw_grid_by_shape.medium_low_plain_production;
        total.raw_grid_by_shape.medium_low_plain_test += b.raw_grid_by_shape.medium_low_plain_test;
        total.raw_grid_by_shape.medium_low_plain_comment += b.raw_grid_by_shape.medium_low_plain_comment;
        total.raw_grid_by_shape.medium_low_plain_doc += b.raw_grid_by_shape.medium_low_plain_doc;
        total.raw_grid_by_shape.medium_low_branch_production += b.raw_grid_by_shape.medium_low_branch_production;
        total.raw_grid_by_shape.medium_low_branch_test += b.raw_grid_by_shape.medium_low_branch_test;
        total.raw_grid_by_shape.medium_low_branch_comment += b.raw_grid_by_shape.medium_low_branch_comment;
        total.raw_grid_by_shape.medium_low_branch_doc += b.raw_grid_by_shape.medium_low_branch_doc;
        total.raw_grid_by_shape.medium_low_nested_production += b.raw_grid_by_shape.medium_low_nested_production;
        total.raw_grid_by_shape.medium_low_nested_test += b.raw_grid_by_shape.medium_low_nested_test;
        total.raw_grid_by_shape.medium_low_nested_comment += b.raw_grid_by_shape.medium_low_nested_comment;
        total.raw_grid_by_shape.medium_low_nested_doc += b.raw_grid_by_shape.medium_low_nested_doc;
        total.raw_grid_by_shape.medium_high_plain_production += b.raw_grid_by_shape.medium_high_plain_production;
        total.raw_grid_by_shape.medium_high_plain_test += b.raw_grid_by_shape.medium_high_plain_test;
        total.raw_grid_by_shape.medium_high_plain_comment += b.raw_grid_by_shape.medium_high_plain_comment;
        total.raw_grid_by_shape.medium_high_plain_doc += b.raw_grid_by_shape.medium_high_plain_doc;
        total.raw_grid_by_shape.medium_high_branch_production += b.raw_grid_by_shape.medium_high_branch_production;
        total.raw_grid_by_shape.medium_high_branch_test += b.raw_grid_by_shape.medium_high_branch_test;
        total.raw_grid_by_shape.medium_high_branch_comment += b.raw_grid_by_shape.medium_high_branch_comment;
        total.raw_grid_by_shape.medium_high_branch_doc += b.raw_grid_by_shape.medium_high_branch_doc;
        total.raw_grid_by_shape.medium_high_nested_production += b.raw_grid_by_shape.medium_high_nested_production;
        total.raw_grid_by_shape.medium_high_nested_test += b.raw_grid_by_shape.medium_high_nested_test;
        total.raw_grid_by_shape.medium_high_nested_comment += b.raw_grid_by_shape.medium_high_nested_comment;
        total.raw_grid_by_shape.medium_high_nested_doc += b.raw_grid_by_shape.medium_high_nested_doc;
        total.raw_grid_by_shape.high_plain_production += b.raw_grid_by_shape.high_plain_production;
        total.raw_grid_by_shape.high_plain_test += b.raw_grid_by_shape.high_plain_test;
        total.raw_grid_by_shape.high_plain_comment += b.raw_grid_by_shape.high_plain_comment;
        total.raw_grid_by_shape.high_plain_doc += b.raw_grid_by_shape.high_plain_doc;
        total.raw_grid_by_shape.high_branch_production += b.raw_grid_by_shape.high_branch_production;
        total.raw_grid_by_shape.high_branch_test += b.raw_grid_by_shape.high_branch_test;
        total.raw_grid_by_shape.high_branch_comment += b.raw_grid_by_shape.high_branch_comment;
        total.raw_grid_by_shape.high_branch_doc += b.raw_grid_by_shape.high_branch_doc;
        total.raw_grid_by_shape.high_nested_production += b.raw_grid_by_shape.high_nested_production;
        total.raw_grid_by_shape.high_nested_test += b.raw_grid_by_shape.high_nested_test;
        total.raw_grid_by_shape.high_nested_comment += b.raw_grid_by_shape.high_nested_comment;
        total.raw_grid_by_shape.high_nested_doc += b.raw_grid_by_shape.high_nested_doc;
        total.raw_grid_by_shape.move_plain_production += b.raw_grid_by_shape.move_plain_production;
        total.raw_grid_by_shape.move_plain_test += b.raw_grid_by_shape.move_plain_test;
        total.raw_grid_by_shape.move_plain_comment += b.raw_grid_by_shape.move_plain_comment;
        total.raw_grid_by_shape.move_plain_doc += b.raw_grid_by_shape.move_plain_doc;
        total.raw_grid_by_shape.move_branch_production += b.raw_grid_by_shape.move_branch_production;
        total.raw_grid_by_shape.move_branch_test += b.raw_grid_by_shape.move_branch_test;
        total.raw_grid_by_shape.move_branch_comment += b.raw_grid_by_shape.move_branch_comment;
        total.raw_grid_by_shape.move_branch_doc += b.raw_grid_by_shape.move_branch_doc;
        total.raw_grid_by_shape.move_nested_production += b.raw_grid_by_shape.move_nested_production;
        total.raw_grid_by_shape.move_nested_test += b.raw_grid_by_shape.move_nested_test;
        total.raw_grid_by_shape.move_nested_comment += b.raw_grid_by_shape.move_nested_comment;
        total.raw_grid_by_shape.move_nested_doc += b.raw_grid_by_shape.move_nested_doc;
        total.raw_grid_by_shape.copy_plain_production += b.raw_grid_by_shape.copy_plain_production;
        total.raw_grid_by_shape.copy_plain_test += b.raw_grid_by_shape.copy_plain_test;
        total.raw_grid_by_shape.copy_plain_comment += b.raw_grid_by_shape.copy_plain_comment;
        total.raw_grid_by_shape.copy_plain_doc += b.raw_grid_by_shape.copy_plain_doc;
        total.raw_grid_by_shape.copy_branch_production += b.raw_grid_by_shape.copy_branch_production;
        total.raw_grid_by_shape.copy_branch_test += b.raw_grid_by_shape.copy_branch_test;
        total.raw_grid_by_shape.copy_branch_comment += b.raw_grid_by_shape.copy_branch_comment;
        total.raw_grid_by_shape.copy_branch_doc += b.raw_grid_by_shape.copy_branch_doc;
        total.raw_grid_by_shape.copy_nested_production += b.raw_grid_by_shape.copy_nested_production;
        total.raw_grid_by_shape.copy_nested_test += b.raw_grid_by_shape.copy_nested_test;
        total.raw_grid_by_shape.copy_nested_comment += b.raw_grid_by_shape.copy_nested_comment;
        total.raw_grid_by_shape.copy_nested_doc += b.raw_grid_by_shape.copy_nested_doc;
        total.raw_grid_by_shape.new_plain_production += b.raw_grid_by_shape.new_plain_production;
        total.raw_grid_by_shape.new_plain_test += b.raw_grid_by_shape.new_plain_test;
        total.raw_grid_by_shape.new_plain_comment += b.raw_grid_by_shape.new_plain_comment;
        total.raw_grid_by_shape.new_plain_doc += b.raw_grid_by_shape.new_plain_doc;
        total.raw_grid_by_shape.new_branch_production += b.raw_grid_by_shape.new_branch_production;
        total.raw_grid_by_shape.new_branch_test += b.raw_grid_by_shape.new_branch_test;
        total.raw_grid_by_shape.new_branch_comment += b.raw_grid_by_shape.new_branch_comment;
        total.raw_grid_by_shape.new_branch_doc += b.raw_grid_by_shape.new_branch_doc;
        total.raw_grid_by_shape.new_nested_production += b.raw_grid_by_shape.new_nested_production;
        total.raw_grid_by_shape.new_nested_test += b.raw_grid_by_shape.new_nested_test;
        total.raw_grid_by_shape.new_nested_comment += b.raw_grid_by_shape.new_nested_comment;
        total.raw_grid_by_shape.new_nested_doc += b.raw_grid_by_shape.new_nested_doc;

        total.neutral_content_grid.formatting_neutral_comment += b.neutral_content_grid.formatting_neutral_comment;
        total.neutral_content_grid.formatting_neutral_doc += b.neutral_content_grid.formatting_neutral_doc;
        total.neutral_content_grid.formatting_neutral_code += b.neutral_content_grid.formatting_neutral_code;
        total.neutral_content_grid.low_neutral_comment += b.neutral_content_grid.low_neutral_comment;
        total.neutral_content_grid.low_neutral_doc += b.neutral_content_grid.low_neutral_doc;
        total.neutral_content_grid.low_neutral_code += b.neutral_content_grid.low_neutral_code;
        total.neutral_content_grid.medium_low_neutral_comment += b.neutral_content_grid.medium_low_neutral_comment;
        total.neutral_content_grid.medium_low_neutral_doc += b.neutral_content_grid.medium_low_neutral_doc;
        total.neutral_content_grid.medium_low_neutral_code += b.neutral_content_grid.medium_low_neutral_code;
        total.neutral_content_grid.medium_high_neutral_comment += b.neutral_content_grid.medium_high_neutral_comment;
        total.neutral_content_grid.medium_high_neutral_doc += b.neutral_content_grid.medium_high_neutral_doc;
        total.neutral_content_grid.medium_high_neutral_code += b.neutral_content_grid.medium_high_neutral_code;
        total.neutral_content_grid.high_neutral_comment += b.neutral_content_grid.high_neutral_comment;
        total.neutral_content_grid.high_neutral_doc += b.neutral_content_grid.high_neutral_doc;
        total.neutral_content_grid.high_neutral_code += b.neutral_content_grid.high_neutral_code;
        total.neutral_content_grid.move_neutral_comment += b.neutral_content_grid.move_neutral_comment;
        total.neutral_content_grid.move_neutral_doc += b.neutral_content_grid.move_neutral_doc;
        total.neutral_content_grid.move_neutral_code += b.neutral_content_grid.move_neutral_code;
        total.neutral_content_grid.copy_neutral_comment += b.neutral_content_grid.copy_neutral_comment;
        total.neutral_content_grid.copy_neutral_doc += b.neutral_content_grid.copy_neutral_doc;
        total.neutral_content_grid.copy_neutral_code += b.neutral_content_grid.copy_neutral_code;
        total.neutral_content_grid.new_neutral_comment += b.neutral_content_grid.new_neutral_comment;
        total.neutral_content_grid.new_neutral_doc += b.neutral_content_grid.new_neutral_doc;
        total.neutral_content_grid.new_neutral_code += b.neutral_content_grid.new_neutral_code;
        total.moved_lines += b.moved_lines;
        total.moved_lines_cross_pr += b.moved_lines_cross_pr;
        total.copied_lines += b.copied_lines;
        total.pr_touched_lines += b.pr_touched_lines;
    }
    total
}

/// Per-user serial number for each PR row, aligned index-for-index with
/// `rows`: restarts at 1 for every new user (by `user` field) and
/// increments only on `Pr` rows. `None` for every other row type (File/
/// subtotal/total/grand_total), which get a blank "S.No" cell — they
/// aren't a PR entry in their own right. Shared by `write_xlsx`,
/// `render_markdown`, and `render_html` so the numbering stays in sync.
pub(super) fn compute_serial_numbers(rows: &[Row]) -> Vec<Option<u64>> {
    let mut serials = Vec::with_capacity(rows.len());
    let mut current_user: Option<&str> = None;
    let mut counter = 0u64;
    for r in rows {
        if current_user != Some(r.identity.user.as_str()) {
            current_user = Some(r.identity.user.as_str());
            counter = 0;
        }
        if matches!(r.identity.row_type, RowType::Pr | RowType::OpenPr) {
            counter += 1;
            serials.push(Some(counter));
        } else {
            serials.push(None);
        }
    }
    serials
}

/// The columns of the main report table (25 with "File Status", 24
/// without), in the same order as the XLSX `LOC Report` sheet (no
/// `Delivered (Merged)`/`Closed` columns — those live in the separate
/// Delivered summary, mirroring the XLSX design; `PRs` likewise lives
/// only in the Delivered summary now, since every row here already is one
/// PR/file/summary entry). No standalone `PR #`/`PR Link` columns: the PR
/// id is implicit in the PR's Bitbucket URL, which is instead attached
/// directly to `Title / File` as a hyperlink (see `main_row_values`), so a
/// reader can click straight through to the PR without a separate column
/// eating width. `S.No` leads the table (see `compute_serial_numbers`)
/// and `Repo` trails it, after the user asked for repo to move to the
/// end. `include_file_status` should be `has_file_rows(rows)` — callers
/// drop the column entirely when the report has no file rows
/// (`--file-details` wasn't used), since it would otherwise be blank on
/// every row. `include_weighted_loc` should be `has_weighted_loc_rows(rows)`
/// (always `false` for the separate Open/WIP PRs table, which never scores
/// weighted-loc) — same drop-the-column-entirely rule, for the "Weighted
/// Change Score" columns (`--weighted-loc`). Shared by `write_xlsx`,
/// `render_markdown`, and `render_html` so the three stay in sync.
pub(super) fn main_table_headers(
    include_file_status: bool,
    include_weighted_loc: bool,
) -> Vec<&'static str> {
    let mut headers = vec!["S.No", "User", "Title / File"];
    if include_file_status {
        headers.push("File Status");
    }
    headers.extend_from_slice(&[
        "Merged On",
        "PR State",
        "Lines Added",
        "Lines Removed",
        "Lines Net",
        "Total Change",
        "Added (New Files)",
        "Removed (New Files)",
        "Added (Modified Files)",
        "Removed (Modified Files)",
        "Added (Test)",
        "Removed (Test)",
        "Added (Production)",
        "Removed (Production)",
        "Comment Lines Added",
        "Comment Lines Removed",
        "Source Lines Added",
        "Source Lines Removed",
        "Blank Lines Added",
        "Blank Lines Removed",
    ]);
    if include_weighted_loc {
        headers.extend_from_slice(&[
            "Weighted Change Score Added",
            "Weighted Change Score Removed",
            "Weighted Change Score Status",
        ]);
    }
    headers.push("Repo");
    headers
}

/// The cell values for one row of the main report table (as display
/// strings, matching the table/CSV conventions), plus the raw PR URL (if
/// any) so each renderer can turn the "Title / File" cell itself (index
/// 2) into a hyperlink in its own link syntax, instead of a separate
/// trailing link column. `include_file_status`/`include_weighted_loc`
/// must match whatever was passed to `main_table_headers` so cells line
/// up with headers. `serial` should be the matching entry from
/// `compute_serial_numbers(rows)` (`None` renders as a blank "S.No" cell,
/// for non-PR rows).
pub(super) fn main_row_values(
    r: &Row,
    include_file_status: bool,
    include_weighted_loc: bool,
    serial: Option<u64>,
) -> (Vec<String>, Option<String>) {
    let merged = if matches!(r.identity.row_type, RowType::Pr | RowType::OpenPr) {
        r.identity.merged_on.as_deref().unwrap_or("")
    } else {
        ""
    };
    let merged = &merged[..merged.len().min(10)];
    let title_or_file = if matches!(r.identity.row_type, RowType::File | RowType::OpenFile) {
        r.file.as_ref().map(|f| f.path.as_str())
    } else {
        r.identity.title.as_deref()
    };
    let breakdown = r.counts.breakdown.as_ref();
    let line_stats = r.counts.line_stats.as_ref();
    let mut cells = vec![
        opt_u64(serial),
        r.identity.user.clone(),
        title_or_file.unwrap_or("").to_string(),
    ];
    if include_file_status {
        cells.push(r.file.as_ref().map(|f| f.status.clone()).unwrap_or_default());
    }
    cells.extend([
        merged.to_string(),
        r.identity.pr_state.clone().unwrap_or_default(),
        r.counts.total.added.to_string(),
        r.counts.total.removed.to_string(),
        r.counts.total.net.to_string(),
        r.counts.total.total_change.to_string(),
        opt_i64(breakdown.map(|b| b.new.added)),
        opt_i64(breakdown.map(|b| b.new.removed)),
        opt_i64(breakdown.map(|b| b.modified.added)),
        opt_i64(breakdown.map(|b| b.modified.removed)),
        opt_i64(breakdown.map(|b| b.test.added)),
        opt_i64(breakdown.map(|b| b.test.removed)),
        opt_i64(breakdown.map(|b| b.production.added)),
        opt_i64(breakdown.map(|b| b.production.removed)),
        opt_i64(line_stats.map(|l| l.comment_added)),
        opt_i64(line_stats.map(|l| l.comment_removed)),
        opt_i64(line_stats.map(|l| l.source_added)),
        opt_i64(line_stats.map(|l| l.source_removed)),
        opt_i64(line_stats.map(|l| l.blank_added)),
        opt_i64(line_stats.map(|l| l.blank_removed)),
    ]);
    if include_weighted_loc {
        let weighted_loc = r.weighted_loc.as_ref();
        cells.extend([
            weighted_score_cell(weighted_loc.and_then(|w| w.points_added)),
            weighted_score_cell(weighted_loc.and_then(|w| w.points_removed)),
            weighted_loc.map(|w| w.status.clone()).unwrap_or_default(),
        ]);
    }
    cells.push(r.identity.repo.clone());
    (cells, r.identity.pr_url.clone())
}

/// The columns of the optional per-module LOC summary (only rendered when
/// at least one `Module` row is present, i.e. `modules:` was configured --
/// see `config::Config::modules`). Breaks out Delivered (merged-only) from
/// Closed (declined-only), mirroring the `delivered_*`/`closed_*`
/// convention used by the subtotal/total/grand_total rows (see
/// `delivered_summary_headers`). Deliberately has no "Worked On" column
/// group: it's always exactly Delivered + Closed, so showing it would
/// just restate the other two groups' sum.
pub(super) fn module_summary_headers() -> [&'static str; 10] {
    [
        "Module",
        "Delivered PRs",
        "Delivered Files",
        "Delivered Lines Added",
        "Delivered Lines Removed",
        "Delivered Lines Net",
        "Closed PRs",
        "Closed Lines Added",
        "Closed Lines Removed",
        "Closed Lines Net",
    ]
}

/// A module row's identity: its name, plus whether it's a pre-seeded "no
/// activity" entry (see `ModuleInfo::no_activity`; `false` on every real
/// module row and on the trailing "GRAND TOTAL" entry).
pub(super) struct ModuleMeta {
    pub module: String,
    pub no_activity: bool,
}

/// A module's Delivered (merged-only) PR/file/line totals, as `Option` --
/// `None` only on a no-activity row, which every renderer shows as "N/A"
/// (not 0) and highlights in red, matching the user's requested treatment
/// for a configured module that matched zero files.
pub(super) struct ModuleDeliveredStats {
    pub prs: Option<u64>,
    pub files: Option<u64>,
    pub added: Option<i64>,
    pub removed: Option<i64>,
    pub net: Option<i64>,
}

/// A module's Closed (declined-only) PR/line totals, same `Option`/"N/A"
/// convention as `ModuleDeliveredStats`.
pub(super) struct ModuleClosedStats {
    pub prs: Option<u64>,
    pub added: Option<i64>,
    pub removed: Option<i64>,
    pub net: Option<i64>,
}

/// One row of `module_summary_rows`'s output, grouped by concern: identity
/// (`meta`), Delivered totals (`delivered`), and Closed totals (`closed`).
pub(super) struct ModuleSummaryEntry {
    pub meta: ModuleMeta,
    pub delivered: ModuleDeliveredStats,
    pub closed: ModuleClosedStats,
}

/// `Module` rows in the order they appear in `rows` (already deterministic
/// from `module_stats::build_module_rows`: real modules in config/
/// first-seen order, "(other)" always last among real rows, then any
/// configured module that matched zero files as a trailing
/// `no_activity: true` entry), projected onto `module_summary_headers`'
/// column order, followed by a final `"GRAND TOTAL"` entry summing every
/// *real* module (no-activity rows contribute nothing, since their
/// `ModuleSummaryEntry` fields are `None`, not 0) -- same pattern as
/// `delivered_summary_rows`'s trailing grand total. Shared by
/// `render_markdown`, `render_html`, and the XLSX "Module Summary" sheet.
/// Returns an empty `Vec` (no grand total appended either) when there are
/// no `Module` rows at all, so callers' existing `is_empty()` checks still
/// work unchanged.
pub(super) fn module_summary_rows(rows: &[Row]) -> Vec<ModuleSummaryEntry> {
    let mut result: Vec<ModuleSummaryEntry> = rows
        .iter()
        .filter(|r| matches!(r.identity.row_type, RowType::Module))
        .filter_map(|r| r.module.as_ref())
        .map(|m| {
            if m.no_activity {
                ModuleSummaryEntry {
                    meta: ModuleMeta {
                        module: m.module.clone(),
                        no_activity: true,
                    },
                    delivered: ModuleDeliveredStats {
                        prs: None,
                        files: None,
                        added: None,
                        removed: None,
                        net: None,
                    },
                    closed: ModuleClosedStats {
                        prs: None,
                        added: None,
                        removed: None,
                        net: None,
                    },
                }
            } else {
                ModuleSummaryEntry {
                    meta: ModuleMeta {
                        module: m.module.clone(),
                        no_activity: false,
                    },
                    delivered: ModuleDeliveredStats {
                        prs: Some(m.delivered.prs),
                        files: Some(m.delivered.file_count),
                        added: Some(m.delivered.lines.added),
                        removed: Some(m.delivered.lines.removed),
                        net: Some(m.delivered.lines.net),
                    },
                    closed: ModuleClosedStats {
                        prs: Some(m.closed.prs),
                        added: Some(m.closed.lines.added),
                        removed: Some(m.closed.lines.removed),
                        net: Some(m.closed.lines.net),
                    },
                }
            }
        })
        .collect();
    if !result.is_empty() {
        let mut grand = (0u64, 0u64, 0i64, 0i64, 0i64, 0u64, 0i64, 0i64, 0i64);
        for r in result.iter().filter(|r| !r.meta.no_activity) {
            grand.0 += r.delivered.prs.unwrap_or(0);
            grand.1 += r.delivered.files.unwrap_or(0);
            grand.2 += r.delivered.added.unwrap_or(0);
            grand.3 += r.delivered.removed.unwrap_or(0);
            grand.4 += r.delivered.net.unwrap_or(0);
            grand.5 += r.closed.prs.unwrap_or(0);
            grand.6 += r.closed.added.unwrap_or(0);
            grand.7 += r.closed.removed.unwrap_or(0);
            grand.8 += r.closed.net.unwrap_or(0);
        }
        result.push(ModuleSummaryEntry {
            meta: ModuleMeta {
                module: "GRAND TOTAL".to_string(),
                no_activity: false,
            },
            delivered: ModuleDeliveredStats {
                prs: Some(grand.0),
                files: Some(grand.1),
                added: Some(grand.2),
                removed: Some(grand.3),
                net: Some(grand.4),
            },
            closed: ModuleClosedStats {
                prs: Some(grand.5),
                added: Some(grand.6),
                removed: Some(grand.7),
                net: Some(grand.8),
            },
        });
    }
    result
}

/// The 10 visible columns of the Delivered (Merged) Summary table (used by
/// `render_markdown`/`render_html`; the XLSX Delivered sheet keeps its own
/// header list since it additionally carries "New Lines Added"/"Modified
/// Lines Added" as hidden chart-source columns, see `xlsx/mod.rs`).
/// "Production Lines Added" and "Test Lines Added" (Production first) sit
/// right after "Delivered PRs" per the user's requested order; "New Lines
/// Added"/"Modified Lines Added" are dropped from display entirely (XLSX's
/// own `write_delivered_charts`/HTML's `DeliveredCharts.elm` both compute
/// their "New vs Modified Lines Added by User" chart from the raw `Row`
/// data directly, not from this table's entries).
pub(super) fn delivered_summary_headers() -> [&'static str; 10] {
    [
        "User",
        "Delivered PRs",
        "Production Lines Added",
        "Test Lines Added",
        "Delivered Lines Added",
        "Delivered Lines Removed",
        "Delivered Lines Net",
        "Delivered Total Change",
        "Avg Delivered Lines/PR",
        "Closed PRs",
    ]
}

/// One row of `delivered_summary_rows`'s output: the 10 visible columns
/// from `delivered_summary_headers` as named fields. Grouping this way
/// (vs. the old 13-field positional tuple) means a renderer can read
/// `entry.production_added`/`entry.test_added`/etc. directly in whatever
/// order it needs, with no separate projection step.
pub(super) struct DeliveredSummaryEntry {
    pub user: String,
    pub prs: u64,
    pub added: i64,
    pub removed: i64,
    pub net: i64,
    pub total_change: i64,
    pub avg_per_pr: f64,
    pub closed: u64,
    pub test_added: i64,
    pub production_added: i64,
}

/// One row per user's merged-only totals (pulled from each `Total` row,
/// same source data as the XLSX Delivered sheet), followed by a final
/// `"GRAND TOTAL"` row summing every user. `avg_per_pr` is derived here
/// (not stored on `Row`) as `delivered_lines_added / delivered_prs`,
/// guarding divide-by-zero — a reviewer-workload signal, since the same
/// total delivered LOC spread across fewer, larger PRs is harder to
/// review than many small ones. Shared by `render_markdown` and
/// `render_html`.
pub(super) fn delivered_summary_rows(rows: &[Row]) -> Vec<DeliveredSummaryEntry> {
    let mut result = Vec::new();
    let mut grand = (0u64, 0i64, 0i64, 0i64, 0i64, 0u64, 0i64, 0i64);
    for r in rows
        .iter()
        .filter(|r| matches!(r.identity.row_type, RowType::Total))
    {
        let delivered = r.summary.as_ref().map(|s| &s.delivered);
        let breakdown = r.counts.breakdown.as_ref();
        let prs = delivered.map(|d| d.prs).unwrap_or(0);
        let added = delivered.map(|d| d.lines.added).unwrap_or(0);
        let removed = delivered.map(|d| d.lines.removed).unwrap_or(0);
        let net = delivered.map(|d| d.lines.net).unwrap_or(0);
        let total_change = delivered.map(|d| d.lines.total_change).unwrap_or(0);
        let avg_per_pr = if prs > 0 {
            added as f64 / prs as f64
        } else {
            0.0
        };
        let closed = r.summary.as_ref().map(|s| s.closed.prs).unwrap_or(0);
        let test_added = breakdown.map(|b| b.test.added).unwrap_or(0);
        let production_added = breakdown.map(|b| b.production.added).unwrap_or(0);

        grand.0 += prs;
        grand.1 += added;
        grand.2 += removed;
        grand.3 += net;
        grand.4 += total_change;
        grand.5 += closed;
        grand.6 += test_added;
        grand.7 += production_added;

        result.push(DeliveredSummaryEntry {
            user: r.identity.user.clone(),
            prs,
            added,
            removed,
            net,
            total_change,
            avg_per_pr,
            closed,
            test_added,
            production_added,
        });
    }
    let grand_avg = if grand.0 > 0 {
        grand.1 as f64 / grand.0 as f64
    } else {
        0.0
    };
    result.push(DeliveredSummaryEntry {
        user: "GRAND TOTAL".to_string(),
        prs: grand.0,
        added: grand.1,
        removed: grand.2,
        net: grand.3,
        total_change: grand.4,
        avg_per_pr: grand_avg,
        closed: grand.5,
        test_added: grand.6,
        production_added: grand.7,
    });
    result
}

/// Sorts `(category, value)` pairs by value descending (stable, so ties
/// keep their original relative order) and computes each entry's running
/// share of the total as a 0-1 fraction -- feeds a Pareto chart's bars +
/// cumulative-%-line series in both the XLSX combo chart
/// (`xlsx_charts::write_delivered_charts`) and the inline SVG renderer
/// (`charts_svg::svg_pareto_chart`), replacing the old one-slice-per-user
/// pie chart (which got unreadable as the user count grew). The final
/// fraction is forced to exactly `1.0` whenever the total is positive,
/// guarding against floating-point summation drift (e.g. summing to
/// `0.9999999999999999` instead of `1.0`) so the line visibly closes out
/// at 100% on the last bar, as a Pareto chart's cumulative line should.
/// Returns three parallel vectors the same length as `categories`/
/// `values`; an empty input yields three empty vectors, and an all-zero
/// `values` yields a cumulative fraction of `0.0` throughout (the
/// division by `total` is guarded).
pub(super) fn pareto_sort_and_accumulate(
    categories: &[String],
    values: &[f64],
) -> (Vec<String>, Vec<f64>, Vec<f64>) {
    let mut paired: Vec<(String, f64)> = categories
        .iter()
        .cloned()
        .zip(values.iter().copied())
        .collect();
    paired.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let total: f64 = values.iter().sum();
    let last_index = paired.len().saturating_sub(1);
    let mut running = 0.0;
    let mut cumulative = Vec::with_capacity(paired.len());
    for (i, (_, v)) in paired.iter().enumerate() {
        running += v;
        let frac = if total > 0.0 { running / total } else { 0.0 };
        let frac = if i == last_index && total > 0.0 {
            1.0
        } else {
            frac
        };
        cumulative.push(frac);
    }

    let sorted_categories = paired.iter().map(|(c, _)| c.clone()).collect();
    let sorted_values = paired.iter().map(|(_, v)| *v).collect();
    (sorted_categories, sorted_values, cumulative)
}

/// The 3 columns of the "Monthly Trends" chart's underlying data grid
/// (only built when at least one `MonthlyTrend` row is present -- see
/// `monthly_stats::build_monthly_trend_rows`). Monthly Trends is
/// chart-only (HTML/XLSX, gated on `--charts`): CSV/table/Markdown have
/// no chart primitive and don't render this section at all, so these
/// headers only back the (hidden, in XLSX) data cells the chart series
/// read from.
pub(super) fn monthly_trend_headers() -> [&'static str; 3] {
    ["Month", "Opened PRs", "Merged PRs"]
}

/// `MonthlyTrend` rows in the chronological order `build_monthly_trend_rows`
/// already guarantees (zero-filled across the since/until window, no
/// month skipped), followed by a final `"TOTAL"` row summing every
/// month's Opened/Merged PRs -- same trailing-summary convention as
/// `module_summary_rows`/`delivered_summary_rows`. Shared by `render_html`
/// (chart-only, gated on `--charts`) and the XLSX "Monthly Trends" sheet
/// (chart-only, same gating, data columns hidden). Returns an empty `Vec`
/// (no trailing TOTAL either) when there are no `MonthlyTrend` rows, so
/// callers' existing `is_empty()` checks keep working.
pub(super) fn monthly_trend_rows(rows: &[Row]) -> Vec<(String, u64, u64)> {
    let mut result: Vec<(String, u64, u64)> = rows
        .iter()
        .filter(|r| matches!(r.identity.row_type, RowType::MonthlyTrend))
        .map(|r| {
            let m = r.monthly_trend.as_ref();
            (
                m.map(|m| m.month.clone()).unwrap_or_default(),
                m.map(|m| m.opened_prs).unwrap_or(0),
                m.map(|m| m.merged_prs).unwrap_or(0),
            )
        })
        .collect();
    if !result.is_empty() {
        let total_opened: u64 = result.iter().map(|(_, o, _)| *o).sum();
        let total_merged: u64 = result.iter().map(|(_, _, m)| *m).sum();
        result.push(("TOTAL".to_string(), total_opened, total_merged));
    }
    result
}

pub(super) fn opt_i64(v: Option<i64>) -> String {
    v.map(|v| v.to_string()).unwrap_or_default()
}

pub(super) fn opt_u64(v: Option<u64>) -> String {
    v.map(|v| v.to_string()).unwrap_or_default()
}

/// Renders a churn percentage to 2 decimal places (e.g. "42.86"), or blank
/// for `None` (a pre-PR fetch failure -- see `ChurnInfo::pre_pr_lines`),
/// matching `opt_i64`/`opt_u64`'s blank-for-`None` convention.
pub(super) fn opt_f64(v: Option<f64>) -> String {
    v.map(|v| format!("{v:.2}")).unwrap_or_default()
}

/// Renders a "Weighted Change Score" cell: the value to 2 decimal places
/// if present, or the literal text "N/A" for `None` -- unlike
/// `opt_f64`'s blank-for-`None` convention, `None` here only ever happens
/// on a row where the column is already known to be included (gated by
/// `has_weighted_loc_rows`) but this particular PR's score has
/// `weighted_loc.status == "unavailable"` (no usable diff/summary was
/// found), so a blank cell would be indistinguishable from "zero effort"
/// rather than "not computed for this PR" -- same rationale as
/// `module_cell_i64`'s "N/A" for a no-activity module.
pub(super) fn weighted_score_cell(v: Option<f64>) -> String {
    v.map(|v| format!("{v:.2}"))
        .unwrap_or_else(|| "N/A".to_string())
}

/// Renders a Module Summary numeric cell: the value if present, or the
/// literal text "N/A" for a pre-seeded no-activity module row (see
/// `ModuleInfo::no_activity`/`ModuleSummaryEntry`) -- distinct from
/// `opt_i64`/`opt_u64`'s blank-for-`None`, which is used elsewhere (e.g.
/// the main table's merged-only columns on `File`/`Pr` rows) and must not
/// change, since blank there just means "not computed for this row type",
/// not "this module has zero recorded activity".
pub(super) fn module_cell_i64(v: Option<i64>) -> String {
    v.map(|v| v.to_string())
        .unwrap_or_else(|| "N/A".to_string())
}

pub(super) fn module_cell_u64(v: Option<u64>) -> String {
    v.map(|v| v.to_string())
        .unwrap_or_else(|| "N/A".to_string())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::super::test_fixtures::sample_rows;
    use super::*;
    use crate::rows::WeightedLocInfo;

    #[test]
    fn has_file_rows_true_when_file_rows_present() {
        assert!(has_file_rows(&sample_rows()));
    }

    #[test]
    fn has_file_rows_false_when_no_file_rows() {
        let rows: Vec<Row> = sample_rows()
            .into_iter()
            .filter(|r| !matches!(r.identity.row_type, RowType::File))
            .collect();
        assert!(!has_file_rows(&rows));
    }

    #[test]
    fn main_table_headers_returns_25_columns() {
        let headers = main_table_headers(true, false);
        assert_eq!(headers.len(), 25);
        assert_eq!(headers[0], "S.No");
        assert_eq!(headers[1], "User");
        assert_eq!(headers[2], "Title / File");
        assert_eq!(headers[3], "File Status");
        assert_eq!(headers[headers.len() - 1], "Repo");
        assert!(!headers.contains(&"PRs"));
    }

    #[test]
    fn main_table_headers_omits_file_status_when_requested() {
        let headers = main_table_headers(false, false);
        assert_eq!(headers.len(), 24);
        assert!(!headers.contains(&"File Status"));
        assert_eq!(headers[2], "Title / File");
        assert_eq!(headers[3], "Merged On");
        assert_eq!(headers[headers.len() - 1], "Repo");
    }

    #[test]
    fn main_table_headers_adds_weighted_loc_columns_when_requested() {
        let headers = main_table_headers(true, true);
        assert_eq!(headers.len(), 28);
        assert_eq!(headers[headers.len() - 4], "Weighted Change Score Added");
        assert_eq!(headers[headers.len() - 3], "Weighted Change Score Removed");
        assert_eq!(headers[headers.len() - 2], "Weighted Change Score Status");
        assert_eq!(headers[headers.len() - 1], "Repo");
    }

    #[test]
    fn main_table_headers_omits_weighted_loc_columns_by_default() {
        let headers = main_table_headers(true, false);
        assert!(!headers.iter().any(|h| h.contains("Weighted Change Score")));
    }

    #[test]
    fn main_row_values_pr_row_has_serial_and_trailing_repo() {
        let rows = sample_rows();
        let (cells, pr_url) = main_row_values(&rows[0], true, false, Some(1));
        assert_eq!(cells[0], "1");
        assert_eq!(cells[1], "Krishna Addepalli");
        assert_eq!(cells[2], "Fix sensor fusion race condition");
        assert_eq!(cells[cells.len() - 1], "eve");
        assert!(pr_url.is_some());
    }

    #[test]
    fn main_row_values_none_serial_renders_as_empty_string() {
        let rows = sample_rows();
        let subtotal = rows
            .iter()
            .find(|r| matches!(r.identity.row_type, RowType::Subtotal))
            .unwrap();
        let (cells, _) = main_row_values(subtotal, true, false, None);
        assert_eq!(cells[0], "");
    }

    #[test]
    fn main_row_values_omits_file_status_cell_when_requested() {
        let rows = sample_rows();
        let (cells, _) = main_row_values(&rows[0], false, false, Some(1));
        assert_eq!(cells.len(), 24);
        assert_eq!(cells[2], "Fix sensor fusion race condition");
        assert_eq!(cells[3], "2026-09-10");
        assert_eq!(cells[cells.len() - 1], "eve");
    }

    #[test]
    fn main_row_values_includes_weighted_loc_cells_when_requested() {
        let rows = sample_rows();
        let mut pr = rows[0].clone();
        pr.weighted_loc = Some(WeightedLocInfo {
            status: "ok".to_string(),
            points_added: Some(12.5),
            points_removed: Some(3.0),
            breakdown: None,
            per_file: Vec::new(),
        });
        let (cells, _) = main_row_values(&pr, true, true, Some(1));
        assert_eq!(cells.len(), 28);
        assert_eq!(cells[cells.len() - 4], "12.50");
        assert_eq!(cells[cells.len() - 3], "3.00");
        assert_eq!(cells[cells.len() - 2], "ok");
        assert_eq!(cells[cells.len() - 1], "eve");
    }

    #[test]
    fn main_row_values_renders_na_for_unavailable_weighted_loc_score() {
        let rows = sample_rows();
        let mut pr = rows[0].clone();
        pr.weighted_loc = Some(WeightedLocInfo {
            status: "unavailable".to_string(),
            points_added: None,
            points_removed: None,
            breakdown: None,
            per_file: Vec::new(),
        });
        let (cells, _) = main_row_values(&pr, true, true, Some(1));
        assert_eq!(cells[cells.len() - 4], "N/A");
        assert_eq!(cells[cells.len() - 3], "N/A");
        assert_eq!(cells[cells.len() - 2], "unavailable");
    }

    #[test]
    fn compute_serial_numbers_restarts_per_user_and_counts_pr_rows_only() {
        let rows = sample_rows();
        let serials = compute_serial_numbers(&rows);
        let pr_serials: Vec<Option<u64>> = rows
            .iter()
            .zip(serials.iter())
            .filter(|(r, _)| !matches!(r.identity.row_type, RowType::Pr))
            .map(|(_, s)| *s)
            .collect();
        assert!(pr_serials.iter().all(|s| s.is_none()));
        assert_eq!(
            serials[rows
                .iter()
                .position(|r| matches!(r.identity.row_type, RowType::Pr))
                .unwrap()],
            Some(1)
        );
    }

    #[test]
    fn compute_serial_numbers_second_pr_for_same_user_increments() {
        let mut rows = sample_rows();
        let extra_pr = rows[0].clone();
        rows.insert(1, extra_pr);
        let serials = compute_serial_numbers(&rows);
        assert_eq!(serials[0], Some(1));
        assert_eq!(serials[1], Some(2));
    }

    #[test]
    fn compute_serial_numbers_new_user_restarts_at_one() {
        let mut rows = sample_rows();
        let mut other_user_pr = rows[0].clone();
        other_user_pr.identity.user = "Bhargav Nammi".to_string();
        rows.push(other_user_pr);
        let serials = compute_serial_numbers(&rows);
        assert_eq!(serials[serials.len() - 1], Some(1));
    }

    #[test]
    fn delivered_summary_headers_returns_10_columns_in_order() {
        let headers = delivered_summary_headers();
        assert_eq!(headers.len(), 10);
        assert_eq!(headers[0], "User");
        assert_eq!(headers[1], "Delivered PRs");
        assert_eq!(headers[2], "Production Lines Added");
        assert_eq!(headers[3], "Test Lines Added");
        assert_eq!(headers[8], "Avg Delivered Lines/PR");
        assert!(!headers.contains(&"New Lines Added"));
        assert!(!headers.contains(&"Modified Lines Added"));
    }

    #[test]
    fn delivered_summary_rows_exposes_the_10_visible_columns_as_named_fields() {
        let rows = sample_rows();
        let summary = delivered_summary_rows(&rows);
        let krishna = summary
            .iter()
            .find(|r| r.user == "Krishna Addepalli")
            .unwrap();
        assert_eq!(krishna.prs, 2);
        assert_eq!(krishna.production_added, 120);
        assert_eq!(krishna.test_added, 30);
        assert_eq!(krishna.added, 150);
        assert_eq!(krishna.avg_per_pr, 75.0);
        assert_eq!(krishna.closed, 1);
    }

    #[test]
    fn pareto_sort_and_accumulate_sorts_descending_and_reaches_100_percent() {
        let categories = vec!["A".to_string(), "B".to_string(), "C".to_string()];
        let values = vec![10.0, 50.0, 40.0];
        let (sorted_cats, sorted_vals, cumulative) =
            pareto_sort_and_accumulate(&categories, &values);
        assert_eq!(sorted_cats, vec!["B", "C", "A"]);
        assert_eq!(sorted_vals, vec![50.0, 40.0, 10.0]);
        assert_eq!(cumulative, vec![0.5, 0.9, 1.0]);
    }

    #[test]
    fn pareto_sort_and_accumulate_stable_for_ties() {
        let categories = vec!["A".to_string(), "B".to_string(), "C".to_string()];
        let values = vec![10.0, 10.0, 5.0];
        let (sorted_cats, _, _) = pareto_sort_and_accumulate(&categories, &values);
        // Equal values (A, B) keep their original relative order.
        assert_eq!(sorted_cats, vec!["A", "B", "C"]);
    }

    #[test]
    fn pareto_sort_and_accumulate_guards_divide_by_zero_when_total_is_zero() {
        let categories = vec!["A".to_string(), "B".to_string()];
        let values = vec![0.0, 0.0];
        let (_, _, cumulative) = pareto_sort_and_accumulate(&categories, &values);
        assert_eq!(cumulative, vec![0.0, 0.0]);
    }

    #[test]
    fn pareto_sort_and_accumulate_empty_input_yields_empty_output() {
        let (cats, vals, cumulative) = pareto_sort_and_accumulate(&[], &[]);
        assert!(cats.is_empty());
        assert!(vals.is_empty());
        assert!(cumulative.is_empty());
    }

    // Regression test for a bug where `weighted_loc_breakdown_grand_total`
    // summed every `WeightedLocBreakdown` field except `raw_grid`, leaving
    // the GRAND TOTAL row's 32 raw-grid fields at `RawScoringGrid::default()`
    // (all zero) even though the contributing PR rows had real values. The
    // client-side live-weights recompute (`Score.applyLiveWeights`) derives
    // its Pts columns and chart data from exactly this raw grid, so the
    // GRAND TOTAL row -- and anything chart-wise built from it -- rendered
    // as all zeros.
    #[test]
    fn weighted_loc_breakdown_grand_total_sums_raw_grid_fields() {
        use crate::rows::{
            ArtifactBucketPoints, NeutralContentGrid, NoveltyBucketPoints, RawScoringGrid,
            RawScoringGridByShape, WeightedLocBreakdown, WeightedLocInfo, WlbRollup,
        };
        use super::super::test_fixtures::base_row;

        let row_a = Row {
            weighted_loc: Some(WeightedLocInfo {
                status: "ok".to_string(),
                points_added: Some(1.0),
                points_removed: Some(0.0),
                breakdown: Some(WeightedLocBreakdown {
                    rollup: WlbRollup {
                        added_points: 1.0,
                        removed_points: 0.0,
                    },
                    novelty: NoveltyBucketPoints::default(),
                    artifact: ArtifactBucketPoints::default(),
                    raw_grid: RawScoringGrid {
                        low_production: 3.0,
                        copy_test: 2.0,
                        ..RawScoringGrid::default()
                    },
                    raw_grid_by_shape: RawScoringGridByShape::default(),
                    neutral_content_grid: NeutralContentGrid::default(),
                    moved_lines: 0,
                    moved_lines_cross_pr: 0,
                    copied_lines: 0,
                    pr_touched_lines: 10,
                }),
                per_file: Vec::new(),
            }),
            ..base_row(RowType::Pr, "A")
        };
        let row_b = Row {
            weighted_loc: Some(WeightedLocInfo {
                status: "ok".to_string(),
                points_added: Some(1.0),
                points_removed: Some(0.0),
                breakdown: Some(WeightedLocBreakdown {
                    rollup: WlbRollup {
                        added_points: 1.0,
                        removed_points: 0.0,
                    },
                    novelty: NoveltyBucketPoints::default(),
                    artifact: ArtifactBucketPoints::default(),
                    raw_grid: RawScoringGrid {
                        low_production: 4.0,
                        new_doc: 5.0,
                        ..RawScoringGrid::default()
                    },
                    raw_grid_by_shape: RawScoringGridByShape::default(),
                    neutral_content_grid: NeutralContentGrid::default(),
                    moved_lines: 0,
                    moved_lines_cross_pr: 0,
                    copied_lines: 0,
                    pr_touched_lines: 5,
                }),
                per_file: Vec::new(),
            }),
            ..base_row(RowType::Pr, "B")
        };
        let rows = [row_a, row_b];
        let refs: Vec<&Row> = rows.iter().collect();
        let total = weighted_loc_breakdown_grand_total(&refs);
        assert_eq!(total.raw_grid.low_production, 7.0);
        assert_eq!(total.raw_grid.copy_test, 2.0);
        assert_eq!(total.raw_grid.new_doc, 5.0);
        // Every untouched field stays exactly 0, not accidentally summed.
        assert_eq!(total.raw_grid.high_production, 0.0);
    }
}
