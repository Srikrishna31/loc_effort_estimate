//! The eight native XLSX charts on the Delivered sheet -- seven over
//! per-user data plus "Opened vs Merged PRs by Month" (Monthly Trends has
//! no sheet of its own; its chart is folded into this same stack) --
//! mirroring the inline-SVG HTML charts in `charts_svg.rs` exactly (same
//! titles, same data, GRAND TOTAL/trailing TOTAL row excluded).
use anyhow::Result;
use rust_xlsxwriter::{Chart, ChartDataLabel, ChartLegendPosition, ChartType};

/// Row anchor of the eighth and last chart slot in the Delivered sheet's
/// stack ("Opened vs Merged PRs by Month", see `write_monthly_trends_chart`),
/// one 16-row stride past the sixth per-user chart at row 80 (the two
/// Pareto charts at row 32 now sit side by side rather than each taking
/// their own vertical slot -- see `PARETO_CHART_COL2` -- so the stack is
/// one slot shorter than it used to be). Exposed so `xlsx/mod.rs` can
/// compute a legend/footer row guaranteed clear of the chart stack's
/// bottom edge without duplicating (and risking drift from) this literal.
pub(super) const MONTHLY_TRENDS_CHART_ROW: u32 = 96;

/// Row anchor of the sixth and last *per-user* chart slot in the single-
/// column part of the stack ("Test vs Production Lines Added by User"),
/// used by `xlsx/mod.rs` as the chart stack's bottom anchor when no
/// monthly-trends chart is drawn. The two Pareto (bar+cumulative-line)
/// charts at row 32 don't extend this, since they sit side by side at
/// the same row rather than below it.
pub(super) const LAST_PER_USER_CHART_ROW: u32 = 80;

/// Column anchor of the second of the two side-by-side Pareto charts at
/// row 32 (see `write_delivered_charts`). Must clear the first chart's
/// own ~480px-wide rendered box, which starts at `chart_col`'s real-width
/// pixel offset and runs through the sheet's hidden helper columns
/// (10-21, see `write_delivered_sheet`) before it starts consuming any
/// real column's width -- so anchoring the second chart anywhere inside
/// or just past that hidden run would still land its top-left corner at
/// (or very near) the same pixel X as the first chart's, overlapping
/// rather than sitting beside it. column 30 gives roughly eight real
/// (non-hidden) columns of clearance past the first chart's own box,
/// confirmed by rendering both to PDF via LibreOffice and inspecting the
/// page image.
pub(super) const PARETO_CHART_COL2: u16 = 30;

/// Rows a single chart's default height (288px) occupies at the default
/// row height (20px): 288 / 20 = 14.4, rounded up to 15 so `chart_row +
/// CHART_ROW_HEIGHT` is always past the chart's actual bottom edge, never
/// short of it.
pub(super) const CHART_ROW_HEIGHT: u32 = 15;

