//! The `.csv` outfile renderer: one row per `Row`, every field as its own
//! column (the only format that exposes delivered/closed columns
//! alongside the headline figures in a single flat table).
use super::shared::{opt_f64, opt_i64, opt_u64};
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
        "module",
        "module_prs",
        "module_file_count",
        "module_delivered_prs",
        "module_delivered_file_count",
        "module_delivered_lines_added",
        "module_delivered_lines_removed",
        "module_delivered_lines_net",
        "module_delivered_lines_total_change",
        "module_closed_prs",
        "module_closed_file_count",
        "module_closed_lines_added",
        "module_closed_lines_removed",
        "module_closed_lines_net",
        "module_closed_lines_total_change",
        "month",
        "monthly_opened_prs",
        "monthly_merged_prs",
        "bucket",
        "bucket_lines_added",
        "bucket_lines_removed",
        "bucket_prs_opened",
        "bucket_prs_merged",
        "pre_pr_lines",
        "churn_pct",
        "weighted_points_added",
        "weighted_points_removed",
        "weighted_loc_status",
    ])?;
    for r in rows {
        // Monthly Trends is chart-only now (see the HTML/XLSX renderers'
        // equivalent sections); CSV has no chart primitive either, so
        // these rows are dropped entirely rather than appearing as
        // otherwise-unreachable flat data. LocVelocity rows, unlike
        // MonthlyTrend, are a pivot *table* on the dashboard side (no
        // chart), so CSV parity means keeping them -- see `bucket`/
        // `bucket_lines_added`/`bucket_lines_removed` below.
        if matches!(r.identity.row_type, RowType::MonthlyTrend) {
            continue;
        }
        let row_type = match r.identity.row_type {
            RowType::Pr => "pr",
            RowType::File => "file",
            RowType::Subtotal => "subtotal",
            RowType::Total => "total",
            RowType::GrandTotal => "grand_total",
            RowType::Module => "module",
            RowType::OpenPr => "open_pr",
            RowType::OpenFile => "open_file",
            RowType::OpenSubtotal => "open_subtotal",
            RowType::OpenTotal => "open_total",
            RowType::OpenGrandTotal => "open_grand_total",
            RowType::MonthlyTrend => "monthly_trend",
            RowType::LocVelocity => "loc_velocity",
            RowType::ChurnFile => "churn_file",
        };
        let breakdown = r.counts.breakdown.as_ref();
        let line_stats = r.counts.line_stats.as_ref();
        let delivered = r.summary.as_ref().map(|s| &s.delivered);
        let closed = r.summary.as_ref().map(|s| &s.closed);
        let module = r.module.as_ref();
        let monthly_trend = r.monthly_trend.as_ref();
        let loc_velocity = r.loc_velocity.as_ref();
        let churn = r.churn.as_ref();
        let weighted_loc = r.weighted_loc.as_ref();
        wtr.write_record([
            row_type.to_string(),
            r.identity.user.clone(),
            r.identity.repo.clone(),
            r.identity.pr_id.map(|v| v.to_string()).unwrap_or_default(),
            r.identity.title.clone().unwrap_or_default(),
            r.identity.merged_on.clone().unwrap_or_default(),
            r.identity.pr_state.clone().unwrap_or_default(),
            r.identity.pr_url.clone().unwrap_or_default(),
            r.file.as_ref().map(|f| f.path.clone()).unwrap_or_default(),
            r.file
                .as_ref()
                .map(|f| f.status.clone())
                .unwrap_or_default(),
            r.identity.prs.map(|v| v.to_string()).unwrap_or_default(),
            r.counts.total.added.to_string(),
            r.counts.total.removed.to_string(),
            r.counts.total.net.to_string(),
            r.counts.total.total_change.to_string(),
            opt_i64(breakdown.map(|b| b.new.added)),
            opt_i64(breakdown.map(|b| b.new.removed)),
            opt_i64(breakdown.map(|b| b.modified.added)),
            opt_i64(breakdown.map(|b| b.modified.removed)),
            opt_i64(breakdown.map(|b| b.test.added)),
            opt_i64(breakdown.map(|b| b.test.removed)),
            opt_i64(breakdown.map(|b| b.production.added)),
            opt_i64(breakdown.map(|b| b.production.removed)),
            opt_i64(line_stats.map(|l| l.comment_added)),
            opt_i64(line_stats.map(|l| l.comment_removed)),
            opt_i64(line_stats.map(|l| l.source_added)),
            opt_i64(line_stats.map(|l| l.source_removed)),
            opt_i64(line_stats.map(|l| l.blank_added)),
            opt_i64(line_stats.map(|l| l.blank_removed)),
            opt_u64(delivered.map(|d| d.prs)),
            opt_i64(delivered.map(|d| d.lines.added)),
            opt_i64(delivered.map(|d| d.lines.removed)),
            opt_i64(delivered.map(|d| d.lines.net)),
            opt_i64(delivered.map(|d| d.lines.total_change)),
            opt_u64(closed.map(|c| c.prs)),
            opt_i64(closed.map(|c| c.lines.added)),
            opt_i64(closed.map(|c| c.lines.removed)),
            opt_i64(closed.map(|c| c.lines.net)),
            opt_i64(closed.map(|c| c.lines.total_change)),
            module.map(|m| m.module.clone()).unwrap_or_default(),
            opt_u64(module.map(|m| m.prs)),
            opt_u64(module.map(|m| m.file_count)),
            opt_u64(module.map(|m| m.delivered.prs)),
            opt_u64(module.map(|m| m.delivered.file_count)),
            opt_i64(module.map(|m| m.delivered.lines.added)),
            opt_i64(module.map(|m| m.delivered.lines.removed)),
            opt_i64(module.map(|m| m.delivered.lines.net)),
            opt_i64(module.map(|m| m.delivered.lines.total_change)),
            opt_u64(module.map(|m| m.closed.prs)),
            opt_u64(module.map(|m| m.closed.file_count)),
            opt_i64(module.map(|m| m.closed.lines.added)),
            opt_i64(module.map(|m| m.closed.lines.removed)),
            opt_i64(module.map(|m| m.closed.lines.net)),
            opt_i64(module.map(|m| m.closed.lines.total_change)),
            monthly_trend
                .map(|m| m.month.clone())
                .unwrap_or_default(),
            opt_u64(monthly_trend.map(|m| m.opened_prs)),
            opt_u64(monthly_trend.map(|m| m.merged_prs)),
            loc_velocity.map(|l| l.bucket.clone()).unwrap_or_default(),
            opt_i64(loc_velocity.map(|l| l.lines_added)),
            opt_i64(loc_velocity.map(|l| l.lines_removed)),
            opt_i64(loc_velocity.map(|l| l.prs_opened)),
            opt_i64(loc_velocity.map(|l| l.prs_merged)),
            opt_i64(churn.and_then(|c| c.pre_pr_lines)),
            opt_f64(churn.and_then(|c| c.churn_pct)),
            opt_f64(weighted_loc.and_then(|w| w.points_added)),
            opt_f64(weighted_loc.and_then(|w| w.points_removed)),
            weighted_loc
                .map(|w| w.status.clone())
                .unwrap_or_default(),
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
            "row_type,user,repo,pr_id,title,merged_on,pr_state,pr_url,file_path,file_status,prs,lines_added,lines_removed,lines_net,lines_total_change,lines_added_new,lines_removed_new,lines_added_modified,lines_removed_modified,lines_added_test,lines_removed_test,lines_added_production,lines_removed_production,comment_lines_added,comment_lines_removed,source_lines_added,source_lines_removed,blank_lines_added,blank_lines_removed,delivered_prs,delivered_lines_added,delivered_lines_removed,delivered_lines_net,delivered_lines_total_change,closed_prs,closed_lines_added,closed_lines_removed,closed_lines_net,closed_lines_total_change,module,module_prs,module_file_count,module_delivered_prs,module_delivered_file_count,module_delivered_lines_added,module_delivered_lines_removed,module_delivered_lines_net,module_delivered_lines_total_change,module_closed_prs,module_closed_file_count,module_closed_lines_added,module_closed_lines_removed,module_closed_lines_net,module_closed_lines_total_change,month,monthly_opened_prs,monthly_merged_prs,bucket,bucket_lines_added,bucket_lines_removed,bucket_prs_opened,bucket_prs_merged,pre_pr_lines,churn_pct,weighted_points_added,weighted_points_removed,weighted_loc_status"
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
    fn csv_omits_monthly_trend_rows() {
        // Chart-only now (see html.rs/xlsx's equivalent sections); CSV
        // has no chart primitive, so these rows are dropped entirely,
        // even though the header still carries their columns.
        use super::super::test_fixtures::sample_monthly_trend_rows;
        let mut rows = sample_rows();
        rows.extend(sample_monthly_trend_rows());

        let text = render_csv(&rows).unwrap();
        assert!(!text.lines().any(|l| l.starts_with("monthly_trend,")));
        assert!(!text.contains("2026-08"));
    }

    #[test]
    fn csv_emits_loc_velocity_rows_unlike_monthly_trend() {
        // Unlike `MonthlyTrend` (chart-only, dropped from CSV entirely),
        // `LocVelocity` rows carry real tabular data CSV can represent
        // directly, so they ARE emitted as flat records.
        use super::super::test_fixtures::sample_loc_velocity_rows;
        let mut rows = sample_rows();
        rows.extend(sample_loc_velocity_rows());

        let text = render_csv(&rows).unwrap();
        assert!(
            text.lines()
                .any(|l| l.starts_with("loc_velocity,") && l.contains("2026-08"))
        );
        let krishna_aug = text
            .lines()
            .find(|l| l.starts_with("loc_velocity,") && l.contains("Krishna Addepalli"))
            .unwrap();
        assert!(krishna_aug.ends_with(",2026-08,120,10,3,2,,,,,"));
    }

    #[test]
    fn csv_emits_churn_file_rows() {
        use super::super::test_fixtures::sample_churn_file_rows;
        let mut rows = sample_rows();
        rows.extend(sample_churn_file_rows());

        let text = render_csv(&rows).unwrap();
        let hotspot = text
            .lines()
            .find(|l| l.starts_with("churn_file,") && l.contains("hotspot.py"))
            .unwrap();
        assert!(hotspot.ends_with(",100,100.00,,,"));
        let existing = text
            .lines()
            .find(|l| l.starts_with("churn_file,") && l.contains("existing.py"))
            .unwrap();
        assert!(existing.ends_with(",700,2.00,,,"));
        let binary = text
            .lines()
            .find(|l| l.starts_with("churn_file,") && l.contains("logo.png"))
            .unwrap();
        // Binary/untrackable file: churn_pct is 0.00, not blank.
        assert!(binary.ends_with(",0,0.00,,,"));
    }

    #[test]
    fn csv_writes_module_row() {
        use super::super::test_fixtures::base_row;
        use crate::rows::{ModuleEffortTotals, ModuleInfo, RowType};
        let mut rows = sample_rows();
        let mut m = base_row(RowType::Module, "");
        m.module = Some(ModuleInfo {
            module: "Comms".to_string(),
            prs: 3,
            file_count: 4,
            delivered: ModuleEffortTotals {
                prs: 2,
                file_count: 3,
                lines: crate::rows::LineTotal::new(40, 5),
            },
            closed: ModuleEffortTotals {
                prs: 1,
                file_count: 1,
                lines: crate::rows::LineTotal::new(7, 1),
            },
            no_activity: false,
        });
        m.counts.total = crate::rows::LineTotal::new(47, 6);
        rows.push(m);
        let text = render_csv(&rows).unwrap();
        assert!(text.lines().any(|l| l.starts_with("module,")
            && l.ends_with(",Comms,3,4,2,3,40,5,35,45,1,1,7,1,6,8,,,,,,,,,,,,,")));
    }
}
