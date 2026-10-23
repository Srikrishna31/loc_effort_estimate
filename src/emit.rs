use crate::cli::OutputFormat;
use crate::rows::{Row, RowType};
use anyhow::Result;
use rust_xlsxwriter::{Color, Format, Workbook};
use std::fs;

pub fn emit(rows: &[Row], fmt: OutputFormat, outfile: Option<&str>) -> Result<()> {
    match fmt {
        OutputFormat::Xlsx => {
            let Some(path) = outfile else {
                eprintln!("ERROR: --outfile is required for --output xlsx");
                std::process::exit(1);
            };
            write_xlsx(rows, path)?;
            eprintln!("Written to {path}");
        }
        OutputFormat::Json => {
            let text = serde_json::to_string_pretty(rows)?;
            write_text(&text, outfile)?;
        }
        OutputFormat::Csv => {
            let text = render_csv(rows)?;
            write_text(&text, outfile)?;
        }
        OutputFormat::Table => {
            let text = render_table(rows);
            write_text(&text, outfile)?;
        }
    }
    Ok(())
}

fn opt_i64(v: Option<i64>) -> String {
    v.map(|v| v.to_string()).unwrap_or_default()
}

fn opt_u64(v: Option<u64>) -> String {
    v.map(|v| v.to_string()).unwrap_or_default()
}

fn render_csv(rows: &[Row]) -> Result<String> {
    let mut wtr = csv::Writer::from_writer(vec![]);
    wtr.write_record([
        "row_type",
        "user",
        "repo",
        "pr_id",
        "title",
        "merged_on",
        "pr_state",
        "pr_url",
        "file_path",
        "file_status",
        "prs",
        "lines_added",
        "lines_removed",
        "lines_net",
        "lines_total_change",
        "lines_added_new",
        "lines_removed_new",
        "lines_added_modified",
        "lines_removed_modified",
        "comment_lines_added",
        "comment_lines_removed",
        "source_lines_added",
        "source_lines_removed",
        "blank_lines_added",
        "blank_lines_removed",
        "delivered_prs",
        "delivered_lines_added",
        "delivered_lines_removed",
        "delivered_lines_net",
        "delivered_lines_total_change",
        "closed_prs",
        "closed_lines_added",
        "closed_lines_removed",
        "closed_lines_net",
        "closed_lines_total_change",
    ])?;
    for r in rows {
        let row_type = match r.row_type {
            RowType::Pr => "pr",
            RowType::File => "file",
            RowType::Subtotal => "subtotal",
            RowType::Total => "total",
            RowType::GrandTotal => "grand_total",
        };
        wtr.write_record([
            row_type.to_string(),
            r.user.clone(),
            r.repo.clone(),
            r.pr_id.map(|v| v.to_string()).unwrap_or_default(),
            r.title.clone().unwrap_or_default(),
            r.merged_on.clone().unwrap_or_default(),
            r.pr_state.clone().unwrap_or_default(),
            r.pr_url.clone().unwrap_or_default(),
            r.file_path.clone().unwrap_or_default(),
            r.file_status.clone().unwrap_or_default(),
            r.prs.map(|v| v.to_string()).unwrap_or_default(),
            r.lines_added.to_string(),
            r.lines_removed.to_string(),
            r.lines_net.to_string(),
            r.lines_total_change.to_string(),
            opt_i64(r.lines_added_new),
            opt_i64(r.lines_removed_new),
            opt_i64(r.lines_added_modified),
            opt_i64(r.lines_removed_modified),
            opt_i64(r.comment_lines_added),
            opt_i64(r.comment_lines_removed),
            opt_i64(r.source_lines_added),
            opt_i64(r.source_lines_removed),
            opt_i64(r.blank_lines_added),
            opt_i64(r.blank_lines_removed),
            opt_u64(r.delivered_prs),
            opt_i64(r.delivered_lines_added),
            opt_i64(r.delivered_lines_removed),
            opt_i64(r.delivered_lines_net),
            opt_i64(r.delivered_lines_total_change),
            opt_u64(r.closed_prs),
            opt_i64(r.closed_lines_added),
            opt_i64(r.closed_lines_removed),
            opt_i64(r.closed_lines_net),
            opt_i64(r.closed_lines_total_change),
        ])?;
    }
    let bytes = wtr.into_inner()?;
    Ok(String::from_utf8(bytes)?)
}

