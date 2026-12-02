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
    CoefficientsTable, churn_legend_columns, delivered_legend_columns, loc_velocity_legend_columns,
    module_legend_columns, open_prs_legend_columns, report_legend_columns,
    weighted_loc_breakdown_legend_columns, weighted_loc_breakdown_orientation,
    weighted_loc_coefficients_tables, weighted_loc_legend,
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
    CHART_ROW_HEIGHT, LAST_PER_USER_CHART_ROW, LOC_VELOCITY_CHART_ROW_STRIDE,
    MONTHLY_TRENDS_CHART_ROW, write_delivered_charts, write_loc_report_charts,
    write_loc_velocity_charts, write_monthly_trends_chart, write_weighted_loc_breakdown_charts,
};
use crate::rows::{Row, RowType};
use crate::weighted_loc::EffortWeights;
use anyhow::Result;
use rust_xlsxwriter::{
    Color, ConditionalFormat3ColorScale, ConditionalFormatDataBar, Format, Note, Table,
    TableColumn, Url, Workbook, Worksheet, worksheet_range_absolute,
};

/// Sheet tab colors (`Worksheet::set_tab_color`), grouped by rough theme
/// so the tab strip itself hints at a sheet's role before it's even
/// opened, while every sheet still gets its own distinct shade (no two
/// tabs share a literal color, even within the same theme family):
/// "Contents" neutral gray, "Delivered"/"Module Summary" two shades of
/// green (per-user/per-module totals), "LOC Report" blue and "Open-WIP
/// PRs" orange (both detailed PR-level tables, but distinct from each
/// other), "LOC Velocity" teal, "High-Churn Files" red (a "where to
/// look first" signal), "Weighted Change Breakdown" purple.
const TAB_COLOR_CONTENTS: u32 = 0x808080;
const TAB_COLOR_DELIVERED: u32 = 0x70AD47;
const TAB_COLOR_MODULE_SUMMARY: u32 = 0x375623;
const TAB_COLOR_REPORT: u32 = 0x4472C4;
const TAB_COLOR_OPEN: u32 = 0xED7D31;
const TAB_COLOR_VELOCITY: u32 = 0x2E86AB;
const TAB_COLOR_CHURN: u32 = 0xC00000;
const TAB_COLOR_WEIGHTED: u32 = 0x7030A0;

#[cfg(test)]
fn write_xlsx(rows: &[Row], outfile: &str, charts: bool, weights: &EffortWeights) -> Result<()> {
    write_xlsx_with_evidence(rows, outfile, charts, weights, &[])
}

