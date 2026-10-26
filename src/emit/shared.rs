//! Row-formatting helpers and constants shared across every renderer
//! (table/CSV/Markdown/HTML/XLSX): the main report table's header/cell
//! layout, the row-type -> CSS/fill-color mapping, the Delivered (Merged)
//! Summary table rows, and generic `Option<i64/u64>` cell formatting.
use crate::rows::{Row, RowType};

/// The 27 columns of the main report table, in the same order as the XLSX
/// `LOC Report` sheet (no `Delivered (Merged)`/`Closed` columns — those
/// live in the separate Delivered summary, mirroring the XLSX design).
/// Shared by `write_xlsx`, `render_markdown`, and `render_html` so the
/// three stay in sync.
pub(super) fn main_table_headers() -> [&'static str; 27] {
    [
        "User",
        "Repo",
        "PR #",
        "Title / File",
        "File Status",
        "Merged On",
        "PR State",
        "PRs",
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
        "PR Link",
    ]
}

/// The 26 non-link cell values for one row of the main report table (as
/// display strings, matching the table/CSV conventions), plus the raw PR
/// URL (if any) so each renderer can format the final "PR Link" column in
/// its own link syntax.
pub(super) fn main_row_values(r: &Row) -> (Vec<String>, Option<String>) {
    let merged = if matches!(r.row_type, RowType::Pr) {
        r.merged_on.as_deref().unwrap_or("")
    } else {
        ""
    };
    let merged = &merged[..merged.len().min(10)];
    let title_or_file = if matches!(r.row_type, RowType::File) {
        r.file_path.as_deref()
    } else {
        r.title.as_deref()
    };
    let cells = vec![
        r.user.clone(),
        r.repo.clone(),
        opt_u64(r.pr_id),
        title_or_file.unwrap_or("").to_string(),
        r.file_status.clone().unwrap_or_default(),
        merged.to_string(),
        r.pr_state.clone().unwrap_or_default(),
        opt_u64(r.prs),
        r.lines_added.to_string(),
        r.lines_removed.to_string(),
        r.lines_net.to_string(),
        r.lines_total_change.to_string(),
        opt_i64(r.lines_added_new),
        opt_i64(r.lines_removed_new),
        opt_i64(r.lines_added_modified),
        opt_i64(r.lines_removed_modified),
        opt_i64(r.lines_added_test),
        opt_i64(r.lines_removed_test),
        opt_i64(r.lines_added_production),
        opt_i64(r.lines_removed_production),
        opt_i64(r.comment_lines_added),
        opt_i64(r.comment_lines_removed),
        opt_i64(r.source_lines_added),
        opt_i64(r.source_lines_removed),
        opt_i64(r.blank_lines_added),
        opt_i64(r.blank_lines_removed),
    ];
    (cells, r.pr_url.clone())
}

/// CSS class for a row's styling, matching the XLSX fill colors
/// (subtotal/total/grand_total shaded blue, file rows shaded grey). `None`
/// for a plain `pr` row.
pub(super) fn row_style_class(row_type: RowType) -> Option<&'static str> {
    match row_type {
        RowType::Subtotal => Some("subtotal"),
        RowType::Total => Some("total"),
        RowType::GrandTotal => Some("grand-total"),
        RowType::File => Some("file-row"),
        RowType::Pr => None,
    }
}

/// The 12 columns of the Delivered (Merged) Summary table, matching the
/// XLSX Delivered sheet.
pub(super) fn delivered_summary_headers() -> [&'static str; 12] {
    [
        "User",
        "Delivered PRs",
        "Delivered Lines Added",
        "Delivered Lines Removed",
        "Delivered Lines Net",
        "Delivered Total Change",
        "Avg Delivered Lines/PR",
        "Closed PRs",
        "New Lines Added",
        "Modified Lines Added",
        "Test Lines Added",
        "Production Lines Added",
    ]
}

/// One row per user's merged-only totals (pulled from each `Total` row,
/// same source data as the XLSX Delivered sheet), followed by a final
/// `"GRAND TOTAL"` row summing every user. `Avg Delivered Lines/PR` is
/// derived here (not stored on `Row`) as `delivered_lines_added /
/// delivered_prs`, guarding divide-by-zero — a reviewer-workload signal,
/// since the same total delivered LOC spread across fewer, larger PRs is
/// harder to review than many small ones. Shared by `render_markdown` and
/// `render_html`.
#[allow(clippy::type_complexity)]
pub(super) fn delivered_summary_rows(
    rows: &[Row],
) -> Vec<(
    String,
    u64,
    i64,
    i64,
    i64,
    i64,
    f64,
    u64,
    i64,
    i64,
    i64,
    i64,
)> {
    let mut result = Vec::new();
    let mut grand = (0u64, 0i64, 0i64, 0i64, 0i64, 0u64, 0i64, 0i64, 0i64, 0i64);
    for r in rows.iter().filter(|r| matches!(r.row_type, RowType::Total)) {
        let delivered_prs = r.delivered_prs.unwrap_or(0);
        let delivered_lines_added = r.delivered_lines_added.unwrap_or(0);
        let avg_delivered_lines_per_pr = if delivered_prs > 0 {
            delivered_lines_added as f64 / delivered_prs as f64
        } else {
            0.0
        };
        let entry = (
            r.user.clone(),
            delivered_prs,
            delivered_lines_added,
            r.delivered_lines_removed.unwrap_or(0),
            r.delivered_lines_net.unwrap_or(0),
            r.delivered_lines_total_change.unwrap_or(0),
            avg_delivered_lines_per_pr,
            r.closed_prs.unwrap_or(0),
            r.lines_added_new.unwrap_or(0),
            r.lines_added_modified.unwrap_or(0),
            r.lines_added_test.unwrap_or(0),
            r.lines_added_production.unwrap_or(0),
        );
        grand.0 += entry.1;
        grand.1 += entry.2;
        grand.2 += entry.3;
        grand.3 += entry.4;
        grand.4 += entry.5;
        grand.5 += entry.7;
        grand.6 += entry.8;
        grand.7 += entry.9;
        grand.8 += entry.10;
        grand.9 += entry.11;
        result.push(entry);
    }
    let grand_avg = if grand.0 > 0 {
        grand.1 as f64 / grand.0 as f64
    } else {
        0.0
    };
    result.push((
        "GRAND TOTAL".to_string(),
        grand.0,
        grand.1,
        grand.2,
        grand.3,
        grand.4,
        grand_avg,
        grand.5,
        grand.6,
        grand.7,
        grand.8,
        grand.9,
    ));
    result
}

pub(super) fn opt_i64(v: Option<i64>) -> String {
    v.map(|v| v.to_string()).unwrap_or_default()
}

pub(super) fn opt_u64(v: Option<u64>) -> String {
    v.map(|v| v.to_string()).unwrap_or_default()
}