/// A short explanation of the summary-row columns, appended once after the
/// grand total. The headline figures on every subtotal/total/grand_total
/// row are merged+closed combined ("effort"), which is easy to misread as
/// "what shipped" — this spells out the split so a reader doesn't have to
/// guess.
fn legend() -> Vec<String> {
    vec![
        "Legend:".to_string(),
        "  Headline (PRs/+/-/net/total) = total effort: merged + closed (declined) PRs combined."
            .to_string(),
        "  Delivered (merged) = the merged-only subset: code that actually shipped.".to_string(),
        "  Closed = the closed/declined-only subset: PRs raised but not merged.".to_string(),
        "  Delivered + Closed always adds back up to the headline.".to_string(),
    ]
}

fn render_table(rows: &[Row]) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut last_user: Option<&str> = None;
    let mut last_repo: Option<&str> = None;

    for r in rows {
        if matches!(r.row_type, RowType::GrandTotal) {
            lines.push(String::new());
            lines.push(format!(
                "GRAND TOTAL: {} PR(s) (merged + closed), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
                r.prs.unwrap_or(0),
                r.lines_added,
                r.lines_removed,
                r.lines_net,
                r.lines_total_change,
                r.lines_added_new.unwrap_or(0),
                r.lines_removed_new.unwrap_or(0),
                r.lines_added_modified.unwrap_or(0),
                r.lines_removed_modified.unwrap_or(0),
            ));
            if r.comment_lines_added.is_some() {
                lines.push(format!(
                    "  lines: comment +{}/-{}, source +{}/-{}, blank +{}/-{}",
                    r.comment_lines_added.unwrap_or(0),
                    r.comment_lines_removed.unwrap_or(0),
                    r.source_lines_added.unwrap_or(0),
                    r.source_lines_removed.unwrap_or(0),
                    r.blank_lines_added.unwrap_or(0),
                    r.blank_lines_removed.unwrap_or(0),
                ));
            }
            lines.push(format!(
                "  delivered (merged): {} PR(s), +{} -{} net {} total {}",
                r.delivered_prs.unwrap_or(0),
                r.delivered_lines_added.unwrap_or(0),
                r.delivered_lines_removed.unwrap_or(0),
                r.delivered_lines_net.unwrap_or(0),
                r.delivered_lines_total_change.unwrap_or(0),
            ));
            lines.push(format!(
                "  closed: {} PR(s), +{} -{} net {} total {}",
                r.closed_prs.unwrap_or(0),
                r.closed_lines_added.unwrap_or(0),
                r.closed_lines_removed.unwrap_or(0),
                r.closed_lines_net.unwrap_or(0),
                r.closed_lines_total_change.unwrap_or(0),
            ));
            lines.push(String::new());
            lines.extend(legend());
            continue;
        }
        if last_user != Some(r.user.as_str()) {
            lines.push(String::new());
            lines.push(r.user.clone());
            lines.push("=".repeat(r.user.len()));
            last_repo = None;
        }
        if matches!(r.row_type, RowType::Pr | RowType::Subtotal)
            && last_repo != Some(r.repo.as_str())
        {
            lines.push(format!("  [{}]", r.repo));
            lines.push(format!(
                "    {:<11} {:<12} {:<9}{:<9} {:>7}  Title",
                "PR", "Merged", "Added", "Removed", "Net"
            ));
            last_repo = Some(r.repo.as_str());
        }

        match r.row_type {
            RowType::Pr => {
                let merged = r.merged_on.as_deref().unwrap_or("");
                let merged = &merged[..merged.len().min(10)];
                let mut title = r.title.clone().unwrap_or_default();
                if title.chars().count() > 60 {
                    title = title.chars().take(57).collect::<String>() + "...";
                }
                let state_tag = match r.pr_state.as_deref() {
                    Some("closed") => "[closed] ",
                    _ => "",
                };
                lines.push(format!(
                    "    PR #{:<8} {:<12} +{:<8}-{:<8} net {:>7} total {:<7}(new +{}/-{}, mod +{}/-{})  {}{}",
                    r.pr_id.unwrap_or(0),
                    merged,
                    r.lines_added,
                    r.lines_removed,
                    r.lines_net,
                    r.lines_total_change,
                    r.lines_added_new.unwrap_or(0),
                    r.lines_removed_new.unwrap_or(0),
                    r.lines_added_modified.unwrap_or(0),
                    r.lines_removed_modified.unwrap_or(0),
                    state_tag,
                    title
                ));
                if r.comment_lines_added.is_some() {
                    lines.push(format!(
                        "        lines: comment +{}/-{}, source +{}/-{}, blank +{}/-{}",
                        r.comment_lines_added.unwrap_or(0),
                        r.comment_lines_removed.unwrap_or(0),
                        r.source_lines_added.unwrap_or(0),
                        r.source_lines_removed.unwrap_or(0),
                        r.blank_lines_added.unwrap_or(0),
                        r.blank_lines_removed.unwrap_or(0),
                    ));
                }
                if let Some(url) = r.pr_url.as_deref() {
                    lines.push(format!("        {url}"));
                }
            }
            RowType::File => {
                lines.push(format!(
                    "        {:<10} +{:<6}-{:<6}  {}",
                    r.file_status.as_deref().unwrap_or(""),
                    r.lines_added,
                    r.lines_removed,
                    r.file_path.as_deref().unwrap_or("")
                ));
            }
            RowType::Subtotal => {
                lines.push(format!(
                    "    subtotal: {} PR(s) (merged + closed), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
                    r.prs.unwrap_or(0),
                    r.lines_added,
                    r.lines_removed,
                    r.lines_net,
                    r.lines_total_change,
                    r.lines_added_new.unwrap_or(0),
                    r.lines_removed_new.unwrap_or(0),
                    r.lines_added_modified.unwrap_or(0),
                    r.lines_removed_modified.unwrap_or(0),
                ));
                if r.comment_lines_added.is_some() {
                    lines.push(format!(
                        "      lines: comment +{}/-{}, source +{}/-{}, blank +{}/-{}",
                        r.comment_lines_added.unwrap_or(0),
                        r.comment_lines_removed.unwrap_or(0),
                        r.source_lines_added.unwrap_or(0),
                        r.source_lines_removed.unwrap_or(0),
                        r.blank_lines_added.unwrap_or(0),
                        r.blank_lines_removed.unwrap_or(0),
                    ));
                }
                lines.push(format!(
                    "      delivered (merged): {} PR(s), +{} -{} net {} total {}",
                    r.delivered_prs.unwrap_or(0),
                    r.delivered_lines_added.unwrap_or(0),
                    r.delivered_lines_removed.unwrap_or(0),
                    r.delivered_lines_net.unwrap_or(0),
                    r.delivered_lines_total_change.unwrap_or(0),
                ));
                if r.closed_prs.unwrap_or(0) > 0 {
                    lines.push(format!(
                        "      closed: {} PR(s), +{} -{} net {} total {}",
                        r.closed_prs.unwrap_or(0),
                        r.closed_lines_added.unwrap_or(0),
                        r.closed_lines_removed.unwrap_or(0),
                        r.closed_lines_net.unwrap_or(0),
                        r.closed_lines_total_change.unwrap_or(0),
                    ));
                }
            }
            RowType::Total => {
                lines.push(format!(
                    "  TOTAL across repos: {} PR(s) (merged + closed), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
                    r.prs.unwrap_or(0),
                    r.lines_added,
                    r.lines_removed,
                    r.lines_net,
                    r.lines_total_change,
                    r.lines_added_new.unwrap_or(0),
                    r.lines_removed_new.unwrap_or(0),
                    r.lines_added_modified.unwrap_or(0),
                    r.lines_removed_modified.unwrap_or(0),
                ));
                if r.comment_lines_added.is_some() {
                    lines.push(format!(
                        "    lines: comment +{}/-{}, source +{}/-{}, blank +{}/-{}",
                        r.comment_lines_added.unwrap_or(0),
                        r.comment_lines_removed.unwrap_or(0),
                        r.source_lines_added.unwrap_or(0),
                        r.source_lines_removed.unwrap_or(0),
                        r.blank_lines_added.unwrap_or(0),
                        r.blank_lines_removed.unwrap_or(0),
                    ));
                }
                lines.push(format!(
                    "    delivered (merged): {} PR(s), +{} -{} net {} total {}",
                    r.delivered_prs.unwrap_or(0),
                    r.delivered_lines_added.unwrap_or(0),
                    r.delivered_lines_removed.unwrap_or(0),
                    r.delivered_lines_net.unwrap_or(0),
                    r.delivered_lines_total_change.unwrap_or(0),
                ));
                lines.push(format!(
                    "    closed: {} PR(s), +{} -{} net {} total {}",
                    r.closed_prs.unwrap_or(0),
                    r.closed_lines_added.unwrap_or(0),
                    r.closed_lines_removed.unwrap_or(0),
                    r.closed_lines_net.unwrap_or(0),
                    r.closed_lines_total_change.unwrap_or(0),
                ));
                last_repo = None;
            }
            RowType::GrandTotal => unreachable!("handled above via `continue`"),
        }
        last_user = Some(r.user.as_str());
    }

    // Python's version starts rows with "\n{user}" (one leading blank line
    // per new user, none before the very first line). Trim the artificial
    // leading blank line this loop produces before the first user header.
    if lines.first().map(String::is_empty).unwrap_or(false) {
        lines.remove(0);
    }
    lines.join("\n")
}

