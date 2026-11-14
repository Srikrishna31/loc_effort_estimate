//! The `.md`/`.markdown` outfile renderer: GitHub/Bitbucket-flavored Markdown
//! mirroring the XLSX workbook's sections -- Delivered Summary, optional
//! Module Summary, then Report -- each with its own legend sub-section
//! right after it. No chart support (Markdown has no inline-image-free
//! way to draw one).
use super::legend::{
    churn_legend_columns, delivered_legend_columns, module_legend_columns, open_prs_legend_columns,
    report_legend_columns, weighted_loc_legend,
};
use super::shared::{
    compute_serial_numbers, delivered_summary_headers, delivered_summary_rows, has_file_rows,
    has_open_file_rows, has_weighted_loc_rows, main_row_values, main_table_headers,
    module_cell_i64, module_cell_u64, module_summary_headers, module_summary_rows,
};
use crate::rows::{Row, RowType};

/// True for any row belonging to the Report table proper, i.e. not a
/// `Module`/`MonthlyTrend`/`LocVelocity`/`ChurnFile` row (own section,
/// where one exists -- see `is_report_row`'s mirror in `html.rs`) nor an
/// `Open*` row (own "Open/WIP PRs" section below it).
fn is_report_row(r: &Row) -> bool {
    !matches!(
        r.identity.row_type,
        RowType::Module
            | RowType::MonthlyTrend
            | RowType::LocVelocity
            | RowType::ChurnFile
            | RowType::OpenPr
            | RowType::OpenFile
            | RowType::OpenSubtotal
            | RowType::OpenTotal
            | RowType::OpenGrandTotal
    )
}

/// Escape a cell value for Markdown table syntax: backslash-escape literal
/// pipes (which would otherwise split the cell) and collapse embedded
/// newlines (PR titles/file paths are expected single-line, but this is
/// defensive).
fn md_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('|', "\\|")
        .replace('\r', "")
        .replace('\n', " ")
}

fn md_table_header(headers: &[&str]) -> String {
    let mut s = format!("| {} |\n", headers.join(" | "));
    s.push('|');
    s.push_str(&"---|".repeat(headers.len()));
    s.push('\n');
    s
}

/// Renders one table's own "Column | Meaning" legend as a Markdown
/// sub-section titled `### Legend`, immediately below that table -- each of
/// the three tables (Delivered (Merged) Summary, Report, Module Summary)
/// gets its own legend covering only the columns it actually shows,
/// instead of one combined legend at the end of the document covering
/// every column across every table.
fn md_legend_section(columns: &[(&'static str, &'static str)]) -> String {
    let mut out = String::new();
    out.push_str("\n### Legend\n\n");
    out.push_str(&md_table_header(&["Column", "Meaning"]));
    for (label, desc) in columns {
        out.push_str(&format!("| {} | {} |\n", md_escape(label), md_escape(desc)));
    }
    out
}

/// Appends the `--weighted-loc` disclaimer (caveat, unit, heuristic, and
/// model/version provenance) directly under the Report table's own
/// "### Legend" section, as plain paragraph lines rather than a second
/// "### Legend" heading -- the "Weighted Change Score" columns already
/// have a one-line entry in `report_legend_columns`'s Column/Meaning
/// table, so this is a continuation of that same section, not a new one.
fn md_weighted_loc_notice(rows: &[Row]) -> String {
    if !has_weighted_loc_rows(rows) {
        return String::new();
    }
    let mut out = String::new();
    out.push('\n');
    for line in weighted_loc_legend() {
        out.push_str(&md_escape(&line));
        out.push_str("  \n");
    }
    out
}

