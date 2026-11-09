//! The `.xlsx` outfile renderer: a workbook with one sheet per table
//! (Delivered, optionally Module Summary, LOC Report -- Delivered leads,
//! per the user's "first sheet" request, and Module Summary (when
//! present) follows it directly, ahead of LOC Report), optionally with
//! the native charts from `xlsx_charts.rs` on the Delivered sheet (eight
//! of them: seven over per-user data, plus "Opened vs Merged PRs by
//! Month" folded into the same stack -- Monthly Trends has no sheet of
//! its own). Each sheet carries its own "Legend" block (covering only
//! that sheet's columns) a few rows below and to the right of its table,
//! rather than a single combined "Legend" sheet covering every column
//! across every table.
#[cfg(test)]
mod tests;

use super::legend::{
    churn_legend_columns, delivered_legend_columns, loc_velocity_legend_columns,
    module_legend_columns, open_prs_legend_columns, report_legend_columns,
    weighted_loc_breakdown_legend_columns, weighted_loc_breakdown_orientation,
    weighted_loc_coefficients_legend, weighted_loc_legend,
};
use super::shared::{
    compute_serial_numbers, has_file_rows, has_open_file_rows, has_weighted_loc_rows,
    main_table_headers, module_summary_headers, module_summary_rows, monthly_trend_headers,
    monthly_trend_rows, pareto_sort_and_accumulate, weighted_loc_breakdown_grand_total,
    weighted_loc_breakdown_rows_for_state,
};
use super::xlsx_cells::{
    write_cell_i64, write_cell_module_i64, write_cell_module_u64, write_cell_opt_f64,
    write_cell_opt_i64, write_cell_opt_str, write_cell_opt_u64, write_cell_str,
};
use super::xlsx_charts::{
    write_delivered_charts, write_loc_velocity_charts, write_monthly_trends_chart,
    CHART_ROW_HEIGHT, LAST_PER_USER_CHART_ROW, LOC_VELOCITY_LAST_CHART_ROW,
    MONTHLY_TRENDS_CHART_ROW,
};
use crate::rows::{Row, RowType};
use anyhow::Result;
use rust_xlsxwriter::{Color, Format, Url, Workbook, Worksheet};

pub(super) fn write_xlsx(rows: &[Row], outfile: &str, charts: bool) -> Result<()> {
    let mut workbook = Workbook::new();

    let header_fmt = Format::new().set_bold();
    let subtotal_fmt = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0xDCE6F1));
    let total_fmt = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0xB8CCE4));
    let grand_total_fmt = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0x8EA9DB));
    let file_fmt = Format::new().set_background_color(Color::RGB(0xF2F2F2));
    let module_no_activity_fmt = Format::new()
        .set_font_color(Color::RGB(0xB00000))
        .set_background_color(Color::RGB(0xFDECEA));
    let link_fmt = Format::new()
        .set_font_color(Color::RGB(0x0563C1))
        .set_underline(rust_xlsxwriter::FormatUnderline::Single);

    // "Delivered" is added first so it's the workbook's first sheet, per
    // the user's request (sheet order follows `add_worksheet()` call
    // order in rust_xlsxwriter). The optional "Module Summary" sheet comes
    // right after it, ahead of "LOC Report". Monthly Trends has no sheet
    // of its own -- its hidden data columns and chart are written by
    // `write_delivered_sheet` as part of the Delivered sheet.
    write_delivered_sheet(&mut workbook, rows, &header_fmt, &grand_total_fmt, charts)?;

    write_module_summary_sheet(
        &mut workbook,
        rows,
        &header_fmt,
        &grand_total_fmt,
        &module_no_activity_fmt,
    )?;

    write_loc_velocity_sheet(&mut workbook, rows, &header_fmt, charts)?;

    write_churn_file_sheet(&mut workbook, rows, &header_fmt, &link_fmt)?;

    write_weighted_loc_breakdown_sheet(
        &mut workbook,
        rows,
        &header_fmt,
        &link_fmt,
        &grand_total_fmt,
    )?;

    let worksheet = workbook.add_worksheet();
    worksheet.set_name("LOC Report")?;
    // Freeze "S.No"/"User"/"Title / File" so row context survives a
    // horizontal scroll through the 20+ trailing data columns.
    apply_standard_page_setup(worksheet, 3)?;

    // "File Status" is only ever populated on `File` rows (--file-details);
    // with no file rows it would be blank on every row, so drop the column
    // entirely rather than show empty noise.
    let include_file_status = has_file_rows(rows);
    let include_weighted_loc = has_weighted_loc_rows(rows);
    let serials = compute_serial_numbers(rows);

    let headers = main_table_headers(include_file_status, include_weighted_loc);
    for (col, h) in headers.iter().enumerate() {
        worksheet.write_with_format(0, col as u16, *h, &header_fmt)?;
    }

    // Column indices of "S.No" (0), "User" (1), and "Title / File" (2) are
    // fixed; "File Status" (3) is present only when `include_file_status`.
    // Everything from "Merged On" onward is computed off `base`, and
    // "Repo" trails every other column (see `main_table_headers`), after
    // the optional "Weighted Change Score" columns.
    let file_status_col: u16 = 3;
    let base: u16 = if include_file_status { 4 } else { 3 };
    let weighted_loc_col_count: u16 = if include_weighted_loc { 3 } else { 0 };
    let repo_col = base + 20 + weighted_loc_col_count;

    // `Module` rows have no user/repo/PR data -- they belong on their own
    // "Module Summary" sheet below, not this one. `Open*` rows belong on
    // the separate "Open-WIP PRs" sheet below that. `MonthlyTrend` rows
    // are chart-only, folded into the Delivered sheet. `LocVelocity` rows
    // belong on their own "LOC Velocity" pivot sheet, written just after
    // "Module Summary" below.
    // Weighted Change Score cells always render to exactly 2 decimal
    // places (see `shared::opt_f64`/`weighted_score_cell`'s own
    // `{v:.2}` convention for CSV/Markdown/plain-text) -- XLSX needs its
    // own `num_format` for the same effect, since a cell written with no
    // format falls back to Excel's "General" display (which can show up
    // to ~11 significant digits, inconsistent with every other
    // renderer). One "0.00" variant per row-type background this sheet
    // already uses, so the 2dp format doesn't clobber the
    // Subtotal/Total/GrandTotal row shading.
    let points_fmt = Format::new().set_num_format("0.00");
    let subtotal_points_fmt = subtotal_fmt.clone().set_num_format("0.00");
    let total_points_fmt = total_fmt.clone().set_num_format("0.00");
    let grand_total_points_fmt = grand_total_fmt.clone().set_num_format("0.00");

    let mut next_sheet_row = 1u32;
    for (idx, r) in rows.iter().enumerate() {
        if matches!(
            r.row_type,
            RowType::Module
                | RowType::OpenPr
                | RowType::OpenFile
                | RowType::OpenSubtotal
                | RowType::OpenTotal
                | RowType::OpenGrandTotal
                | RowType::MonthlyTrend
                | RowType::LocVelocity
                | RowType::ChurnFile
        ) {
            continue;
        }
        let row = next_sheet_row;
        next_sheet_row += 1;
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

        let fmt = match r.row_type {
            RowType::Subtotal => Some(&subtotal_fmt),
            RowType::Total => Some(&total_fmt),
            RowType::GrandTotal => Some(&grand_total_fmt),
            RowType::File => Some(&file_fmt),
            RowType::Pr | RowType::Module => None,
            RowType::OpenPr
            | RowType::OpenFile
            | RowType::OpenSubtotal
            | RowType::OpenTotal
            | RowType::OpenGrandTotal
            | RowType::MonthlyTrend
            | RowType::LocVelocity
            | RowType::ChurnFile => {
                unreachable!(
                    "Open*/MonthlyTrend/LocVelocity/ChurnFile rows are filtered out of this sheet above"
                )
            }
        };

        write_cell_opt_u64(worksheet, row, 0, serials[idx], fmt)?;
        write_cell_str(worksheet, row, 1, &r.user, fmt)?;
        // "Title / File" (column 2) is itself the clickable hyperlink
        // straight through to Bitbucket when a PR URL exists, rather than
        // a separate trailing "PR Link"/"PR #" column.
        match r.pr_url.as_deref() {
            Some(url) => {
                let link = Url::new(url).set_text(title_or_file.unwrap_or(""));
                worksheet.write_url_with_format(row, 2, link, &link_fmt)?;
            }
            None => {
                write_cell_opt_str(worksheet, row, 2, title_or_file, fmt)?;
            }
        }
        if include_file_status {
            write_cell_opt_str(
                worksheet,
                row,
                file_status_col,
                r.file_status.as_deref(),
                fmt,
            )?;
        }
        write_cell_str(worksheet, row, base, merged, fmt)?;
        write_cell_opt_str(worksheet, row, base + 1, r.pr_state.as_deref(), fmt)?;
        write_cell_i64(worksheet, row, base + 2, r.lines_added, fmt)?;
        write_cell_i64(worksheet, row, base + 3, r.lines_removed, fmt)?;
        write_cell_i64(worksheet, row, base + 4, r.lines_net, fmt)?;
        write_cell_i64(worksheet, row, base + 5, r.lines_total_change, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 6, r.lines_added_new, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 7, r.lines_removed_new, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 8, r.lines_added_modified, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 9, r.lines_removed_modified, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 10, r.lines_added_test, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 11, r.lines_removed_test, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 12, r.lines_added_production, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 13, r.lines_removed_production, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 14, r.comment_lines_added, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 15, r.comment_lines_removed, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 16, r.source_lines_added, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 17, r.source_lines_removed, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 18, r.blank_lines_added, fmt)?;
        write_cell_opt_i64(worksheet, row, base + 19, r.blank_lines_removed, fmt)?;
        if include_weighted_loc {
            let weighted_fmt = match r.row_type {
                RowType::Subtotal => Some(&subtotal_points_fmt),
                RowType::Total => Some(&total_points_fmt),
                RowType::GrandTotal => Some(&grand_total_points_fmt),
                _ => Some(&points_fmt),
            };
            write_cell_opt_f64(worksheet, row, base + 20, r.weighted_points_added, weighted_fmt)?;
            write_cell_opt_f64(
                worksheet,
                row,
                base + 21,
                r.weighted_points_removed,
                weighted_fmt,
            )?;
            write_cell_opt_str(
                worksheet,
                row,
                base + 22,
                r.weighted_loc_status.as_deref(),
                fmt,
            )?;
        }
        write_cell_str(worksheet, row, repo_col, &r.repo, fmt)?;
    }

    let mut widths: Vec<f64> = vec![8.0, 20.0, 50.0];
    if include_file_status {
        widths.push(10.0);
    }
    widths.extend_from_slice(&[
        12.0, 10.0, 12.0, 14.0, 10.0, 12.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 12.0, 12.0,
        12.0, 12.0, 12.0, 12.0, 12.0,
    ]);
    if include_weighted_loc {
        widths.extend_from_slice(&[14.0, 14.0, 14.0]);
    }
    widths.push(12.0); // Repo
    for (col, w) in widths.iter().enumerate() {
        worksheet.set_column_width(col as u16, *w)?;
    }

    // This sheet's own Legend block, offset a couple of blank rows below
    // the table and well to the right of every real data column (col 30
    // clears "Repo" even with "Weighted Change Score" columns present --
    // up to 28 real columns -- with room to spare) so it never shares a
    // column with (and can't have its width clobbered by) the table
    // itself.
    write_xlsx_legend_block(
        worksheet,
        next_sheet_row + 2,
        30,
        &header_fmt,
        &report_legend_columns(),
    )?;
    if include_weighted_loc {
        write_xlsx_plain_lines(
            worksheet,
            next_sheet_row + 2 + report_legend_columns().len() as u32 + 3,
            30,
            &weighted_loc_legend(),
        )?;
    }

    write_open_prs_sheet(
        &mut workbook,
        rows,
        &header_fmt,
        &subtotal_fmt,
        &total_fmt,
        &grand_total_fmt,
        &file_fmt,
        &link_fmt,
    )?;

    workbook.save(outfile)?;
    Ok(())
}