/// Seven charts covering different aspects of the same per-user Delivered
/// data, stacked vertically starting at column K (past the data columns):
/// added-vs-removed volume, merged-vs-closed PR split, each user's share of
/// total delivered effort (as a Pareto chart: a column series sorted
/// descending, combined via `Chart::combine` with a line series on a
/// secondary 0-100% axis for the running cumulative percentage), a
/// new-vs-modified breakdown of what they added, an average-lines-per-PR
/// column chart, a test-vs-production breakdown of what they added, and
/// each user's share of total effort (merged + closed combined, also a
/// Pareto chart). All exclude the GRAND TOTAL row so per-user bars aren't
/// dwarfed by the sum of everyone. An eighth chart, "Opened vs Merged PRs
/// by Month" (see `write_monthly_trends_chart`), continues the same
/// vertical stack when monthly trend data is present -- call it
/// separately since it renders independently of whether any delivered
/// users exist.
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

    // Pareto chart: a column series (per-user "Delivered Total Change",
    // sorted descending -- see the hidden helper columns 13-15 written by
    // `write_delivered_sheet` via `pareto_sort_and_accumulate`) combined
    // with a line series on a secondary 0-100% axis for the running
    // cumulative share, closing out at exactly 100% on the last bar.
    // Replaces the old one-slice-per-user pie chart, which got unreadable
    // as the user count grew.
    let mut pareto_bar_label = ChartDataLabel::new();
    pareto_bar_label.show_value().set_num_format("#,##0");

    let mut delivered_effort_bars = Chart::new(ChartType::Column);
    delivered_effort_bars
        .add_series()
        .set_name("Delivered Total Change")
        .set_categories(("Delivered", 1, 13, last_user_row, 13))
        .set_values(("Delivered", 1, 14, last_user_row, 14))
        .set_data_label(&pareto_bar_label);
    delivered_effort_bars
        .title()
        .set_name("Share of Total Delivered Effort by User");
    delivered_effort_bars
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    delivered_effort_bars.x_axis().set_name("User");
    delivered_effort_bars
        .y_axis()
        .set_name("Lines of Code")
        .set_num_format("#,##0");

    // Same no-num_format caveat as the data-label comment elsewhere: a
    // data label's num_format affects show_value's rendering directly
    // here (there's no show_percentage involved), so "0%" is safe and
    // intentional on this line series.
    let mut pareto_line_label = ChartDataLabel::new();
    pareto_line_label.show_value().set_num_format("0%");

    let mut delivered_effort_cumulative = Chart::new(ChartType::Line);
    delivered_effort_cumulative
        .add_series()
        .set_name("Cumulative %")
        .set_categories(("Delivered", 1, 13, last_user_row, 13))
        .set_values(("Delivered", 1, 15, last_user_row, 15))
        .set_data_label(&pareto_line_label)
        .set_secondary_axis(true);

    delivered_effort_bars.combine(&delivered_effort_cumulative);
    delivered_effort_bars
        .y2_axis()
        .set_name("Cumulative %")
        .set_num_format("0%")
        .set_min(0.0)
        .set_max(1.0);
    sheet.insert_chart(32, chart_col, &delivered_effort_bars)?;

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
    avg_lines_per_pr_label.show_value().set_num_format("0.00");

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
        .set_num_format("0.00");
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

    // Same Pareto construction as `delivered_effort_bars` above, over the
    // sorted-and-accumulated "Total Change (Merged + Closed)" helper
    // columns 16-18.
    let mut total_effort_bar_label = ChartDataLabel::new();
    total_effort_bar_label.show_value().set_num_format("#,##0");

    let mut total_effort_bars = Chart::new(ChartType::Column);
    total_effort_bars
        .add_series()
        .set_name("Total Change (Merged + Closed)")
        .set_categories(("Delivered", 1, 16, last_user_row, 16))
        .set_values(("Delivered", 1, 17, last_user_row, 17))
        .set_data_label(&total_effort_bar_label);
    total_effort_bars
        .title()
        .set_name("Share of Total Effort (Merged + Closed) by User");
    total_effort_bars
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    total_effort_bars.x_axis().set_name("User");
    total_effort_bars
        .y_axis()
        .set_name("Lines of Code")
        .set_num_format("#,##0");

    let mut total_effort_line_label = ChartDataLabel::new();
    total_effort_line_label.show_value().set_num_format("0%");

    let mut total_effort_cumulative = Chart::new(ChartType::Line);
    total_effort_cumulative
        .add_series()
        .set_name("Cumulative %")
        .set_categories(("Delivered", 1, 16, last_user_row, 16))
        .set_values(("Delivered", 1, 18, last_user_row, 18))
        .set_data_label(&total_effort_line_label)
        .set_secondary_axis(true);

    total_effort_bars.combine(&total_effort_cumulative);
    total_effort_bars
        .y2_axis()
        .set_name("Cumulative %")
        .set_num_format("0%")
        .set_min(0.0)
        .set_max(1.0);
    // Same row as `delivered_effort_bars` above, in the second Pareto
    // chart column -- side by side rather than its own vertical slot, so
    // the two bar+cumulative-line combo charts (the pair this report
    // calls out specifically as "paired bar+line charts") sit next to
    // each other for a direct visual comparison.
    sheet.insert_chart(32, PARETO_CHART_COL2, &total_effort_bars)?;

    Ok(())
}