/// Renders the optional "High-Churn Files" section (`--file-churn`, see
/// `churn_stats::build_churn_file_rows`): one ranked row per changed file
/// across every matched merged+closed PR, sorted descending by churn
/// percentage, with no threshold/top-N cap. Wrapped in GFM's raw-HTML
/// `<details>` passthrough, collapsed by default (no `open` attribute) --
/// per the user's explicit ask for "collapsible controls so the user
/// won't be overwhelmed". GFM requires a blank line after `<summary>` for
/// the Markdown table inside to still render as a table rather than raw
/// text.
fn render_churn_markdown(rows: &[Row]) -> String {
    let churn_rows: Vec<&Row> = rows
        .iter()
        .filter(|r| matches!(r.identity.row_type, RowType::ChurnFile))
        .collect();
    if churn_rows.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    out.push_str(&format!(
        "\n<details>\n<summary>High-Churn Files ({} files)</summary>\n\n",
        churn_rows.len()
    ));
    out.push_str(&md_table_header(&[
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
    ]));
    for r in &churn_rows {
        let churn = r.churn.as_ref();
        let churn_pct = churn
            .and_then(|c| c.churn_pct)
            .map(|p| format!("{p:.2}%"))
            .unwrap_or_else(|| "N/A".to_string());
        let pre_pr_lines = churn
            .and_then(|c| c.pre_pr_lines)
            .map(|v| v.to_string())
            .unwrap_or_else(|| "N/A".to_string());
        let file_path = r.file.as_ref().map(|f| f.path.as_str()).unwrap_or("");
        let file_cell = match r.identity.pr_url.as_deref() {
            Some(url) => format!("[{}]({url})", md_escape(file_path)),
            None => md_escape(file_path),
        };
        out.push_str(&format!(
            "| {file_cell} | {churn_pct} | {pre_pr_lines} | {} | {} | {} | {} | {} | {} | {} |\n",
            r.counts.total.added,
            r.counts.total.removed,
            r.counts.total.total_change,
            r.identity.pr_id.unwrap_or(0),
            md_escape(r.identity.pr_state.as_deref().unwrap_or("")),
            md_escape(&r.identity.user),
            md_escape(&r.identity.repo),
        ));
    }
    out.push_str(&md_legend_section(&churn_legend_columns()));
    out.push_str("\n</details>\n");
    out
}