fn write_xlsx(rows: &[Row], outfile: &str) -> Result<()> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("LOC Report")?;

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
    let link_fmt = Format::new()
        .set_font_color(Color::RGB(0x0563C1))
        .set_underline(rust_xlsxwriter::FormatUnderline::Single);

    let headers = [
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
        "Comment Lines Added",
        "Comment Lines Removed",
        "Source Lines Added",
        "Source Lines Removed",
        "Blank Lines Added",
        "Blank Lines Removed",
        "Delivered (Merged) PRs",
        "Delivered (Merged) Lines Added",
        "Delivered (Merged) Lines Removed",
        "Delivered (Merged) Lines Net",
        "Delivered (Merged) Total Change",
        "Closed PRs",
        "Closed Lines Added",
        "Closed Lines Removed",
        "Closed Lines Net",
        "Closed Total Change",
        "PR Link",
    ];
    for (col, h) in headers.iter().enumerate() {
        worksheet.write_with_format(0, col as u16, *h, &header_fmt)?;
    }

    for (idx, r) in rows.iter().enumerate() {
        let row = (idx + 1) as u32;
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
            RowType::Pr => None,
        };

        write_cell_str(worksheet, row, 0, &r.user, fmt)?;
        write_cell_str(worksheet, row, 1, &r.repo, fmt)?;
        write_cell_opt_u64(worksheet, row, 2, r.pr_id, fmt)?;
        write_cell_opt_str(worksheet, row, 3, title_or_file, fmt)?;
        write_cell_opt_str(worksheet, row, 4, r.file_status.as_deref(), fmt)?;
        write_cell_str(worksheet, row, 5, merged, fmt)?;
        write_cell_opt_str(worksheet, row, 6, r.pr_state.as_deref(), fmt)?;
        write_cell_opt_u64(worksheet, row, 7, r.prs, fmt)?;
        write_cell_i64(worksheet, row, 8, r.lines_added, fmt)?;
        write_cell_i64(worksheet, row, 9, r.lines_removed, fmt)?;
        write_cell_i64(worksheet, row, 10, r.lines_net, fmt)?;
        write_cell_i64(worksheet, row, 11, r.lines_total_change, fmt)?;
        write_cell_opt_i64(worksheet, row, 12, r.lines_added_new, fmt)?;
        write_cell_opt_i64(worksheet, row, 13, r.lines_removed_new, fmt)?;
        write_cell_opt_i64(worksheet, row, 14, r.lines_added_modified, fmt)?;
        write_cell_opt_i64(worksheet, row, 15, r.lines_removed_modified, fmt)?;
        write_cell_opt_i64(worksheet, row, 16, r.comment_lines_added, fmt)?;
        write_cell_opt_i64(worksheet, row, 17, r.comment_lines_removed, fmt)?;
        write_cell_opt_i64(worksheet, row, 18, r.source_lines_added, fmt)?;
        write_cell_opt_i64(worksheet, row, 19, r.source_lines_removed, fmt)?;
        write_cell_opt_i64(worksheet, row, 20, r.blank_lines_added, fmt)?;
        write_cell_opt_i64(worksheet, row, 21, r.blank_lines_removed, fmt)?;
        write_cell_opt_u64(worksheet, row, 22, r.delivered_prs, fmt)?;
        write_cell_opt_i64(worksheet, row, 23, r.delivered_lines_added, fmt)?;
        write_cell_opt_i64(worksheet, row, 24, r.delivered_lines_removed, fmt)?;
        write_cell_opt_i64(worksheet, row, 25, r.delivered_lines_net, fmt)?;
        write_cell_opt_i64(worksheet, row, 26, r.delivered_lines_total_change, fmt)?;
        write_cell_opt_u64(worksheet, row, 27, r.closed_prs, fmt)?;
        write_cell_opt_i64(worksheet, row, 28, r.closed_lines_added, fmt)?;
        write_cell_opt_i64(worksheet, row, 29, r.closed_lines_removed, fmt)?;
        write_cell_opt_i64(worksheet, row, 30, r.closed_lines_net, fmt)?;
        write_cell_opt_i64(worksheet, row, 31, r.closed_lines_total_change, fmt)?;
        match r.pr_url.as_deref() {
            Some(url) => {
                worksheet.write_url_with_format(row, 32, url, &link_fmt)?;
            }
            None => {
                write_cell_str(worksheet, row, 32, "", fmt)?;
            }
        }
    }

    let widths: [f64; 33] = [
        20.0, 12.0, 8.0, 50.0, 10.0, 12.0, 10.0, 6.0, 12.0, 14.0, 10.0, 12.0, 10.0, 10.0, 10.0,
        10.0, 12.0, 12.0, 12.0, 12.0, 12.0, 12.0, 10.0, 12.0, 14.0, 10.0, 12.0, 10.0, 12.0, 14.0,
        10.0, 12.0, 40.0,
    ];
    for (col, w) in widths.iter().enumerate() {
        worksheet.set_column_width(col as u16, *w)?;
    }

    let legend_sheet = workbook.add_worksheet();
    legend_sheet.set_name("Legend")?;
    legend_sheet.set_column_width(0, 100.0)?;
    let bold = Format::new().set_bold();
    for (row, line) in legend().iter().enumerate() {
        if line.ends_with(':') || row == 0 {
            legend_sheet.write_with_format(row as u32, 0, line.as_str(), &bold)?;
        } else {
            legend_sheet.write(row as u32, 0, line.trim_start())?;
        }
    }

    workbook.save(outfile)?;
    Ok(())
}

