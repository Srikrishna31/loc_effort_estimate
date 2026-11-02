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
    delivered_legend_columns, module_legend_columns, open_prs_legend_columns, report_legend_columns,
};
use super::shared::{
    compute_serial_numbers, has_file_rows, has_open_file_rows, main_table_headers,
    module_summary_headers, module_summary_rows, monthly_trend_headers, monthly_trend_rows,
    pareto_sort_and_accumulate,
};
use super::xlsx_cells::{
    write_cell_i64, write_cell_module_i64, write_cell_module_u64, write_cell_opt_f64,
    write_cell_opt_i64, write_cell_opt_str, write_cell_opt_u64, write_cell_str,
};
use super::xlsx_charts::{write_delivered_charts, write_monthly_trends_chart};
use crate::rows::{Row, RowType};
use anyhow::Result;
use rust_xlsxwriter::{Color, Format, Url, Workbook};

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

    let worksheet = workbook.add_worksheet();
    worksheet.set_name("LOC Report")?;

    // "File Status" is only ever populated on `File` rows (--file-details);
    // with no file rows it would be blank on every row, so drop the column
    // entirely rather than show empty noise.
    let include_file_status = has_file_rows(rows);
    let serials = compute_serial_numbers(rows);

    let headers = main_table_headers(include_file_status);
    for (col, h) in headers.iter().enumerate() {
        worksheet.write_with_format(0, col as u16, *h, &header_fmt)?;
    }

    // Column indices of "S.No" (0), "User" (1), and "Title / File" (2) are
    // fixed; "File Status" (3) is present only when `include_file_status`.
    // Everything from "Merged On" onward is computed off `base`, and
    // "Repo" trails every other column (see `main_table_headers`).
    let file_status_col: u16 = 3;
    let base: u16 = if include_file_status { 4 } else { 3 };

    // `Module` rows have no user/repo/PR data -- they belong on their own
    // "Module Summary" sheet below, not this one. `Open*` rows belong on
    // the separate "Open-WIP PRs" sheet below that. `MonthlyTrend` rows
    // belong on their own "Monthly Trends" sheet, written just after
    // "Module Summary" below.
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
            | RowType::MonthlyTrend => {
                unreachable!("Open*/MonthlyTrend rows are filtered out of this sheet above")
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
        write_cell_str(worksheet, row, base + 20, &r.repo, fmt)?;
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
        worksheet.set_column_width(col as u16, *w)?;
    }

    // This sheet's own Legend block, offset a couple of blank rows below
    // the table and well to the right of every real data column (col 27
    // clears "Repo", the last of up to 25 columns, with room to spare) so
    // it never shares a column with (and can't have its width clobbered
    // by) the table itself.
    write_xlsx_legend_block(
        worksheet,
        next_sheet_row + 2,
        27,
        &header_fmt,
        &report_legend_columns(),
    )?;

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

    let include_file_status = has_open_file_rows(rows);
    let serials = compute_serial_numbers(rows);

    let headers = main_table_headers(include_file_status);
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
        write_cell_opt_f64(sheet, next_row, 8, avg_delivered_lines_per_pr, None)?;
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
    write_cell_opt_f64(sheet, next_row, 8, grand_avg, Some(grand_total_fmt))?;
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
            }
        }
    }

    if charts && last_user_row >= 1 {
        write_delivered_charts(sheet, last_user_row)?;
    }

    // This sheet's own Legend block, a couple of blank rows below the
    // GRAND TOTAL row and well to the right of both the data columns
    // (0-12) and the native charts (which float over columns K-R, i.e.
    // 10-17, when `charts` is set) so it never visually collides with
    // either.
    write_xlsx_legend_block(
        sheet,
        next_row + 2,
        24,
        header_fmt,
        &delivered_legend_columns(),
    )?;
    Ok(())
}
