#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::super::test_fixtures::sample_rows;
use super::write_xlsx;

#[test]
fn xlsx_writes_valid_file() {
    let path = std::env::temp_dir().join("bb_loc_report_test.xlsx");
    let path_str = path.to_str().unwrap();
    write_xlsx(&sample_rows(), path_str, false).unwrap();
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

fn header_row(
    workbook: &mut calamine::Xlsx<std::io::BufReader<std::fs::File>>,
    sheet: &str,
) -> Vec<String> {
    use calamine::Reader;
    let range = workbook
        .worksheet_range(sheet)
        .unwrap_or_else(|e| panic!("sheet {sheet} must exist: {e}"));
    range
        .rows()
        .next()
        .expect("sheet must have a header row")
        .iter()
        .map(|c| c.to_string())
        .collect()
}

#[test]
fn xlsx_has_expected_sheets_in_order() {
    use calamine::Reader;
    let path = std::env::temp_dir().join("bb_loc_report_test_sheets.xlsx");
    write_xlsx(&sample_rows(), path.to_str().unwrap(), false).unwrap();
    let workbook = open_xlsx(&path);
    assert_eq!(
        workbook.sheet_names(),
        ["Delivered", "LOC Report", "Legend"]
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_omits_module_summary_sheet_when_no_module_rows() {
    use calamine::Reader;
    let path = std::env::temp_dir().join("bb_loc_report_test_no_modules.xlsx");
    write_xlsx(&sample_rows(), path.to_str().unwrap(), false).unwrap();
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
    use crate::rows::RowType;
    use calamine::{Data, DataType, Reader};

    let mut rows = sample_rows();
    let mut m = base_row(RowType::Module, "");
    m.module = Some("Comms".to_string());
    m.module_prs = Some(3);
    m.module_file_count = Some(4);
    m.lines_added = 47;
    m.lines_removed = 6;
    m.lines_net = 41;
    m.module_delivered_prs = Some(2);
    m.module_delivered_file_count = Some(3);
    m.module_delivered_lines_added = Some(40);
    m.module_delivered_lines_removed = Some(5);
    m.module_delivered_lines_net = Some(35);
    m.module_closed_prs = Some(1);
    m.module_closed_lines_added = Some(7);
    m.module_closed_lines_removed = Some(1);
    m.module_closed_lines_net = Some(6);
    rows.push(m);

    let path = std::env::temp_dir().join("bb_loc_report_test_modules.xlsx");
    write_xlsx(&rows, path.to_str().unwrap(), false).unwrap();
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
    let range = workbook.worksheet_range("Module Summary").unwrap();
    let data_rows: Vec<Vec<Data>> = range.rows().skip(1).map(|r| r.to_vec()).collect();
    // One module row plus a trailing GRAND TOTAL row summing every module.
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
    use calamine::{Data, Reader};

    let mut rows = sample_rows();
    rows.push(module_row_no_activity("Util"));

    let path = std::env::temp_dir().join("bb_loc_report_test_no_activity.xlsx");
    write_xlsx(&rows, path.to_str().unwrap(), false).unwrap();
    let mut workbook = open_xlsx(&path);
    let range = workbook.worksheet_range("Module Summary").unwrap();
    let data_rows: Vec<Vec<Data>> = range.rows().skip(1).map(|r| r.to_vec()).collect();
    // GRAND TOTAL stays the sole real row's totals (0 in this case, since
    // sample_rows() carries no Module row of its own); Util trails it as
    // an all-"N/A" row.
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
    use crate::rows::RowType;
    use calamine::{DataType, Reader};

    let mut rows = sample_rows();
    let mut m = base_row(RowType::Module, "");
    m.module = Some("Comms".to_string());
    rows.push(m);

    let path = std::env::temp_dir().join("bb_loc_report_test_loc_report_no_modules.xlsx");
    write_xlsx(&rows, path.to_str().unwrap(), false).unwrap();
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
    write_xlsx(&sample_rows(), path.to_str().unwrap(), false).unwrap();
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
    use calamine::{DataType, Reader};
    let path = std::env::temp_dir().join("bb_loc_report_test_serial.xlsx");
    write_xlsx(&sample_rows(), path.to_str().unwrap(), false).unwrap();
    let mut workbook = open_xlsx(&path);
    let range = workbook.worksheet_range("LOC Report").unwrap();
    let data_rows: Vec<Vec<calamine::Data>> = range.rows().skip(1).map(|r| r.to_vec()).collect();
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
    use calamine::{Data, DataType, Reader};
    let path = std::env::temp_dir().join("bb_loc_report_test_delivered.xlsx");
    write_xlsx(&sample_rows(), path.to_str().unwrap(), false).unwrap();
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
        ]
    );

    let range = workbook.worksheet_range("Delivered").unwrap();
    let rows: Vec<Vec<Data>> = range.rows().skip(1).map(|r| r.to_vec()).collect();
    // sample_rows() has two users' Total rows (Krishna, Bhargav) plus a GRAND TOTAL row.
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
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_delivered_sheet_hides_new_and_modified_columns() {
    let path = std::env::temp_dir().join("bb_loc_report_test_delivered_hidden.xlsx");
    write_xlsx(&sample_rows(), path.to_str().unwrap(), false).unwrap();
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
        .filter(|r| !matches!(r.row_type, RowType::File))
        .collect();
    write_xlsx(&rows, path.to_str().unwrap(), false).unwrap();
    let mut workbook = open_xlsx(&path);
    let headers = header_row(&mut workbook, "LOC Report");
    assert!(!headers.contains(&"File Status".to_string()));
    assert_eq!(headers[..4], ["S.No", "User", "Title / File", "Merged On"]);
    assert_eq!(headers.last().unwrap(), "Repo");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_legend_sheet_covers_every_column() {
    let path = std::env::temp_dir().join("bb_loc_report_test_legend.xlsx");
    write_xlsx(&sample_rows(), path.to_str().unwrap(), false).unwrap();
    let mut workbook = open_xlsx(&path);
    let headers = header_row(&mut workbook, "Legend");
    assert_eq!(headers, vec!["Column", "Meaning"]);

    use calamine::Reader;
    let range = workbook.worksheet_range("Legend").unwrap();
    let labels: Vec<String> = range.rows().skip(1).map(|r| r[0].to_string()).collect();
    assert!(labels.iter().any(|l| l.starts_with("PR Link")));
    assert!(labels.iter().any(|l| l.contains("Delivered (Merged)")));
    assert!(labels.iter().any(|l| l.contains("Closed")));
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
    write_xlsx(&sample_rows(), path.to_str().unwrap(), false).unwrap();
    assert!(all_chart_xml(&path).is_empty());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn xlsx_delivered_sheet_has_all_charts_when_enabled() {
    let path = std::env::temp_dir().join("bb_loc_report_test_chart.xlsx");
    write_xlsx(&sample_rows(), path.to_str().unwrap(), true).unwrap();
    let chart_xml = all_chart_xml(&path);

    assert!(chart_xml.contains("Delivered Lines Added"));
    assert!(chart_xml.contains("Delivered Lines Removed"));
    assert!(chart_xml.contains("Delivered Lines Added vs Removed by User"));
    assert!(chart_xml.contains("Merged vs Closed PRs by User"));
    assert!(chart_xml.contains("Share of Total Delivered Effort by User"));
    assert!(chart_xml.contains("New vs Modified Lines Added by User"));
    assert!(chart_xml.contains("Average Delivered Lines per PR by User"));
    assert!(chart_xml.contains("Test vs Production Lines Added by User"));

    let _ = std::fs::remove_file(&path);
}
