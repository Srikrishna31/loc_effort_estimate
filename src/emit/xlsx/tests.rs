#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::super::test_fixtures::{sample_open_rows, sample_rows};
use super::write_xlsx;
use crate::weighted_loc::{BucketWeights, ComplexityWeights, EffortWeights};

#[test]
fn xlsx_writes_valid_file() {
    let path = std::env::temp_dir().join("bb_loc_report_test.xlsx");
    let path_str = path.to_str().unwrap();
    write_xlsx(&sample_rows(), path_str, false, &EffortWeights::default()).unwrap();
    assert!(path.exists());
    let bytes = std::fs::read(&path).unwrap();
    // xlsx is a zip; a valid file starts with the local file header magic.
    assert_eq!(&bytes[0..2], b"PK");
    let _ = std::fs::remove_file(&path);
}

/// Opens an xlsx produced by `write_xlsx` and returns its sheet names in
/// workbook order, for structural assertions without a Python/openpyxl
/// dependency.
fn open_xlsx(path: &std::path::Path) -> calamine::Xlsx<std::io::BufReader<std::fs::File>> {
    calamine::open_workbook(path).expect("xlsx must open with calamine")
}

/// Returns a sheet's header row (row 0), trimmed of the trailing empty
/// cells `calamine` pads every row out to once a sheet's own Legend block
/// (written many columns to the right of the real table, see
/// `write_xlsx_legend_block`) widens `worksheet_range`'s bounding box.
fn header_row(
    workbook: &mut calamine::Xlsx<std::io::BufReader<std::fs::File>>,
    sheet: &str,
) -> Vec<String> {
    use calamine::Reader;
    let range = workbook
        .worksheet_range(sheet)
        .unwrap_or_else(|e| panic!("sheet {sheet} must exist: {e}"));
    let mut row: Vec<String> = range
        .rows()
        .next()
        .expect("sheet must have a header row")
        .iter()
        .map(|c| c.to_string())
        .collect();
    while row.last().is_some_and(|s| s.is_empty()) {
        row.pop();
    }
    row
}

/// Returns every data row (after the header) truncated to `width` columns
/// -- the real table's column count, i.e. the padding `calamine` adds once
/// the sheet's own Legend block (written far to the right) widens
/// `worksheet_range`'s bounding box is dropped.
fn data_rows_trimmed(
    workbook: &mut calamine::Xlsx<std::io::BufReader<std::fs::File>>,
    sheet: &str,
    width: usize,
) -> Vec<Vec<calamine::Data>> {
    use calamine::Reader;
    let range = workbook
        .worksheet_range(sheet)
        .unwrap_or_else(|e| panic!("sheet {sheet} must exist: {e}"));
    range
        .rows()
        .skip(1)
        .map(|r| r[..width.min(r.len())].to_vec())
        .collect()
}

