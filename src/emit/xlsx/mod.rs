//! The `.xlsx` outfile renderer: a three-sheet workbook (Delivered, LOC
//! Report, Legend -- Delivered leads, per the user's "first sheet"
//! request), optionally with the five native charts from `xlsx_charts.rs`
//! on the Delivered sheet.
#[cfg(test)]
mod tests;

use super::legend::legend_columns;
use super::shared::{
    compute_serial_numbers, has_file_rows, main_table_headers, module_summary_headers,
    module_summary_rows,
};
use super::xlsx_cells::{
    write_cell_i64, write_cell_module_i64, write_cell_module_u64, write_cell_opt_f64,
    write_cell_opt_i64, write_cell_opt_str, write_cell_opt_u64, write_cell_str,
};
use super::xlsx_charts::write_delivered_charts;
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
    // order in rust_xlsxwriter).
    write_delivered_sheet(&mut workbook, rows, &header_fmt, &grand_total_fmt, charts)?;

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
    // "Module Summary" sheet below, not this one.
    let mut next_sheet_row = 1u32;
    for (idx, r) in rows.iter().enumerate() {
        if matches!(r.row_type, RowType::Module) {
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

    write_module_summary_sheet(
        &mut workbook,
        rows,
        &header_fmt,
        &grand_total_fmt,
        &module_no_activity_fmt,
    )?;
    write_legend_sheet(&mut workbook)?;

    workbook.save(outfile)?;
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
    Ok(())
}

fn write_legend_sheet(workbook: &mut Workbook) -> Result<()> {
    let legend_sheet = workbook.add_worksheet();
    legend_sheet.set_name("Legend")?;
    legend_sheet.set_column_width(0, 42.0)?;
    legend_sheet.set_column_width(1, 110.0)?;
    let bold = Format::new().set_bold();
    legend_sheet.write_with_format(0, 0, "Column", &bold)?;
    legend_sheet.write_with_format(0, 1, "Meaning", &bold)?;
    for (idx, (label, desc)) in legend_columns().iter().enumerate() {
        let row = (idx + 1) as u32;
        legend_sheet.write_with_format(row, 0, *label, &bold)?;
        legend_sheet.write(row, 1, *desc)?;
    }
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
/// still needs a cell range to read from.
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
    ];
    for (col, h) in headers.iter().enumerate() {
        sheet.write_with_format(0, col as u16, *h, header_fmt)?;
    }

    let mut next_row = 1u32;
    // Field order matches the new column layout: prs, production, test,
    // added, removed, net, total_change, closed, new, modified.
    let mut grand = (0u64, 0i64, 0i64, 0i64, 0i64, 0i64, 0i64, 0u64, 0i64, 0i64);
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

    let widths: [f64; 12] = [
        20.0, 14.0, 18.0, 16.0, 18.0, 18.0, 16.0, 18.0, 18.0, 12.0, 16.0, 18.0,
    ];
    for (col, w) in widths.iter().enumerate() {
        sheet.set_column_width(col as u16, *w)?;
    }
    // "New Lines Added"/"Modified Lines Added" are chart-only now (see
    // delivered_summary_display_values in shared.rs, which the
    // Markdown/HTML renderers use to drop them from display); hide the
    // columns here too rather than deleting them, so write_delivered_charts
    // below still has real cells to point its series at.
    sheet.set_column_hidden(10)?;
    sheet.set_column_hidden(11)?;

    if charts && last_user_row >= 1 {
        write_delivered_charts(sheet, last_user_row)?;
    }
    Ok(())
}
