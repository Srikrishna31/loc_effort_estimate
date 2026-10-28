//! Small `rust_xlsxwriter` cell-write helpers shared by `xlsx.rs`: writing
//! a plain string, or an `Option<i64>`/`Option<u64>` as a numeric cell (or
//! an empty cell when `None`), with an optional row format applied.
use anyhow::Result;
use rust_xlsxwriter::Format;

pub(super) fn write_cell_str(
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

pub(super) fn write_cell_opt_str(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: Option<&str>,
    fmt: Option<&Format>,
) -> Result<()> {
    write_cell_str(worksheet, row, col, value.unwrap_or(""), fmt)
}

pub(super) fn write_cell_opt_u64(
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

pub(super) fn write_cell_opt_i64(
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

pub(super) fn write_cell_i64(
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

/// Writes an `Option<i64>`/`Option<u64>` Module Summary cell as a number
/// when present, or the literal text "N/A" when absent (a pre-seeded
/// no-activity module row -- see `rows::Row::module_no_activity`) --
/// distinct from `write_cell_opt_i64`/`write_cell_opt_u64`, which write an
/// empty cell for `None` everywhere else in the workbook.
pub(super) fn write_cell_module_i64(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: Option<i64>,
    fmt: Option<&Format>,
) -> Result<()> {
    match value {
        Some(v) => write_cell_i64(worksheet, row, col, v, fmt),
        None => write_cell_str(worksheet, row, col, "N/A", fmt),
    }
}

pub(super) fn write_cell_module_u64(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: Option<u64>,
    fmt: Option<&Format>,
) -> Result<()> {
    match value {
        Some(v) => match fmt {
            Some(f) => {
                worksheet.write_with_format(row, col, v as f64, f)?;
            }
            None => {
                worksheet.write(row, col, v as f64)?;
            }
        },
        None => write_cell_str(worksheet, row, col, "N/A", fmt)?,
    };
    Ok(())
}

pub(super) fn write_cell_opt_f64(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    col: u16,
    value: Option<f64>,
    fmt: Option<&Format>,
) -> Result<()> {
    match value {
        Some(v) => match fmt {
            Some(f) => worksheet.write_with_format(row, col, v, f)?,
            None => worksheet.write(row, col, v)?,
        },
        None => match fmt {
            Some(f) => worksheet.write_with_format(row, col, "", f)?,
            None => worksheet.write(row, col, "")?,
        },
    };
    Ok(())
}