/// The optional "Open-WIP PRs" sheet (only added when at least one
/// `Open*` row is present, i.e. `--no-open-prs` was not set and some
/// tracked user has open PRs): same column layout/formatting as the "LOC
/// Report" sheet (see `write_xlsx`'s main loop), but over `OpenPr`/
/// `OpenFile`/`OpenSubtotal`/`OpenTotal`/`OpenGrandTotal` rows only.
/// (Excel sheet names can't contain `/`, hence "Open-WIP PRs" rather than
/// "Open/WIP PRs".)
#[allow(clippy::too_many_arguments)]
fn write_open_prs_sheet(
    workbook: &mut Workbook,
    rows: &[Row],
    header_fmt: &Format,
    subtotal_fmt: &Format,
    total_fmt: &Format,
    grand_total_fmt: &Format,
    file_fmt: &Format,
    link_fmt: &Format,
) -> Result<()> {
    let open_rows: Vec<&Row> = rows
        .iter()
        .filter(|r| {
            matches!(
                r.row_type,
                RowType::OpenPr
                    | RowType::OpenFile
                    | RowType::OpenSubtotal
                    | RowType::OpenTotal
                    | RowType::OpenGrandTotal
            )
        })
        .collect();
    if open_rows.is_empty() {
        return Ok(());
    }

    let sheet = workbook.add_worksheet();
    sheet.set_name("Open-WIP PRs")?;
    apply_standard_page_setup(sheet, 3)?;

    let include_file_status = has_open_file_rows(rows);
    let serials = compute_serial_numbers(rows);

    let headers = main_table_headers(include_file_status, false);
    for (col, h) in headers.iter().enumerate() {
        sheet.write_with_format(0, col as u16, *h, header_fmt)?;
    }

    let file_status_col: u16 = 3;
    let base: u16 = if include_file_status { 4 } else { 3 };

    let mut next_sheet_row = 1u32;
    for (idx, r) in rows.iter().enumerate() {
        if !matches!(
            r.row_type,
            RowType::OpenPr
                | RowType::OpenFile
                | RowType::OpenSubtotal
                | RowType::OpenTotal
                | RowType::OpenGrandTotal
        ) {
            continue;
        }
        let row = next_sheet_row;
        next_sheet_row += 1;
        let merged = if matches!(r.row_type, RowType::OpenPr) {
            r.merged_on.as_deref().unwrap_or("")
        } else {
            ""
        };
        let merged = &merged[..merged.len().min(10)];
        let title_or_file = if matches!(r.row_type, RowType::OpenFile) {
            r.file_path.as_deref()
        } else {
            r.title.as_deref()
        };

        let fmt = match r.row_type {
            RowType::OpenSubtotal => Some(subtotal_fmt),
            RowType::OpenTotal => Some(total_fmt),
            RowType::OpenGrandTotal => Some(grand_total_fmt),
            RowType::OpenFile => Some(file_fmt),
            RowType::OpenPr => None,
            _ => unreachable!("filtered to open row types above"),
        };

        write_cell_opt_u64(sheet, row, 0, serials[idx], fmt)?;
        write_cell_str(sheet, row, 1, &r.user, fmt)?;
        match r.pr_url.as_deref() {
            Some(url) => {
                let link = Url::new(url).set_text(title_or_file.unwrap_or(""));
                sheet.write_url_with_format(row, 2, link, link_fmt)?;
            }
            None => {
                write_cell_opt_str(sheet, row, 2, title_or_file, fmt)?;
            }
        }
        if include_file_status {
            write_cell_opt_str(sheet, row, file_status_col, r.file_status.as_deref(), fmt)?;
        }
        write_cell_str(sheet, row, base, merged, fmt)?;
        write_cell_opt_str(sheet, row, base + 1, r.pr_state.as_deref(), fmt)?;
        write_cell_i64(sheet, row, base + 2, r.lines_added, fmt)?;
        write_cell_i64(sheet, row, base + 3, r.lines_removed, fmt)?;
        write_cell_i64(sheet, row, base + 4, r.lines_net, fmt)?;
        write_cell_i64(sheet, row, base + 5, r.lines_total_change, fmt)?;
        write_cell_opt_i64(sheet, row, base + 6, r.lines_added_new, fmt)?;
        write_cell_opt_i64(sheet, row, base + 7, r.lines_removed_new, fmt)?;
        write_cell_opt_i64(sheet, row, base + 8, r.lines_added_modified, fmt)?;
        write_cell_opt_i64(sheet, row, base + 9, r.lines_removed_modified, fmt)?;
        write_cell_opt_i64(sheet, row, base + 10, r.lines_added_test, fmt)?;
        write_cell_opt_i64(sheet, row, base + 11, r.lines_removed_test, fmt)?;
        write_cell_opt_i64(sheet, row, base + 12, r.lines_added_production, fmt)?;
        write_cell_opt_i64(sheet, row, base + 13, r.lines_removed_production, fmt)?;
        write_cell_opt_i64(sheet, row, base + 14, r.comment_lines_added, fmt)?;
        write_cell_opt_i64(sheet, row, base + 15, r.comment_lines_removed, fmt)?;
        write_cell_opt_i64(sheet, row, base + 16, r.source_lines_added, fmt)?;
        write_cell_opt_i64(sheet, row, base + 17, r.source_lines_removed, fmt)?;
        write_cell_opt_i64(sheet, row, base + 18, r.blank_lines_added, fmt)?;
        write_cell_opt_i64(sheet, row, base + 19, r.blank_lines_removed, fmt)?;
        write_cell_str(sheet, row, base + 20, &r.repo, fmt)?;
    }

    let mut widths: Vec<f64> = vec![8.0, 20.0, 50.0];
    if include_file_status {
        widths.push(10.0);
    }
    widths.extend_from_slice(&[
        12.0, 10.0, 12.0, 14.0, 10.0, 12.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 12.0, 12.0,
        12.0, 12.0, 12.0, 12.0, 12.0,
    ]);
    for (col, w) in widths.iter().enumerate() {
        sheet.set_column_width(col as u16, *w)?;
    }

    write_xlsx_legend_block(
        sheet,
        next_sheet_row + 2,
        27,
        header_fmt,
        &open_prs_legend_columns(),
    )?;

    Ok(())
}