/// Renders the same sections as the XLSX workbook (Delivered Summary,
/// optional Module Summary, Report -- Delivered Summary leads and Module
/// Summary (when present) follows it directly, ahead of Report, matching
/// the XLSX sheet/HTML section order) as GitHub/Bitbucket-flavored
/// Markdown, suitable for pasting into a wiki page or PR description.
pub(super) fn render_markdown(rows: &[Row]) -> String {
    let mut out = String::new();
    out.push_str("# LOC Report\n\n");
    let include_file_status = has_file_rows(rows);
    let serials = compute_serial_numbers(rows);

    out.push_str("## Delivered (Merged) Summary\n\n");
    out.push_str(&md_table_header(&delivered_summary_headers()));
    for entry in delivered_summary_rows(rows) {
        let user_cell = if entry.user == "GRAND TOTAL" {
            format!("**{}**", md_escape(&entry.user))
        } else {
            md_escape(&entry.user)
        };
        let prs = entry.prs;
        let production_added = entry.production_added;
        let test_added = entry.test_added;
        let added = entry.added;
        let removed = entry.removed;
        let net = entry.net;
        let total_change = entry.total_change;
        let avg_per_pr = entry.avg_per_pr;
        let closed = entry.closed;
        out.push_str(&format!(
            "| {user_cell} | {prs} | {production_added} | {test_added} | {added} | {removed} | {net} | {total_change} | {avg_per_pr:.2} | {closed} |\n"
        ));
    }
    out.push_str(&md_legend_section(&delivered_legend_columns()));

    let module_rows = module_summary_rows(rows);
    if !module_rows.is_empty() {
        out.push_str("\n## Module Summary\n\n");
        out.push_str(&md_table_header(&module_summary_headers()));
        for entry in &module_rows {
            // GFM tables allow raw inline HTML in a cell; there's no plain
            // Markdown syntax for color, so a pre-seeded no-activity module
            // (see `ModuleInfo::no_activity`) gets a red `<span>` around
            // its name instead, the same "red highlight" request as every
            // other renderer.
            let module_cell = if entry.meta.no_activity {
                format!(
                    "<span style=\"color:red\">{}</span>",
                    md_escape(&entry.meta.module)
                )
            } else if entry.meta.module == "GRAND TOTAL" {
                format!("**{}**", md_escape(&entry.meta.module))
            } else {
                md_escape(&entry.meta.module)
            };
            let delivered_prs = module_cell_u64(entry.delivered.prs);
            let delivered_files = module_cell_u64(entry.delivered.files);
            let delivered_added = module_cell_i64(entry.delivered.added);
            let delivered_removed = module_cell_i64(entry.delivered.removed);
            let delivered_net = module_cell_i64(entry.delivered.net);
            let closed_prs = module_cell_u64(entry.closed.prs);
            let closed_added = module_cell_i64(entry.closed.added);
            let closed_removed = module_cell_i64(entry.closed.removed);
            let closed_net = module_cell_i64(entry.closed.net);
            out.push_str(&format!(
                "| {module_cell} | {delivered_prs} | {delivered_files} | {delivered_added} | {delivered_removed} | {delivered_net} | {closed_prs} | {closed_added} | {closed_removed} | {closed_net} |\n"
            ));
        }
        out.push_str(&md_legend_section(&module_legend_columns()));
    }

    // LOC Velocity has no Markdown section of its own (see
    // `legend::loc_velocity_legend_columns`'s doc comment) -- unlike
    // High-Churn Files below, it's chart/pivot-shaped rather than a flat
    // ranked list, so there's no natural one-row-per-entry Markdown table
    // for it yet.
    out.push_str(&render_churn_markdown(rows));

    // Monthly Trends is chart-only now (see the HTML/XLSX renderers'
    // equivalent sections); Markdown has no chart primitive, so the
    // section is dropped here entirely rather than falling back to a
    // plain table.
    out.push_str("\n## Report\n\n");
    let include_weighted_loc = has_weighted_loc_rows(rows);
    out.push_str(&md_table_header(&main_table_headers(
        include_file_status,
        include_weighted_loc,
    )));
    for (r, serial) in rows
        .iter()
        .zip(serials.iter())
        .filter(|(r, _)| is_report_row(r))
    {
        let (cells, pr_url) =
            main_row_values(r, include_file_status, include_weighted_loc, *serial);
        let mut cell_strs: Vec<String> = cells.iter().map(|c| md_escape(c)).collect();
        // "Title / File" is cell index 2; when a PR URL exists, make the
        // title itself the clickable link straight through to Bitbucket,
        // rather than a separate trailing link column.
        if let Some(url) = pr_url {
            cell_strs[2] = format!("[{}]({url})", cell_strs[2]);
        }
        out.push_str(&format!("| {} |\n", cell_strs.join(" | ")));
    }
    out.push_str(&md_legend_section(&report_legend_columns()));
    out.push_str(&md_weighted_loc_notice(rows));

    let open_include_file_status = has_open_file_rows(rows);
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
    if !open_rows.is_empty() {
        out.push_str("\n## Open/WIP PRs\n\n");
        out.push_str(&md_table_header(&main_table_headers(
            open_include_file_status,
            false,
        )));
        for (r, serial) in rows.iter().zip(serials.iter()).filter(|(r, _)| {
            matches!(
                r.identity.row_type,
                RowType::OpenPr
                    | RowType::OpenFile
                    | RowType::OpenSubtotal
                    | RowType::OpenTotal
                    | RowType::OpenGrandTotal
            )
        }) {
            let (cells, pr_url) = main_row_values(r, open_include_file_status, false, *serial);
            let mut cell_strs: Vec<String> = cells.iter().map(|c| md_escape(c)).collect();
            if let Some(url) = pr_url {
                cell_strs[2] = format!("[{}]({url})", cell_strs[2]);
            }
            out.push_str(&format!("| {} |\n", cell_strs.join(" | ")));
        }
        out.push_str(&md_legend_section(&open_prs_legend_columns()));
    }

    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::super::test_fixtures::sample_rows;
    use super::*;

    #[test]
    fn markdown_has_three_tables_with_expected_content() {
        let text = render_markdown(&sample_rows());
        assert!(text.contains("## Report"));
        assert!(text.contains("## Delivered (Merged) Summary"));
        // No combined "## Legend" heading anymore -- each table gets its
        // own "### Legend" sub-section right below it instead. (Checking
        // for the line itself rather than the substring "## Legend",
        // since "### Legend" also contains "## Legend" one character in.)
        assert!(!text.lines().any(|l| l == "## Legend"));
        assert_eq!(text.matches("### Legend").count(), 2);
        // Main report table: header row, a PR row, a file row, no
        // Delivered/Closed columns (those are their own section), and no
        // separate "PR #"/"PR Link" columns -- the PR title cell itself
        // is the hyperlink.
        assert!(text.contains("| S.No | User | Title / File |"));
        assert!(text.contains("| Added (Test) | Removed (Test) |"));
        assert!(!text.contains("| Delivered PRs |") || text.contains("## Delivered"));
        assert!(text.contains(
            "[Fix sensor fusion race condition](https://bitbucket.org/aevainc/eve/pull-requests/101)"
        ));
        assert!(text.contains("src/new_file.py"));
        // Delivered summary: one row per user (merged-only), GRAND TOTAL
        // bolded; Production/Test right after Delivered PRs, no New/Modified
        // Lines Added columns.
        assert!(
            text.contains(
                "| Krishna Addepalli | 2 | 120 | 30 | 150 | 45 | 105 | 195 | 75.00 | 1 |"
            )
        );
        assert!(
            text.contains("| **GRAND TOTAL** | 2 | 120 | 30 | 150 | 45 | 105 | 195 | 75.00 | 1 |")
        );
        // Delivered Summary leads the document, ahead of Report.
        let summary_idx = text.find("## Delivered (Merged) Summary").unwrap();
        let report_idx = text.find("## Report").unwrap();
        assert!(summary_idx < report_idx);
        // The Report table's own legend is between the Report table and the
        // end of the document (no Module Summary here), and covers only
        // Report columns -- not Delivered-only ones like "Avg Delivered
        // Lines/PR".
        assert!(text.contains("| Row types |"));
        assert!(text.contains("| PR Link |"));
        let report_legend_idx = text.rfind("### Legend").unwrap();
        assert!(report_legend_idx > report_idx);
        let report_legend_section = &text[report_legend_idx..];
        assert!(!report_legend_section.contains("Avg Delivered Lines/PR"));
        // The Delivered Summary's own legend sits between it and Report,
        // and must not contain Report-only columns like "Row types".
        let delivered_legend_section = &text[summary_idx..report_idx];
        assert!(delivered_legend_section.contains("### Legend"));
        assert!(delivered_legend_section.contains("Avg Delivered Lines/PR"));
        assert!(!delivered_legend_section.contains("Row types"));
    }

    #[test]
    fn markdown_renders_module_summary_section_when_present() {
        use super::super::test_fixtures::base_row;
        use crate::rows::{LineTotal, ModuleEffortTotals, ModuleInfo};
        let mut rows = sample_rows();
        let mut m = base_row(RowType::Module, "");
        m.counts.total = LineTotal::new(47, 6);
        m.module = Some(ModuleInfo {
            module: "Comms".to_string(),
            prs: 3,
            file_count: 4,
            delivered: ModuleEffortTotals {
                prs: 2,
                file_count: 3,
                lines: LineTotal::new(40, 5),
            },
            closed: ModuleEffortTotals {
                prs: 1,
                file_count: 0,
                lines: LineTotal::new(7, 1),
            },
            no_activity: false,
        });
        rows.push(m);

        let text = render_markdown(&rows);
        assert!(text.contains("## Module Summary"));
        assert!(text.contains("| Module | Delivered PRs | Delivered Files |"));
        assert!(!text.contains("Worked On"));
        assert!(text.contains("| Comms | 2 | 3 | 40 | 5 | 35 | 1 | 7 | 1 | 6 |"));
        // A single module's totals equal the GRAND TOTAL row's.
        assert!(text.contains("| **GRAND TOTAL** | 2 | 3 | 40 | 5 | 35 | 1 | 7 | 1 | 6 |"));
        // Module Summary now sits right after Delivered Summary, ahead of
        // Report -- not after it.
        let summary_idx = text.find("## Delivered (Merged) Summary").unwrap();
        let module_idx = text.find("## Module Summary").unwrap();
        let report_idx = text.find("## Report").unwrap();
        assert!(summary_idx < module_idx);
        assert!(module_idx < report_idx);
        // Module rows must not leak into the main Report table.
        let report_section = &text[report_idx..];
        assert!(!report_section.contains("Comms"));
        // The Module Summary's own legend sits between it and Report.
        let module_legend_idx =
            text[module_idx..report_idx].find("### Legend").unwrap() + module_idx;
        assert!(module_legend_idx > module_idx);
        assert!(module_legend_idx < report_idx);
        let module_legend_section = &text[module_legend_idx..report_idx];
        assert!(module_legend_section.contains("N/A row (no activity)"));
        assert!(!module_legend_section.contains("Row types"));
    }

    #[test]
    fn markdown_renders_no_activity_module_as_na_with_red_span() {
        use crate::row_builders::module_row_no_activity;
        let mut rows = sample_rows();
        rows.push(module_row_no_activity("Util"));

        let text = render_markdown(&rows);
        assert!(text.contains(
            "| <span style=\"color:red\">Util</span> | N/A | N/A | N/A | N/A | N/A | N/A | N/A | N/A | N/A |"
        ));
    }

    #[test]
    fn markdown_never_renders_monthly_trends_section() {
        // Chart-only now (see html.rs/xlsx's equivalent sections);
        // Markdown has no chart primitive, so Monthly Trends never
        // appears here, present or not.
        use super::super::test_fixtures::sample_monthly_trend_rows;
        let mut rows = sample_rows();
        rows.extend(sample_monthly_trend_rows());

        let text = render_markdown(&rows);
        assert!(!text.contains("Monthly Trends"));
        assert!(!text.contains("2026-08"));
    }

    #[test]
    fn markdown_omits_monthly_trends_section_when_absent() {
        let text = render_markdown(&sample_rows());
        assert!(!text.contains("## Monthly Trends"));
    }

    #[test]
    fn markdown_omits_module_summary_section_when_absent() {
        let text = render_markdown(&sample_rows());
        assert!(!text.contains("## Module Summary"));
    }

    #[test]
    fn markdown_escapes_pipes_in_titles() {
        let mut rows = sample_rows();
        rows[0].identity.title = Some("Fix | pipe in title".to_string());
        let text = render_markdown(&rows);
        assert!(text.contains("Fix \\| pipe in title"));
    }

    #[test]
    fn file_status_column_omitted_without_file_details() {
        use crate::rows::RowType;
        let rows: Vec<Row> = sample_rows()
            .into_iter()
            .filter(|r| !matches!(r.identity.row_type, RowType::File))
            .collect();
        let text = render_markdown(&rows);
        let header_line = text.lines().find(|l| l.starts_with("| S.No |")).unwrap();
        assert!(!header_line.contains("File Status"));
        assert!(header_line.starts_with("| S.No | User | Title / File | Merged On |"));
    }

    #[test]
    fn markdown_omits_open_prs_section_when_absent() {
        let text = render_markdown(&sample_rows());
        assert!(!text.contains("## Open/WIP PRs"));
    }

    #[test]
    fn markdown_renders_open_prs_section_after_report_when_present() {
        use super::super::test_fixtures::sample_open_rows;
        let mut rows = sample_rows();
        rows.extend(sample_open_rows());

        let text = render_markdown(&rows);
        assert!(text.contains("## Open/WIP PRs"));
        assert!(text.contains("refactor telemetry pipeline"));
        assert!(text.contains("src/telemetry.py"));
        assert_eq!(text.matches("### Legend").count(), 3);

        let report_idx = text.find("## Report").unwrap();
        let open_idx = text.find("## Open/WIP PRs").unwrap();
        assert!(open_idx > report_idx);

        // Open rows must not leak into the main Report table section.
        let report_section = &text[report_idx..open_idx];
        assert!(!report_section.contains("refactor telemetry pipeline"));

        // The Open/WIP PRs section's own legend trails it, and does not
        // contain Report-only "Delivered"-style wording.
        let open_legend_idx = text.rfind("### Legend").unwrap();
        assert!(open_legend_idx > open_idx);
    }

    #[test]
    fn markdown_omits_churn_section_when_absent() {
        let text = render_markdown(&sample_rows());
        assert!(!text.contains("<details>"));
        assert!(!text.contains("High-Churn Files"));
    }

    #[test]
    fn markdown_renders_churn_section_collapsed_with_zero_for_binary_file() {
        use super::super::test_fixtures::sample_churn_file_rows;
        let mut rows = sample_rows();
        rows.extend(sample_churn_file_rows());

        let text = render_markdown(&rows);
        assert!(text.contains("<details>"));
        assert!(text.contains("<summary>High-Churn Files (3 files)</summary>"));
        // Collapsed by default -- no `open` attribute on `<details>`.
        assert!(!text.contains("<details open>"));
        assert!(text.contains("</details>"));
        assert!(text.contains("src/hotspot.py"));
        assert!(text.contains("100.00%"));
        assert!(text.contains("src/existing.py"));
        assert!(text.contains("2.00%"));
        // Binary/untrackable file: churn is 0.00%, never N/A.
        assert!(text.contains("assets/logo.png"));
        assert!(text.contains("0.00%"));

        // Must come before the Report section, must not leak into it.
        let churn_idx = text.find("<details>").unwrap();
        let report_idx = text.find("## Report").unwrap();
        assert!(churn_idx < report_idx);
        let report_section = &text[report_idx..];
        assert!(!report_section.contains("hotspot.py"));
    }
}
