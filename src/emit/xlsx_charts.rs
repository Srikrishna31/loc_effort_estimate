//! The seven native XLSX charts on the Delivered sheet, mirroring the
//! inline-SVG HTML charts in `charts_svg.rs` exactly (same titles, same
//! data, GRAND TOTAL excluded).
use anyhow::Result;
use rust_xlsxwriter::{Chart, ChartDataLabel, ChartLegendPosition, ChartType};

/// Seven charts covering different aspects of the same per-user Delivered
/// data, stacked vertically starting at column K (past the data columns):
/// added-vs-removed volume, merged-vs-closed PR split, each user's share of
/// total delivered effort, a new-vs-modified breakdown of what they added,
/// an average-lines-per-PR column chart, a test-vs-production breakdown of
/// what they added, and each user's share of total effort (merged +
/// closed combined). All exclude the GRAND TOTAL row so per-user
/// bars/slices aren't dwarfed by the sum of everyone.
pub(super) fn write_delivered_charts(
    sheet: &mut rust_xlsxwriter::Worksheet,
    last_user_row: u32,
) -> Result<()> {
    let chart_col = 10u16;

    let mut lines_of_code_label = ChartDataLabel::new();
    lines_of_code_label.show_value().set_num_format("#,##0");

    let mut added_vs_removed = Chart::new(ChartType::Column);
    added_vs_removed
        .add_series()
        .set_name("Delivered Lines Added")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 4, last_user_row, 4))
        .set_data_label(&lines_of_code_label);
    added_vs_removed
        .add_series()
        .set_name("Delivered Lines Removed")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 5, last_user_row, 5))
        .set_data_label(&lines_of_code_label);
    added_vs_removed
        .title()
        .set_name("Delivered Lines Added vs Removed by User");
    added_vs_removed
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    added_vs_removed.x_axis().set_name("User");
    added_vs_removed
        .y_axis()
        .set_name("Lines of Code")
        .set_num_format("#,##0");
    sheet.insert_chart(0, chart_col, &added_vs_removed)?;

    let mut pr_count_label = ChartDataLabel::new();
    pr_count_label.show_value();

    let mut pr_split = Chart::new(ChartType::Column);
    pr_split
        .add_series()
        .set_name("Delivered (Merged) PRs")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 1, last_user_row, 1))
        .set_data_label(&pr_count_label);
    pr_split
        .add_series()
        .set_name("Closed PRs")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 9, last_user_row, 9))
        .set_data_label(&pr_count_label);
    pr_split.title().set_name("Merged vs Closed PRs by User");
    pr_split.legend().set_position(ChartLegendPosition::Bottom);
    pr_split.x_axis().set_name("User");
    pr_split.y_axis().set_name("PR Count").set_num_format("0");
    sheet.insert_chart(16, chart_col, &pr_split)?;

    // No set_num_format() here: Excel/LibreOffice apply a data label's
    // num_format to BOTH show_value and show_percentage, so a plain
    // "#,##0" format mangles the 0-1 percentage fraction (e.g. 0.75 rounds
    // down to "1") instead of leaving the percentage in its own default
    // "0%"-style format.
    let mut contribution_share_label = ChartDataLabel::new();
    contribution_share_label.show_percentage().show_value();

    let mut contribution_share = Chart::new(ChartType::Pie);
    contribution_share
        .add_series()
        .set_name("Delivered Total Change")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 7, last_user_row, 7))
        .set_data_label(&contribution_share_label);
    contribution_share
        .title()
        .set_name("Share of Total Delivered Effort by User");
    sheet.insert_chart(32, chart_col, &contribution_share)?;

    let mut new_vs_modified = Chart::new(ChartType::ColumnStacked);
    new_vs_modified
        .add_series()
        .set_name("New Lines Added")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 10, last_user_row, 10))
        .set_data_label(&lines_of_code_label);
    new_vs_modified
        .add_series()
        .set_name("Modified Lines Added")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 11, last_user_row, 11))
        .set_data_label(&lines_of_code_label);
    new_vs_modified
        .title()
        .set_name("New vs Modified Lines Added by User");
    new_vs_modified
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    new_vs_modified.x_axis().set_name("User");
    new_vs_modified
        .y_axis()
        .set_name("Lines of Code")
        .set_num_format("#,##0");
    sheet.insert_chart(48, chart_col, &new_vs_modified)?;

    let mut avg_lines_per_pr_label = ChartDataLabel::new();
    avg_lines_per_pr_label.show_value().set_num_format("0.0");

    let mut avg_lines_per_pr = Chart::new(ChartType::Column);
    avg_lines_per_pr
        .add_series()
        .set_name("Avg Delivered Lines/PR")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 8, last_user_row, 8))
        .set_data_label(&avg_lines_per_pr_label);
    avg_lines_per_pr
        .title()
        .set_name("Average Delivered Lines per PR by User");
    avg_lines_per_pr
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    avg_lines_per_pr.x_axis().set_name("User");
    avg_lines_per_pr
        .y_axis()
        .set_name("Lines per PR")
        .set_num_format("0.0");
    sheet.insert_chart(64, chart_col, &avg_lines_per_pr)?;

    let mut test_vs_production = Chart::new(ChartType::ColumnStacked);
    test_vs_production
        .add_series()
        .set_name("Test Lines Added")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 3, last_user_row, 3))
        .set_data_label(&lines_of_code_label);
    test_vs_production
        .add_series()
        .set_name("Production Lines Added")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 2, last_user_row, 2))
        .set_data_label(&lines_of_code_label);
    test_vs_production
        .title()
        .set_name("Test vs Production Lines Added by User");
    test_vs_production
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    test_vs_production.x_axis().set_name("User");
    test_vs_production
        .y_axis()
        .set_name("Lines of Code")
        .set_num_format("#,##0");
    sheet.insert_chart(80, chart_col, &test_vs_production)?;

    // Same no-num_format caveat as `contribution_share` above: a data
    // label's num_format applies to both show_value and show_percentage.
    let mut total_effort_share_label = ChartDataLabel::new();
    total_effort_share_label.show_percentage().show_value();

    let mut total_effort_share = Chart::new(ChartType::Pie);
    total_effort_share
        .add_series()
        .set_name("Total Change (Merged + Closed)")
        .set_categories(("Delivered", 1, 0, last_user_row, 0))
        .set_values(("Delivered", 1, 12, last_user_row, 12))
        .set_data_label(&total_effort_share_label);
    total_effort_share
        .title()
        .set_name("Share of Total Effort (Merged + Closed) by User");
    sheet.insert_chart(96, chart_col, &total_effort_share)?;

    Ok(())
}