/// Writes one sheet's own "Legend" block: a bold "Legend" title followed
/// by a "Column"/"Meaning" two-column table, starting at `(start_row,
/// start_col)` -- a gap below and to the right of that same sheet's data
/// table (see callers), rather than every sheet sharing one combined
/// "Legend" sheet covering every column across every table.
fn write_xlsx_legend_block(
    sheet: &mut rust_xlsxwriter::Worksheet,
    start_row: u32,
    start_col: u16,
    bold_fmt: &Format,
    columns: &[(&'static str, &'static str)],
) -> Result<()> {
    sheet.write_with_format(start_row, start_col, "Legend", bold_fmt)?;
    sheet.write_with_format(start_row + 1, start_col, "Column", bold_fmt)?;
    sheet.write_with_format(start_row + 1, start_col + 1, "Meaning", bold_fmt)?;
    for (idx, (label, desc)) in columns.iter().enumerate() {
        let row = start_row + 2 + idx as u32;
        sheet.write_with_format(row, start_col, *label, bold_fmt)?;
        sheet.write(row, start_col + 1, *desc)?;
    }
    sheet.set_column_width(start_col, 42.0)?;
    sheet.set_column_width(start_col + 1, 110.0)?;
    Ok(())
}

/// Applies a consistent page setup to a sheet whose header row sits at
/// row 0: freezes that row plus `freeze_cols` leading columns
/// (`set_freeze_panes`) so they stay visible while scrolling in Excel
/// (pass 0 to freeze just the header row), repeats the header row as the
/// print title row on every printed page, and switches to landscape A4
/// with the printed width capped to one page
/// (`set_print_fit_to_pages(1, 0)` -- unlimited pages tall, but never
/// more than one page wide). Without this, a worksheet wider than one
/// printed page silently splits its columns across several separate
/// pages instead of just growing taller. Call right after
/// `add_worksheet()`/`set_name()`, before any data is written.
fn apply_standard_page_setup(sheet: &mut Worksheet, freeze_cols: u16) -> Result<()> {
    sheet.set_freeze_panes(1, freeze_cols)?;
    sheet.set_repeat_rows(0, 0)?;
    sheet.set_landscape();
    sheet.set_paper_size(9); // A4
    sheet.set_print_fit_to_pages(1, 0);
    Ok(())
}

/// Same print-layout fix as `apply_standard_page_setup` (landscape A4,
/// fit-to-one-page-wide), but for sheets that don't have a single header
/// row at a fixed position -- e.g. "Weighted Change Breakdown", which
/// stacks two independently-headed tables -- so no freeze panes/repeated
/// print-title row is set (there's no one row to pin).
fn apply_print_only_page_setup(sheet: &mut Worksheet) {
    sheet.set_landscape();
    sheet.set_paper_size(9); // A4
    sheet.set_print_fit_to_pages(1, 0);
}

/// Writes a flat list of pre-formatted legend/notice lines a couple of
/// rows below a sheet's own "Legend" block, as plain single-cell lines
/// rather than a second Column/Meaning table -- mirrors
/// `markdown::md_weighted_loc_notice`'s placement rationale. Used for
/// both the "LOC Report" sheet's `--weighted-loc` disclaimer (caveat,
/// unit, heuristic, model/version provenance) and the "Weighted Change
/// Breakdown" sheet's own coefficients reference.
fn write_xlsx_plain_lines(
    sheet: &mut rust_xlsxwriter::Worksheet,
    start_row: u32,
    start_col: u16,
    lines: &[String],
) -> Result<()> {
    for (idx, line) in lines.iter().enumerate() {
        sheet.write(start_row + idx as u32, start_col, line.as_str())?;
    }
    Ok(())
}

