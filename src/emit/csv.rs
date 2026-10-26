//! The `.csv` outfile renderer: one row per `Row`, every field as its own
//! column (the only format that exposes delivered/closed columns
//! alongside the headline figures in a single flat table).
use super::shared::{opt_i64, opt_u64};
use crate::rows::{Row, RowType};
use anyhow::Result;

pub(super) fn render_csv(rows: &[Row]) -> Result<String> {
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
        "lines_added_test",
        "lines_removed_test",
        "lines_added_production",
        "lines_removed_production",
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
            opt_i64(r.lines_added_test),
            opt_i64(r.lines_removed_test),
            opt_i64(r.lines_added_production),
            opt_i64(r.lines_removed_production),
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::super::test_fixtures::sample_rows;
    use super::*;

    #[test]
    fn csv_has_header_and_rows() {
        let text = render_csv(&sample_rows()).unwrap();
        let mut lines = text.lines();
        assert_eq!(
            lines.next().unwrap(),
            "row_type,user,repo,pr_id,title,merged_on,pr_state,pr_url,file_path,file_status,prs,lines_added,lines_removed,lines_net,lines_total_change,lines_added_new,lines_removed_new,lines_added_modified,lines_removed_modified,lines_added_test,lines_removed_test,lines_added_production,lines_removed_production,comment_lines_added,comment_lines_removed,source_lines_added,source_lines_removed,blank_lines_added,blank_lines_removed,delivered_prs,delivered_lines_added,delivered_lines_removed,delivered_lines_net,delivered_lines_total_change,closed_prs,closed_lines_added,closed_lines_removed,closed_lines_net,closed_lines_total_change"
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
}