fn write_cell_str(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: &str,
    fmt: Option<&Format>,
) -> Result<()> {
    match fmt {
        Some(f) => worksheet.write_with_format(row, col, value, f)?,
        None => worksheet.write(row, col, value)?,
    };
    Ok(())
}

fn write_cell_opt_str(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: Option<&str>,
    fmt: Option<&Format>,
) -> Result<()> {
    write_cell_str(worksheet, row, col, value.unwrap_or(""), fmt)
}

fn write_cell_opt_u64(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: Option<u64>,
    fmt: Option<&Format>,
) -> Result<()> {
    match value {
        Some(v) => match fmt {
            Some(f) => worksheet.write_with_format(row, col, v as f64, f)?,
            None => worksheet.write(row, col, v as f64)?,
        },
        None => match fmt {
            Some(f) => worksheet.write_with_format(row, col, "", f)?,
            None => worksheet.write(row, col, "")?,
        },
    };
    Ok(())
}

fn write_cell_opt_i64(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: Option<i64>,
    fmt: Option<&Format>,
) -> Result<()> {
    match value {
        Some(v) => write_cell_i64(worksheet, row, col, v, fmt),
        None => match fmt {
            Some(f) => {
                worksheet.write_with_format(row, col, "", f)?;
                Ok(())
            }
            None => {
                worksheet.write(row, col, "")?;
                Ok(())
            }
        },
    }
}

