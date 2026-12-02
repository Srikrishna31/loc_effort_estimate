//! Render `Row`s into any of the supported output formats and write them to
//! stdout or `--outfile` (the format is deciphered from `--outfile`'s
//! extension by `cli::resolve_output_format`; no `--outfile` means plain
//! table on stdout). Each format has its own submodule; `shared.rs`/
//! `legend.rs` hold the layout data every renderer draws from so headers/
//! columns/descriptions stay in sync across formats.
mod csv;
mod html;
mod legend;
mod markdown;
mod shared;
mod table;
#[cfg(test)]
mod test_fixtures;
mod xlsx;
mod xlsx_cells;
mod xlsx_charts;

use crate::cli::{HtmlUi, OutputFormat};
use crate::progress::status;
use crate::rows::Row;
use crate::weighted_loc::EffortWeights;
use anyhow::Result;
pub(crate) use html::evidence;
#[cfg(feature = "dashboard")]
pub(crate) use html::{add_report_documentation, page_data_payload, render_modern_payload};
use std::fs;

pub fn emit(
    rows: &[Row],
    fmt: OutputFormat,
    outfile: Option<&str>,
    charts: bool,
    html_ui: HtmlUi,
    weights: &EffortWeights,
    evidence: Option<&[evidence::PrEvidence<'_>]>,
) -> Result<()> {
    match fmt {
        OutputFormat::Xlsx => {
            // `cli::resolve_output_format` only ever returns `Xlsx` when
            // `outfile` has a `.xlsx` extension, so `outfile` is always
            // `Some` here.
            let Some(path) = outfile else {
                unreachable!("xlsx format implies an outfile");
            };
            xlsx::write_xlsx_with_evidence(
                rows,
                path,
                charts,
                weights,
                evidence.unwrap_or_default(),
            )?;
            status(&format!("Written to {path}"));
        }
        OutputFormat::Json => {
            let text = serde_json::to_string_pretty(rows)?;
            write_text(&text, outfile)?;
        }
        OutputFormat::Csv => {
            let text = csv::render_csv(rows)?;
            write_text(&text, outfile)?;
        }
        OutputFormat::Table => {
            let text = table::render_table(rows);
            write_text(&text, outfile)?;
        }
        OutputFormat::Markdown => {
            let text = markdown::render_markdown(rows);
            write_text(&text, outfile)?;
        }
        OutputFormat::Html => {
            let text = html::render_html(rows, charts, html_ui, weights, evidence);
            write_text(&text, outfile)?;
        }
    }
    Ok(())
}

fn write_text(text: &str, outfile: Option<&str>) -> Result<()> {
    match outfile {
        Some(path) => {
            fs::write(path, format!("{text}\n"))?;
            status(&format!("Written to {path}"));
        }
        None => println!("{text}"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::test_fixtures::sample_rows;

    #[test]
    fn json_round_trips_row_count() {
        let rows = sample_rows();
        let text = serde_json::to_string(&rows).unwrap();
        let parsed: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed.len(), rows.len());
    }
}