/// The eighth chart in the Delivered sheet's stack (see
/// `write_delivered_charts`, same `chart_col`, continuing the same
/// 16-row vertical spacing one slot past "Share of Total Effort (Merged +
/// Closed) by User" at row 96): a grouped column chart comparing "Opened
/// PRs" (by `created_on`, including still-open PRs) against "Merged PRs"
/// for each month in chronological order -- mirroring
/// `render_charts_html`'s inline-SVG equivalent exactly (same titles,
/// same data, trailing "TOTAL" row excluded). Reads from the Delivered
/// sheet's own hidden Month/Opened PRs/Merged PRs columns (19-21, written
/// by `write_delivered_sheet`) rather than a separate "Monthly Trends"
/// sheet -- Monthly Trends has no sheet, table, or legend of its own
/// anymore, chart-only and folded into this one gallery. `last_month_row`
/// is the sheet row of the last real month (the hidden grid starts at
/// row 1; the trailing "TOTAL" row sits one row past it and is
/// deliberately not included here, same reasoning as the other charts
/// excluding GRAND TOTAL).
pub(super) fn write_monthly_trends_chart(
    sheet: &mut rust_xlsxwriter::Worksheet,
    last_month_row: u32,
) -> Result<()> {
    let chart_col = 10u16;

    let mut pr_count_label = ChartDataLabel::new();
    pr_count_label.show_value();

    let mut opened_vs_merged = Chart::new(ChartType::Column);
    opened_vs_merged
        .add_series()
        .set_name("Opened PRs")
        .set_categories(("Delivered", 1, 19, last_month_row, 19))
        .set_values(("Delivered", 1, 20, last_month_row, 20))
        .set_data_label(&pr_count_label);
    opened_vs_merged
        .add_series()
        .set_name("Merged PRs")
        .set_categories(("Delivered", 1, 19, last_month_row, 19))
        .set_values(("Delivered", 1, 21, last_month_row, 21))
        .set_data_label(&pr_count_label);
    opened_vs_merged
        .title()
        .set_name("Opened vs Merged PRs by Month");
    opened_vs_merged
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    opened_vs_merged.x_axis().set_name("Month");
    opened_vs_merged
        .y_axis()
        .set_name("PR Count")
        .set_num_format("0");
    sheet.insert_chart(MONTHLY_TRENDS_CHART_ROW, chart_col, &opened_vs_merged)?;

    Ok(())
}

/// Row stride between one user's chart pair and the next on the "LOC
/// Velocity" sheet (see `write_loc_velocity_charts`): one 16-row step,
/// same spacing convention as every other chart stack in this module
/// (`CHART_ROW_HEIGHT` rounded up, plus a one-row buffer).
pub(super) const LOC_VELOCITY_CHART_ROW_STRIDE: u32 = 16;

/// Column offset of the second (Lines Added/Removed) chart in each
/// user's side-by-side pair on the "LOC Velocity" sheet, relative to
/// `chart_col` (the first/PRs chart's column). Same reasoning as
/// `PARETO_CHART_COL2`: must clear the first chart's own ~480px-wide
/// rendered box, confirmed by rendering to PDF via LibreOffice and
/// inspecting the page image.
pub(super) const LOC_VELOCITY_CHART_COL2_OFFSET: u16 = 9;