/// The optional "Module Summary" sheet (only added when at least one
/// `Module` row is present, i.e. `modules:` was configured -- see
/// `config::Config::modules`/`module_stats::build_module_rows`): one row
/// per configured module (plus the built-in "(other)" catch-all, always
/// last), with Delivered (merged-only) and Closed (declined-only)
/// PR/file/line totals, followed by a final "GRAND TOTAL" row summing
/// every module (see `module_summary_rows`), same pattern as the
/// "Delivered" sheet's trailing grand total. No "Worked On" column
/// group: it's always exactly Delivered + Closed.
fn write_module_summary_sheet(
    workbook: &mut Workbook,
    rows: &[Row],
    header_fmt: &Format,
    grand_total_fmt: &Format,
    module_no_activity_fmt: &Format,
) -> Result<()> {
    let module_rows = module_summary_rows(rows);
    if module_rows.is_empty() {
        return Ok(());
    }

    let sheet = workbook.add_worksheet();
    sheet.set_name("Module Summary")?;
    apply_standard_page_setup(sheet, 1)?;

    let headers = module_summary_headers();
    for (col, h) in headers.iter().enumerate() {
        sheet.write_with_format(0, col as u16, *h, header_fmt)?;
    }

    for (idx, entry) in module_rows.iter().enumerate() {
        let row = (idx + 1) as u32;
        let fmt = if entry.no_activity {
            Some(module_no_activity_fmt)
        } else {
            (entry.module == "GRAND TOTAL").then_some(grand_total_fmt)
        };
        write_cell_str(sheet, row, 0, &entry.module, fmt)?;
        write_cell_module_u64(sheet, row, 1, entry.delivered_prs, fmt)?;
        write_cell_module_u64(sheet, row, 2, entry.delivered_files, fmt)?;
        write_cell_module_i64(sheet, row, 3, entry.delivered_added, fmt)?;
        write_cell_module_i64(sheet, row, 4, entry.delivered_removed, fmt)?;
        write_cell_module_i64(sheet, row, 5, entry.delivered_net, fmt)?;
        write_cell_module_u64(sheet, row, 6, entry.closed_prs, fmt)?;
        write_cell_module_i64(sheet, row, 7, entry.closed_added, fmt)?;
        write_cell_module_i64(sheet, row, 8, entry.closed_removed, fmt)?;
        write_cell_module_i64(sheet, row, 9, entry.closed_net, fmt)?;
    }

    let widths: [f64; 10] = [24.0, 14.0, 14.0, 16.0, 16.0, 14.0, 10.0, 16.0, 16.0, 14.0];
    for (col, w) in widths.iter().enumerate() {
        sheet.set_column_width(col as u16, *w)?;
    }

    // This sheet's own Legend block, a couple of blank rows below the
    // table and a couple of columns to the right of it (the table only
    // uses columns 0-9).
    let legend_row = module_rows.len() as u32 + 1 + 2;
    write_xlsx_legend_block(sheet, legend_row, 12, header_fmt, &module_legend_columns())?;
    Ok(())
}

/// The optional "LOC Velocity" sheet (only added when at least one
/// `LocVelocity` row is present, i.e. `--bucket` scanned at least one
/// merged PR): CLI parity with the dashboard's §1.2 pivot export (see
/// `dashboard::xlsx_export::write_loc_trends_xlsx`) -- same "pivot
/// (buckets as columns)" shape, one row per user and four numeric columns
/// (PRs Opened/PRs Merged/Added/Removed) per bucket, but a fresh
/// implementation over `Row` rather than a reuse of that dashboard-only
/// function (which takes `LocTrendRow`, a type the CLI never builds) --
/// same "dashboard never reuses CLI rendering code, and vice versa"
/// convention already established by `xlsx_export.rs`'s own header
/// comment. With `--charts` and at least two buckets, also adds a
/// per-bucket (summed across every user) "PRs Opened vs Merged" and
/// "Lines Added vs Removed" chart pair below a hidden aggregate grid --
/// see `write_loc_velocity_charts`.
fn write_loc_velocity_sheet(
    workbook: &mut Workbook,
    rows: &[Row],
    header_fmt: &Format,
    charts: bool,
) -> Result<()> {
    let velocity_rows: Vec<&Row> = rows
        .iter()
        .filter(|r| matches!(r.row_type, RowType::LocVelocity))
        .collect();
    if velocity_rows.is_empty() {
        return Ok(());
    }

    let sheet = workbook.add_worksheet();
    sheet.set_name("LOC Velocity")?;
    // Freeze "User" too: this pivot grows 4 columns per bucket, so a
    // multi-month report scrolls horizontally almost immediately.
    apply_standard_page_setup(sheet, 1)?;

    // `velocity_rows` is bucket-major (see
    // `loc_velocity_stats::build_loc_velocity_rows`) -- a consecutive
    // dedup recovers the chronological bucket axis, and the first
    // bucket's slice recovers the user axis, without re-sorting either
    // (same technique `dashboard::xlsx_export` uses).
    let mut buckets: Vec<&str> = Vec::new();
    for r in &velocity_rows {
        if buckets.last().copied() != r.bucket.as_deref() {
            if let Some(b) = r.bucket.as_deref() {
                buckets.push(b);
            }
        }
    }
    let users: Vec<&str> = match velocity_rows.first() {
        Some(first) => velocity_rows
            .iter()
            .take_while(|r| r.bucket == first.bucket)
            .map(|r| r.user.as_str())
            .collect(),
        None => Vec::new(),
    };

    sheet.write_with_format(0, 0, "User", header_fmt)?;
    for (i, b) in buckets.iter().enumerate() {
        let col = 1 + (i as u16) * 4;
        sheet.write_with_format(0, col, format!("{b} PRs Opened"), header_fmt)?;
        sheet.write_with_format(0, col + 1, format!("{b} PRs Merged"), header_fmt)?;
        sheet.write_with_format(0, col + 2, format!("{b} Added"), header_fmt)?;
        sheet.write_with_format(0, col + 3, format!("{b} Removed"), header_fmt)?;
    }

    let cells: std::collections::HashMap<(&str, &str), &Row> = velocity_rows
        .iter()
        .filter_map(|r| r.bucket.as_deref().map(|b| ((b, r.user.as_str()), *r)))
        .collect();

    for (row_idx, user) in users.iter().enumerate() {
        let row = 1 + row_idx as u32;
        write_cell_str(sheet, row, 0, user, None)?;
        for (i, b) in buckets.iter().enumerate() {
            let col = 1 + (i as u16) * 4;
            let (opened, merged, added, removed) = cells
                .get(&(*b, *user))
                .map(|r| {
                    (
                        r.bucket_prs_opened.unwrap_or(0),
                        r.bucket_prs_merged.unwrap_or(0),
                        r.bucket_lines_added.unwrap_or(0),
                        r.bucket_lines_removed.unwrap_or(0),
                    )
                })
                .unwrap_or((0, 0, 0, 0));
            write_cell_i64(sheet, row, col, opened, None)?;
            write_cell_i64(sheet, row, col + 1, merged, None)?;
            write_cell_i64(sheet, row, col + 2, added, None)?;
            write_cell_i64(sheet, row, col + 3, removed, None)?;
        }
    }

    sheet.set_column_width(0, 20.0)?;
    for i in 0..buckets.len() {
        let col = 1 + (i as u16) * 4;
        sheet.set_column_width(col, 14.0)?;
        sheet.set_column_width(col + 1, 14.0)?;
        sheet.set_column_width(col + 2, 14.0)?;
        sheet.set_column_width(col + 3, 14.0)?;
    }

    // A bucket-major (rather than the pivot table's user-major) grid
    // feeding the two charts below: a native XLSX chart series needs a
    // single contiguous range per series, which the pivot table above
    // can't offer directly for "one series per user across buckets" (a
    // given user's values there sit at a fixed *row* but a stride-4
    // *column* per bucket, not a contiguous range). This grid inverts
    // that: one row per bucket, and for every user, one column pair per
    // chart (PRs Opened/Merged, then separately Lines Added/Removed).
    // Needs at least two buckets for a meaningful trend -- same
    // reasoning as the Monthly Trends chart requiring at least two
    // months.
    let agg_col = 1 + (buckets.len() as u16) * 4;
    let charts_drawn = charts && buckets.len() >= 2;
    if charts_drawn {
        let n = users.len() as u16;
        let pr_block_start = agg_col + 1;
        let lines_block_start = pr_block_start + 2 * n;

        sheet.write_with_format(0, agg_col, "Bucket", header_fmt)?;
        for (i, user) in users.iter().enumerate() {
            let i = i as u16;
            sheet.write_with_format(0, pr_block_start + 2 * i, format!("{user} PRs Opened"), header_fmt)?;
            sheet.write_with_format(0, pr_block_start + 2 * i + 1, format!("{user} PRs Merged"), header_fmt)?;
            sheet.write_with_format(0, lines_block_start + 2 * i, format!("{user} Lines Added"), header_fmt)?;
            sheet.write_with_format(0, lines_block_start + 2 * i + 1, format!("{user} Lines Removed"), header_fmt)?;
        }

        for (row_idx, b) in buckets.iter().enumerate() {
            let row = 1 + row_idx as u32;
            write_cell_str(sheet, row, agg_col, b, None)?;
            for (i, user) in users.iter().enumerate() {
                let i = i as u16;
                let (opened, merged, added, removed) = cells
                    .get(&(*b, *user))
                    .map(|r| {
                        (
                            r.bucket_prs_opened.unwrap_or(0),
                            r.bucket_prs_merged.unwrap_or(0),
                            r.bucket_lines_added.unwrap_or(0),
                            r.bucket_lines_removed.unwrap_or(0),
                        )
                    })
                    .unwrap_or((0, 0, 0, 0));
                write_cell_i64(sheet, row, pr_block_start + 2 * i, opened, None)?;
                write_cell_i64(sheet, row, pr_block_start + 2 * i + 1, merged, None)?;
                write_cell_i64(sheet, row, lines_block_start + 2 * i, added, None)?;
                write_cell_i64(sheet, row, lines_block_start + 2 * i + 1, removed, None)?;
            }
        }

        let last_hidden_col = lines_block_start + 2 * n - 1;
        for c in agg_col..=last_hidden_col {
            sheet.set_column_hidden(c)?;
        }

        let user_columns: Vec<(String, u16, u16, u16, u16)> = users
            .iter()
            .enumerate()
            .map(|(i, user)| {
                let i = i as u16;
                (
                    (*user).to_string(),
                    pr_block_start + 2 * i,
                    pr_block_start + 2 * i + 1,
                    lines_block_start + 2 * i,
                    lines_block_start + 2 * i + 1,
                )
            })
            .collect();

        let chart_col = last_hidden_col + 2;
        let last_bucket_row = buckets.len() as u32;
        write_loc_velocity_charts(sheet, agg_col, last_bucket_row, chart_col, &user_columns)?;
    }

    // Same "legend below the chart stack, at column 0" fix as the
    // Delivered sheet's own charts (see its header comment): the hidden
    // aggregate columns above are treated as zero-width when
    // `rust_xlsxwriter` positions a floating object, so a legend placed
    // to the side of them (this sheet's own placement when no charts are
    // drawn) can collide with a chart's actual pixel-width box. Below
    // everything sidesteps that column math entirely.
    if charts_drawn {
        let legend_row = (users.len() as u32 + 1 + 2).max(LOC_VELOCITY_LAST_CHART_ROW + CHART_ROW_HEIGHT + 2);
        write_xlsx_legend_block(sheet, legend_row, 0, header_fmt, &loc_velocity_legend_columns())?;
    } else {
        let legend_col = 1 + (buckets.len() as u16) * 4 + 1;
        write_xlsx_legend_block(
            sheet,
            users.len() as u32 + 1 + 2,
            legend_col,
            header_fmt,
            &loc_velocity_legend_columns(),
        )?;
    }
    Ok(())
}