pub(super) fn write_xlsx_with_evidence(
    rows: &[Row],
    outfile: &str,
    charts: bool,
    weights: &EffortWeights,
    evidence: &[super::evidence::PrEvidence<'_>],
) -> Result<()> {
    let mut workbook = Workbook::new();

    // Header row styling: bold text plus a light fill and a thin border
    // so a header row reads as a distinct banner rather than just bold
    // text sitting on the same white background as the data beneath it.
    let header_fmt = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0xD9E1F2))
        .set_border(rust_xlsxwriter::FormatBorder::Thin);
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

    // "Contents" is added first so it's the workbook's leftmost tab
    // (sheet order follows `add_worksheet()` call order in
    // rust_xlsxwriter): a one-row-per-sheet table of internal hyperlinks
    // straight to every other sheet this report actually produced, in
    // the same order those sheets are added below. A sheet that gets
    // skipped for having no rows of its own (e.g. "Module Summary" with
    // no `modules:` configured) is simply left out here too, same "no
    // rows -> no entry" rule every sheet already follows for its own
    // content.
    let has_module_summary = !module_summary_rows(rows).is_empty();
    let has_velocity = rows
        .iter()
        .any(|r| matches!(r.identity.row_type, RowType::LocVelocity));
    let has_churn = rows
        .iter()
        .any(|r| matches!(r.identity.row_type, RowType::ChurnFile));
    let has_weighted_breakdown = !weighted_loc_breakdown_rows_for_state(rows, "merged").is_empty()
        || !weighted_loc_breakdown_rows_for_state(rows, "closed").is_empty();
    let has_open = rows.iter().any(|r| {
        matches!(
            r.identity.row_type,
            RowType::OpenPr
                | RowType::OpenFile
                | RowType::OpenSubtotal
                | RowType::OpenTotal
                | RowType::OpenGrandTotal
        )
    });

    let mut contents_entries: Vec<(&str, &str)> = vec![(
        "Delivered",
        "Per-user delivered (merged-only) totals, with native charts when --charts is set.",
    )];
    if has_module_summary {
        contents_entries.push((
            "Module Summary",
            "Delivered/Closed PR and line totals per configured module.",
        ));
    }
    contents_entries.push((
        "LOC Report",
        "The full per-PR/per-file line-change detail, one row per PR (and per file with --file-details).",
    ));
    if has_velocity {
        contents_entries.push((
            "LOC Velocity",
            "Per-user, per-bucket PR/line pivot (--bucket), with charts when enabled.",
        ));
    }
    if has_churn {
        contents_entries.push((
            "High-Churn Files",
            "Every changed file across merged+closed PRs, ranked by churn % (--file-churn).",
        ));
    }
    if has_weighted_breakdown {
        contents_entries.push((
            "Weighted Change Breakdown",
            "Per-PR novelty/artifact scoring detail behind the Weighted Change Score columns (--weighted-loc).",
        ));
    }
    if has_open {
        contents_entries.push((
            "Open-WIP PRs",
            "Still-open/WIP PRs, same column layout as LOC Report.",
        ));
    }
    let has_copy_evidence = evidence.iter().any(|pr| {
        !pr.copy_warnings.is_empty()
            || pr
                .files
                .values()
                .flatten()
                .any(|range| !range.copy_sources.is_empty())
    });
    if has_copy_evidence {
        contents_entries.push((
            "Copy Sources",
            "Verified historical sources and copy detection limitations.",
        ));
    }
    write_contents_sheet(&mut workbook, &header_fmt, &link_fmt, &contents_entries)?;

    // "Delivered" comes next so it's the first *data* sheet, per the
    // user's request (sheet order follows `add_worksheet()` call order in
    // rust_xlsxwriter). The optional "Module Summary" sheet comes right
    // after it, ahead of "LOC Report". Monthly Trends has no sheet of its
    // own -- its hidden data columns and chart are written by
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
        weights,
        charts,
    )?;

    let worksheet = workbook.add_worksheet();
    worksheet.set_name("LOC Report")?;
    worksheet.set_tab_color(Color::RGB(TAB_COLOR_REPORT));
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

    // Header-cell notes on the three "Weighted Change Score" columns --
    // the least self-explanatory headers on this sheet -- so a reader
    // hovering the header gets the one-line definition immediately,
    // without having to scroll right to this sheet's own Legend block
    // first. Mirrors the wording in `report_legend_columns`/
    // `weighted_loc_legend` rather than duplicating a third phrasing.
    if include_weighted_loc {
        worksheet.insert_note(
            0,
            base + 20,
            &Note::new(
                "Heuristic, lexical (not semantic) weighting of this PR's added lines by file type, change shape, and other surface signals -- a relative effort PROXY, not a measurement of actual effort. Points, not hours. See this sheet's Legend block for the full caveat.",
            )
            .set_author("bb_loc_report"),
        )?;
        worksheet.insert_note(
            0,
            base + 21,
            &Note::new(
                "Same heuristic weighting applied to this PR's removed lines. See this sheet's Legend block for the full caveat.",
            )
            .set_author("bb_loc_report"),
        )?;
        worksheet.insert_note(
            0,
            base + 22,
            &Note::new(
                "\"ok\" = scored normally. \"partial\" = diff truncated/fetch degraded, score likely understates the change. \"unavailable\" = no usable diff found; Added/Removed render as N/A, never 0.",
            )
            .set_author("bb_loc_report"),
        )?;
    }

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
    // Row outline grouping (see below): a repo's PR/File detail rows
    // collapse under that repo's own Subtotal row (only emitted when a
    // user touched more than one repo -- see `build_rows::build_rows`),
    // and every repo block for one user -- any Subtotal rows included --
    // collapses under that user's own Total row, mirroring the HTML
    // report's collapsible sections.
    let mut user_group_start: Option<u32> = None;
    let mut repo_group_start: Option<u32> = None;
    let mut last_repo: Option<&str> = None;
    for (idx, r) in rows.iter().enumerate() {
        if matches!(
            r.identity.row_type,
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

        match r.identity.row_type {
            RowType::Pr | RowType::File => {
                if user_group_start.is_none() {
                    user_group_start = Some(row);
                }
                if last_repo != Some(r.identity.repo.as_str()) {
                    repo_group_start = Some(row);
                    last_repo = Some(r.identity.repo.as_str());
                }
            }
            RowType::Subtotal => {
                if let Some(start) = repo_group_start.take() {
                    if row > start {
                        worksheet.group_rows(start, row - 1)?;
                    }
                }
            }
            RowType::Total => {
                repo_group_start = None;
                last_repo = None;
                if let Some(start) = user_group_start.take() {
                    if row > start {
                        worksheet.group_rows(start, row - 1)?;
                    }
                }
            }
            _ => {}
        }

        let merged = if matches!(r.identity.row_type, RowType::Pr) {
            r.identity.merged_on.as_deref().unwrap_or("")
        } else {
            ""
        };
        let merged = &merged[..merged.len().min(10)];
        let title_or_file = if matches!(r.identity.row_type, RowType::File) {
            r.file.as_ref().map(|f| f.path.as_str())
        } else {
            r.identity.title.as_deref()
        };

        let fmt = match r.identity.row_type {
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

        let breakdown = r.counts.breakdown.as_ref();
        let line_stats = r.counts.line_stats.as_ref();

        write_cell_opt_u64(worksheet, row, 0, serials[idx], fmt)?;
        write_cell_str(worksheet, row, 1, &r.identity.user, fmt)?;
        // "Title / File" (column 2) is itself the clickable hyperlink
        // straight through to Bitbucket when a PR URL exists, rather than
        // a separate trailing "PR Link"/"PR #" column.
        match r.identity.pr_url.as_deref() {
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
                r.file.as_ref().map(|f| f.status.as_str()),
                fmt,
            )?;
        }
        write_cell_str(worksheet, row, base, merged, fmt)?;
        write_cell_opt_str(
            worksheet,
            row,
            base + 1,
            r.identity.pr_state.as_deref(),
            fmt,
        )?;
        write_cell_i64(worksheet, row, base + 2, r.counts.total.added, fmt)?;
        write_cell_i64(worksheet, row, base + 3, r.counts.total.removed, fmt)?;
        write_cell_i64(worksheet, row, base + 4, r.counts.total.net, fmt)?;
        write_cell_i64(worksheet, row, base + 5, r.counts.total.total_change, fmt)?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 6,
            breakdown.map(|b| b.new.added),
            fmt,
        )?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 7,
            breakdown.map(|b| b.new.removed),
            fmt,
        )?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 8,
            breakdown.map(|b| b.modified.added),
            fmt,
        )?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 9,
            breakdown.map(|b| b.modified.removed),
            fmt,
        )?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 10,
            breakdown.map(|b| b.test.added),
            fmt,
        )?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 11,
            breakdown.map(|b| b.test.removed),
            fmt,
        )?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 12,
            breakdown.map(|b| b.production.added),
            fmt,
        )?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 13,
            breakdown.map(|b| b.production.removed),
            fmt,
        )?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 14,
            line_stats.map(|l| l.comment_added),
            fmt,
        )?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 15,
            line_stats.map(|l| l.comment_removed),
            fmt,
        )?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 16,
            line_stats.map(|l| l.source_added),
            fmt,
        )?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 17,
            line_stats.map(|l| l.source_removed),
            fmt,
        )?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 18,
            line_stats.map(|l| l.blank_added),
            fmt,
        )?;
        write_cell_opt_i64(
            worksheet,
            row,
            base + 19,
            line_stats.map(|l| l.blank_removed),
            fmt,
        )?;
        if include_weighted_loc {
            let weighted_fmt = match r.identity.row_type {
                RowType::Subtotal => Some(&subtotal_points_fmt),
                RowType::Total => Some(&total_points_fmt),
                RowType::GrandTotal => Some(&grand_total_points_fmt),
                _ => Some(&points_fmt),
            };
            let weighted_loc = r.weighted_loc.as_ref();
            write_cell_opt_f64(
                worksheet,
                row,
                base + 20,
                weighted_loc.and_then(|w| w.points_added),
                weighted_fmt,
            )?;
            write_cell_opt_f64(
                worksheet,
                row,
                base + 21,
                weighted_loc.and_then(|w| w.points_removed),
                weighted_fmt,
            )?;
            write_cell_opt_str(
                worksheet,
                row,
                base + 22,
                weighted_loc.map(|w| w.status.as_str()),
                fmt,
            )?;
        }
        write_cell_str(worksheet, row, repo_col, &r.identity.repo, fmt)?;
    }

    // Filter dropdowns on the header row -- this table mixes PR/File
    // detail rows with inline Subtotal/Total/GrandTotal rows (not a
    // clean contiguous data block), so a native Excel Table (which
    // expects one data shape throughout) doesn't fit; a plain
    // `autofilter` over the same range gets the same dropdown-based
    // filtering/sorting without that constraint.
    let last_data_row = next_sheet_row.saturating_sub(1);
    if last_data_row >= 1 {
        worksheet.autofilter(0, 0, last_data_row, repo_col)?;
    }

    // Data bars on the Weighted Change Score columns so a reviewer can
    // spot high-novelty/high-effort PRs by eye, without needing to sort.
    if include_weighted_loc && last_data_row >= 1 {
        let added_bar = ConditionalFormatDataBar::new().set_fill_color(Color::RGB(0x638EC6));
        let removed_bar = ConditionalFormatDataBar::new().set_fill_color(Color::RGB(0xE06666));
        worksheet.add_conditional_format(1, base + 20, last_data_row, base + 20, &added_bar)?;
        worksheet.add_conditional_format(1, base + 21, last_data_row, base + 21, &removed_bar)?;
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

    // Optional chart gallery for this sheet's own per-user merged+closed
    // totals -- previously this was the one sheet in the workbook with
    // `--charts` set but no charts of its own. Distinct data from the
    // Delivered sheet's charts (merged-only): built from this sheet's own
    // `Total` rows (already merged+closed combined, see that row type's
    // doc comment), not a duplicate of Delivered's. A native chart can
    // only reference real sheet cells, so the totals are first copied
    // into a small hidden grid -- placed at column 45, comfortably clear
    // of "Repo" (up to column 27) and this sheet's own Legend block (30/
    // 31, with column 31 alone 110 characters wide) so neither a hidden
    // cell nor a chart's pixel box lands under either.
    if charts {
        let totals: Vec<(&str, u64, i64, i64)> = rows
            .iter()
            .filter(|r| matches!(r.identity.row_type, RowType::Total))
            .map(|r| {
                (
                    r.identity.user.as_str(),
                    r.identity.prs.unwrap_or(0),
                    r.counts.total.added,
                    r.counts.total.removed,
                )
            })
            .collect();
        if !totals.is_empty() {
            let agg_col: u16 = 45;
            worksheet.write_with_format(0, agg_col, "User", &header_fmt)?;
            worksheet.write_with_format(0, agg_col + 1, "PRs", &header_fmt)?;
            worksheet.write_with_format(0, agg_col + 2, "Lines Added", &header_fmt)?;
            worksheet.write_with_format(0, agg_col + 3, "Lines Removed", &header_fmt)?;
            for (idx, (user, prs, added, removed)) in totals.iter().enumerate() {
                let row = 1 + idx as u32;
                write_cell_str(worksheet, row, agg_col, user, None)?;
                write_cell_opt_u64(worksheet, row, agg_col + 1, Some(*prs), None)?;
                write_cell_i64(worksheet, row, agg_col + 2, *added, None)?;
                write_cell_i64(worksheet, row, agg_col + 3, *removed, None)?;
            }
            for c in agg_col..=agg_col + 3 {
                worksheet.set_column_hidden(c)?;
            }
            let last_total_row = totals.len() as u32;
            write_loc_report_charts(worksheet, agg_col, last_total_row, agg_col + 5)?;
        }
    }

    // A named range over this sheet's data (header row included) so a
    // formula/Contents-sheet reference survives a future column/row
    // shuffle instead of hardcoding "LOC Report!A1:AB123" by hand. Not a
    // native Excel Table here (see the `autofilter` comment above for
    // why), so this is the one place that benefit comes from otherwise.
    if last_data_row >= 1 {
        workbook.define_name(
            "LocReportData",
            &format!(
                "={}",
                worksheet_range_absolute("LOC Report", 0, 0, last_data_row, repo_col)
            ),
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

    if has_copy_evidence {
        write_copy_sources(&mut workbook, evidence, &header_fmt, &link_fmt)?;
    }
    workbook.save(outfile)?;
    Ok(())
}

fn write_copy_sources(
    workbook: &mut Workbook,
    evidence: &[super::evidence::PrEvidence<'_>],
    header: &Format,
    link: &Format,
) -> Result<()> {
    let sheet = workbook.add_worksheet();
    sheet.set_name("Copy Sources")?;
    apply_standard_page_setup(sheet, 2)?;
    for (col, (title, width)) in [
        ("Repo", 20.0),
        ("PR", 10.0),
        ("Destination file", 52.0),
        ("Destination lines", 18.0),
        ("Matching source", 52.0),
        ("Source commit", 44.0),
        ("Source lines", 18.0),
        ("Evidence", 75.0),
    ]
    .into_iter()
    .enumerate()
    {
        sheet.write_string_with_format(0, col as u16, title, header)?;
        sheet.set_column_width(col as u16, width)?;
    }
    let mut row = 1;
    for pr in evidence {
        for (path, ranges) in &pr.files {
            for range in ranges {
                for source in &range.copy_sources {
                    sheet.write_string(row, 0, pr.repo)?;
                    sheet.write_string(row, 1, pr.pr_id.to_string())?;
                    sheet.write_string(row, 2, *path)?;
                    sheet.write_string(row, 3, format!("{}–{}", range.start, range.end))?;
                    sheet.write_url_with_format(
                        row,
                        4,
                        Url::new(&source.url).set_text(&source.source.path),
                        link,
                    )?;
                    sheet.write_string(row, 5, &source.source.commit)?;
                    let (start, end) = source.source.line_range;
                    sheet.write_string(row, 6, format!("{start}–{end}"))?;
                    sheet.write_string(row, 7, source.source.kind.label())?;
                    row += 1;
                }
            }
        }
        for warning in &pr.copy_warnings {
            sheet.write_string(row, 0, pr.repo)?;
            sheet.write_string(row, 1, pr.pr_id.to_string())?;
            sheet.write_string(row, 7, *warning)?;
            row += 1;
        }
    }
    sheet.autofilter(0, 0, row - 1, 7)?;
    Ok(())
}

/// The "Contents" sheet (see `write_xlsx`'s call site for how `entries`
/// is assembled): one row per `(sheet name, one-line description)` pair,
/// the sheet name itself written as a clickable internal hyperlink
/// (`internal:'Name'!A1`) straight to that sheet's own top-left cell, so
/// opening the workbook lands on a table of contents rather than
/// whichever sheet happens to be first.
fn write_contents_sheet(
    workbook: &mut Workbook,
    header_fmt: &Format,
    link_fmt: &Format,
    entries: &[(&str, &str)],
) -> Result<()> {
    let sheet = workbook.add_worksheet();
    sheet.set_name("Contents")?;
    sheet.set_tab_color(Color::RGB(TAB_COLOR_CONTENTS));
    apply_standard_page_setup(sheet, 0)?;

    sheet.write_with_format(0, 0, "Sheet", header_fmt)?;
    sheet.write_with_format(0, 1, "Contents", header_fmt)?;
    for (idx, (name, desc)) in entries.iter().enumerate() {
        let row = 1 + idx as u32;
        let url = Url::new(format!("internal:'{name}'!A1")).set_text(*name);
        sheet.write_url_with_format(row, 0, url, link_fmt)?;
        sheet.write(row, 1, *desc)?;
    }
    sheet.set_column_width(0, 26.0)?;
    sheet.set_column_width(1, 90.0)?;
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
                r.identity.row_type,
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
    sheet.set_tab_color(Color::RGB(TAB_COLOR_OPEN));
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
    // Same repo-under-Subtotal/user-under-Total row grouping as the "LOC
    // Report" sheet above (see its own comment for the rationale).
    let mut user_group_start: Option<u32> = None;
    let mut repo_group_start: Option<u32> = None;
    let mut last_repo: Option<&str> = None;
    for (idx, r) in rows.iter().enumerate() {
        if !matches!(
            r.identity.row_type,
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

        match r.identity.row_type {
            RowType::OpenPr | RowType::OpenFile => {
                if user_group_start.is_none() {
                    user_group_start = Some(row);
                }
                if last_repo != Some(r.identity.repo.as_str()) {
                    repo_group_start = Some(row);
                    last_repo = Some(r.identity.repo.as_str());
                }
            }
            RowType::OpenSubtotal => {
                if let Some(start) = repo_group_start.take() {
                    if row > start {
                        sheet.group_rows(start, row - 1)?;
                    }
                }
            }
            RowType::OpenTotal => {
                repo_group_start = None;
                last_repo = None;
                if let Some(start) = user_group_start.take() {
                    if row > start {
                        sheet.group_rows(start, row - 1)?;
                    }
                }
            }
            _ => {}
        }

        let merged = if matches!(r.identity.row_type, RowType::OpenPr) {
            r.identity.merged_on.as_deref().unwrap_or("")
        } else {
            ""
        };
        let merged = &merged[..merged.len().min(10)];
        let title_or_file = if matches!(r.identity.row_type, RowType::OpenFile) {
            r.file.as_ref().map(|f| f.path.as_str())
        } else {
            r.identity.title.as_deref()
        };

        let fmt = match r.identity.row_type {
            RowType::OpenSubtotal => Some(subtotal_fmt),
            RowType::OpenTotal => Some(total_fmt),
            RowType::OpenGrandTotal => Some(grand_total_fmt),
            RowType::OpenFile => Some(file_fmt),
            RowType::OpenPr => None,
            _ => unreachable!("filtered to open row types above"),
        };

        let breakdown = r.counts.breakdown.as_ref();
        let line_stats = r.counts.line_stats.as_ref();

        write_cell_opt_u64(sheet, row, 0, serials[idx], fmt)?;
        write_cell_str(sheet, row, 1, &r.identity.user, fmt)?;
        match r.identity.pr_url.as_deref() {
            Some(url) => {
                let link = Url::new(url).set_text(title_or_file.unwrap_or(""));
                sheet.write_url_with_format(row, 2, link, link_fmt)?;
            }
            None => {
                write_cell_opt_str(sheet, row, 2, title_or_file, fmt)?;
            }
        }
        if include_file_status {
            write_cell_opt_str(
                sheet,
                row,
                file_status_col,
                r.file.as_ref().map(|f| f.status.as_str()),
                fmt,
            )?;
        }
        write_cell_str(sheet, row, base, merged, fmt)?;
        write_cell_opt_str(sheet, row, base + 1, r.identity.pr_state.as_deref(), fmt)?;
        write_cell_i64(sheet, row, base + 2, r.counts.total.added, fmt)?;
        write_cell_i64(sheet, row, base + 3, r.counts.total.removed, fmt)?;
        write_cell_i64(sheet, row, base + 4, r.counts.total.net, fmt)?;
        write_cell_i64(sheet, row, base + 5, r.counts.total.total_change, fmt)?;
        write_cell_opt_i64(sheet, row, base + 6, breakdown.map(|b| b.new.added), fmt)?;
        write_cell_opt_i64(sheet, row, base + 7, breakdown.map(|b| b.new.removed), fmt)?;
        write_cell_opt_i64(
            sheet,
            row,
            base + 8,
            breakdown.map(|b| b.modified.added),
            fmt,
        )?;
        write_cell_opt_i64(
            sheet,
            row,
            base + 9,
            breakdown.map(|b| b.modified.removed),
            fmt,
        )?;
        write_cell_opt_i64(sheet, row, base + 10, breakdown.map(|b| b.test.added), fmt)?;
        write_cell_opt_i64(
            sheet,
            row,
            base + 11,
            breakdown.map(|b| b.test.removed),
            fmt,
        )?;
        write_cell_opt_i64(
            sheet,
            row,
            base + 12,
            breakdown.map(|b| b.production.added),
            fmt,
        )?;
        write_cell_opt_i64(
            sheet,
            row,
            base + 13,
            breakdown.map(|b| b.production.removed),
            fmt,
        )?;
        write_cell_opt_i64(
            sheet,
            row,
            base + 14,
            line_stats.map(|l| l.comment_added),
            fmt,
        )?;
        write_cell_opt_i64(
            sheet,
            row,
            base + 15,
            line_stats.map(|l| l.comment_removed),
            fmt,
        )?;
        write_cell_opt_i64(
            sheet,
            row,
            base + 16,
            line_stats.map(|l| l.source_added),
            fmt,
        )?;
        write_cell_opt_i64(
            sheet,
            row,
            base + 17,
            line_stats.map(|l| l.source_removed),
            fmt,
        )?;
        write_cell_opt_i64(
            sheet,
            row,
            base + 18,
            line_stats.map(|l| l.blank_added),
            fmt,
        )?;
        write_cell_opt_i64(
            sheet,
            row,
            base + 19,
            line_stats.map(|l| l.blank_removed),
            fmt,
        )?;
        write_cell_str(sheet, row, base + 20, &r.identity.repo, fmt)?;
    }

    let last_data_row = next_sheet_row.saturating_sub(1);
    if last_data_row >= 1 {
        sheet.autofilter(0, 0, last_data_row, base + 20)?;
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

    if last_data_row >= 1 {
        workbook.define_name(
            "OpenWipPrsData",
            &format!(
                "={}",
                worksheet_range_absolute("Open-WIP PRs", 0, 0, last_data_row, base + 20)
            ),
        )?;
    }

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

/// Writes a stack of `CoefficientsTable`s (see
/// `legend::weighted_loc_coefficients_tables`) as real Column/Meaning-
/// style tables -- a bold title row, an optional plain lead-in row, a
/// bold header row, then one data row per entry, each sub-table followed
/// by a blank row of margin -- mirroring `Coefficients.elm`'s client-side
/// layout (one sub-heading + `<table>` per weight category, itself a
/// direct port of this crate's now-removed `html_coefficients_table`/
/// `render_coefficients_html`) in place of the single dense
/// pipe-separated paragraph `write_xlsx_plain_lines` rendered here
/// before. Used only by the "Weighted Change Breakdown" sheet's own
/// coefficients reference.
fn write_xlsx_coefficients_tables(
    sheet: &mut rust_xlsxwriter::Worksheet,
    start_row: u32,
    start_col: u16,
    bold_fmt: &Format,
    tables: &[CoefficientsTable],
) -> Result<()> {
    sheet.write_with_format(
        start_row,
        start_col,
        "Coefficients (Weighted Change Score)",
        bold_fmt,
    )?;
    sheet.write(
        start_row + 1,
        start_col,
        "These are the actual coefficients used to produce this report -- the model's \
         built-in defaults merged with any effort_weights: override from \
         report_settings.yaml.",
    )?;
    let mut row = start_row + 3;
    for table in tables {
        sheet.write_with_format(row, start_col, table.title, bold_fmt)?;
        row += 1;
        if let Some(lead_in) = &table.lead_in {
            sheet.write(row, start_col, lead_in.as_str())?;
            row += 1;
        }
        for (col, header) in table.headers.iter().enumerate() {
            sheet.write_with_format(row, start_col + col as u16, *header, bold_fmt)?;
        }
        row += 1;
        for data_row in &table.rows {
            for (col, cell) in data_row.cells().iter().enumerate() {
                sheet.write(row, start_col + col as u16, cell.as_str())?;
            }
            row += 1;
        }
        row += 1;
    }
    sheet.set_column_width(start_col, 32.0)?;
    sheet.set_column_width(start_col + 1, 14.0)?;
    sheet.set_column_width(start_col + 2, 65.0)?;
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
    sheet.set_tab_color(Color::RGB(TAB_COLOR_MODULE_SUMMARY));
    apply_standard_page_setup(sheet, 1)?;

    let headers = module_summary_headers();

    for (idx, entry) in module_rows.iter().enumerate() {
        let row = (idx + 1) as u32;
        let fmt = if entry.meta.no_activity {
            Some(module_no_activity_fmt)
        } else {
            (entry.meta.module == "GRAND TOTAL").then_some(grand_total_fmt)
        };
        write_cell_str(sheet, row, 0, &entry.meta.module, fmt)?;
        write_cell_module_u64(sheet, row, 1, entry.delivered.prs, fmt)?;
        write_cell_module_u64(sheet, row, 2, entry.delivered.files, fmt)?;
        write_cell_module_i64(sheet, row, 3, entry.delivered.added, fmt)?;
        write_cell_module_i64(sheet, row, 4, entry.delivered.removed, fmt)?;
        write_cell_module_i64(sheet, row, 5, entry.delivered.net, fmt)?;
        write_cell_module_u64(sheet, row, 6, entry.closed.prs, fmt)?;
        write_cell_module_i64(sheet, row, 7, entry.closed.added, fmt)?;
        write_cell_module_i64(sheet, row, 8, entry.closed.removed, fmt)?;
        write_cell_module_i64(sheet, row, 9, entry.closed.net, fmt)?;
    }

    let widths: [f64; 10] = [24.0, 14.0, 14.0, 16.0, 16.0, 14.0, 10.0, 16.0, 16.0, 14.0];
    for (col, w) in widths.iter().enumerate() {
        sheet.set_column_width(col as u16, *w)?;
    }

    // Same "flat, one consistent row shape" case as "High-Churn Files":
    // a native Excel Table for banded rows and filter dropdowns, with
    // the already-computed "GRAND TOTAL" row just as an ordinary last
    // row of table data rather than the table's own formula-driven total
    // row (it's a cross-module sum, not a per-column `SUBTOTAL`, and
    // it's already right there in `module_rows`).
    let last_row = module_rows.len() as u32;
    let table_columns: Vec<TableColumn> = headers
        .iter()
        .map(|h| {
            TableColumn::new()
                .set_header(*h)
                .set_header_format(header_fmt.clone())
        })
        .collect();
    let table = Table::new()
        .set_name("ModuleSummaryTable")
        .set_columns(&table_columns);
    sheet.add_table(0, 0, last_row, 9, &table)?;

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
        .filter(|r| matches!(r.identity.row_type, RowType::LocVelocity))
        .collect();
    if velocity_rows.is_empty() {
        return Ok(());
    }

    let sheet = workbook.add_worksheet();
    sheet.set_name("LOC Velocity")?;
    sheet.set_tab_color(Color::RGB(TAB_COLOR_VELOCITY));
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
        let bucket = r.loc_velocity.as_ref().map(|lv| lv.bucket.as_str());
        if buckets.last().copied() != bucket {
            if let Some(b) = bucket {
                buckets.push(b);
            }
        }
    }
    let users: Vec<&str> = match velocity_rows.first() {
        Some(first) => {
            let first_bucket = first.loc_velocity.as_ref().map(|lv| lv.bucket.as_str());
            velocity_rows
                .iter()
                .take_while(|r| {
                    r.loc_velocity.as_ref().map(|lv| lv.bucket.as_str()) == first_bucket
                })
                .map(|r| r.identity.user.as_str())
                .collect()
        }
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
        .filter_map(|r| {
            r.loc_velocity
                .as_ref()
                .map(|lv| ((lv.bucket.as_str(), r.identity.user.as_str()), *r))
        })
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
                        r.loc_velocity.as_ref().map(|lv| lv.prs_opened).unwrap_or(0),
                        r.loc_velocity.as_ref().map(|lv| lv.prs_merged).unwrap_or(0),
                        r.loc_velocity
                            .as_ref()
                            .map(|lv| lv.lines_added)
                            .unwrap_or(0),
                        r.loc_velocity
                            .as_ref()
                            .map(|lv| lv.lines_removed)
                            .unwrap_or(0),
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
            sheet.write_with_format(
                0,
                pr_block_start + 2 * i,
                format!("{user} PRs Opened"),
                header_fmt,
            )?;
            sheet.write_with_format(
                0,
                pr_block_start + 2 * i + 1,
                format!("{user} PRs Merged"),
                header_fmt,
            )?;
            sheet.write_with_format(
                0,
                lines_block_start + 2 * i,
                format!("{user} Lines Added"),
                header_fmt,
            )?;
            sheet.write_with_format(
                0,
                lines_block_start + 2 * i + 1,
                format!("{user} Lines Removed"),
                header_fmt,
            )?;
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
                            r.loc_velocity.as_ref().map(|lv| lv.prs_opened).unwrap_or(0),
                            r.loc_velocity.as_ref().map(|lv| lv.prs_merged).unwrap_or(0),
                            r.loc_velocity
                                .as_ref()
                                .map(|lv| lv.lines_added)
                                .unwrap_or(0),
                            r.loc_velocity
                                .as_ref()
                                .map(|lv| lv.lines_removed)
                                .unwrap_or(0),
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
        // One chart-pair row per user now (see `write_loc_velocity_charts`),
        // so the stack's bottom edge scales with team size instead of
        // sitting at a fixed two-chart row.
        let last_chart_row = (users.len() as u32).saturating_sub(1) * LOC_VELOCITY_CHART_ROW_STRIDE;
        let legend_row = (users.len() as u32 + 1 + 2).max(last_chart_row + CHART_ROW_HEIGHT + 2);
        write_xlsx_legend_block(
            sheet,
            legend_row,
            0,
            header_fmt,
            &loc_velocity_legend_columns(),
        )?;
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
        .filter(|r| matches!(r.identity.row_type, RowType::ChurnFile))
        .collect();
    if churn_rows.is_empty() {
        return Ok(());
    }

    let sheet = workbook.add_worksheet();
    sheet.set_name("High-Churn Files")?;
    sheet.set_tab_color(Color::RGB(TAB_COLOR_CHURN));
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

    // "Churn %" is a computed percentage (`(Lines Added + Lines Removed) /
    // Pre-PR Lines * 100`, see `churn_legend_columns`) -- same "0.00\"%\""
    // convention as every other derived-percentage column in this report
    // (e.g. the Weighted Change Breakdown sheet's "% PR Moved"), rather
    // than Excel's bare "General" display this column had before.
    let churn_pct_fmt = Format::new().set_num_format("0.00\"%\"");

    for (idx, r) in churn_rows.iter().enumerate() {
        let row = (idx + 1) as u32;
        // "File" (column 0) is itself the clickable hyperlink straight
        // through to the PR that touched it, same "cell is the link"
        // convention as the "LOC Report" sheet's "Title / File" column.
        let file_path = r.file.as_ref().map(|f| f.path.as_str());
        match r.identity.pr_url.as_deref() {
            Some(url) => {
                let link = Url::new(url).set_text(file_path.unwrap_or(""));
                sheet.write_url_with_format(row, 0, link, link_fmt)?;
            }
            None => {
                write_cell_opt_str(sheet, row, 0, file_path, None)?;
            }
        }
        let churn = r.churn.as_ref();
        write_cell_opt_f64(
            sheet,
            row,
            1,
            churn.and_then(|c| c.churn_pct),
            Some(&churn_pct_fmt),
        )?;
        write_cell_opt_i64(sheet, row, 2, churn.and_then(|c| c.pre_pr_lines), None)?;
        write_cell_i64(sheet, row, 3, r.counts.total.added, None)?;
        write_cell_i64(sheet, row, 4, r.counts.total.removed, None)?;
        write_cell_i64(sheet, row, 5, r.counts.total.total_change, None)?;
        write_cell_opt_u64(sheet, row, 6, r.identity.pr_id, None)?;
        write_cell_opt_str(sheet, row, 7, r.identity.pr_state.as_deref(), None)?;
        write_cell_str(sheet, row, 8, &r.identity.user, None)?;
        write_cell_str(sheet, row, 9, &r.identity.repo, None)?;
    }

    let widths: [f64; 10] = [50.0, 10.0, 13.0, 13.0, 14.0, 14.0, 8.0, 10.0, 18.0, 18.0];
    for (col, w) in widths.iter().enumerate() {
        sheet.set_column_width(col as u16, *w)?;
    }

    // This is a flat, already-sorted ranked list with one consistent row
    // shape throughout (no inline Subtotal/Total rows to break it up,
    // unlike "LOC Report"/"Open-WIP PRs"), so it converts cleanly to a
    // native Excel Table: banded rows plus a filter/sort dropdown on
    // every column, both for free from the table style, rather than a
    // bare `autofilter` range.
    let last_row = churn_rows.len() as u32;
    let table_columns: Vec<TableColumn> = headers
        .iter()
        .map(|h| {
            TableColumn::new()
                .set_header(*h)
                .set_header_format(header_fmt.clone())
        })
        .collect();
    let table = Table::new()
        .set_name("HighChurnFilesTable")
        .set_columns(&table_columns);
    sheet.add_table(0, 0, last_row, 9, &table)?;

    // A 3-color scale on "Churn %" so the highest-risk files stand out
    // by color without needing to re-sort (the list is already ranked,
    // but a long one still benefits from an at-a-glance heat map).
    if last_row >= 1 {
        // Default color scale is already green (low) -> yellow (mid) ->
        // red (high), which conveniently matches "green: low churn risk"
        // / "red: high churn risk" with no color overrides needed.
        let scale = ConditionalFormat3ColorScale::new();
        sheet.add_conditional_format(1, 1, last_row, 1, &scale)?;
    }

    sheet.insert_note(
        0,
        1,
        &Note::new(
            "(Lines Added + Lines Removed) / Pre-PR Lines x 100 -- this PR's touch relative to the file's pre-PR size, not a cross-file-history churn measure. 100% for a brand-new file. See this sheet's Legend block for the exact definition.",
        )
        .set_author("bb_loc_report"),
    )?;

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
/// follows. With `charts: true` and at least one Merged PR scored, also
/// adds the six "Weighted Change Breakdown" charts (see
/// `write_weighted_loc_breakdown_charts`) right below the table stack --
/// merged-only, same "delivered effort" convention as every other chart
/// in this workbook, so declined/closed effort stays table-only. One
/// shared "Legend" block sits below the charts (or directly below the
/// tables when no charts are drawn). XLSX/HTML only (see
/// `WEIGHTED_LOC_IMPLEMENTATION_PLAN.md` Phase 11 "corrected scope") --
/// CSV/Markdown never get this sheet/section.
fn write_weighted_loc_breakdown_sheet(
    workbook: &mut Workbook,
    rows: &[Row],
    header_fmt: &Format,
    link_fmt: &Format,
    grand_total_fmt: &Format,
    weights: &EffortWeights,
    charts: bool,
) -> Result<()> {
    let merged_rows = weighted_loc_breakdown_rows_for_state(rows, "merged");
    let closed_rows = weighted_loc_breakdown_rows_for_state(rows, "closed");
    if merged_rows.is_empty() && closed_rows.is_empty() {
        return Ok(());
    }

    let sheet = workbook.add_worksheet();
    sheet.set_name("Weighted Change Breakdown")?;
    sheet.set_tab_color(Color::RGB(TAB_COLOR_WEIGHTED));
    // No single header row at a fixed position here (two stacked tables
    // with their own headers below a notice block), so print-layout only.
    apply_print_only_page_setup(sheet);

    let widths: [f64; 22] = [
        40.0, 10.0, 18.0, 18.0, 14.0, 10.0, 14.0, 10.0, 15.0, 16.0, 16.0, 12.0, 10.0, 10.0, 12.0,
        10.0, 10.0, 13.0, 10.0, 16.0, 13.0, 15.0,
    ];
    for (col, w) in widths.iter().enumerate() {
        sheet.set_column_width(col as u16, *w)?;
    }

    let orientation = weighted_loc_breakdown_orientation();
    write_xlsx_plain_lines(sheet, 0, 0, &orientation)?;
    let mut next_row = orientation.len() as u32 + 1;
    // Filter dropdowns over whichever table(s) are present -- Excel only
    // supports one `autofilter` region per worksheet, and this sheet has
    // two independently-headed tables (Merged PRs, Closed PRs) rather
    // than one contiguous block, so a single filter spans from the first
    // table's own header row through the last table's GRAND TOTAL row.
    // The second table's header row then sits inside that range as an
    // ordinary (if visually obvious) row rather than a second set of
    // dropdowns -- Excel has no native concept of two headers in one
    // filter region, and this still gets every column's sort/filter
    // dropdown without the two-tables-in-one-sheet layout fighting it.
    let mut first_header_row: Option<u32> = None;
    if !merged_rows.is_empty() {
        first_header_row = Some(next_row + 1);
        next_row = write_weighted_loc_breakdown_table(
            sheet,
            next_row,
            "Merged PRs",
            &merged_rows,
            header_fmt,
            link_fmt,
            grand_total_fmt,
        )?;

        // Weighted-LOC breakdown chart gallery -- one chart per dimension
        // of the model (Novelty, Net Direction, Reuse Volume, Move
        // Locality, then Artifact last), plus a dedicated Production-vs-
        // Test reconciliation chart, merged PRs only (per the user's
        // explicit scope decision -- closed/declined effort stays
        // table-only, same as every other chart in this workbook). A
        // native chart can only reference real sheet cells, so the
        // merged-only GRAND TOTAL is first copied into a small hidden
        // one-row grid (columns 24-43, comfortably clear of "Repo" at
        // column 21) just for `write_weighted_loc_breakdown_charts` to
        // point at -- same hidden-grid convention as every other chart in
        // this workbook. See that function's own doc comment for the
        // exact column layout.
        if charts {
            let g = weighted_loc_breakdown_grand_total(&merged_rows);
            let data_row = 0u32;
            let data_col = 24u16;
            write_cell_str(sheet, data_row, data_col, "Merged PRs", None)?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 1,
                Some(g.novelty.formatting_points),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 2,
                Some(g.novelty.low_points),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 3,
                Some(g.novelty.medium_low_points),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 4,
                Some(g.novelty.medium_high_points),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 5,
                Some(g.novelty.high_points),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 6,
                Some(g.novelty.move_points),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 7,
                Some(g.novelty.copy_points),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 8,
                Some(g.novelty.new_points),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 9,
                Some(g.rollup.added_points),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 10,
                Some(g.rollup.removed_points),
                None,
            )?;
            write_cell_opt_u64(sheet, data_row, data_col + 11, Some(g.moved_lines), None)?;
            write_cell_opt_u64(sheet, data_row, data_col + 12, Some(g.copied_lines), None)?;
            write_cell_opt_u64(
                sheet,
                data_row,
                data_col + 13,
                Some(g.moved_lines_cross_pr),
                None,
            )?;
            write_cell_opt_u64(
                sheet,
                data_row,
                data_col + 14,
                // In-PR-only moved lines -- derived, not stored on
                // `WeightedLocBreakdown` itself: every moved line is
                // either counted as cross-PR (moved in from a different
                // PR's earlier diff) or not, so the complement is exactly
                // "moved, but only within this PR's own diff".
                Some(g.moved_lines.saturating_sub(g.moved_lines_cross_pr)),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 15,
                Some(g.artifact.production_points),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 16,
                Some(g.artifact.test_points),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 17,
                Some(g.artifact.comment_points),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 18,
                Some(g.artifact.doc_points),
                None,
            )?;
            write_cell_opt_f64(
                sheet,
                data_row,
                data_col + 19,
                Some(g.artifact.traceability_points),
                None,
            )?;
            for c in data_col..=data_col + 19 {
                sheet.set_column_hidden(c)?;
            }
            write_weighted_loc_breakdown_charts(
                sheet,
                "Weighted Change Breakdown",
                data_row,
                data_col,
                data_col + 22,
            )?;
        }
    }
    if !closed_rows.is_empty() {
        if next_row > 0 {
            next_row += 1;
        }
        if first_header_row.is_none() {
            first_header_row = Some(next_row + 1);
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
    if let Some(header_row) = first_header_row {
        if next_row > 0 {
            sheet.autofilter(header_row, 0, next_row - 1, 20)?;
        }
    }

    let legend_row = next_row + 2;
    write_xlsx_legend_block(
        sheet,
        legend_row,
        22,
        header_fmt,
        &weighted_loc_breakdown_legend_columns(),
    )?;
    write_xlsx_coefficients_tables(
        sheet,
        legend_row + 2 + weighted_loc_breakdown_legend_columns().len() as u32 + 1,
        26,
        header_fmt,
        &weighted_loc_coefficients_tables(weights),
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
        "Copy Pts",
        "Moved Lines",
        "% PR Moved",
        "Cross-PR Moved Lines",
        "Copied Lines",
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
    // Same 2dp/percentage formats as above, but for the trailing GRAND
    // TOTAL row below, which otherwise inherits only `grand_total_fmt`'s
    // bold+fill (no num_format) and would show the sums at Excel's bare
    // "General" precision -- inconsistent with every per-PR row above it.
    let grand_total_points_fmt = grand_total_fmt.clone().set_num_format("0.00");
    let grand_total_pct_fmt = grand_total_fmt.clone().set_num_format("0.00\"%\"");
    // "% PR Moved" is a derived percentage (`WeightedLocBreakdown::
    // move_pct`, already scaled *100) -- a dedicated literal "%" suffix
    // format so Excel shows e.g. "18.42%" rather than the bare number.
    let pct_fmt = Format::new().set_num_format("0.00\"%\"");

    for (idx, r) in breakdown_rows.iter().enumerate() {
        let row = header_row_idx + 1 + idx as u32;
        // Callers already filtered to `Some(_)` only.
        let Some(b) = r.weighted_loc.as_ref().and_then(|w| w.breakdown) else {
            continue;
        };
        let title = r.identity.title.as_deref().unwrap_or("");
        // "Title" (column 0) is itself the clickable hyperlink straight
        // through to the PR, same "cell is the link" convention as the
        // "High-Churn Files" sheet's "File" column.
        match r.identity.pr_url.as_deref() {
            Some(url) => {
                let link = Url::new(url).set_text(title);
                sheet.write_url_with_format(row, 0, link, link_fmt)?;
            }
            None => {
                write_cell_str(sheet, row, 0, title, None)?;
            }
        }
        write_cell_str(sheet, row, 1, &r.identity.user, None)?;
        write_cell_opt_f64(
            sheet,
            row,
            2,
            Some(b.artifact.production_points),
            Some(&points_fmt),
        )?;
        write_cell_opt_f64(
            sheet,
            row,
            3,
            Some(b.artifact.test_points),
            Some(&points_fmt),
        )?;
        write_cell_opt_f64(
            sheet,
            row,
            4,
            Some(b.novelty.formatting_points),
            Some(&points_fmt),
        )?;
        write_cell_opt_f64(sheet, row, 5, Some(b.novelty.low_points), Some(&points_fmt))?;
        write_cell_opt_f64(
            sheet,
            row,
            6,
            Some(b.novelty.medium_low_points),
            Some(&points_fmt),
        )?;
        write_cell_opt_f64(
            sheet,
            row,
            7,
            Some(b.novelty.medium_high_points),
            Some(&points_fmt),
        )?;
        write_cell_opt_f64(
            sheet,
            row,
            8,
            Some(b.novelty.high_points),
            Some(&points_fmt),
        )?;
        write_cell_opt_f64(
            sheet,
            row,
            9,
            Some(b.novelty.move_points),
            Some(&points_fmt),
        )?;
        write_cell_opt_f64(
            sheet,
            row,
            10,
            Some(b.novelty.copy_points),
            Some(&points_fmt),
        )?;
        write_cell_opt_u64(sheet, row, 11, Some(b.moved_lines), None)?;
        write_cell_opt_f64(sheet, row, 12, Some(b.move_pct()), Some(&pct_fmt))?;
        write_cell_opt_u64(sheet, row, 13, Some(b.moved_lines_cross_pr), None)?;
        write_cell_opt_u64(sheet, row, 14, Some(b.copied_lines), None)?;
        write_cell_opt_f64(
            sheet,
            row,
            15,
            Some(b.novelty.new_points),
            Some(&points_fmt),
        )?;
        write_cell_opt_f64(
            sheet,
            row,
            16,
            Some(b.artifact.comment_points),
            Some(&points_fmt),
        )?;
        write_cell_opt_f64(
            sheet,
            row,
            17,
            Some(b.artifact.doc_points),
            Some(&points_fmt),
        )?;
        write_cell_opt_f64(
            sheet,
            row,
            18,
            Some(b.artifact.traceability_points),
            Some(&points_fmt),
        )?;
        write_cell_opt_f64(
            sheet,
            row,
            19,
            Some(b.rollup.added_points),
            Some(&points_fmt),
        )?;
        write_cell_opt_f64(
            sheet,
            row,
            20,
            Some(b.rollup.removed_points),
            Some(&points_fmt),
        )?;
        write_cell_str(sheet, row, 21, &r.identity.repo, None)?;
    }

    // Data bars on "Added Points"/"Removed Points" -- the two rollup
    // columns this whole table exists to justify -- scoped to just the
    // per-PR data rows (excludes the trailing GRAND TOTAL row below so
    // one outsized sum doesn't flatten every other bar's scale).
    if !breakdown_rows.is_empty() {
        let first_data_row = header_row_idx + 1;
        let last_data_row = header_row_idx + breakdown_rows.len() as u32;
        let added_bar = ConditionalFormatDataBar::new().set_fill_color(Color::RGB(0x638EC6));
        let removed_bar = ConditionalFormatDataBar::new().set_fill_color(Color::RGB(0xE06666));
        sheet.add_conditional_format(first_data_row, 19, last_data_row, 19, &added_bar)?;
        sheet.add_conditional_format(first_data_row, 20, last_data_row, 20, &removed_bar)?;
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
        Some(g.artifact.production_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        3,
        Some(g.artifact.test_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        4,
        Some(g.novelty.formatting_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        5,
        Some(g.novelty.low_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        6,
        Some(g.novelty.medium_low_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        7,
        Some(g.novelty.medium_high_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        8,
        Some(g.novelty.high_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        9,
        Some(g.novelty.move_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        10,
        Some(g.novelty.copy_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_u64(
        sheet,
        grand_total_row,
        11,
        Some(g.moved_lines),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        12,
        Some(g.move_pct()),
        Some(&grand_total_pct_fmt),
    )?;
    write_cell_opt_u64(
        sheet,
        grand_total_row,
        13,
        Some(g.moved_lines_cross_pr),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_u64(
        sheet,
        grand_total_row,
        14,
        Some(g.copied_lines),
        Some(grand_total_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        15,
        Some(g.novelty.new_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        16,
        Some(g.artifact.comment_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        17,
        Some(g.artifact.doc_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        18,
        Some(g.artifact.traceability_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        19,
        Some(g.rollup.added_points),
        Some(&grand_total_points_fmt),
    )?;
    write_cell_opt_f64(
        sheet,
        grand_total_row,
        20,
        Some(g.rollup.removed_points),
        Some(grand_total_fmt),
    )?;
    write_cell_str(sheet, grand_total_row, 21, "", Some(grand_total_fmt))?;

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
    sheet.set_tab_color(Color::RGB(TAB_COLOR_DELIVERED));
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
    for r in rows
        .iter()
        .filter(|r| matches!(r.identity.row_type, RowType::Total))
    {
        let summary = r.summary.as_ref();
        let breakdown = r.counts.breakdown.as_ref();
        let delivered_prs = summary.map(|s| s.delivered.prs).unwrap_or(0);
        let delivered_lines_added = summary.map(|s| s.delivered.lines.added).unwrap_or(0);
        let avg_delivered_lines_per_pr = if delivered_prs > 0 {
            Some(delivered_lines_added as f64 / delivered_prs as f64)
        } else {
            None
        };
        write_cell_str(sheet, next_row, 0, &r.identity.user, None)?;
        write_cell_opt_u64(sheet, next_row, 1, summary.map(|s| s.delivered.prs), None)?;
        write_cell_opt_i64(
            sheet,
            next_row,
            2,
            breakdown.map(|b| b.production.added),
            None,
        )?;
        write_cell_opt_i64(sheet, next_row, 3, breakdown.map(|b| b.test.added), None)?;
        write_cell_opt_i64(
            sheet,
            next_row,
            4,
            summary.map(|s| s.delivered.lines.added),
            None,
        )?;
        write_cell_opt_i64(
            sheet,
            next_row,
            5,
            summary.map(|s| s.delivered.lines.removed),
            None,
        )?;
        write_cell_opt_i64(
            sheet,
            next_row,
            6,
            summary.map(|s| s.delivered.lines.net),
            None,
        )?;
        write_cell_opt_i64(
            sheet,
            next_row,
            7,
            summary.map(|s| s.delivered.lines.total_change),
            None,
        )?;
        write_cell_opt_f64(
            sheet,
            next_row,
            8,
            avg_delivered_lines_per_pr,
            Some(&avg_fmt),
        )?;
        write_cell_opt_u64(sheet, next_row, 9, summary.map(|s| s.closed.prs), None)?;
        write_cell_opt_i64(sheet, next_row, 10, breakdown.map(|b| b.new.added), None)?;
        write_cell_opt_i64(
            sheet,
            next_row,
            11,
            breakdown.map(|b| b.modified.added),
            None,
        )?;
        write_cell_i64(sheet, next_row, 12, r.counts.total.total_change, None)?;
        pareto_users.push(r.identity.user.clone());
        delivered_total_change_vals
            .push(summary.map(|s| s.delivered.lines.total_change).unwrap_or(0) as f64);
        total_effort_change_vals.push(r.counts.total.total_change as f64);
        grand.0 += delivered_prs;
        grand.1 += breakdown.map(|b| b.production.added).unwrap_or(0);
        grand.2 += breakdown.map(|b| b.test.added).unwrap_or(0);
        grand.3 += delivered_lines_added;
        grand.4 += summary.map(|s| s.delivered.lines.removed).unwrap_or(0);
        grand.5 += summary.map(|s| s.delivered.lines.net).unwrap_or(0);
        grand.6 += summary.map(|s| s.delivered.lines.total_change).unwrap_or(0);
        grand.7 += summary.map(|s| s.closed.prs).unwrap_or(0);
        grand.8 += breakdown.map(|b| b.new.added).unwrap_or(0);
        grand.9 += breakdown.map(|b| b.modified.added).unwrap_or(0);
        grand.10 += r.counts.total.total_change;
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

    // Filtering/sorting on the per-user rows, and data bars on the two
    // "how much did this person actually deliver" headline columns --
    // same rationale as the "LOC Report" sheet's own data bars. Scoped to
    // the per-user rows only (excludes GRAND TOTAL, same reasoning as
    // every other sheet's data bars).
    if last_user_row >= 1 {
        sheet.autofilter(0, 0, last_user_row, 12)?;
        let added_bar = ConditionalFormatDataBar::new().set_fill_color(Color::RGB(0x638EC6));
        sheet.add_conditional_format(1, 7, last_user_row, 7, &added_bar)?;
        sheet.add_conditional_format(1, 12, last_user_row, 12, &added_bar)?;
    }

    let widths: [f64; 19] = [
        20.0, 14.0, 18.0, 16.0, 18.0, 18.0, 16.0, 18.0, 18.0, 12.0, 16.0, 18.0, 22.0, 20.0, 18.0,
        14.0, 20.0, 18.0, 14.0,
    ];
    for (col, w) in widths.iter().enumerate() {
        sheet.set_column_width(col as u16, *w)?;
    }
    // "New Lines Added"/"Modified Lines Added"/"Total Change (Merged +
    // Closed)" are chart-only now (see `DeliveredSummaryEntry::chart` in
    // shared.rs, which the Markdown/HTML renderers never read); hide the
    // columns here too rather than deleting them, so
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
    write_xlsx_legend_block(
        sheet,
        legend_row,
        0,
        header_fmt,
        &delivered_legend_columns(),
    )?;

    workbook.define_name(
        "DeliveredData",
        &format!(
            "={}",
            worksheet_range_absolute("Delivered", 0, 0, next_row, 12)
        ),
    )?;

    Ok(())
}