/// The chart gallery on the "LOC Velocity" sheet (see `xlsx/mod.rs`'s
/// `write_loc_velocity_sheet`): one small-multiple pair of charts *per
/// user* -- "PRs Opened & Merged by User per Bucket" and "Lines Added vs
/// Removed by User per Bucket", each with exactly two series (Opened/
/// Merged, or Added/Removed) -- rather than one combined chart carrying
/// 2*N series (and 2*N bars in every bucket's group) across every user
/// at once. The combined form became unreadable well before team size
/// reached the handful of users a typical report covers; mirrors the
/// small-multiples fix already applied to the HTML renderer's own
/// gallery (see `html.rs`'s `render_velocity_charts_html`), just laid
/// out as a grid of native charts instead of flex-wrapped inline SVG:
/// each user's pair sits on its own row (`LOC_VELOCITY_CHART_ROW_STRIDE`
/// apart), the PRs chart at `chart_col` and the Lines chart
/// `LOC_VELOCITY_CHART_COL2_OFFSET` columns further right, so the two
/// stay legible side by side regardless of how many users or buckets the
/// report covers. `bucket_col` is the hidden grid's own bucket-label
/// column (the shared category axis for every chart); `user_columns` is,
/// per user, the `(name, prs_opened_col, prs_merged_col,
/// lines_added_col, lines_removed_col)` quad of that same hidden grid
/// (written by `write_loc_velocity_sheet` just for these charts to point
/// at, since a native XLSX chart can only reference real sheet cells,
/// and the sheet's own pivot table lays per-user values out at a stride
/// the chart axis can't follow -- see that function's own comment).
/// `last_bucket_row` is the sheet row of the last bucket (data starts at
/// row 1, since row 0 is the grid's own header).
pub(super) fn write_loc_velocity_charts(
    sheet: &mut rust_xlsxwriter::Worksheet,
    bucket_col: u16,
    last_bucket_row: u32,
    chart_col: u16,
    user_columns: &[(String, u16, u16, u16, u16)],
) -> Result<()> {
    let mut pr_count_label = ChartDataLabel::new();
    pr_count_label.show_value();
    let mut lines_of_code_label = ChartDataLabel::new();
    lines_of_code_label.show_value().set_num_format("#,##0");
    let chart_col2 = chart_col + LOC_VELOCITY_CHART_COL2_OFFSET;

    for (i, (user, opened_col, merged_col, added_col, removed_col)) in
        user_columns.iter().enumerate()
    {
        let row = i as u32 * LOC_VELOCITY_CHART_ROW_STRIDE;

        let mut prs_by_user = Chart::new(ChartType::Column);
        prs_by_user
            .add_series()
            .set_name("Opened")
            .set_categories(("LOC Velocity", 1, bucket_col, last_bucket_row, bucket_col))
            .set_values(("LOC Velocity", 1, *opened_col, last_bucket_row, *opened_col))
            .set_data_label(&pr_count_label);
        prs_by_user
            .add_series()
            .set_name("Merged")
            .set_categories(("LOC Velocity", 1, bucket_col, last_bucket_row, bucket_col))
            .set_values(("LOC Velocity", 1, *merged_col, last_bucket_row, *merged_col))
            .set_data_label(&pr_count_label);
        prs_by_user
            .title()
            .set_name(&format!("PRs Opened & Merged by User per Bucket - {user}"));
        prs_by_user
            .legend()
            .set_position(ChartLegendPosition::Bottom);
        prs_by_user.x_axis().set_name("Bucket");
        prs_by_user
            .y_axis()
            .set_name("PR Count")
            .set_num_format("0");
        sheet.insert_chart(row, chart_col, &prs_by_user)?;

        let mut lines_by_user = Chart::new(ChartType::Column);
        lines_by_user
            .add_series()
            .set_name("Added")
            .set_categories(("LOC Velocity", 1, bucket_col, last_bucket_row, bucket_col))
            .set_values(("LOC Velocity", 1, *added_col, last_bucket_row, *added_col))
            .set_data_label(&lines_of_code_label);
        lines_by_user
            .add_series()
            .set_name("Removed")
            .set_categories(("LOC Velocity", 1, bucket_col, last_bucket_row, bucket_col))
            .set_values((
                "LOC Velocity",
                1,
                *removed_col,
                last_bucket_row,
                *removed_col,
            ))
            .set_data_label(&lines_of_code_label);
        lines_by_user.title().set_name(&format!(
            "Lines Added vs Removed by User per Bucket - {user}"
        ));
        lines_by_user
            .legend()
            .set_position(ChartLegendPosition::Bottom);
        lines_by_user.x_axis().set_name("Bucket");
        lines_by_user
            .y_axis()
            .set_name("Lines of Code")
            .set_num_format("#,##0");
        sheet.insert_chart(row, chart_col2, &lines_by_user)?;
    }

    Ok(())
}