/// The optional "High-Churn Files" sheet (only added when at least one
/// `ChurnFile` row is present, i.e. `--file-churn` was used): a flat,
/// already-sorted-descending-by-churn-percentage list, one row per
/// changed file across every matched merged+closed PR -- no
/// threshold/top-N cap, mirroring the plain-text/Markdown/HTML renderers
/// of the same section (see `table::push_churn_section`,
/// `markdown::render_churn_markdown`, `html::render_churn_html`). Unlike
/// "LOC Velocity" above, this is a flat ranked list rather than a pivot,
/// so it follows "Module Summary"'s simpler one-row-per-entry shape
/// instead.
fn write_churn_file_sheet(
    workbook: &mut Workbook,
    rows: &[Row],
    header_fmt: &Format,
    link_fmt: &Format,
) -> Result<()> {
    let churn_rows: Vec<&Row> = rows
        .iter()
        .filter(|r| matches!(r.row_type, RowType::ChurnFile))
        .collect();
    if churn_rows.is_empty() {
        return Ok(());
    }

    let sheet = workbook.add_worksheet();
    sheet.set_name("High-Churn Files")?;
    apply_standard_page_setup(sheet, 1)?;

    let headers = [
        "File",
        "Churn %",
        "Pre-PR Lines",
        "Lines Added",
        "Lines Removed",
        "Total Change",
        "PR #",
        "PR State",
        "User",
        "Repo",
    ];
    for (col, h) in headers.iter().enumerate() {
        sheet.write_with_format(0, col as u16, *h, header_fmt)?;
    }

    for (idx, r) in churn_rows.iter().enumerate() {
        let row = (idx + 1) as u32;
        // "File" (column 0) is itself the clickable hyperlink straight
        // through to the PR that touched it, same "cell is the link"
        // convention as the "LOC Report" sheet's "Title / File" column.
        match r.pr_url.as_deref() {
            Some(url) => {
                let link = Url::new(url).set_text(r.file_path.as_deref().unwrap_or(""));
                sheet.write_url_with_format(row, 0, link, link_fmt)?;
            }
            None => {
                write_cell_opt_str(sheet, row, 0, r.file_path.as_deref(), None)?;
            }
        }
        write_cell_opt_f64(sheet, row, 1, r.churn_pct, None)?;
        write_cell_opt_i64(sheet, row, 2, r.pre_pr_lines, None)?;
        write_cell_i64(sheet, row, 3, r.lines_added, None)?;
        write_cell_i64(sheet, row, 4, r.lines_removed, None)?;
        write_cell_i64(sheet, row, 5, r.lines_total_change, None)?;
        write_cell_opt_u64(sheet, row, 6, r.pr_id, None)?;
        write_cell_opt_str(sheet, row, 7, r.pr_state.as_deref(), None)?;
        write_cell_str(sheet, row, 8, &r.user, None)?;
        write_cell_str(sheet, row, 9, &r.repo, None)?;
    }

    let widths: [f64; 10] = [50.0, 10.0, 13.0, 13.0, 14.0, 14.0, 8.0, 10.0, 18.0, 18.0];
    for (col, w) in widths.iter().enumerate() {
        sheet.set_column_width(col as u16, *w)?;
    }

    let legend_row = churn_rows.len() as u32 + 1 + 2;
    write_xlsx_legend_block(sheet, legend_row, 12, header_fmt, &churn_legend_columns())?;
    Ok(())
}