#[test]
fn xlsx_has_expected_sheets_in_order() {
    use calamine::Reader;
    let path = std::env::temp_dir().join("bb_loc_report_test_sheets.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let workbook = open_xlsx(&path);
    // No more standalone "Legend" sheet -- each sheet now carries its own
    // legend block, offset below and to the right of its own table. No
    // Module rows here, so "Module Summary" is absent and the order is
    // just Contents -> Delivered -> LOC Report ("Contents" always leads,
    // as the workbook's table-of-contents tab).
    assert_eq!(
        workbook.sheet_names(),
        ["Contents", "Delivered", "LOC Report"]
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_omits_open_prs_sheet_when_no_open_rows() {
    use calamine::Reader;
    let path = std::env::temp_dir().join("bb_loc_report_test_no_open_prs.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let workbook = open_xlsx(&path);
    assert!(!workbook.sheet_names().contains(&"Open-WIP PRs".to_string()));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_adds_open_prs_sheet_last_when_open_rows_present() {
    use calamine::Reader;
    let mut rows = sample_rows();
    rows.extend(sample_open_rows());
    let path = std::env::temp_dir().join("bb_loc_report_test_open_prs.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    assert_eq!(
        workbook.sheet_names(),
        ["Contents", "Delivered", "LOC Report", "Open-WIP PRs"]
    );

    let header = header_row(&mut workbook, "Open-WIP PRs");
    assert_eq!(header[0], "S.No");
    assert_eq!(header[2], "Title / File");
    assert!(header.contains(&"Repo".to_string()));

    let data = data_rows_trimmed(&mut workbook, "Open-WIP PRs", header.len());
    let joined: Vec<String> = data
        .iter()
        .map(|r| {
            r.iter()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(",")
        })
        .collect();
    assert!(
        joined
            .iter()
            .any(|l| l.contains("refactor telemetry pipeline"))
    );
    assert!(joined.iter().any(|l| l.contains("src/telemetry.py")));
    assert!(joined.iter().any(|l| l.contains("GRAND TOTAL")));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_module_summary_sheet_comes_right_after_delivered() {
    use super::super::test_fixtures::base_row;
    use crate::rows::RowType;
    use calamine::Reader;

    use crate::rows::{ModuleEffortTotals, ModuleInfo};

    let mut rows = sample_rows();
    let mut m = base_row(RowType::Module, "");
    m.module = Some(ModuleInfo {
        module: "Comms".to_string(),
        prs: 0,
        file_count: 0,
        delivered: ModuleEffortTotals::default(),
        closed: ModuleEffortTotals::default(),
        no_activity: false,
    });
    rows.push(m);

    let path = std::env::temp_dir().join("bb_loc_report_test_sheet_order_module.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let workbook = open_xlsx(&path);
    // Module Summary sheet now sits right after Delivered, ahead of LOC
    // Report, instead of trailing at the very end.
    assert_eq!(
        workbook.sheet_names(),
        ["Contents", "Delivered", "Module Summary", "LOC Report"]
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_omits_module_summary_sheet_when_no_module_rows() {
    use calamine::Reader;
    let path = std::env::temp_dir().join("bb_loc_report_test_no_modules.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let workbook = open_xlsx(&path);
    assert!(
        !workbook
            .sheet_names()
            .contains(&"Module Summary".to_string())
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_adds_module_summary_sheet_when_module_rows_present() {
    use super::super::test_fixtures::base_row;
    use crate::rows::{LineTotal, ModuleEffortTotals, ModuleInfo, RowType};
    use calamine::{Data, DataType, Reader};

    let mut rows = sample_rows();
    let mut m = base_row(RowType::Module, "");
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
            file_count: 1,
            lines: LineTotal::new(7, 1),
        },
        no_activity: false,
    });
    m.counts.total = LineTotal::new(47, 6);
    rows.push(m);

    let path = std::env::temp_dir().join("bb_loc_report_test_modules.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    assert!(
        workbook
            .sheet_names()
            .contains(&"Module Summary".to_string())
    );

    let headers = header_row(&mut workbook, "Module Summary");
    assert_eq!(
        headers,
        vec![
            "Module",
            "Delivered PRs",
            "Delivered Files",
            "Delivered Lines Added",
            "Delivered Lines Removed",
            "Delivered Lines Net",
            "Closed PRs",
            "Closed Lines Added",
            "Closed Lines Removed",
            "Closed Lines Net",
        ]
    );
    assert!(!headers.iter().any(|h| h.contains("Worked On")));
    // One module row plus a trailing GRAND TOTAL row summing every module;
    // the sheet's own Legend block trails further down (see
    // write_xlsx_legend_block), so only take the first 2 rows here.
    let data_rows: Vec<Vec<Data>> = data_rows_trimmed(&mut workbook, "Module Summary", 10)
        .into_iter()
        .take(2)
        .collect();
    assert_eq!(data_rows.len(), 2);
    assert_eq!(data_rows[0][0].to_string(), "Comms");
    assert_eq!(data_rows[0][1].as_i64(), Some(2));
    assert_eq!(data_rows[0][2].as_i64(), Some(3));
    assert_eq!(data_rows[0][3].as_i64(), Some(40));
    assert_eq!(data_rows[0][4].as_i64(), Some(5));
    assert_eq!(data_rows[0][5].as_i64(), Some(35));
    assert_eq!(data_rows[0][6].as_i64(), Some(1));
    assert_eq!(data_rows[0][7].as_i64(), Some(7));
    assert_eq!(data_rows[0][8].as_i64(), Some(1));
    assert_eq!(data_rows[0][9].as_i64(), Some(6));
    assert_eq!(data_rows[1][0].to_string(), "GRAND TOTAL");
    assert_eq!(data_rows[1][1].as_i64(), Some(2));
    assert_eq!(data_rows[1][2].as_i64(), Some(3));
    assert_eq!(data_rows[1][3].as_i64(), Some(40));
    assert_eq!(data_rows[1][4].as_i64(), Some(5));
    assert_eq!(data_rows[1][5].as_i64(), Some(35));
    assert_eq!(data_rows[1][6].as_i64(), Some(1));
    assert_eq!(data_rows[1][7].as_i64(), Some(7));
    assert_eq!(data_rows[1][8].as_i64(), Some(1));
    assert_eq!(data_rows[1][9].as_i64(), Some(6));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_module_summary_sheet_renders_no_activity_module_as_na() {
    use crate::row_builders::module_row_no_activity;
    use calamine::Data;

    let mut rows = sample_rows();
    rows.push(module_row_no_activity("Util"));

    let path = std::env::temp_dir().join("bb_loc_report_test_no_activity.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let data_rows: Vec<Vec<Data>> = data_rows_trimmed(&mut workbook, "Module Summary", 10)
        .into_iter()
        .take(2)
        .collect();
    // GRAND TOTAL stays the sole real row's totals (0 in this case, since
    // sample_rows() carries no Module row of its own); Util trails it as
    // an all-"N/A" row. The sheet's own Legend block trails further down
    // (see write_xlsx_legend_block), hence the take(2) above.
    assert_eq!(data_rows.len(), 2);
    let util = &data_rows[0];
    assert_eq!(util[0].to_string(), "Util");
    for cell in &util[1..] {
        assert_eq!(cell.to_string(), "N/A");
    }
    assert_eq!(data_rows[1][0].to_string(), "GRAND TOTAL");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_loc_report_sheet_excludes_module_rows() {
    use super::super::test_fixtures::base_row;
    use crate::rows::{ModuleEffortTotals, ModuleInfo, RowType};
    use calamine::{DataType, Reader};

    let mut rows = sample_rows();
    let mut m = base_row(RowType::Module, "");
    m.module = Some(ModuleInfo {
        module: "Comms".to_string(),
        prs: 0,
        file_count: 0,
        delivered: ModuleEffortTotals::default(),
        closed: ModuleEffortTotals::default(),
        no_activity: false,
    });
    rows.push(m);

    let path = std::env::temp_dir().join("bb_loc_report_test_loc_report_no_modules.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let range = workbook.worksheet_range("LOC Report").unwrap();
    let data_rows: Vec<_> = range.rows().skip(1).collect();
    assert!(
        data_rows
            .iter()
            .all(|r| !r.iter().any(|c| c.as_string().as_deref() == Some("Comms"))),
        "module rows must not appear on the LOC Report sheet"
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_loc_report_sheet_has_no_delivered_or_closed_columns() {
    let path = std::env::temp_dir().join("bb_loc_report_test_loc_report.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let headers = header_row(&mut workbook, "LOC Report");
    assert_eq!(
        headers,
        vec![
            "S.No",
            "User",
            "Title / File",
            "File Status",
            "Merged On",
            "PR State",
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
            "Repo",
        ]
    );
    assert!(
        headers
            .iter()
            .all(|h| !h.contains("Delivered") && !h.contains("Closed")),
        "LOC Report sheet must not carry Delivered/Closed columns: {headers:?}"
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_loc_report_sheet_serial_numbers_and_trailing_repo() {
    use calamine::DataType;
    let path = std::env::temp_dir().join("bb_loc_report_test_serial.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let data_rows: Vec<Vec<calamine::Data>> = data_rows_trimmed(&mut workbook, "LOC Report", 25);
    // First row is Krishna's PR row: S.No=1, User, ..., trailing Repo="eve".
    assert_eq!(data_rows[0][0].as_i64(), Some(1));
    assert_eq!(data_rows[0][1].to_string(), "Krishna Addepalli");
    assert_eq!(
        data_rows[0][2].to_string(),
        "Fix sensor fusion race condition"
    );
    assert_eq!(data_rows[0].last().unwrap().to_string(), "eve");
    // File rows (non-PR) leave S.No blank.
    assert!(data_rows[1][0].is_empty());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_delivered_sheet_has_merged_only_totals_and_grand_total() {
    use calamine::{Data, DataType};
    let path = std::env::temp_dir().join("bb_loc_report_test_delivered.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let headers = header_row(&mut workbook, "Delivered");
    assert_eq!(
        headers,
        vec![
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
        ]
    );

    let all_rows = data_rows_trimmed(&mut workbook, "Delivered", 13);
    // sample_rows() has two users' Total rows (Krishna, Bhargav) plus a
    // GRAND TOTAL row; the sheet's own Legend block trails further down
    // (see write_xlsx_legend_block), so only take the first 3 rows here.
    let rows: Vec<Vec<Data>> = all_rows.into_iter().take(3).collect();
    assert_eq!(rows.len(), 3);

    let krishna = &rows[0];
    assert_eq!(krishna[0].to_string(), "Krishna Addepalli");
    assert_eq!(krishna[1].as_i64(), Some(2));
    assert_eq!(krishna[2].as_i64(), Some(120));
    assert_eq!(krishna[3].as_i64(), Some(30));
    assert_eq!(krishna[4].as_i64(), Some(150));
    assert_eq!(krishna[5].as_i64(), Some(45));
    assert_eq!(krishna[6].as_i64(), Some(105));
    assert_eq!(krishna[7].as_i64(), Some(195));
    assert_eq!(krishna[8].as_f64(), Some(75.0));
    assert_eq!(krishna[9].as_i64(), Some(1));
    assert_eq!(krishna[10].as_i64(), Some(50));
    assert_eq!(krishna[11].as_i64(), Some(100));
    // sample_rows()'s Krishna "Total" row headline (merged + closed
    // combined) `lines_total_change` is 202, distinct from the merged-only
    // "Delivered Total Change" (195) above.
    assert_eq!(krishna[12].as_i64(), Some(202));

    let grand = &rows[2];
    assert_eq!(grand[0].to_string(), "GRAND TOTAL");
    assert_eq!(grand[1].as_i64(), Some(2));
    assert_eq!(grand[2].as_i64(), Some(120));
    assert_eq!(grand[3].as_i64(), Some(30));
    assert_eq!(grand[4].as_i64(), Some(150));
    assert_eq!(grand[5].as_i64(), Some(45));
    assert_eq!(grand[6].as_i64(), Some(105));
    assert_eq!(grand[7].as_i64(), Some(195));
    assert_eq!(grand[8].as_f64(), Some(75.0));
    assert_eq!(grand[9].as_i64(), Some(1));
    assert_eq!(grand[10].as_i64(), Some(50));
    assert_eq!(grand[11].as_i64(), Some(100));
    assert_eq!(grand[12].as_i64(), Some(202));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_delivered_sheet_hides_new_and_modified_columns() {
    let path = std::env::temp_dir().join("bb_loc_report_test_delivered_hidden.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let file = std::fs::File::open(&path).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    // Find the Delivered sheet's XML part and confirm columns K/L (indices
    // 11/12, 1-based) are marked hidden="1" -- rust_xlsxwriter emits
    // <col min="11" max="11" ... hidden="1"/> style entries for hidden cols.
    let mut found = false;
    for i in 0..archive.len() {
        let mut f = archive.by_index(i).unwrap();
        let name = f.name().unwrap_or_default().to_string();
        if name.starts_with("xl/worksheets/sheet") && name.ends_with(".xml") {
            let mut content = String::new();
            std::io::Read::read_to_string(&mut f, &mut content).unwrap();
            if content.contains("hidden=\"1\"") {
                found = true;
            }
        }
    }
    assert!(found, "expected a hidden column in the workbook's sheets");
    // Sanity: the workbook still opens fine despite hidden columns.
    let _: calamine::Xlsx<_> = open_xlsx(&path);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_file_status_column_omitted_without_file_details() {
    use crate::rows::RowType;
    let path = std::env::temp_dir().join("bb_loc_report_test_no_file_status.xlsx");
    let rows: Vec<_> = sample_rows()
        .into_iter()
        .filter(|r| !matches!(r.identity.row_type, RowType::File))
        .collect();
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let headers = header_row(&mut workbook, "LOC Report");
    assert!(!headers.contains(&"File Status".to_string()));
    assert_eq!(headers[..4], ["S.No", "User", "Title / File", "Merged On"]);
    assert_eq!(headers.last().unwrap(), "Repo");
    let _ = std::fs::remove_file(&path);
}

/// Scans `sheet` for a cell containing the literal text "Legend" (the
/// bold title each sheet's own legend block starts with -- see
/// `write_xlsx_legend_block`) and returns every label from the "Column"
/// column of the "Column"/"Meaning" table immediately below it, i.e. the
/// set of column names that sheet's own legend documents.
fn legend_block_labels(
    workbook: &mut calamine::Xlsx<std::io::BufReader<std::fs::File>>,
    sheet: &str,
) -> Vec<String> {
    use calamine::Reader;
    let range = workbook
        .worksheet_range(sheet)
        .unwrap_or_else(|e| panic!("sheet {sheet} must exist: {e}"));
    let rows: Vec<Vec<calamine::Data>> = range.rows().map(|r| r.to_vec()).collect();
    let (legend_row, legend_col) = rows
        .iter()
        .enumerate()
        .find_map(|(r, row)| row.iter().position(|c| *c == "Legend").map(|c| (r, c)))
        .unwrap_or_else(|| panic!("sheet {sheet} must have its own Legend block"));
    assert_eq!(rows[legend_row + 1][legend_col].to_string(), "Column");
    assert_eq!(rows[legend_row + 1][legend_col + 1].to_string(), "Meaning");
    rows[legend_row + 2..]
        .iter()
        .map(|r| r[legend_col].to_string())
        .take_while(|s| !s.is_empty())
        .collect()
}

#[test]
fn xlsx_report_sheet_legend_covers_report_columns_only() {
    let path = std::env::temp_dir().join("bb_loc_report_test_legend_report.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let labels = legend_block_labels(&mut workbook, "LOC Report");
    assert!(labels.iter().any(|l| l.starts_with("PR Link")));
    assert!(labels.iter().any(|l| l == "Row types"));
    assert!(!labels.iter().any(|l| l.contains("Avg Delivered")));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_delivered_sheet_legend_covers_delivered_columns_only() {
    let path = std::env::temp_dir().join("bb_loc_report_test_legend_delivered.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let labels = legend_block_labels(&mut workbook, "Delivered");
    assert!(labels.iter().any(|l| l.contains("Avg Delivered Lines/PR")));
    assert!(labels.iter().any(|l| l == "Closed PRs"));
    assert!(!labels.iter().any(|l| l == "Row types"));
    assert!(!labels.iter().any(|l| l.starts_with("PR Link")));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_module_summary_sheet_legend_covers_module_columns_only() {
    use super::super::test_fixtures::base_row;
    use crate::rows::{ModuleEffortTotals, ModuleInfo, RowType};

    let mut rows = sample_rows();
    let mut m = base_row(RowType::Module, "");
    m.module = Some(ModuleInfo {
        module: "Comms".to_string(),
        prs: 0,
        file_count: 0,
        delivered: ModuleEffortTotals::default(),
        closed: ModuleEffortTotals::default(),
        no_activity: false,
    });
    rows.push(m);

    let path = std::env::temp_dir().join("bb_loc_report_test_legend_module.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let labels = legend_block_labels(&mut workbook, "Module Summary");
    assert!(labels.iter().any(|l| l.contains("N/A row")));
    assert!(!labels.iter().any(|l| l.starts_with("PR Link")));
    let _ = std::fs::remove_file(&path);
}

/// calamine doesn't expose a chart-reading API, so this opens the xlsx
/// as a raw zip archive (which is all an xlsx is) and returns the
/// concatenated text of every `xl/charts/chart*.xml` part. This is the
/// Rust-native equivalent of inspecting the chart XML by hand in a zip
/// browser.
fn all_chart_xml(path: &std::path::Path) -> String {
    let file = std::fs::File::open(path).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let chart_names: Vec<String> = (0..archive.len())
        .map(|i| {
            archive
                .by_index(i)
                .unwrap()
                .name()
                .unwrap_or_default()
                .to_string()
        })
        .filter(|name| name.starts_with("xl/charts/chart") && name.ends_with(".xml"))
        .collect();
    let mut combined = String::new();
    for name in chart_names {
        std::io::Read::read_to_string(&mut archive.by_name(&name).unwrap(), &mut combined).unwrap();
    }
    combined
}

#[test]
fn xlsx_has_no_charts_by_default() {
    let path = std::env::temp_dir().join("bb_loc_report_test_no_charts.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    assert!(all_chart_xml(&path).is_empty());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_delivered_sheet_has_all_charts_when_enabled() {
    let path = std::env::temp_dir().join("bb_loc_report_test_chart.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();
    let chart_xml = all_chart_xml(&path);

    assert!(chart_xml.contains("Delivered Lines Added"));
    assert!(chart_xml.contains("Delivered Lines Removed"));
    assert!(chart_xml.contains("Delivered Lines Added vs Removed by User"));
    assert!(chart_xml.contains("Merged vs Closed PRs by User"));
    assert!(chart_xml.contains("Share of Total Delivered Effort by User"));
    assert!(chart_xml.contains("New vs Modified Lines Added by User"));
    assert!(chart_xml.contains("Average Delivered Lines per PR by User"));
    assert!(chart_xml.contains("Test vs Production Lines Added by User"));
    assert!(chart_xml.contains("Share of Total Effort (Merged + Closed) by User"));

    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_share_of_effort_charts_are_pareto_not_pie() {
    // The two "Share of..." charts used to be one-slice-per-user pie
    // charts; they're now Pareto charts (a column series combined with a
    // cumulative-% line series on a secondary axis). Assert the chart XML
    // has no `<c:pieChart>` at all, and that exactly the expected two
    // `<c:lineChart>` elements (one per Pareto chart's cumulative-%
    // series) are present alongside the bar charts.
    let path = std::env::temp_dir().join("bb_loc_report_test_pareto_chart_shape.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();
    let chart_xml = all_chart_xml(&path);

    assert!(!chart_xml.contains("<c:pieChart>"));
    assert_eq!(chart_xml.matches("<c:lineChart>").count(), 2);
    assert!(chart_xml.contains("Cumulative %"));

    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_never_has_a_dedicated_monthly_trends_sheet() {
    // Monthly Trends has no sheet of its own anymore (nor a table, nor a
    // legend): its data lives in hidden columns on "Delivered" and its
    // chart is folded into that sheet's own chart stack -- true whether
    // or not any `MonthlyTrend` rows or `--charts` are present.
    use super::super::test_fixtures::sample_monthly_trend_rows;
    use calamine::Reader;

    let mut rows = sample_rows();
    rows.extend(sample_monthly_trend_rows());

    for charts in [false, true] {
        let path = std::env::temp_dir().join(format!(
            "bb_loc_report_test_no_monthly_trends_sheet_{charts}.xlsx"
        ));
        write_xlsx(
            &rows,
            path.to_str().unwrap(),
            charts,
            &EffortWeights::default(),
        )
        .unwrap();
        let workbook = open_xlsx(&path);
        assert!(
            !workbook
                .sheet_names()
                .contains(&"Monthly Trends".to_string())
        );
        let _ = std::fs::remove_file(&path);
    }
}

#[test]
fn xlsx_delivered_sheet_carries_monthly_trend_data_in_hidden_columns_when_charts_enabled() {
    use super::super::test_fixtures::{base_row, sample_monthly_trend_rows};
    use crate::rows::{ModuleEffortTotals, ModuleInfo, RowType};
    use calamine::{Data, DataType, Reader};

    let mut rows = sample_rows();
    let mut m = base_row(RowType::Module, "");
    m.module = Some(ModuleInfo {
        module: "Comms".to_string(),
        prs: 0,
        file_count: 0,
        delivered: ModuleEffortTotals::default(),
        closed: ModuleEffortTotals::default(),
        no_activity: false,
    });
    rows.push(m);
    rows.extend(sample_monthly_trend_rows());

    // Sheet order is unaffected by Monthly Trends data -- it never adds
    // a sheet of its own, just three extra hidden columns on Delivered.
    let path = std::env::temp_dir().join("bb_loc_report_test_monthly_trends_on_delivered.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    assert_eq!(
        workbook.sheet_names(),
        ["Contents", "Delivered", "Module Summary", "LOC Report"]
    );

    let headers = header_row(&mut workbook, "Delivered");
    assert_eq!(headers[19], "Month");
    assert_eq!(headers[20], "Opened PRs");
    assert_eq!(headers[21], "Merged PRs");

    // Two months plus a trailing "TOTAL" row.
    let data_rows: Vec<Vec<Data>> = data_rows_trimmed(&mut workbook, "Delivered", 22)
        .into_iter()
        .map(|r| r[19..22].to_vec())
        .filter(|r| !r[0].to_string().is_empty())
        .collect();
    assert_eq!(data_rows.len(), 3);
    assert_eq!(data_rows[0][0].to_string(), "2026-08");
    assert_eq!(data_rows[0][1].as_i64(), Some(3));
    assert_eq!(data_rows[0][2].as_i64(), Some(2));
    assert_eq!(data_rows[1][0].to_string(), "2026-09");
    assert_eq!(data_rows[1][1].as_i64(), Some(0));
    assert_eq!(data_rows[1][2].as_i64(), Some(1));
    assert_eq!(data_rows[2][0].to_string(), "TOTAL");
    assert_eq!(data_rows[2][1].as_i64(), Some(3));
    assert_eq!(data_rows[2][2].as_i64(), Some(3));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_omits_monthly_trend_hidden_columns_when_charts_disabled() {
    use super::super::test_fixtures::sample_monthly_trend_rows;

    let mut rows = sample_rows();
    rows.extend(sample_monthly_trend_rows());

    // Chart-only: with no chart requested there's nothing to show, so
    // the hidden Month/Opened/Merged columns must be skipped entirely
    // rather than sitting unused on the Delivered sheet.
    let path = std::env::temp_dir().join("bb_loc_report_test_monthly_trends_no_charts.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let headers = header_row(&mut workbook, "Delivered");
    assert!(!headers.iter().any(|h| h == "Month"));
    assert!(!headers.iter().any(|h| h == "Opened PRs"));
    assert!(!headers.iter().any(|h| h == "Merged PRs"));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_delivered_legend_has_no_monthly_trends_entries() {
    // No legend for Monthly Trends anywhere: its chart's own inline
    // per-series legend is the only explanation it gets, same as HTML.
    use super::super::test_fixtures::sample_monthly_trend_rows;

    let mut rows = sample_rows();
    rows.extend(sample_monthly_trend_rows());

    let path = std::env::temp_dir().join("bb_loc_report_test_no_monthly_trends_legend.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let labels = legend_block_labels(&mut workbook, "Delivered");
    assert!(!labels.iter().any(|l| l == "Month"));
    assert!(!labels.iter().any(|l| l == "Opened PRs"));
    assert!(!labels.iter().any(|l| l == "Merged PRs"));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_delivered_sheet_has_monthly_trends_chart_when_enabled() {
    use super::super::test_fixtures::sample_monthly_trend_rows;

    let mut rows = sample_rows();
    rows.extend(sample_monthly_trend_rows());

    let path = std::env::temp_dir().join("bb_loc_report_test_monthly_trends_chart.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();
    let chart_xml = all_chart_xml(&path);
    assert!(chart_xml.contains("Opened vs Merged PRs by Month"));
    assert!(chart_xml.contains("Opened PRs"));
    assert!(chart_xml.contains("Merged PRs"));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_monthly_trends_hidden_columns_dont_add_an_extra_hidden_sheet() {
    // Delivered already hides its own chart-only helper columns; folding
    // Monthly Trends' Month/Opened/Merged grid into the same sheet must
    // not add a *third* sheet with hidden columns on top of Delivered's
    // own and LOC Report's own per-user chart-aggregate grid (see
    // `write_loc_report_charts`) -- exactly two sheets (Delivered, LOC
    // Report) should have any.
    use super::super::test_fixtures::sample_monthly_trend_rows;

    let mut rows = sample_rows();
    rows.extend(sample_monthly_trend_rows());

    let path = std::env::temp_dir().join("bb_loc_report_test_monthly_trends_hidden.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();
    let file = std::fs::File::open(&path).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let mut sheets_with_hidden_cols = 0;
    for i in 0..archive.len() {
        let mut f = archive.by_index(i).unwrap();
        let name = f.name().unwrap_or_default().to_string();
        if name.starts_with("xl/worksheets/sheet") && name.ends_with(".xml") {
            let mut content = String::new();
            std::io::Read::read_to_string(&mut f, &mut content).unwrap();
            if content.contains("hidden=\"1\"") {
                sheets_with_hidden_cols += 1;
            }
        }
    }
    assert_eq!(sheets_with_hidden_cols, 2);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_delivered_sheet_writes_sorted_cumulative_helper_columns() {
    // Columns 13-15 and 16-18 are the hidden Pareto helper columns the
    // two combo charts above read their sorted-descending categories,
    // values, and cumulative fractions from.
    let path = std::env::temp_dir().join("bb_loc_report_test_pareto_helper_columns.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();

    let mut workbook = open_xlsx(&path);
    use calamine::{Data, Reader};
    let range = workbook.worksheet_range("Delivered").unwrap();
    let mut rows = range.rows();
    let _header = rows.next().unwrap();
    let first_user_row = rows.next().unwrap();

    // Both helper blocks' cumulative fraction (columns 15 and 18) must
    // reach exactly 1.0 by the last user row -- checked here on the first
    // data row since the fixture's dominant user ends up sorted first
    // with a 100% share.
    assert!(matches!(first_user_row[15], Data::Float(f) if f == 1.0));
    assert!(matches!(first_user_row[18], Data::Float(f) if f == 1.0));

    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_omits_loc_velocity_sheet_when_no_bucket_rows() {
    use calamine::Reader;
    let path = std::env::temp_dir().join("bb_loc_report_test_no_loc_velocity_sheet.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let workbook = open_xlsx(&path);
    assert!(!workbook.sheet_names().contains(&"LOC Velocity".to_string()));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_loc_velocity_sheet_is_a_pivot_with_buckets_as_columns() {
    use super::super::test_fixtures::sample_loc_velocity_rows;
    use calamine::{Data, DataType, Reader};

    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());

    let path = std::env::temp_dir().join("bb_loc_report_test_loc_velocity_sheet.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    assert!(workbook.sheet_names().contains(&"LOC Velocity".to_string()));

    let headers = header_row(&mut workbook, "LOC Velocity");
    assert_eq!(
        headers,
        vec![
            "User",
            "2026-08 PRs Opened",
            "2026-08 PRs Merged",
            "2026-08 Added",
            "2026-08 Removed",
            "2026-09 PRs Opened",
            "2026-09 PRs Merged",
            "2026-09 Added",
            "2026-09 Removed",
        ]
    );

    let data_rows: Vec<Vec<Data>> = data_rows_trimmed(&mut workbook, "LOC Velocity", 9)
        .into_iter()
        .filter(|r| !r[0].to_string().is_empty())
        .collect();
    assert_eq!(data_rows.len(), 2);
    assert_eq!(data_rows[0][0].to_string(), "Krishna Addepalli");
    assert_eq!(data_rows[0][1].as_i64(), Some(3));
    assert_eq!(data_rows[0][2].as_i64(), Some(2));
    assert_eq!(data_rows[0][3].as_i64(), Some(120));
    assert_eq!(data_rows[0][4].as_i64(), Some(10));
    // Zero-filled: no activity in the second bucket.
    assert_eq!(data_rows[0][5].as_i64(), Some(0));
    assert_eq!(data_rows[0][6].as_i64(), Some(0));
    assert_eq!(data_rows[0][7].as_i64(), Some(0));
    assert_eq!(data_rows[0][8].as_i64(), Some(0));
    assert_eq!(data_rows[1][0].to_string(), "Bhargav Nammi");
    assert_eq!(data_rows[1][5].as_i64(), Some(2));
    assert_eq!(data_rows[1][6].as_i64(), Some(2));
    assert_eq!(data_rows[1][7].as_i64(), Some(75));
    assert_eq!(data_rows[1][8].as_i64(), Some(8));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_loc_velocity_sheet_has_its_own_legend() {
    use super::super::test_fixtures::sample_loc_velocity_rows;

    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());

    let path = std::env::temp_dir().join("bb_loc_report_test_loc_velocity_legend.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let labels = legend_block_labels(&mut workbook, "LOC Velocity");
    assert!(labels.iter().any(|l| l == "User"));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_loc_velocity_sheet_has_charts_when_enabled_with_two_or_more_buckets() {
    use super::super::test_fixtures::sample_loc_velocity_rows;

    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());

    let path = std::env::temp_dir().join("bb_loc_report_test_loc_velocity_charts.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();
    let chart_xml = all_chart_xml(&path);

    // Small multiples: one chart pair per user, each titled with that
    // user's name, rather than one combined chart with a per-user series
    // (see `write_loc_velocity_charts`'s own doc comment).
    assert!(chart_xml.contains("PRs Opened &amp; Merged by User per Bucket - Krishna Addepalli"));
    assert!(chart_xml.contains("PRs Opened &amp; Merged by User per Bucket - Bhargav Nammi"));
    assert!(chart_xml.contains("Lines Added vs Removed by User per Bucket - Krishna Addepalli"));
    assert!(chart_xml.contains("Lines Added vs Removed by User per Bucket - Bhargav Nammi"));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_omits_loc_velocity_charts_when_charts_disabled() {
    use super::super::test_fixtures::sample_loc_velocity_rows;

    let mut rows = sample_rows();
    rows.extend(sample_loc_velocity_rows());

    let path = std::env::temp_dir().join("bb_loc_report_test_loc_velocity_no_charts.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let chart_xml = all_chart_xml(&path);
    assert!(!chart_xml.contains("PRs Opened &amp; Merged by User per Bucket"));
    assert!(!chart_xml.contains("Lines Added vs Removed by User per Bucket"));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_omits_loc_velocity_charts_when_fewer_than_two_buckets() {
    use super::super::test_fixtures::base_row;
    use crate::rows::{LocVelocityInfo, Row, RowType};

    // A single bucket has no trend to show -- same reasoning as Monthly
    // Trends requiring at least two months before drawing its own chart.
    let mut rows = sample_rows();
    rows.push(Row {
        loc_velocity: Some(LocVelocityInfo {
            bucket: "2026-08".to_string(),
            lines_added: 120,
            lines_removed: 10,
            prs_opened: 3,
            prs_merged: 2,
        }),
        ..base_row(RowType::LocVelocity, "Krishna Addepalli")
    });

    let path = std::env::temp_dir().join("bb_loc_report_test_loc_velocity_one_bucket.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();
    let chart_xml = all_chart_xml(&path);
    assert!(!chart_xml.contains("PRs Opened &amp; Merged by User per Bucket"));
    assert!(!chart_xml.contains("Lines Added vs Removed by User per Bucket"));

    // The pivot table and its legend must still render untouched.
    let mut workbook = open_xlsx(&path);
    let headers = header_row(&mut workbook, "LOC Velocity");
    assert_eq!(
        headers,
        vec![
            "User",
            "2026-08 PRs Opened",
            "2026-08 PRs Merged",
            "2026-08 Added",
            "2026-08 Removed"
        ]
    );
    let labels = legend_block_labels(&mut workbook, "LOC Velocity");
    assert!(labels.iter().any(|l| l == "User"));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_omits_churn_file_sheet_when_no_churn_rows() {
    use calamine::Reader;
    let path = std::env::temp_dir().join("bb_loc_report_test_no_churn_sheet.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let workbook = open_xlsx(&path);
    assert!(
        !workbook
            .sheet_names()
            .contains(&"High-Churn Files".to_string())
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_churn_file_sheet_is_a_flat_ranked_list_with_zero_for_binary_file() {
    use super::super::test_fixtures::sample_churn_file_rows;
    use calamine::{DataType, Reader};

    let mut rows = sample_rows();
    rows.extend(sample_churn_file_rows());

    let path = std::env::temp_dir().join("bb_loc_report_test_churn_sheet.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    assert!(
        workbook
            .sheet_names()
            .contains(&"High-Churn Files".to_string())
    );

    let headers = header_row(&mut workbook, "High-Churn Files");
    assert_eq!(
        headers,
        vec![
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
        ]
    );

    let data_rows: Vec<Vec<calamine::Data>> =
        data_rows_trimmed(&mut workbook, "High-Churn Files", 10)
            .into_iter()
            .filter(|r| !r[0].to_string().is_empty())
            .collect();
    assert_eq!(data_rows.len(), 3);
    assert_eq!(data_rows[0][0].to_string(), "src/hotspot.py");
    assert_eq!(data_rows[0][1].as_f64(), Some(100.0));
    assert_eq!(data_rows[0][2].as_i64(), Some(100));
    assert_eq!(data_rows[1][0].to_string(), "src/existing.py");
    assert_eq!(data_rows[1][1].as_f64(), Some(2.0));
    // Binary/untrackable file: churn is 0.0, never blank/N/A.
    assert_eq!(data_rows[2][0].to_string(), "assets/logo.png");
    assert_eq!(data_rows[2][1].as_f64(), Some(0.0));
    assert_eq!(data_rows[2][2].as_i64(), Some(0));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_churn_file_sheet_has_its_own_legend() {
    use super::super::test_fixtures::sample_churn_file_rows;

    let mut rows = sample_rows();
    rows.extend(sample_churn_file_rows());

    let path = std::env::temp_dir().join("bb_loc_report_test_churn_legend.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let labels = legend_block_labels(&mut workbook, "High-Churn Files");
    assert!(labels.iter().any(|l| l == "Churn %"));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_omits_weighted_loc_breakdown_sheet_when_no_breakdown_rows() {
    use calamine::Reader;
    let path = std::env::temp_dir().join("bb_loc_report_test_no_weighted_loc_breakdown_sheet.xlsx");
    write_xlsx(
        &sample_rows(),
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let workbook = open_xlsx(&path);
    assert!(
        !workbook
            .sheet_names()
            .contains(&"Weighted Change Breakdown".to_string())
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_weighted_loc_breakdown_sheet_has_one_row_per_scored_pr_only() {
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    use calamine::{DataType, Reader};

    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let path = std::env::temp_dir().join("bb_loc_report_test_weighted_loc_breakdown_sheet.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    assert!(
        workbook
            .sheet_names()
            .contains(&"Weighted Change Breakdown".to_string())
    );

    // Orientation blurb occupies rows 0-10 (one blank row below it), then
    // two stacked tables -- "Merged PRs" (row 12 title, row 13 headers, one
    // scored PR, GRAND TOTAL), then "Closed PRs" (same shape, one blank
    // separator row above it). PR 202 scored "unavailable" (no
    // breakdown) -- must not appear in either table.
    let range = workbook
        .worksheet_range("Weighted Change Breakdown")
        .unwrap();
    let sheet_rows: Vec<Vec<calamine::Data>> = range.rows().map(|r| r.to_vec()).collect();

    assert_eq!(sheet_rows[0][0].to_string(), "How to read this table:");
    assert_eq!(sheet_rows[12][0].to_string(), "Merged PRs (1)");
    let merged_headers: Vec<String> = sheet_rows[13]
        .iter()
        .take(22)
        .map(|c| c.to_string())
        .collect();
    assert_eq!(
        merged_headers,
        vec![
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
        ]
    );
    assert_eq!(
        sheet_rows[14][0].to_string(),
        "Refactor move-detection scoring"
    );
    assert_eq!(sheet_rows[14][2].as_f64(), Some(10.0)); // Production Pts
    assert_eq!(sheet_rows[14][3].as_f64(), Some(2.0)); // Test Pts
    assert_eq!(sheet_rows[14][4].as_f64(), Some(0.5)); // Formatting Pts
    assert_eq!(sheet_rows[14][9].as_f64(), Some(1.5)); // Move Pts
    assert_eq!(sheet_rows[14][10].as_f64(), Some(0.0)); // Copy Pts
    assert_eq!(sheet_rows[14][11].as_f64(), Some(8.0)); // Moved Lines
    assert_eq!(sheet_rows[14][12].as_f64(), Some(20.0)); // % PR Moved
    assert_eq!(sheet_rows[14][13].as_f64(), Some(0.0)); // Cross-PR Moved Lines
    assert_eq!(sheet_rows[14][14].as_f64(), Some(0.0)); // Copied Lines
    assert_eq!(sheet_rows[14][19].as_f64(), Some(12.5)); // Added Points
    assert_eq!(sheet_rows[14][20].as_f64(), Some(2.5)); // Removed Points
    assert_eq!(sheet_rows[14][21].to_string(), "eve"); // Repo
    // GRAND TOTAL row: a single scored PR, so it mirrors that PR's own
    // values (same convention the Module Summary GRAND TOTAL test uses).
    assert_eq!(sheet_rows[15][0].to_string(), "GRAND TOTAL");
    assert_eq!(sheet_rows[15][2].as_f64(), Some(10.0)); // Production Pts
    assert_eq!(sheet_rows[15][3].as_f64(), Some(2.0)); // Test Pts
    assert_eq!(sheet_rows[15][10].as_f64(), Some(0.0)); // Copy Pts
    assert_eq!(sheet_rows[15][11].as_f64(), Some(8.0)); // Moved Lines
    assert_eq!(sheet_rows[15][12].as_f64(), Some(20.0)); // % PR Moved
    assert_eq!(sheet_rows[15][13].as_f64(), Some(0.0)); // Cross-PR Moved Lines
    assert_eq!(sheet_rows[15][14].as_f64(), Some(0.0)); // Copied Lines
    assert_eq!(sheet_rows[15][19].as_f64(), Some(12.5)); // Added Points
    assert_eq!(sheet_rows[15][20].as_f64(), Some(2.5)); // Removed Points

    // Blank separator row, then "Closed PRs" with PR 203's own entry.
    assert!(sheet_rows[16][0].to_string().is_empty());
    assert_eq!(sheet_rows[17][0].to_string(), "Closed PRs (1)");
    assert_eq!(
        sheet_rows[19][0].to_string(),
        "Attempt async retry rework (declined)"
    );
    assert_eq!(sheet_rows[19][2].as_f64(), Some(5.0)); // Production Pts
    assert_eq!(sheet_rows[19][10].as_f64(), Some(0.0)); // Copy Pts
    assert_eq!(sheet_rows[19][11].as_f64(), Some(2.0)); // Moved Lines
    assert_eq!(sheet_rows[19][12].as_f64(), Some(10.0)); // % PR Moved
    assert_eq!(sheet_rows[19][13].as_f64(), Some(0.0)); // Cross-PR Moved Lines
    assert_eq!(sheet_rows[19][14].as_f64(), Some(0.0)); // Copied Lines
    assert_eq!(sheet_rows[19][19].as_f64(), Some(6.0)); // Added Points
    assert_eq!(sheet_rows[19][20].as_f64(), Some(1.0)); // Removed Points
    assert_eq!(sheet_rows[19][21].to_string(), "eve"); // Repo
    assert_eq!(sheet_rows[20][0].to_string(), "GRAND TOTAL");
    assert_eq!(sheet_rows[20][2].as_f64(), Some(5.0)); // Production Pts
    assert_eq!(sheet_rows[20][10].as_f64(), Some(0.0)); // Copy Pts
    assert_eq!(sheet_rows[20][11].as_f64(), Some(2.0)); // Moved Lines
    assert_eq!(sheet_rows[20][12].as_f64(), Some(10.0)); // % PR Moved
    assert_eq!(sheet_rows[20][13].as_f64(), Some(0.0)); // Cross-PR Moved Lines
    assert_eq!(sheet_rows[20][14].as_f64(), Some(0.0)); // Copied Lines
    assert_eq!(sheet_rows[20][19].as_f64(), Some(6.0)); // Added Points
    assert_eq!(sheet_rows[20][20].as_f64(), Some(1.0)); // Removed Points
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_weighted_loc_breakdown_sheet_has_its_own_legend() {
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;

    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let path = std::env::temp_dir().join("bb_loc_report_test_weighted_loc_breakdown_legend.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let labels = legend_block_labels(&mut workbook, "Weighted Change Breakdown");
    assert!(
        labels
            .iter()
            .any(|l| l.contains("Formatting / Low / Medium-Low"))
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_weighted_loc_breakdown_sheet_has_full_chart_gallery_when_enabled() {
    // One chart per dimension of the weighted-LOC model (merged PRs
    // only), Artifact last, then a dedicated Production-vs-Test
    // reconciliation chart -- six charts total.
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;

    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let path =
        std::env::temp_dir().join("bb_loc_report_test_weighted_loc_breakdown_charts.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();
    let chart_xml = all_chart_xml(&path);

    assert!(chart_xml.contains("Effort by Novelty (Merged PRs)"));
    assert!(chart_xml.contains("Net Effort Direction (Merged PRs)"));
    assert!(chart_xml.contains("Reuse Volume: Moved vs Copied Lines (Merged PRs)"));
    assert!(chart_xml.contains("Move Locality (Merged PRs)"));
    assert!(chart_xml.contains("Effort by Artifact Category (Merged PRs)"));
    assert!(chart_xml.contains("Reconciliation: Production vs Test Effort (Merged PRs)"));

    // Spot-check series names from a couple of the dimension charts, and
    // that the reconciliation chart's two series are the same Production/
    // Test vocabulary as the Artifact chart (same underlying cells).
    assert!(chart_xml.contains("Formatting"));
    assert!(chart_xml.contains("Cross-PR Moved Lines"));
    assert!(chart_xml.contains("In-PR-only Moved Lines"));
    assert!(chart_xml.contains("Production Points"));
    assert!(chart_xml.contains("Test Points"));

    // Regression check: the 8-segment Novelty chart used to rely on
    // Excel's default 6-accent theme, aliasing "Copy"/"New" onto
    // "Formatting"/"Low"'s colors once a stacked chart ran past 6 series.
    // Each series now pins an explicit solid-fill color (see
    // `xlsx_charts::solid_fill`), so all 8 of the Novelty hex values
    // (plus the Artifact chart's own 5) must appear in the raw chart XML.
    for hex in [
        "4472C4", "ED7D31", "A5A5A5", "FFC000", "5B9BD5", "70AD47", "264478", "9E480E",
    ] {
        assert!(
            chart_xml.contains(hex),
            "expected solid-fill color {hex} in chart XML"
        );
    }

    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_weighted_loc_breakdown_charts_absent_when_charts_disabled() {
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;

    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let path = std::env::temp_dir()
        .join("bb_loc_report_test_weighted_loc_breakdown_charts_disabled.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        false,
        &EffortWeights::default(),
    )
    .unwrap();
    assert!(all_chart_xml(&path).is_empty());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_weighted_loc_breakdown_charts_absent_when_no_merged_rows() {
    // Charts are merged-PRs-only: even with `--charts` on, a workbook
    // whose only breakdown rows are closed/declined must get no chart
    // gallery on this sheet (table-only, same as the closed-rows table
    // itself).
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    use calamine::Reader;

    let mut rows = sample_rows();
    // Skip index 0 (the merged, scored PR 201); keep the "unavailable"
    // PR 202 and the closed, scored PR 203.
    rows.extend(sample_weighted_loc_breakdown_rows().into_iter().skip(1));

    let path = std::env::temp_dir()
        .join("bb_loc_report_test_weighted_loc_breakdown_no_merged_charts.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();
    let workbook = open_xlsx(&path);
    assert!(
        workbook
            .sheet_names()
            .contains(&"Weighted Change Breakdown".to_string())
    );
    let chart_xml = all_chart_xml(&path);
    assert!(!chart_xml.contains("Effort by Novelty (Merged PRs)"));
    assert!(!chart_xml.contains("Reconciliation: Production vs Test Effort"));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_weighted_loc_breakdown_sheet_hidden_grid_matches_merged_grand_total() {
    // The chart gallery's series point at a small hidden one-row grid
    // (columns 24-43) holding the merged-only GRAND TOTAL -- assert its
    // values directly, independent of chart XML internals.
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    use calamine::{DataType, Reader};

    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let path =
        std::env::temp_dir().join("bb_loc_report_test_weighted_loc_breakdown_hidden_grid.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();
    let mut workbook = open_xlsx(&path);
    let range = workbook
        .worksheet_range("Weighted Change Breakdown")
        .unwrap();
    let sheet_rows: Vec<Vec<calamine::Data>> = range.rows().map(|r| r.to_vec()).collect();
    let hidden = &sheet_rows[0];

    assert_eq!(hidden[24].to_string(), "Merged PRs");
    assert_eq!(hidden[25].as_f64(), Some(0.5)); // Formatting
    assert_eq!(hidden[26].as_f64(), Some(1.0)); // Low
    assert_eq!(hidden[27].as_f64(), Some(2.0)); // Medium-Low
    assert_eq!(hidden[28].as_f64(), Some(3.0)); // Medium-High
    assert_eq!(hidden[29].as_f64(), Some(4.0)); // High
    assert_eq!(hidden[30].as_f64(), Some(1.5)); // Move
    assert_eq!(hidden[31].as_f64(), Some(0.0)); // Copy
    assert_eq!(hidden[32].as_f64(), Some(0.5)); // New
    assert_eq!(hidden[33].as_f64(), Some(12.5)); // Added Points
    assert_eq!(hidden[34].as_f64(), Some(2.5)); // Removed Points
    assert_eq!(hidden[35].as_i64(), Some(8)); // Moved Lines
    assert_eq!(hidden[36].as_i64(), Some(0)); // Copied Lines
    assert_eq!(hidden[37].as_i64(), Some(0)); // Cross-PR Moved Lines
    assert_eq!(hidden[38].as_i64(), Some(8)); // In-PR-only Moved Lines
    assert_eq!(hidden[39].as_f64(), Some(10.0)); // Production
    assert_eq!(hidden[40].as_f64(), Some(2.0)); // Test
    assert_eq!(hidden[41].as_f64(), Some(0.3)); // Comment
    assert_eq!(hidden[42].as_f64(), Some(0.1)); // Doc
    assert_eq!(hidden[43].as_f64(), Some(0.1)); // Traceability
    let _ = std::fs::remove_file(&path);
}

/// Guards the display gap this change closes: the "Weighted Change
/// Breakdown" sheet's Coefficients reference must show *this run's*
/// actual weights (defaults merged with any `effort_weights:` config
/// override), not always `EffortWeights::default()` regardless of what
/// produced the report.
#[test]
fn xlsx_coefficients_table_reflects_overridden_weights_not_hardcoded_defaults() {
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;
    use calamine::Reader;

    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let overridden = EffortWeights {
        complexity: ComplexityWeights {
            complexity_branch: 2.5,
            ..ComplexityWeights::default()
        },
        buckets: BucketWeights {
            bucket_low: 0.42,
            ..BucketWeights::default()
        },
        ..EffortWeights::default()
    };

    let path = std::env::temp_dir().join("bb_loc_report_test_coefficients_override.xlsx");
    write_xlsx(&rows, path.to_str().unwrap(), false, &overridden).unwrap();
    let mut workbook = open_xlsx(&path);
    let range = workbook
        .worksheet_range("Weighted Change Breakdown")
        .unwrap();
    let cells: Vec<String> = range.rows().flatten().map(|c| c.to_string()).collect();

    assert!(cells.iter().any(|c| c == "2.50"));
    assert!(cells.iter().any(|c| c == "0.42"));
    assert!(!cells.iter().any(|c| c == "1.30"));
    let _ = std::fs::remove_file(&path);
}

/// Every sheet must open with a frozen header row, a repeated print title
/// row, and landscape/fit-to-one-page-wide printing -- otherwise a wide
/// table silently splits its columns across many separate printed pages
/// (see `apply_standard_page_setup`/`apply_print_only_page_setup`).
#[test]
fn xlsx_every_sheet_has_landscape_fit_to_width_page_setup() {
    let mut rows = sample_rows();
    rows.extend(sample_open_rows());

    let path = std::env::temp_dir().join("bb_loc_report_test_page_setup.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();

    let file = std::fs::File::open(&path).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let sheet_xml_names: Vec<String> = (0..archive.len())
        .map(|i| {
            archive
                .by_index(i)
                .unwrap()
                .name()
                .unwrap_or_default()
                .to_string()
        })
        .filter(|name| name.starts_with("xl/worksheets/sheet") && name.ends_with(".xml"))
        .collect();
    assert!(!sheet_xml_names.is_empty());

    for name in &sheet_xml_names {
        let mut content = String::new();
        std::io::Read::read_to_string(&mut archive.by_name(name).unwrap(), &mut content).unwrap();
        assert!(
            content.contains("orientation=\"landscape\""),
            "{name} must print landscape"
        );
        assert!(
            content.contains("fitToHeight=\"0\""),
            "{name} must fit to one page wide, unlimited pages tall"
        );
        // "Delivered" is the first sheet/first xml part and has a header
        // row at row 0 -- confirm it specifically gets a frozen pane
        // rather than just checking presence anywhere in the workbook.
        if name == "xl/worksheets/sheet1.xml" {
            assert!(
                content.contains("state=\"frozen\""),
                "Delivered sheet must freeze its header row"
            );
        }
    }

    let mut workbook_xml = String::new();
    std::io::Read::read_to_string(
        &mut archive.by_name("xl/workbook.xml").unwrap(),
        &mut workbook_xml,
    )
    .unwrap();
    assert!(
        workbook_xml.contains("_xlnm.Print_Titles"),
        "at least one sheet must repeat its header row on every printed page"
    );

    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_weighted_loc_breakdown_novelty_and_artifact_use_clustered_log_axis() {
    // Novelty, Net Direction, Move Locality, and Artifact replaced their
    // stacked chart with a grouped (clustered) one on a log-scale y-axis,
    // so a small category (e.g. "Low"/"Removed Points"/"Traceability"/one
    // of the two Move Locality segments) isn't reduced to an invisible
    // sliver next to a much larger one (e.g. "New"/"Added Points"/
    // "Production"). The other dimension charts (Reuse Volume,
    // reconciliation) are unaffected and stay plain clustered-linear,
    // with no stacked chart left in this gallery. The workbook's other,
    // unrelated stacked charts (the Delivered sheet's New-vs-Modified
    // and Test-vs-Production) are untouched by this change -- the 2
    // remaining `stacked` hits below are exactly those, not anything in
    // this gallery.
    use super::super::test_fixtures::sample_weighted_loc_breakdown_rows;

    let mut rows = sample_rows();
    rows.extend(sample_weighted_loc_breakdown_rows());

    let path = std::env::temp_dir()
        .join("bb_loc_report_test_weighted_loc_breakdown_log_axis.xlsx");
    write_xlsx(
        &rows,
        path.to_str().unwrap(),
        true,
        &EffortWeights::default(),
    )
    .unwrap();
    let chart_xml = all_chart_xml(&path);

    assert_eq!(chart_xml.matches("<c:logBase val=\"10\"/>").count(), 4);
    assert!(chart_xml.contains("<c:grouping val=\"clustered\"/>"));
    assert_eq!(chart_xml.matches("<c:grouping val=\"stacked\"/>").count(), 2);

    let _ = std::fs::remove_file(&path);
}
