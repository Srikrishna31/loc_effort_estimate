//! §1.2's pivot-shaped XLSX export of `store::loc_trends`: buckets as
//! columns, one row per user -- the "Pivot (buckets as columns)" shape
//! the user picked over a flat per-bucket-row layout, matching how
//! `render_loc_trends_section` already lays the same data out as an HTML
//! table (`server.rs`). Deliberately its own small module, not a reuse of
//! the CLI's `emit::xlsx` (`write_xlsx`) -- same "dashboard never reuses
//! CLI rendering code" convention already established by `store.rs`/
//! `server.rs` (only the `rust_xlsxwriter` dependency is shared, and it's
//! already a base dependency, not a new one).
use anyhow::Result;
use rust_xlsxwriter::{Format, Workbook};
use std::collections::HashMap;

use super::store::LocTrendRow;

/// Builds the in-memory workbook bytes for `GET /api/trends/loc.xlsx`.
/// `rows` must already be `store::loc_trends`'s bucket-major, zero-filled
/// output (the same shape `render_loc_trends_section` consumes) -- this
/// function stays a pure "shape data into cells" step with no query logic
/// or bucket/user-axis sorting of its own. Two numeric columns per bucket
/// (Added/Removed) rather than one combined "+X / -Y" text cell, so the
/// sheet stays Excel-native (sortable, summable, chartable) rather than
/// just a printed copy of the HTML table.
pub fn write_loc_trends_xlsx(rows: &[LocTrendRow]) -> Result<Vec<u8>> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("LOC Velocity")?;

    let header_fmt = Format::new().set_bold();

    // `rows` is bucket-major (every bucket's full run of users, in the
    // same user order, before the next bucket starts) -- see
    // `store::loc_trends`'s construction loop -- so a consecutive-dedup
    // recovers the chronological bucket axis, and the first bucket's
    // slice recovers the user axis, without re-sorting either (same
    // technique `render_loc_trends_section` uses).
    let mut buckets: Vec<&str> = Vec::new();
    for r in rows {
        if buckets.last() != Some(&r.bucket.as_str()) {
            buckets.push(&r.bucket);
        }
    }
    let users: Vec<&str> = match rows.first() {
        Some(first) => rows
            .iter()
            .take_while(|r| r.bucket == first.bucket)
            .map(|r| r.user_name.as_str())
            .collect(),
        None => Vec::new(),
    };

    worksheet.write_with_format(0, 0, "User", &header_fmt)?;
    for (i, b) in buckets.iter().enumerate() {
        let col = 1 + (i as u16) * 2;
        worksheet.write_with_format(0, col, format!("{b} Added"), &header_fmt)?;
        worksheet.write_with_format(0, col + 1, format!("{b} Removed"), &header_fmt)?;
    }

    let cells: HashMap<(&str, &str), &LocTrendRow> = rows
        .iter()
        .map(|r| ((r.bucket.as_str(), r.user_name.as_str()), r))
        .collect();

    for (row_idx, user) in users.iter().enumerate() {
        let row = 1 + row_idx as u32;
        worksheet.write(row, 0, *user)?;
        for (i, b) in buckets.iter().enumerate() {
            let col = 1 + (i as u16) * 2;
            let (added, removed) = cells
                .get(&(*b, *user))
                .map(|r| (r.lines_added, r.lines_removed))
                .unwrap_or((0, 0));
            worksheet.write(row, col, added as f64)?;
            worksheet.write(row, col + 1, removed as f64)?;
        }
    }

    worksheet.autofit();
    Ok(workbook.save_to_buffer()?)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn row(bucket: &str, user: &str, added: i64, removed: i64) -> LocTrendRow {
        LocTrendRow {
            bucket: bucket.to_string(),
            user_name: user.to_string(),
            lines_added: added,
            lines_removed: removed,
        }
    }

    /// Opens the workbook bytes `write_loc_trends_xlsx` produced with
    /// `calamine`, straight from an in-memory `Cursor` -- no temp file
    /// needed, unlike `emit::xlsx`'s tests (which assert against a real
    /// `write_xlsx(..., path, ...)` file path signature; this function's
    /// signature returns bytes instead, matching an HTTP response body).
    fn open_buffer(bytes: Vec<u8>) -> calamine::Xlsx<std::io::Cursor<Vec<u8>>> {
        calamine::Reader::new(std::io::Cursor::new(bytes)).expect("xlsx must open with calamine")
    }

    #[test]
    fn writes_a_valid_xlsx_with_the_pivot_header_and_cells() {
        let rows = vec![
            row("2026-01", "Alice", 100, 10),
            row("2026-01", "Bob", 0, 0),
            row("2026-02", "Alice", 0, 0),
            row("2026-02", "Bob", 50, 5),
        ];
        let bytes = write_loc_trends_xlsx(&rows).unwrap();
        assert_eq!(&bytes[0..2], b"PK");

        let mut workbook = open_buffer(bytes);
        let range = calamine::Reader::worksheet_range(&mut workbook, "LOC Velocity").unwrap();
        let mut data_rows = range.rows();

        let header: Vec<String> = data_rows
            .next()
            .unwrap()
            .iter()
            .map(|c| c.to_string())
            .collect();
        assert_eq!(
            header,
            vec![
                "User",
                "2026-01 Added",
                "2026-01 Removed",
                "2026-02 Added",
                "2026-02 Removed",
            ]
        );

        let alice: Vec<String> = data_rows
            .next()
            .unwrap()
            .iter()
            .map(|c| c.to_string())
            .collect();
        assert_eq!(alice, vec!["Alice", "100", "10", "0", "0"]);
        let bob: Vec<String> = data_rows
            .next()
            .unwrap()
            .iter()
            .map(|c| c.to_string())
            .collect();
        assert_eq!(bob, vec!["Bob", "0", "0", "50", "5"]);
    }

    #[test]
    fn writes_just_a_header_row_when_there_is_no_data() {
        let bytes = write_loc_trends_xlsx(&[]).unwrap();
        let mut workbook = open_buffer(bytes);
        let range = calamine::Reader::worksheet_range(&mut workbook, "LOC Velocity").unwrap();
        assert_eq!(range.rows().count(), 1, "only the \"User\" header cell");
    }
}