/// The optional "Weighted Change Breakdown" sheet (only added when at
/// least one `Pr` row carries a computed `weighted_loc_breakdown`, i.e.
/// `--weighted-loc` was used and at least one PR scored ok/partial): the
/// per-PR novelty-bucket/artifact-category detail behind the "LOC
/// Report" sheet's rollup Weighted Change Score Added/Removed columns.
/// Two separate stacked tables -- "Merged PRs" then "Closed PRs" -- each
/// with its own header row and trailing GRAND TOTAL row scoped to just
/// that subset, per the user's request to not mix delivered and declined
/// effort in one table (same split `delivered_*`/`closed_*` already make
/// everywhere else in this report); a state with zero scored PRs gets no
/// table at all, same "no rows -> no section" rule the whole sheet
/// follows. One shared "Legend" block sits below both tables. XLSX/HTML
/// only (see `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 11 "corrected
/// scope") -- CSV/Markdown never get this sheet/section.
fn write_weighted_loc_breakdown_sheet(
    workbook: &mut Workbook,
    rows: &[Row],
    header_fmt: &Format,
    link_fmt: &Format,
    grand_total_fmt: &Format,
) -> Result<()> {
    let merged_rows = weighted_loc_breakdown_rows_for_state(rows, "merged");
    let closed_rows = weighted_loc_breakdown_rows_for_state(rows, "closed");
    if merged_rows.is_empty() && closed_rows.is_empty() {
        return Ok(());
    }

    let sheet = workbook.add_worksheet();
    sheet.set_name("Weighted Change Breakdown")?;
    // No single header row at a fixed position here (two stacked tables
    // with their own headers below a notice block), so print-layout only.
    apply_print_only_page_setup(sheet);

    let widths: [f64; 20] = [
        40.0, 10.0, 18.0, 18.0, 14.0, 10.0, 14.0, 10.0, 15.0, 16.0, 12.0, 10.0, 10.0, 10.0, 10.0,
        13.0, 10.0, 16.0, 13.0, 15.0,
    ];
    for (col, w) in widths.iter().enumerate() {
        sheet.set_column_width(col as u16, *w)?;
    }

    let orientation = weighted_loc_breakdown_orientation();
    write_xlsx_plain_lines(sheet, 0, 0, &orientation)?;
    let mut next_row = orientation.len() as u32 + 1;
    if !merged_rows.is_empty() {
        next_row = write_weighted_loc_breakdown_table(
            sheet,
            next_row,
            "Merged PRs",
            &merged_rows,
            header_fmt,
            link_fmt,
            grand_total_fmt,
        )?;
    }
    if !closed_rows.is_empty() {
        if next_row > 0 {
            next_row += 1;
        }
        next_row = write_weighted_loc_breakdown_table(
            sheet,
            next_row,
            "Closed PRs",
            &closed_rows,
            header_fmt,
            link_fmt,
            grand_total_fmt,
        )?;
    }

    let legend_row = next_row + 2;
    write_xlsx_legend_block(
        sheet,
        legend_row,
        20,
        header_fmt,
        &weighted_loc_breakdown_legend_columns(),
    )?;
    write_xlsx_plain_lines(
        sheet,
        legend_row + 2 + weighted_loc_breakdown_legend_columns().len() as u32 + 1,
        20,
        &weighted_loc_coefficients_legend(),
    )?;
    Ok(())
}

/// Writes one state-scoped table of the "Weighted Change Breakdown" sheet
/// starting at `start_row`: a bold "{label} (N)" section title, the
/// header row (`"Title"` leading -- the PR's title text as a clickable
/// hyperlink through to the PR, same `main_row_values`-style "cell text
/// is the link" convention the main "LOC Report" table's "Title / File"
/// column uses, replacing this sheet's old bare "PR #" column), one row
/// per entry in `breakdown_rows`, and a trailing GRAND TOTAL row scoped
/// to just this subset (`weighted_loc_breakdown_grand_total` summing only
/// `breakdown_rows`, not the whole sheet). Returns the first unused row
/// after the GRAND TOTAL row, so the caller can stack the next table (or
/// the legend) directly below with no overlap.
#[allow(clippy::too_many_arguments)]
fn write_weighted_loc_breakdown_table(
    sheet: &mut Worksheet,
    start_row: u32,
    label: &str,
    breakdown_rows: &[&Row],
    header_fmt: &Format,
    link_fmt: &Format,
    grand_total_fmt: &Format,
) -> Result<u32> {
    write_cell_str(
        sheet,
        start_row,
        0,
        &format!("{label} ({})", breakdown_rows.len()),
        Some(header_fmt),
    )?;

    let header_row_idx = start_row + 1;
    let headers = [
        "Title",
        "User",
        "Production Pts",
        "Test Pts",
        "Formatting Pts",
        "Low Pts",
        "Medium-Low Pts",
        "Medium-High Pts",
        "High Pts",
        "Move Pts",
        "Moved Lines",
        "% PR Moved",
        "New Pts",
        "Comment Pts",
        "Doc Pts",
        "Traceability Pts",
        "Added Points",
        "Removed Points",
        "Repo",
    ];
    for (col, h) in headers.iter().enumerate() {
        sheet.write_with_format(header_row_idx, col as u16, *h, header_fmt)?;
    }

    // Same "0.00" num_format rationale as the "LOC Report" sheet's own
    // Weighted Change Score cells (see `write_xlsx`'s `points_fmt`
    // comment): a cell with no format shows Excel's "General" display,
    // inconsistent with every other renderer's `{v:.2}` convention.
    let points_fmt = Format::new().set_num_format("0.00");
    // "% PR Moved" is a derived percentage (`WeightedLocBreakdown::
    // move_pct`, already scaled *100) -- a dedicated literal "%" suffix
    // format so Excel shows e.g. "18.42%" rather than the bare number.
    let pct_fmt = Format::new().set_num_format("0.00\"%\"");

    for (idx, r) in breakdown_rows.iter().enumerate() {
        let row = header_row_idx + 1 + idx as u32;
        // Callers already filtered to `Some(_)` only.
        let Some(b) = r.weighted_loc_breakdown else {
            continue;
        };
        let title = r.title.as_deref().unwrap_or("");
        // "Title" (column 0) is itself the clickable hyperlink straight
        // through to the PR, same "cell is the link" convention as the
        // "High-Churn Files" sheet's "File" column.
        match r.pr_url.as_deref() {
            Some(url) => {
                let link = Url::new(url).set_text(title);
                sheet.write_url_with_format(row, 0, link, link_fmt)?;
            }
            None => {
                write_cell_str(sheet, row, 0, title, None)?;
            }
        }
        write_cell_str(sheet, row, 1, &r.user, None)?;
        write_cell_opt_f64(sheet, row, 2, Some(b.production_points), Some(&points_fmt))?;
        write_cell_opt_f64(sheet, row, 3, Some(b.test_points), Some(&points_fmt))?;
        write_cell_opt_f64(sheet, row, 4, Some(b.formatting_points), Some(&points_fmt))?;
        write_cell_opt_f64(sheet, row, 5, Some(b.low_points), Some(&points_fmt))?;
        write_cell_opt_f64(sheet, row, 6, Some(b.medium_low_points), Some(&points_fmt))?;
        write_cell_opt_f64(sheet, row, 7, Some(b.medium_high_points), Some(&points_fmt))?;
        write_cell_opt_f64(sheet, row, 8, Some(b.high_points), Some(&points_fmt))?;
        write_cell_opt_f64(sheet, row, 9, Some(b.move_points), Some(&points_fmt))?;
        write_cell_opt_u64(sheet, row, 10, Some(b.moved_lines), None)?;
        write_cell_opt_f64(sheet, row, 11, Some(b.move_pct()), Some(&pct_fmt))?;
        write_cell_opt_f64(sheet, row, 12, Some(b.new_points), Some(&points_fmt))?;
        write_cell_opt_f64(sheet, row, 13, Some(b.comment_points), Some(&points_fmt))?;
        write_cell_opt_f64(sheet, row, 14, Some(b.doc_points), Some(&points_fmt))?;
        write_cell_opt_f64(sheet, row, 15, Some(b.traceability_points), Some(&points_fmt))?;
        write_cell_opt_f64(sheet, row, 16, Some(b.added_points), Some(&points_fmt))?;
        write_cell_opt_f64(sheet, row, 17, Some(b.removed_points), Some(&points_fmt))?;
        write_cell_str(sheet, row, 18, &r.repo, None)?;
    }

    // Trailing "GRAND TOTAL" row, same convention/format as the Delivered
    // and Module Summary sheets' own synthesized totals row, scoped to
    // just this state's subset.
    let grand_total_row = header_row_idx + 1 + breakdown_rows.len() as u32;
    let g = weighted_loc_breakdown_grand_total(breakdown_rows);
    write_cell_str(
        sheet,
        grand_total_row,
        0,
        "GRAND TOTAL",
        Some(grand_total_fmt),
    )?;
    write_cell_str(sheet, grand_total_row, 1, "", Some(grand_total_fmt))?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        2,
        Some(g.production_points),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        3,
        Some(g.test_points),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        4,
        Some(g.formatting_points),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        5,
        Some(g.low_points),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        6,
        Some(g.medium_low_points),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        7,
        Some(g.medium_high_points),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        8,
        Some(g.high_points),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        9,
        Some(g.move_points),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_u64(
        sheet,
        grand_total_row,
        10,
        Some(g.moved_lines),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        11,
        Some(g.move_pct()),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        12,
        Some(g.new_points),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        13,
        Some(g.comment_points),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        14,
        Some(g.doc_points),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        15,
        Some(g.traceability_points),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        16,
        Some(g.added_points),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        17,
        Some(g.removed_points),
        Some(grand_total_fmt),
    )?;
    write_cell_str(sheet, grand_total_row, 18, "", Some(grand_total_fmt))?;

    Ok(grand_total_row + 1)
}