fn write_cell_i64(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: i64,
    fmt: Option<&Format>,
) -> Result<()> {
    match fmt {
        Some(f) => worksheet.write_with_format(row, col, value as f64, f)?,
        None => worksheet.write(row, col, value as f64)?,
    };
    Ok(())
}

fn write_text(text: &str, outfile: Option<&str>) -> Result<()> {
    match outfile {
        Some(path) => {
            fs::write(path, format!("{text}\n"))?;
            eprintln!("Written to {path}");
        }
        None => println!("{text}"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn base_row(row_type: RowType, user: &str) -> Row {
        Row {
            row_type,
            user: user.to_string(),
            repo: "eve".to_string(),
            pr_id: None,
            title: None,
            merged_on: None,
            pr_state: None,
            pr_url: None,
            file_path: None,
            file_status: None,
            prs: None,
            lines_added: 0,
            lines_removed: 0,
            lines_net: 0,
            lines_total_change: 0,
            lines_added_new: None,
            lines_removed_new: None,
            lines_added_modified: None,
            lines_removed_modified: None,
            comment_lines_added: None,
            comment_lines_removed: None,
            source_lines_added: None,
            source_lines_removed: None,
            blank_lines_added: None,
            blank_lines_removed: None,
            closed_prs: None,
            closed_lines_added: None,
            closed_lines_removed: None,
            closed_lines_net: None,
            closed_lines_total_change: None,
            delivered_prs: None,
            delivered_lines_added: None,
            delivered_lines_removed: None,
            delivered_lines_net: None,
            delivered_lines_total_change: None,
        }
    }

    fn sample_rows() -> Vec<Row> {
        vec![
            Row {
                pr_id: Some(101),
                title: Some("Fix sensor fusion race condition".to_string()),
                merged_on: Some("2026-09-10T12:00:00Z".to_string()),
                pr_url: Some("https://bitbucket.org/aevainc/eve/pull-requests/101".to_string()),
                pr_state: Some("merged".to_string()),
                lines_added: 60,
                lines_removed: 4,
                lines_net: 56,
                lines_total_change: 64,
                lines_added_new: Some(50),
                lines_removed_new: Some(0),
                lines_added_modified: Some(10),
                lines_removed_modified: Some(4),
                comment_lines_added: Some(8),
                comment_lines_removed: Some(1),
                source_lines_added: Some(45),
                source_lines_removed: Some(3),
                blank_lines_added: Some(7),
                blank_lines_removed: Some(0),
                ..base_row(RowType::Pr, "Krishna Addepalli")
            },
            Row {
                pr_id: Some(101),
                file_path: Some("src/new_file.py".to_string()),
                file_status: Some("added".to_string()),
                pr_state: Some("merged".to_string()),
                lines_added: 50,
                lines_removed: 0,
                lines_net: 50,
                lines_total_change: 50,
                ..base_row(RowType::File, "Krishna Addepalli")
            },
            Row {
                pr_id: Some(101),
                file_path: Some("src/existing.py".to_string()),
                file_status: Some("modified".to_string()),
                pr_state: Some("merged".to_string()),
                lines_added: 10,
                lines_removed: 4,
                lines_net: 6,
                lines_total_change: 14,
                ..base_row(RowType::File, "Krishna Addepalli")
            },
            Row {
                // Headline is total effort (merged + closed): 2 merged + 1
                // closed = 3 PRs, 150+5=155 added, 45+2=47 removed.
                prs: Some(3),
                lines_added: 155,
                lines_removed: 47,
                lines_net: 108,
                lines_total_change: 202,
                lines_added_new: Some(50),
                lines_removed_new: Some(0),
                lines_added_modified: Some(100),
                lines_removed_modified: Some(45),
                delivered_prs: Some(2),
                delivered_lines_added: Some(150),
                delivered_lines_removed: Some(45),
                delivered_lines_net: Some(105),
                delivered_lines_total_change: Some(195),
                closed_prs: Some(1),
                closed_lines_added: Some(5),
                closed_lines_removed: Some(2),
                closed_lines_net: Some(3),
                closed_lines_total_change: Some(7),
                ..base_row(RowType::Subtotal, "Krishna Addepalli")
            },
            Row {
                repo: "TOTAL".to_string(),
                prs: Some(3),
                lines_added: 155,
                lines_removed: 47,
                lines_net: 108,
                lines_total_change: 202,
                lines_added_new: Some(50),
                lines_removed_new: Some(0),
                lines_added_modified: Some(100),
                lines_removed_modified: Some(45),
                delivered_prs: Some(2),
                delivered_lines_added: Some(150),
                delivered_lines_removed: Some(45),
                delivered_lines_net: Some(105),
                delivered_lines_total_change: Some(195),
                closed_prs: Some(1),
                closed_lines_added: Some(5),
                closed_lines_removed: Some(2),
                closed_lines_net: Some(3),
                closed_lines_total_change: Some(7),
                ..base_row(RowType::Total, "Krishna Addepalli")
            },
            Row {
                repo: "TOTAL".to_string(),
                prs: Some(0),
                lines_added_new: Some(0),
                lines_removed_new: Some(0),
                lines_added_modified: Some(0),
                lines_removed_modified: Some(0),
                delivered_prs: Some(0),
                delivered_lines_added: Some(0),
                delivered_lines_removed: Some(0),
                delivered_lines_net: Some(0),
                delivered_lines_total_change: Some(0),
                closed_prs: Some(0),
                closed_lines_added: Some(0),
                closed_lines_removed: Some(0),
                closed_lines_net: Some(0),
                closed_lines_total_change: Some(0),
                ..base_row(RowType::Total, "Bhargav Nammi")
            },
            Row {
                repo: "TOTAL".to_string(),
                prs: Some(3),
                lines_added: 155,
                lines_removed: 47,
                lines_net: 108,
                lines_total_change: 202,
                lines_added_new: Some(50),
                lines_removed_new: Some(0),
                lines_added_modified: Some(100),
                lines_removed_modified: Some(45),
                comment_lines_added: Some(8),
                comment_lines_removed: Some(1),
                source_lines_added: Some(130),
                source_lines_removed: Some(40),
                blank_lines_added: Some(12),
                blank_lines_removed: Some(4),
                delivered_prs: Some(2),
                delivered_lines_added: Some(150),
                delivered_lines_removed: Some(45),
                delivered_lines_net: Some(105),
                delivered_lines_total_change: Some(195),
                closed_prs: Some(1),
                closed_lines_added: Some(5),
                closed_lines_removed: Some(2),
                closed_lines_net: Some(3),
                closed_lines_total_change: Some(7),
                ..base_row(RowType::GrandTotal, "GRAND TOTAL")
            },
        ]
    }

    #[test]
    fn table_renders_both_users_with_headers() {
        let text = render_table(&sample_rows());
        assert!(text.contains("Krishna Addepalli"));
        assert!(text.contains("Bhargav Nammi"));
        assert!(text.contains("PR #101"));
        assert!(text.contains("subtotal: 3 PR(s) (merged + closed)"));
        assert!(text.contains("TOTAL across repos: 3 PR(s) (merged + closed)"));
        assert!(text.contains("TOTAL across repos: 0 PR(s) (merged + closed)"));
        assert!(text.contains("PR          Merged"));
        assert!(text.contains("(new +50/-0, mod +10/-4)"));
        assert!(text.contains("lines: comment +8/-1, source +45/-3, blank +7/-0"));
        assert!(text.contains("https://bitbucket.org/aevainc/eve/pull-requests/101"));
        assert!(text.contains("total 64"));
        assert!(text.contains("delivered (merged): 2 PR(s), +150 -45 net 105 total 195"));
        assert!(text.contains("closed: 1 PR(s), +5 -2 net 3 total 7"));
        assert!(text.contains("Legend:"));
    }

    #[test]
    fn table_renders_file_detail_rows_under_their_pr() {
        let text = render_table(&sample_rows());
        assert!(text.contains("added      +50    -0       src/new_file.py"));
        assert!(text.contains("modified   +10    -4       src/existing.py"));
    }

    #[test]
    fn table_renders_grand_total_last() {
        let text = render_table(&sample_rows());
        assert!(text.contains(
            "GRAND TOTAL: 3 PR(s) (merged + closed), +155 -47 net 108 total 202  (new +50/-0, mod +100/-45)"
        ));
        assert!(text.contains("lines: comment +8/-1, source +130/-40, blank +12/-4"));
        assert!(text.contains("delivered (merged): 2 PR(s), +150 -45 net 105 total 195"));
        assert!(text.contains("closed: 1 PR(s), +5 -2 net 3 total 7"));
        let grand_idx = text.find("GRAND TOTAL:").unwrap();
        let bhargav_idx = text.find("Bhargav Nammi").unwrap();
        assert!(
            grand_idx > bhargav_idx,
            "grand total must come after every user section"
        );
    }

    #[test]
    fn csv_has_header_and_rows() {
        let text = render_csv(&sample_rows()).unwrap();
        let mut lines = text.lines();
        assert_eq!(
            lines.next().unwrap(),
            "row_type,user,repo,pr_id,title,merged_on,pr_state,pr_url,file_path,file_status,prs,lines_added,lines_removed,lines_net,lines_total_change,lines_added_new,lines_removed_new,lines_added_modified,lines_removed_modified,comment_lines_added,comment_lines_removed,source_lines_added,source_lines_removed,blank_lines_added,blank_lines_removed,delivered_prs,delivered_lines_added,delivered_lines_removed,delivered_lines_net,delivered_lines_total_change,closed_prs,closed_lines_added,closed_lines_removed,closed_lines_net,closed_lines_total_change"
        );
        assert_eq!(lines.clone().count(), 7);
        assert!(lines.clone().any(|l| l.starts_with("file,")));
        assert!(
            lines
                .clone()
                .any(|l| l.starts_with("grand_total,GRAND TOTAL,TOTAL,"))
        );
        assert!(lines.any(|l| l.contains("https://bitbucket.org/aevainc/eve/pull-requests/101")));
    }

    #[test]
    fn json_round_trips_row_count() {
        let rows = sample_rows();
        let text = serde_json::to_string(&rows).unwrap();
        let parsed: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed.len(), rows.len());
    }

    #[test]
    fn xlsx_writes_valid_file() {
        let path = std::env::temp_dir().join("bb_loc_report_test.xlsx");
        let path_str = path.to_str().unwrap();
        write_xlsx(&sample_rows(), path_str).unwrap();
        assert!(path.exists());
        let bytes = std::fs::read(&path).unwrap();
        // xlsx is a zip; a valid file starts with the local file header magic.
        assert_eq!(&bytes[0..2], b"PK");
        let _ = std::fs::remove_file(&path);
    }
}
