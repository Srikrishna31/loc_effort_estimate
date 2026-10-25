//! The five native XLSX charts on the Delivered sheet, mirroring the
//! inline-SVG HTML charts in `charts_svg.rs` exactly (same titles, same
//! data, GRAND TOTAL excluded).
use anyhow::Result;
use rust_xlsxwriter::{Chart, ChartDataLabel, ChartLegendPosition, ChartType};

/// Five charts covering different aspects of the same per-user Delivered
/// data, stacked vertically starting at column K (past the data columns):
/// added-vs-removed volume, merged-vs-closed PR split, each user's share of
/// total delivered effort, and a new-vs-modified breakdown of what they
/// added. All exclude the GRAND TOTAL row so per-user bars/slices aren't
/// dwarfed by the sum of everyone.
pub(super) fn write_delivered_charts(
    sheet: &mut rust_xlsxwriter::Worksheet,
    last_user_row: u32,
) -> Result<()> {
    let chart_col = 10u16;

    let mut added_vs_removed = Chart::new(ChartType::Column);
    added_vs_removed
        .add_series()
        .set_name("Delivered Lines Added")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 2, last_user_row, 2));
    added_vs_removed
        .add_series()
        .set_name("Delivered Lines Removed")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 3, last_user_row, 3));
    added_vs_removed
        .title()
        .set_name("Delivered Lines Added vs Removed by User");
    added_vs_removed
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    sheet.insert_chart(0, chart_col, &added_vs_removed)?;

    let mut pr_split = Chart::new(ChartType::Column);
    pr_split
        .add_series()
        .set_name("Delivered (Merged) PRs")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 1, last_user_row, 1));
    pr_split
        .add_series()
        .set_name("Closed PRs")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 7, last_user_row, 7));
    pr_split.title().set_name("Merged vs Closed PRs by User");
    pr_split.legend().set_position(ChartLegendPosition::Bottom);
    sheet.insert_chart(16, chart_col, &pr_split)?;

    let mut contribution_share = Chart::new(ChartType::Pie);
    contribution_share
        .add_series()
        .set_name("Delivered Total Change")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 5, last_user_row, 5))
        .set_data_label(ChartDataLabel::new().show_percentage());
    contribution_share
        .title()
        .set_name("Share of Total Delivered Effort by User");
    sheet.insert_chart(32, chart_col, &contribution_share)?;

    let mut new_vs_modified = Chart::new(ChartType::ColumnStacked);
    new_vs_modified
        .add_series()
        .set_name("New Lines Added")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 8, last_user_row, 8));
    new_vs_modified
        .add_series()
        .set_name("Modified Lines Added")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 9, last_user_row, 9));
    new_vs_modified
        .title()
        .set_name("New vs Modified Lines Added by User");
    new_vs_modified
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    sheet.insert_chart(48, chart_col, &new_vs_modified)?;

    let mut avg_lines_per_pr = Chart::new(ChartType::Column);
    avg_lines_per_pr
        .add_series()
        .set_name("Avg Delivered Lines/PR")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 6, last_user_row, 6));
    avg_lines_per_pr
        .title()
        .set_name("Average Delivered Lines per PR by User");
    avg_lines_per_pr
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    sheet.insert_chart(64, chart_col, &avg_lines_per_pr)?;

    Ok(())
}