/// A one-row-per-user table of delivered (merged-only) totals, pulled from
/// each user's existing `Total` row (which already carries `delivered_*`,
/// `closed_prs`, and the merged-only new/modified split). Lets a reader see
/// "what shipped" per person at a glance, without wading through the
/// merged+closed headline or per-repo subtotals. With `charts: true`, also
/// adds a handful of clustered/stacked/pie charts covering different
/// aspects of the same per-user data (see `write_delivered_charts`).
/// "Production Lines Added"/"Test Lines Added" (Production first) sit
/// right after "Delivered PRs", per the user's requested order. "New Lines
/// Added"/"Modified Lines Added" are written as two trailing *hidden*
/// columns (K/L) rather than dropped outright: they aren't a visible table
/// column anymore, but the "New vs Modified Lines Added by User" chart
/// still needs a cell range to read from. A third trailing *hidden*
/// column (M) carries each user's **total effort** `lines_total_change`
/// (merged + closed combined, the same `Total` row's headline figure, not
/// the merged-only `delivered_lines_total_change`), feeding the "Share of
/// Total Effort (Merged + Closed) by User" chart. Three more trailing
/// *hidden* columns (T/U/V, 19-21) carry the Month/Opened PRs/Merged PRs
/// grid (one row per calendar month, zero-filled, chronological, plus a
/// trailing "TOTAL" row -- see `monthly_trend_rows`), written only when
/// at least one `MonthlyTrend` row is present: Monthly Trends has no
/// sheet, table, or legend of its own, chart-only and folded into this
/// sheet's own chart stack (see `write_monthly_trends_chart`) right after
/// the seven per-user charts, mirroring the HTML renderer's single
/// combined gallery (`render_charts_html`).
fn write_delivered_sheet(
    workbook: &mut Workbook,
    rows: &[Row],
    header_fmt: &Format,
    grand_total_fmt: &Format,
    charts: bool,
) -> Result<()> {
    let sheet = workbook.add_worksheet();
    sheet.set_name("Delivered")?;
    apply_standard_page_setup(sheet, 1)?;

    let headers = [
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
        "New Lines Added",
        "Modified Lines Added",
        "Total Change (Merged + Closed)",
    ];
    for (col, h) in headers.iter().enumerate() {
        sheet.write_with_format(0, col as u16, *h, header_fmt)?;
    }
    // `Avg Delivered Lines/PR` is a division result, so it needs an
    // explicit 2-decimal num_format -- otherwise Excel shows it at
    // "General" precision, inconsistent with every other rounded figure
    // in the report.
    let avg_fmt = Format::new().set_num_format("0.00");
    let grand_total_avg_fmt = grand_total_fmt.clone().set_num_format("0.00");

    let mut next_row = 1u32;
    // Field order matches the new column layout: prs, production, test,
    // added, removed, net, total_change, closed, new, modified, total
    // effort change.
    let mut grand = (
        0u64, 0i64, 0i64, 0i64, 0i64, 0i64, 0i64, 0u64, 0i64, 0i64, 0i64,
    );
    // Collected alongside the main per-user columns so the two Pareto
    // charts' sorted-descending-with-cumulative-% helper columns (13-15,
    // 16-18, written after this loop) can be built from the same data
    // without a second pass over `rows`.
    let mut pareto_users: Vec<String> = Vec::new();
    let mut delivered_total_change_vals: Vec<f64> = Vec::new();
    let mut total_effort_change_vals: Vec<f64> = Vec::new();
    for r in rows.iter().filter(|r| matches!(r.row_type, RowType::Total)) {
        let delivered_prs = r.delivered_prs.unwrap_or(0);
        let delivered_lines_added = r.delivered_lines_added.unwrap_or(0);
        let avg_delivered_lines_per_pr = if delivered_prs > 0 {
            Some(delivered_lines_added as f64 / delivered_prs as f64)
        } else {
            None
        };
        write_cell_str(sheet, next_row, 0, &r.user, None)?;
        write_cell_opt_u64(sheet, next_row, 1, r.delivered_prs, None)?;
        write_cell_opt_i64(sheet, next_row, 2, r.lines_added_production, None)?;
        write_cell_opt_i64(sheet, next_row, 3, r.lines_added_test, None)?;
        write_cell_opt_i64(sheet, next_row, 4, r.delivered_lines_added, None)?;
        write_cell_opt_i64(sheet, next_row, 5, r.delivered_lines_removed, None)?;
        write_cell_opt_i64(sheet, next_row, 6, r.delivered_lines_net, None)?;
        write_cell_opt_i64(sheet, next_row, 7, r.delivered_lines_total_change, None)?;
        write_cell_opt_f64(sheet, next_row, 8, avg_delivered_lines_per_pr, Some(&avg_fmt))?;
        write_cell_opt_u64(sheet, next_row, 9, r.closed_prs, None)?;
        write_cell_opt_i64(sheet, next_row, 10, r.lines_added_new, None)?;
        write_cell_opt_i64(sheet, next_row, 11, r.lines_added_modified, None)?;
        write_cell_i64(sheet, next_row, 12, r.lines_total_change, None)?;
        pareto_users.push(r.user.clone());
        delivered_total_change_vals.push(r.delivered_lines_total_change.unwrap_or(0) as f64);
        total_effort_change_vals.push(r.lines_total_change as f64);
        grand.0 += delivered_prs;
        grand.1 += r.lines_added_production.unwrap_or(0);
        grand.2 += r.lines_added_test.unwrap_or(0);
        grand.3 += delivered_lines_added;
        grand.4 += r.delivered_lines_removed.unwrap_or(0);
        grand.5 += r.delivered_lines_net.unwrap_or(0);
        grand.6 += r.delivered_lines_total_change.unwrap_or(0);
        grand.7 += r.closed_prs.unwrap_or(0);
        grand.8 += r.lines_added_new.unwrap_or(0);
        grand.9 += r.lines_added_modified.unwrap_or(0);
        grand.10 += r.lines_total_change;
        next_row += 1;
    }
    // Capture the per-user row range before writing GRAND TOTAL underneath,
    // so charts compare users against each other without the grand total's
    // much larger bar/slice distorting the scale.
    let last_user_row = next_row - 1;

    let grand_avg = if grand.0 > 0 {
        Some(grand.3 as f64 / grand.0 as f64)
    } else {
        None
    };
    write_cell_str(sheet, next_row, 0, "GRAND TOTAL", Some(grand_total_fmt))?;
    write_cell_opt_u64(sheet, next_row, 1, Some(grand.0), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 2, Some(grand.1), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 3, Some(grand.2), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 4, Some(grand.3), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 5, Some(grand.4), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 6, Some(grand.5), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 7, Some(grand.6), Some(grand_total_fmt))?;
    write_cell_opt_f64(sheet, next_row, 8, grand_avg, Some(&grand_total_avg_fmt))?;
    write_cell_opt_u64(sheet, next_row, 9, Some(grand.7), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 10, Some(grand.8), Some(grand_total_fmt))?;
    write_cell_opt_i64(sheet, next_row, 11, Some(grand.9), Some(grand_total_fmt))?;
    write_cell_i64(sheet, next_row, 12, grand.10, Some(grand_total_fmt))?;

    // Chart-only helper columns 13-15 and 16-18: the same per-user names
    // and "Delivered Total Change"/"Total Change (Merged + Closed)"
    // values as columns 0/7/12 above, but sorted descending by value with
    // a running cumulative-share fraction alongside -- what the two
    // Pareto charts in `write_delivered_charts` plot their bars and
    // cumulative-% line from (a native XLSX chart can only reference real
    // sheet cells, so the sort/accumulate has to be materialized here
    // rather than computed chart-side). Mirrors
    // `pareto_sort_and_accumulate`'s use in the HTML/SVG renderer exactly,
    // so both outputs agree.
    let (sorted_users_a, sorted_vals_a, cumulative_a) =
        pareto_sort_and_accumulate(&pareto_users, &delivered_total_change_vals);
    let (sorted_users_b, sorted_vals_b, cumulative_b) =
        pareto_sort_and_accumulate(&pareto_users, &total_effort_change_vals);
    for (i, user) in sorted_users_a.iter().enumerate() {
        let row = 1 + i as u32;
        write_cell_str(sheet, row, 13, user, None)?;
        write_cell_opt_f64(sheet, row, 14, Some(sorted_vals_a[i]), None)?;
        write_cell_opt_f64(sheet, row, 15, Some(cumulative_a[i]), None)?;
    }
    for (i, user) in sorted_users_b.iter().enumerate() {
        let row = 1 + i as u32;
        write_cell_str(sheet, row, 16, user, None)?;
        write_cell_opt_f64(sheet, row, 17, Some(sorted_vals_b[i]), None)?;
        write_cell_opt_f64(sheet, row, 18, Some(cumulative_b[i]), None)?;
    }

    let widths: [f64; 19] = [
        20.0, 14.0, 18.0, 16.0, 18.0, 18.0, 16.0, 18.0, 18.0, 12.0, 16.0, 18.0, 22.0, 20.0, 18.0,
        14.0, 20.0, 18.0, 14.0,
    ];
    for (col, w) in widths.iter().enumerate() {
        sheet.set_column_width(col as u16, *w)?;
    }
    // "New Lines Added"/"Modified Lines Added"/"Total Change (Merged +
    // Closed)" are chart-only now (see delivered_summary_display_values in
    // shared.rs, which the Markdown/HTML renderers use to drop them from
    // display); hide the columns here too rather than deleting them, so
    // write_delivered_charts below still has real cells to point its
    // series at. Columns 13-18 are the Pareto helper columns above --
    // chart-only in the same sense, never meant for display.
    sheet.set_column_hidden(10)?;
    sheet.set_column_hidden(11)?;
    sheet.set_column_hidden(13)?;
    sheet.set_column_hidden(14)?;
    sheet.set_column_hidden(15)?;
    sheet.set_column_hidden(16)?;
    sheet.set_column_hidden(17)?;
    sheet.set_column_hidden(18)?;
    sheet.set_column_hidden(12)?;

    // The Month/Opened PRs/Merged PRs grid, chart-only (see the doc
    // comment above): only written with `--charts` set, since without it
    // there is no chart to show and a hidden-but-present grid would serve
    // no purpose (mirrors the old standalone sheet's "skip entirely"
    // behavior). Excludes the trailing "TOTAL" row from the chart's
    // x-axis -- same reasoning as the per-user charts excluding GRAND
    // TOTAL -- and needs at least one real month row for a meaningful
    // chart.
    let mut monthly_chart_drawn = false;
    if charts {
        let trend_rows = monthly_trend_rows(rows);
        if !trend_rows.is_empty() {
            let last_month_row = trend_rows.len() as u32 - 1;
            if last_month_row >= 1 {
                let headers = monthly_trend_headers();
                for (col, h) in headers.iter().enumerate() {
                    sheet.write_with_format(0, 19 + col as u16, *h, header_fmt)?;
                }
                for (idx, (month, opened, merged)) in trend_rows.iter().enumerate() {
                    let row = (idx + 1) as u32;
                    let fmt = (month == "TOTAL").then_some(grand_total_fmt);
                    write_cell_str(sheet, row, 19, month, fmt)?;
                    write_cell_opt_u64(sheet, row, 20, Some(*opened), fmt)?;
                    write_cell_opt_u64(sheet, row, 21, Some(*merged), fmt)?;
                }
                sheet.set_column_width(19, 14.0)?;
                sheet.set_column_width(20, 14.0)?;
                sheet.set_column_width(21, 14.0)?;
                sheet.set_column_hidden(19)?;
                sheet.set_column_hidden(20)?;
                sheet.set_column_hidden(21)?;

                write_monthly_trends_chart(sheet, last_month_row)?;
                monthly_chart_drawn = true;
            }
        }
    }

    let per_user_charts_drawn = charts && last_user_row >= 1;
    if per_user_charts_drawn {
        write_delivered_charts(sheet, last_user_row)?;
    }

    // This sheet's own Legend block. Putting it a couple of columns to
    // the right of the table (as every other sheet's legend does) doesn't
    // work here: a hidden column is treated as zero-width when
    // `rust_xlsxwriter` positions a floating object
    // (`Worksheet::column_pixel_width`), and columns 10-21 above are ALL
    // hidden helper columns, so each chart's fixed-pixel box sails straight
    // through them before any real column width accumulates -- landing
    // many columns further right than its nominal "floats over K-R"
    // position, which used to collide with a legend placed at column 24.
    // Placing the legend below the entire chart stack instead sidesteps
    // that column math completely: a row past every chart's bottom edge is
    // clear regardless of how far right any chart's box actually extends.
    let legend_row = if per_user_charts_drawn || monthly_chart_drawn {
        let last_chart_row = if monthly_chart_drawn {
            MONTHLY_TRENDS_CHART_ROW
        } else {
            LAST_PER_USER_CHART_ROW
        };
        (next_row + 2).max(last_chart_row + CHART_ROW_HEIGHT + 2)
    } else {
        next_row + 2
    };
    write_xlsx_legend_block(sheet, legend_row, 0, header_fmt, &delivered_legend_columns())?;
    Ok(())
}