/// The two-chart gallery on the "LOC Report" sheet (see `xlsx/mod.rs`'s
/// inline writer): "PRs by User (Merged + Closed)" and "Lines Added vs
/// Removed by User (Merged + Closed)" -- distinct data from the
/// Delivered sheet's own charts (merged-only), since this is the full
/// per-PR/file detail table and its headline totals are merged+closed
/// combined (see each `Row::prs`/`lines_added`/`lines_removed` field's
/// own doc comment on `Total` rows). Built from a small hidden aggregate
/// grid at `agg_col` (`User | PRs | Lines Added | Lines Removed`, one row
/// per user, header at row 0, data rows 1..=`last_row`) that `xlsx/mod.rs`
/// writes from this sheet's own `Total` rows just for these charts to
/// point at -- same "a native chart can only reference real sheet cells"
/// reasoning as the Delivered/LOC Velocity charts' own hidden grids.
/// Stacked vertically one `CHART_ROW_HEIGHT` apart, same convention as
/// `write_monthly_trends_chart` continuing an existing stack.
pub(super) fn write_loc_report_charts(
    sheet: &mut rust_xlsxwriter::Worksheet,
    agg_col: u16,
    last_row: u32,
    chart_col: u16,
) -> Result<()> {
    let user_col = agg_col;
    let prs_col = agg_col + 1;
    let added_col = agg_col + 2;
    let removed_col = agg_col + 3;

    let mut pr_count_label = ChartDataLabel::new();
    pr_count_label.show_value();

    let mut prs_by_user = Chart::new(ChartType::Column);
    prs_by_user
        .add_series()
        .set_name("PRs")
        .set_categories(("LOC Report", 1, user_col, last_row, user_col))
        .set_values(("LOC Report", 1, prs_col, last_row, prs_col))
        .set_data_label(&pr_count_label);
    prs_by_user
        .title()
        .set_name("PRs by User (Merged + Closed)");
    prs_by_user
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    prs_by_user.x_axis().set_name("User");
    prs_by_user
        .y_axis()
        .set_name("PR Count")
        .set_num_format("0");
    sheet.insert_chart(0, chart_col, &prs_by_user)?;

    let mut lines_of_code_label = ChartDataLabel::new();
    lines_of_code_label.show_value().set_num_format("#,##0");

    let mut lines_by_user = Chart::new(ChartType::Column);
    lines_by_user
        .add_series()
        .set_name("Added")
        .set_categories(("LOC Report", 1, user_col, last_row, user_col))
        .set_values(("LOC Report", 1, added_col, last_row, added_col))
        .set_data_label(&lines_of_code_label);
    lines_by_user
        .add_series()
        .set_name("Removed")
        .set_categories(("LOC Report", 1, user_col, last_row, user_col))
        .set_values(("LOC Report", 1, removed_col, last_row, removed_col))
        .set_data_label(&lines_of_code_label);
    lines_by_user
        .title()
        .set_name("Lines Added vs Removed by User (Merged + Closed)");
    lines_by_user
        .legend()
        .set_position(ChartLegendPosition::Bottom);
    lines_by_user.x_axis().set_name("User");
    lines_by_user
        .y_axis()
        .set_name("Lines of Code")
        .set_num_format("#,##0");
    sheet.insert_chart(CHART_ROW_HEIGHT + 1, chart_col, &lines_by_user)?;

    Ok(())
}
