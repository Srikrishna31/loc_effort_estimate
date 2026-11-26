//! The plain-text table renderer (the default, or `.txt`/`.text` outfile):
//! one indented block per user/repo/PR, ending with a grand total and the
//! legend.
use super::legend::{
    churn_legend, delivered_legend, loc_velocity_legend, module_legend, open_prs_legend,
    report_legend, weighted_loc_legend,
};
use crate::rows::{Row, RowType};

fn push_line_stats(lines: &mut Vec<String>, indent: &str, r: &Row) {
    let line_stats = r.counts.line_stats.as_ref();
    if line_stats.is_some() {
        lines.push(format!(
            "{indent}lines: comment +{}/-{}, source +{}/-{}, blank +{}/-{}",
            line_stats.map(|l| l.comment_added).unwrap_or(0),
            line_stats.map(|l| l.comment_removed).unwrap_or(0),
            line_stats.map(|l| l.source_added).unwrap_or(0),
            line_stats.map(|l| l.source_removed).unwrap_or(0),
            line_stats.map(|l| l.blank_added).unwrap_or(0),
            line_stats.map(|l| l.blank_removed).unwrap_or(0),
        ));
    }
}

fn push_test_split(lines: &mut Vec<String>, indent: &str, r: &Row) {
    let breakdown = r.counts.breakdown.as_ref();
    if breakdown.is_some() {
        lines.push(format!(
            "{indent}test +{}/-{}, production +{}/-{}",
            breakdown.map(|b| b.test.added).unwrap_or(0),
            breakdown.map(|b| b.test.removed).unwrap_or(0),
            breakdown.map(|b| b.production.added).unwrap_or(0),
            breakdown.map(|b| b.production.removed).unwrap_or(0),
        ));
    }
}

/// Renders the optional `--weighted-loc` line: blank (no line at all)
/// unless this row actually carries a computed score, since the headline
/// columns above it already show up on every row type this appears on.
fn push_weighted_loc(lines: &mut Vec<String>, indent: &str, r: &Row) {
    let weighted_loc = r.weighted_loc.as_ref();
    if let Some(added) = weighted_loc.and_then(|w| w.points_added) {
        lines.push(format!(
            "{indent}weighted change score: +{:.2} -{:.2} ({})",
            added,
            weighted_loc.and_then(|w| w.points_removed).unwrap_or(0.0),
            weighted_loc.map(|w| w.status.as_str()).unwrap_or("")
        ));
    }
}

fn push_grand_total(lines: &mut Vec<String>, r: &Row) {
    let breakdown = r.counts.breakdown.as_ref();
    let summary = r.summary.as_ref();
    lines.push(String::new());
    lines.push(format!(
        "GRAND TOTAL: {} PR(s) (merged + closed), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
        r.identity.prs.unwrap_or(0),
        r.counts.total.added,
        r.counts.total.removed,
        r.counts.total.net,
        r.counts.total.total_change,
        breakdown.map(|b| b.new.added).unwrap_or(0),
        breakdown.map(|b| b.new.removed).unwrap_or(0),
        breakdown.map(|b| b.modified.added).unwrap_or(0),
        breakdown.map(|b| b.modified.removed).unwrap_or(0),
    ));
    push_test_split(lines, "  ", r);
    push_line_stats(lines, "  ", r);
    lines.push(format!(
        "  delivered (merged): {} PR(s), +{} -{} net {} total {}",
        summary.map(|s| s.delivered.prs).unwrap_or(0),
        summary.map(|s| s.delivered.lines.added).unwrap_or(0),
        summary.map(|s| s.delivered.lines.removed).unwrap_or(0),
        summary.map(|s| s.delivered.lines.net).unwrap_or(0),
        summary.map(|s| s.delivered.lines.total_change).unwrap_or(0),
    ));
    lines.push(format!(
        "  closed: {} PR(s), +{} -{} net {} total {}",
        summary.map(|s| s.closed.prs).unwrap_or(0),
        summary.map(|s| s.closed.lines.added).unwrap_or(0),
        summary.map(|s| s.closed.lines.removed).unwrap_or(0),
        summary.map(|s| s.closed.lines.net).unwrap_or(0),
        summary.map(|s| s.closed.lines.total_change).unwrap_or(0),
    ));
    push_weighted_loc(lines, "  ", r);
    lines.push(String::new());
    lines.extend(report_legend());
    lines.push(String::new());
    lines.extend(delivered_legend());
    if r.weighted_loc
        .as_ref()
        .is_some_and(|w| w.points_added.is_some())
    {
        lines.push(String::new());
        lines.extend(weighted_loc_legend());
    }
}

fn push_pr_row(lines: &mut Vec<String>, r: &Row) {
    let breakdown = r.counts.breakdown.as_ref();
    let merged = r.identity.merged_on.as_deref().unwrap_or("");
    let merged = &merged[..merged.len().min(10)];
    let mut title = r.identity.title.clone().unwrap_or_default();
    if title.chars().count() > 60 {
        title = title.chars().take(57).collect::<String>() + "...";
    }
    let state_tag = match r.identity.pr_state.as_deref() {
        Some("closed") => "[closed] ",
        _ => "",
    };
    lines.push(format!(
        "    PR #{:<8} {:<12} +{:<8}-{:<8} net {:>7} total {:<7}(new +{}/-{}, mod +{}/-{})  {}{}",
        r.identity.pr_id.unwrap_or(0),
        merged,
        r.counts.total.added,
        r.counts.total.removed,
        r.counts.total.net,
        r.counts.total.total_change,
        breakdown.map(|b| b.new.added).unwrap_or(0),
        breakdown.map(|b| b.new.removed).unwrap_or(0),
        breakdown.map(|b| b.modified.added).unwrap_or(0),
        breakdown.map(|b| b.modified.removed).unwrap_or(0),
        state_tag,
        title
    ));
    push_test_split(lines, "        ", r);
    push_line_stats(lines, "        ", r);
    push_weighted_loc(lines, "        ", r);
    if let Some(url) = r.identity.pr_url.as_deref() {
        lines.push(format!("        {url}"));
    }
}

fn push_file_row(lines: &mut Vec<String>, r: &Row) {
    let file = r.file.as_ref();
    lines.push(format!(
        "        {:<10} +{:<6}-{:<6}  {}",
        file.map(|f| f.status.as_str()).unwrap_or(""),
        r.counts.total.added,
        r.counts.total.removed,
        file.map(|f| f.path.as_str()).unwrap_or("")
    ));
    push_weighted_loc(lines, "            ", r);
}

fn push_subtotal_row(lines: &mut Vec<String>, r: &Row) {
    let breakdown = r.counts.breakdown.as_ref();
    let summary = r.summary.as_ref();
    lines.push(format!(
        "    subtotal: {} PR(s) (merged + closed), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
        r.identity.prs.unwrap_or(0),
        r.counts.total.added,
        r.counts.total.removed,
        r.counts.total.net,
        r.counts.total.total_change,
        breakdown.map(|b| b.new.added).unwrap_or(0),
        breakdown.map(|b| b.new.removed).unwrap_or(0),
        breakdown.map(|b| b.modified.added).unwrap_or(0),
        breakdown.map(|b| b.modified.removed).unwrap_or(0),
    ));
    push_test_split(lines, "      ", r);
    push_line_stats(lines, "      ", r);
    lines.push(format!(
        "      delivered (merged): {} PR(s), +{} -{} net {} total {}",
        summary.map(|s| s.delivered.prs).unwrap_or(0),
        summary.map(|s| s.delivered.lines.added).unwrap_or(0),
        summary.map(|s| s.delivered.lines.removed).unwrap_or(0),
        summary.map(|s| s.delivered.lines.net).unwrap_or(0),
        summary.map(|s| s.delivered.lines.total_change).unwrap_or(0),
    ));
    if summary.map(|s| s.closed.prs).unwrap_or(0) > 0 {
        lines.push(format!(
            "      closed: {} PR(s), +{} -{} net {} total {}",
            summary.map(|s| s.closed.prs).unwrap_or(0),
            summary.map(|s| s.closed.lines.added).unwrap_or(0),
            summary.map(|s| s.closed.lines.removed).unwrap_or(0),
            summary.map(|s| s.closed.lines.net).unwrap_or(0),
            summary.map(|s| s.closed.lines.total_change).unwrap_or(0),
        ));
    }
    push_weighted_loc(lines, "      ", r);
}

/// Renders one numeric field for the plain-text Module Summary: the value
/// if present, or "N/A" for a pre-seeded no-activity module (see
/// `ModuleInfo::no_activity`) -- this renderer has no color concept, so a
/// `[NO ACTIVITY]` tag on the module's own line (see below) stands in for
/// every other renderer's red highlight.
fn module_field(v: Option<i64>) -> String {
    v.map(|v| v.to_string())
        .unwrap_or_else(|| "N/A".to_string())
}

fn module_field_u(v: Option<u64>) -> String {
    v.map(|v| v.to_string())
        .unwrap_or_else(|| "N/A".to_string())
}

fn push_module_summary(lines: &mut Vec<String>, rows: &[Row]) {
    let module_rows: Vec<&Row> = rows
        .iter()
        .filter(|r| matches!(r.identity.row_type, RowType::Module))
        .collect();
    if module_rows.is_empty() {
        return;
    }
    lines.push(String::new());
    lines.push("MODULE SUMMARY".to_string());
    lines.push("=".repeat("MODULE SUMMARY".len()));

    let mut grand_delivered_prs = 0u64;
    let mut grand_delivered_files = 0u64;
    let mut grand_delivered_added = 0i64;
    let mut grand_delivered_removed = 0i64;
    let mut grand_delivered_net = 0i64;
    let mut grand_delivered_total = 0i64;
    let mut grand_closed_prs = 0u64;
    let mut grand_closed_added = 0i64;
    let mut grand_closed_removed = 0i64;
    let mut grand_closed_net = 0i64;
    let mut grand_closed_total = 0i64;

    for r in &module_rows {
        let module = r.module.as_ref();
        let no_activity = module.is_some_and(|m| m.no_activity);
        let no_activity_tag = if no_activity { "  [NO ACTIVITY]" } else { "" };
        let module_delivered_prs = (!no_activity)
            .then(|| module.map(|m| m.delivered.prs))
            .flatten();
        let module_delivered_file_count = (!no_activity)
            .then(|| module.map(|m| m.delivered.file_count))
            .flatten();
        let module_delivered_lines_added = (!no_activity)
            .then(|| module.map(|m| m.delivered.lines.added))
            .flatten();
        let module_delivered_lines_removed = (!no_activity)
            .then(|| module.map(|m| m.delivered.lines.removed))
            .flatten();
        let module_delivered_lines_net = (!no_activity)
            .then(|| module.map(|m| m.delivered.lines.net))
            .flatten();
        let module_delivered_lines_total_change = (!no_activity)
            .then(|| module.map(|m| m.delivered.lines.total_change))
            .flatten();
        let module_closed_prs = (!no_activity)
            .then(|| module.map(|m| m.closed.prs))
            .flatten();
        let module_closed_lines_added = (!no_activity)
            .then(|| module.map(|m| m.closed.lines.added))
            .flatten();
        let module_closed_lines_removed = (!no_activity)
            .then(|| module.map(|m| m.closed.lines.removed))
            .flatten();
        let module_closed_lines_net = (!no_activity)
            .then(|| module.map(|m| m.closed.lines.net))
            .flatten();
        let module_closed_lines_total_change = (!no_activity)
            .then(|| module.map(|m| m.closed.lines.total_change))
            .flatten();
        lines.push(format!(
            "  {:<20} delivered (merged): {} PR(s), {} file(s), +{} -{} net {} total {}{no_activity_tag}",
            module.map(|m| m.module.as_str()).unwrap_or(""),
            module_field_u(module_delivered_prs),
            module_field_u(module_delivered_file_count),
            module_field(module_delivered_lines_added),
            module_field(module_delivered_lines_removed),
            module_field(module_delivered_lines_net),
            module_field(module_delivered_lines_total_change),
        ));
        lines.push(format!(
            "  {:<20}   closed: {} PR(s), +{} -{} net {} total {}",
            "",
            module_field_u(module_closed_prs),
            module_field(module_closed_lines_added),
            module_field(module_closed_lines_removed),
            module_field(module_closed_lines_net),
            module_field(module_closed_lines_total_change),
        ));
        grand_delivered_prs += module_delivered_prs.unwrap_or(0);
        grand_delivered_files += module_delivered_file_count.unwrap_or(0);
        grand_delivered_added += module_delivered_lines_added.unwrap_or(0);
        grand_delivered_removed += module_delivered_lines_removed.unwrap_or(0);
        grand_delivered_net += module_delivered_lines_net.unwrap_or(0);
        grand_delivered_total += module_delivered_lines_total_change.unwrap_or(0);
        grand_closed_prs += module_closed_prs.unwrap_or(0);
        grand_closed_added += module_closed_lines_added.unwrap_or(0);
        grand_closed_removed += module_closed_lines_removed.unwrap_or(0);
        grand_closed_net += module_closed_lines_net.unwrap_or(0);
        grand_closed_total += module_closed_lines_total_change.unwrap_or(0);
    }

    lines.push(format!(
        "  {:<20} delivered (merged): {} PR(s), {} file(s), +{} -{} net {} total {}",
        "GRAND TOTAL",
        grand_delivered_prs,
        grand_delivered_files,
        grand_delivered_added,
        grand_delivered_removed,
        grand_delivered_net,
        grand_delivered_total,
    ));
    lines.push(format!(
        "  {:<20}   closed: {} PR(s), +{} -{} net {} total {}",
        "",
        grand_closed_prs,
        grand_closed_added,
        grand_closed_removed,
        grand_closed_net,
        grand_closed_total,
    ));
    lines.push(String::new());
    lines.extend(module_legend());
}

// Monthly Trends is chart-only now (see the HTML/XLSX renderers'
// equivalent sections); the plain table has no chart primitive, so it
// never renders that section (its rows are simply skipped below, same
// as Module rows interleaved among the per-user blocks).

/// Renders the optional "LOC Velocity by User" pivot section (one row
/// per user, one "PRs Opened / PRs Merged / Added / Removed" group per
/// time bucket), only added when at least one `LocVelocity` row is
/// present (i.e. `--bucket` was used). Mirrors `write_loc_velocity_sheet`
/// (XLSX)'s bucket/user recovery: `LocVelocity` rows are bucket-major
/// then user-major (see `loc_velocity_stats::build_loc_velocity_rows`),
/// so a consecutive dedup recovers the chronological bucket axis and the
/// first bucket's slice recovers the user axis, without re-sorting
/// either.
fn push_loc_velocity_section(lines: &mut Vec<String>, rows: &[Row]) {
    let velocity_rows: Vec<&Row> = rows
        .iter()
        .filter(|r| matches!(r.identity.row_type, RowType::LocVelocity))
        .collect();
    if velocity_rows.is_empty() {
        return;
    }

    fn bucket_of(r: &Row) -> Option<&str> {
        r.loc_velocity.as_ref().map(|lv| lv.bucket.as_str())
    }
    let mut buckets: Vec<&str> = Vec::new();
    for r in &velocity_rows {
        if buckets.last().copied() != bucket_of(r) {
            if let Some(b) = bucket_of(r) {
                buckets.push(b);
            }
        }
    }
    let users: Vec<&str> = match velocity_rows.first() {
        Some(first) => velocity_rows
            .iter()
            .take_while(|r| bucket_of(r) == bucket_of(first))
            .map(|r| r.identity.user.as_str())
            .collect(),
        None => Vec::new(),
    };

    let cells: std::collections::HashMap<(&str, &str), &Row> = velocity_rows
        .iter()
        .filter_map(|r| bucket_of(r).map(|b| ((b, r.identity.user.as_str()), *r)))
        .collect();

    lines.push(String::new());
    lines.push("LOC VELOCITY BY USER".to_string());
    lines.push("=".repeat("LOC VELOCITY BY USER".len()));

    for user in &users {
        lines.push(String::new());
        lines.push((*user).to_string());
        lines.push("-".repeat(user.len()));
        for b in &buckets {
            let (opened, merged, added, removed) = cells
                .get(&(*b, *user))
                .map(|r| {
                    let lv = r.loc_velocity.as_ref();
                    (
                        lv.map(|lv| lv.prs_opened).unwrap_or(0),
                        lv.map(|lv| lv.prs_merged).unwrap_or(0),
                        lv.map(|lv| lv.lines_added).unwrap_or(0),
                        lv.map(|lv| lv.lines_removed).unwrap_or(0),
                    )
                })
                .unwrap_or((0, 0, 0, 0));
            lines.push(format!(
                "    {:<10} PRs opened: {:<4} PRs merged: {:<4} lines +{}-{}",
                b, opened, merged, added, removed
            ));
        }
    }

    lines.push(String::new());
    lines.extend(loc_velocity_legend());
}

/// Renders the optional "High-Churn Files" ranked-list section (one line
/// per changed file across every matched merged+closed PR), only added
/// when at least one `ChurnFile` row is present (i.e. `--file-churn` was
/// used). Rows arrive already sorted descending by churn percentage (see
/// `churn_stats::build_churn_file_rows`), so this just renders them in
/// order with no re-sort/threshold/top-N cap of its own.
fn push_churn_section(lines: &mut Vec<String>, rows: &[Row]) {
    let churn_rows: Vec<&Row> = rows
        .iter()
        .filter(|r| matches!(r.identity.row_type, RowType::ChurnFile))
        .collect();
    if churn_rows.is_empty() {
        return;
    }

    lines.push(String::new());
    lines.push("HIGH-CHURN FILES".to_string());
    lines.push("=".repeat("HIGH-CHURN FILES".len()));

    for (rank, r) in churn_rows.iter().enumerate() {
        let churn = r.churn.as_ref();
        let churn_pct = churn
            .and_then(|c| c.churn_pct)
            .map(|p| format!("{p:.2}%"))
            .unwrap_or_else(|| "N/A".to_string());
        let pre_pr_lines = churn
            .and_then(|c| c.pre_pr_lines)
            .map(|v| v.to_string())
            .unwrap_or_else(|| "N/A".to_string());
        lines.push(format!(
            "  {:>4}. {:<60} churn {:>7}  (pre-PR {} lines, +{}/-{})  PR #{:<8} [{}]  {}  {}",
            rank + 1,
            r.file.as_ref().map(|f| f.path.as_str()).unwrap_or(""),
            churn_pct,
            pre_pr_lines,
            r.counts.total.added,
            r.counts.total.removed,
            r.identity.pr_id.unwrap_or(0),
            r.identity.pr_state.as_deref().unwrap_or(""),
            r.identity.user,
            r.identity.repo,
        ));
        push_weighted_loc(lines, "        ", r);
    }

    lines.push(String::new());
    lines.extend(churn_legend());
    if churn_rows
        .iter()
        .any(|r| r.weighted_loc.as_ref().is_some_and(|w| w.points_added.is_some()))
    {
        lines.push(String::new());
        lines.extend(weighted_loc_legend());
    }
}

fn push_total_row(lines: &mut Vec<String>, r: &Row) {
    let breakdown = r.counts.breakdown.as_ref();
    let summary = r.summary.as_ref();
    lines.push(format!(
        "  TOTAL across repos: {} PR(s) (merged + closed), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
        r.identity.prs.unwrap_or(0),
        r.counts.total.added,
        r.counts.total.removed,
        r.counts.total.net,
        r.counts.total.total_change,
        breakdown.map(|b| b.new.added).unwrap_or(0),
        breakdown.map(|b| b.new.removed).unwrap_or(0),
        breakdown.map(|b| b.modified.added).unwrap_or(0),
        breakdown.map(|b| b.modified.removed).unwrap_or(0),
    ));
    push_test_split(lines, "    ", r);
    push_line_stats(lines, "    ", r);
    lines.push(format!(
        "    delivered (merged): {} PR(s), +{} -{} net {} total {}",
        summary.map(|s| s.delivered.prs).unwrap_or(0),
        summary.map(|s| s.delivered.lines.added).unwrap_or(0),
        summary.map(|s| s.delivered.lines.removed).unwrap_or(0),
        summary.map(|s| s.delivered.lines.net).unwrap_or(0),
        summary.map(|s| s.delivered.lines.total_change).unwrap_or(0),
    ));
    lines.push(format!(
        "    closed: {} PR(s), +{} -{} net {} total {}",
        summary.map(|s| s.closed.prs).unwrap_or(0),
        summary.map(|s| s.closed.lines.added).unwrap_or(0),
        summary.map(|s| s.closed.lines.removed).unwrap_or(0),
        summary.map(|s| s.closed.lines.net).unwrap_or(0),
        summary.map(|s| s.closed.lines.total_change).unwrap_or(0),
    ));
    push_weighted_loc(lines, "    ", r);
}

fn push_open_pr_row(lines: &mut Vec<String>, r: &Row) {
    let breakdown = r.counts.breakdown.as_ref();
    let merged = r.identity.merged_on.as_deref().unwrap_or("");
    let merged = &merged[..merged.len().min(10)];
    let mut title = r.identity.title.clone().unwrap_or_default();
    if title.chars().count() > 60 {
        title = title.chars().take(57).collect::<String>() + "...";
    }
    lines.push(format!(
        "    PR #{:<8} {:<12} +{:<8}-{:<8} net {:>7} total {:<7}(new +{}/-{}, mod +{}/-{})  {}",
        r.identity.pr_id.unwrap_or(0),
        merged,
        r.counts.total.added,
        r.counts.total.removed,
        r.counts.total.net,
        r.counts.total.total_change,
        breakdown.map(|b| b.new.added).unwrap_or(0),
        breakdown.map(|b| b.new.removed).unwrap_or(0),
        breakdown.map(|b| b.modified.added).unwrap_or(0),
        breakdown.map(|b| b.modified.removed).unwrap_or(0),
        title
    ));
    push_test_split(lines, "        ", r);
    push_line_stats(lines, "        ", r);
    if let Some(url) = r.identity.pr_url.as_deref() {
        lines.push(format!("        {url}"));
    }
}

fn push_open_file_row(lines: &mut Vec<String>, r: &Row) {
    push_file_row(lines, r);
}

fn push_open_subtotal_row(lines: &mut Vec<String>, r: &Row) {
    let breakdown = r.counts.breakdown.as_ref();
    lines.push(format!(
        "    subtotal: {} open PR(s), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
        r.identity.prs.unwrap_or(0),
        r.counts.total.added,
        r.counts.total.removed,
        r.counts.total.net,
        r.counts.total.total_change,
        breakdown.map(|b| b.new.added).unwrap_or(0),
        breakdown.map(|b| b.new.removed).unwrap_or(0),
        breakdown.map(|b| b.modified.added).unwrap_or(0),
        breakdown.map(|b| b.modified.removed).unwrap_or(0),
    ));
    push_test_split(lines, "      ", r);
    push_line_stats(lines, "      ", r);
}

fn push_open_total_row(lines: &mut Vec<String>, r: &Row) {
    let breakdown = r.counts.breakdown.as_ref();
    lines.push(format!(
        "  TOTAL across repos: {} open PR(s), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
        r.identity.prs.unwrap_or(0),
        r.counts.total.added,
        r.counts.total.removed,
        r.counts.total.net,
        r.counts.total.total_change,
        breakdown.map(|b| b.new.added).unwrap_or(0),
        breakdown.map(|b| b.new.removed).unwrap_or(0),
        breakdown.map(|b| b.modified.added).unwrap_or(0),
        breakdown.map(|b| b.modified.removed).unwrap_or(0),
    ));
    push_test_split(lines, "    ", r);
    push_line_stats(lines, "    ", r);
}

fn push_open_grand_total(lines: &mut Vec<String>, r: &Row) {
    let breakdown = r.counts.breakdown.as_ref();
    lines.push(String::new());
    lines.push(format!(
        "GRAND TOTAL: {} open PR(s), +{} -{} net {} total {}  (new +{}/-{}, mod +{}/-{})",
        r.identity.prs.unwrap_or(0),
        r.counts.total.added,
        r.counts.total.removed,
        r.counts.total.net,
        r.counts.total.total_change,
        breakdown.map(|b| b.new.added).unwrap_or(0),
        breakdown.map(|b| b.new.removed).unwrap_or(0),
        breakdown.map(|b| b.modified.added).unwrap_or(0),
        breakdown.map(|b| b.modified.removed).unwrap_or(0),
    ));
    push_test_split(lines, "  ", r);
    push_line_stats(lines, "  ", r);
    lines.push(String::new());
    lines.extend(open_prs_legend());
}

/// Renders the separate "Open/WIP PRs" section (on by default;
/// `--no-open-prs` disables it entirely), after the main Report
/// section's grand total/legend and the optional Module Summary. Mirrors
/// `render_table`'s main loop, but over `OpenPr`/`OpenFile`/
/// `OpenSubtotal`/`OpenTotal`/`OpenGrandTotal` rows only.
fn push_open_prs_section(lines: &mut Vec<String>, rows: &[Row]) {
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
        return;
    }

    lines.push(String::new());
    lines.push("OPEN/WIP PRS".to_string());
    lines.push("=".repeat("OPEN/WIP PRS".len()));

    let mut last_user: Option<&str> = None;
    let mut last_repo: Option<&str> = None;

    for r in open_rows {
        if matches!(r.identity.row_type, RowType::OpenGrandTotal) {
            push_open_grand_total(lines, r);
            continue;
        }
        if last_user != Some(r.identity.user.as_str()) {
            lines.push(String::new());
            lines.push(r.identity.user.clone());
            lines.push("=".repeat(r.identity.user.len()));
            last_repo = None;
        }
        if matches!(r.identity.row_type, RowType::OpenPr | RowType::OpenSubtotal)
            && last_repo != Some(r.identity.repo.as_str())
        {
            lines.push(format!("  [{}]", r.identity.repo));
            lines.push(format!(
                "    {:<11} {:<12} {:<9}{:<9} {:>7}  Title",
                "PR", "Updated", "Added", "Removed", "Net"
            ));
            last_repo = Some(r.identity.repo.as_str());
        }

        match r.identity.row_type {
            RowType::OpenPr => push_open_pr_row(lines, r),
            RowType::OpenFile => push_open_file_row(lines, r),
            RowType::OpenSubtotal => push_open_subtotal_row(lines, r),
            RowType::OpenTotal => {
                push_open_total_row(lines, r);
                last_repo = None;
            }
            RowType::OpenGrandTotal => unreachable!("handled above via `continue`"),
            _ => unreachable!("filtered to open row types above"),
        }
        last_user = Some(r.identity.user.as_str());
    }
}

pub(super) fn render_table(rows: &[Row]) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut last_user: Option<&str> = None;
    let mut last_repo: Option<&str> = None;

    for r in rows {
        if matches!(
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
        ) {
            // Module/MonthlyTrend/LocVelocity/ChurnFile rows carry no
            // per-user-block placement (LocVelocity/ChurnFile's "user" is
            // a pivot/ranking axis, not a Report-table grouping key).
            // Module gets its own "MODULE SUMMARY" section
            // (`push_module_summary`), LocVelocity its own "LOC VELOCITY
            // BY USER" section (`push_loc_velocity_section`), and
            // ChurnFile its own "HIGH-CHURN FILES" section
            // (`push_churn_section`), all rendered after this main loop;
            // MonthlyTrend still has no section of its own anywhere
            // (mirroring its "no chart support" precedent -- see
            // `markdown.rs`). Open* rows belong to the separate
            // "Open/WIP PRs" section, rendered by `push_open_prs_section`
            // after that.
            continue;
        }
        if matches!(r.identity.row_type, RowType::GrandTotal) {
            push_grand_total(&mut lines, r);
            continue;
        }
        if last_user != Some(r.identity.user.as_str()) {
            lines.push(String::new());
            lines.push(r.identity.user.clone());
            lines.push("=".repeat(r.identity.user.len()));
            last_repo = None;
        }
        if matches!(r.identity.row_type, RowType::Pr | RowType::Subtotal)
            && last_repo != Some(r.identity.repo.as_str())
        {
            lines.push(format!("  [{}]", r.identity.repo));
            lines.push(format!(
                "    {:<11} {:<12} {:<9}{:<9} {:>7}  Title",
                "PR", "Merged", "Added", "Removed", "Net"
            ));
            last_repo = Some(r.identity.repo.as_str());
        }

        match r.identity.row_type {
            RowType::Pr => push_pr_row(&mut lines, r),
            RowType::File => push_file_row(&mut lines, r),
            RowType::Subtotal => push_subtotal_row(&mut lines, r),
            RowType::Total => {
                push_total_row(&mut lines, r);
                last_repo = None;
            }
            RowType::GrandTotal
            | RowType::Module
            | RowType::MonthlyTrend
            | RowType::LocVelocity
            | RowType::ChurnFile => {
                unreachable!("handled above via `continue`")
            }
            RowType::OpenPr
            | RowType::OpenFile
            | RowType::OpenSubtotal
            | RowType::OpenTotal
            | RowType::OpenGrandTotal => {
                unreachable!("filtered out above via `continue`")
            }
        }
        last_user = Some(r.identity.user.as_str());
    }

    push_module_summary(&mut lines, rows);
    push_loc_velocity_section(&mut lines, rows);
    push_churn_section(&mut lines, rows);
    push_open_prs_section(&mut lines, rows);

    // Python's version starts rows with "\n{user}" (one leading blank line
    // per new user, none before the very first line). Trim the artificial
    // leading blank line this loop produces before the first user header.
    if lines.first().map(String::is_empty).unwrap_or(false) {
        lines.remove(0);
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::super::test_fixtures::sample_rows;
    use super::*;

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
        assert!(text.contains("test +15/-1, production +45/-3"));
        assert!(text.contains("lines: comment +8/-1, source +45/-3, blank +7/-0"));
        assert!(text.contains("https://bitbucket.org/aevainc/eve/pull-requests/101"));
        assert!(text.contains("total 64"));
        assert!(text.contains("delivered (merged): 2 PR(s), +150 -45 net 105 total 195"));
        assert!(text.contains("closed: 1 PR(s), +5 -2 net 3 total 7"));
        assert!(text.contains("Legend:"));
        // The Report legend covers every Report-table column.
        assert!(text.contains("Row types:"));
        assert!(text.contains("PR Link:"));
        assert!(text.contains("Comment/Source/Blank Lines Added/Removed:"));
        // The Delivered/Closed legend is separate and trails the Report one.
        assert!(text.contains("Legend (Delivered/Closed Summary):"));
        assert!(text.contains("Avg Delivered Lines/PR:"));
        let report_legend_idx = text.find("Legend:").unwrap();
        let delivered_legend_idx = text.find("Legend (Delivered/Closed Summary):").unwrap();
        assert!(delivered_legend_idx > report_legend_idx);
    }

    #[test]
    fn table_renders_file_detail_rows_under_their_pr() {
        let text = render_table(&sample_rows());
        assert!(text.contains("added      +50    -0       src/new_file.py"));
        assert!(text.contains("modified   +10    -4       src/existing.py"));
    }

    #[test]
    fn table_renders_module_summary_section_after_legend_when_present() {
        use super::super::test_fixtures::base_row;
        use crate::rows::{LineTotal, ModuleEffortTotals, ModuleInfo, RowType};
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
                file_count: 1,
                lines: LineTotal::new(7, 1),
            },
            no_activity: false,
        });
        rows.push(m);

        let text = render_table(&rows);
        assert!(text.contains("MODULE SUMMARY"));
        assert!(!text.contains("MODULE SUMMARY (merged only)"));
        assert!(text.contains("Comms"));
        assert!(text.contains("delivered (merged): 2 PR(s), 3 file(s), +40 -5 net 35 total 45"));
        assert!(text.contains("closed: 1 PR(s), +7 -1 net 6 total 8"));
        assert!(!text.contains("worked on"));
        // A single module's totals equal the trailing GRAND TOTAL line's:
        // the "delivered (merged): 2 PR(s), ..." line appears twice, once
        // for Comms and once for the GRAND TOTAL row with the same figures.
        assert!(text.contains("GRAND TOTAL"));
        assert_eq!(
            text.matches("delivered (merged): 2 PR(s), 3 file(s), +40 -5 net 35 total 45")
                .count(),
            2
        );
        let legend_idx = text.find("Legend:").unwrap();
        let module_idx = text.find("MODULE SUMMARY").unwrap();
        assert!(module_idx > legend_idx);
        // GRAND TOTAL must be the last module entry, after every real
        // module. Restrict the search to the Module Summary section
        // itself (up to its own trailing legend), since the legend text
        // also mentions "GRAND TOTAL" in a column description.
        let module_legend_idx = text.find("Legend (Module Summary):").unwrap();
        let module_section = &text[module_idx..module_legend_idx];
        let comms_idx = module_section.find("Comms").unwrap();
        let grand_idx = module_section.rfind("GRAND TOTAL").unwrap();
        assert!(grand_idx > comms_idx);
        // The Module Summary's own legend follows the section, after the
        // GRAND TOTAL row.
        assert!(text.contains("Legend (Module Summary):"));
        assert!(module_legend_idx > module_idx);
    }

    #[test]
    fn table_renders_no_activity_module_as_na_with_tag() {
        use crate::row_builders::module_row_no_activity;
        let mut rows = sample_rows();
        rows.push(module_row_no_activity("Util"));

        let text = render_table(&rows);
        assert!(text.contains(
            "Util                 delivered (merged): N/A PR(s), N/A file(s), +N/A -N/A net N/A total N/A  [NO ACTIVITY]"
        ));
        assert!(text.contains("closed: N/A PR(s), +N/A -N/A net N/A total N/A"));
    }

    #[test]
    fn table_omits_module_summary_section_when_absent() {
        let text = render_table(&sample_rows());
        assert!(!text.contains("MODULE SUMMARY"));
    }

    #[test]
    fn table_renders_grand_total_last() {
        let text = render_table(&sample_rows());
        assert!(text.contains(
            "GRAND TOTAL: 3 PR(s) (merged + closed), +155 -47 net 108 total 202  (new +50/-0, mod +100/-45)"
        ));
        assert!(text.contains("test +30/-3, production +120/-42"));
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
    fn table_never_renders_monthly_trends_section() {
        // Chart-only now (see html.rs/xlsx's equivalent sections); the
        // plain table has no chart primitive, so Monthly Trends never
        // appears here, present or not.
        use super::super::test_fixtures::sample_monthly_trend_rows;
        let mut rows = sample_rows();
        rows.extend(sample_monthly_trend_rows());

        let text = render_table(&rows);
        assert!(!text.contains("MONTHLY TRENDS"));
        assert!(!text.contains("Legend (Monthly Trends):"));
        assert!(!text.contains("2026-08"));
    }

    #[test]
    fn table_omits_monthly_trends_section_when_absent() {
        let text = render_table(&sample_rows());
        assert!(!text.contains("MONTHLY TRENDS"));
    }

    #[test]
    fn table_omits_open_prs_section_when_absent() {
        let text = render_table(&sample_rows());
        assert!(!text.contains("OPEN/WIP PRS"));
    }

    #[test]
    fn table_renders_open_prs_section_after_report_legend_when_present() {
        use super::super::test_fixtures::sample_open_rows;
        let mut rows = sample_rows();
        rows.extend(sample_open_rows());

        let text = render_table(&rows);
        assert!(text.contains("OPEN/WIP PRS"));
        assert!(text.contains("refactor telemetry pipeline"));
        assert!(text.contains("src/telemetry.py"));
        assert!(text.contains("Legend (Open/WIP PRs):"));

        let report_legend_idx = text.find("Legend:").unwrap();
        let open_idx = text.find("OPEN/WIP PRS").unwrap();
        assert!(open_idx > report_legend_idx);

        // Open PRs must not leak into the main Report section (before the
        // Report legend).
        let report_section = &text[..report_legend_idx];
        assert!(!report_section.contains("refactor telemetry pipeline"));

        let open_legend_idx = text.find("Legend (Open/WIP PRs):").unwrap();
        assert!(open_legend_idx > open_idx);
    }

    #[test]
    fn table_omits_loc_velocity_section_when_absent() {
        let text = render_table(&sample_rows());
        assert!(!text.contains("LOC VELOCITY BY USER"));
    }

    #[test]
    fn table_renders_loc_velocity_section_with_pr_counts_and_loc() {
        use super::super::test_fixtures::sample_loc_velocity_rows;
        let mut rows = sample_rows();
        rows.extend(sample_loc_velocity_rows());

        let text = render_table(&rows);
        assert!(text.contains("LOC VELOCITY BY USER"));
        assert!(text.contains("Legend (LOC Velocity by User):"));
        assert!(text.contains("2026-08    PRs opened: 3    PRs merged: 2    lines +120-10"));
        assert!(text.contains("2026-09    PRs opened: 0    PRs merged: 0    lines +0-0"));
        assert!(text.contains("2026-09    PRs opened: 2    PRs merged: 2    lines +75-8"));

        // Must not leak into the main Report section.
        let report_legend_idx = text.find("Legend:").unwrap();
        let velocity_idx = text.find("LOC VELOCITY BY USER").unwrap();
        assert!(velocity_idx > report_legend_idx);

        let velocity_legend_idx = text.find("Legend (LOC Velocity by User):").unwrap();
        assert!(velocity_legend_idx > velocity_idx);
    }

    #[test]
    fn table_omits_churn_section_when_absent() {
        let text = render_table(&sample_rows());
        assert!(!text.contains("HIGH-CHURN FILES"));
    }

    #[test]
    fn table_renders_churn_section_with_zero_for_binary_file() {
        use super::super::test_fixtures::sample_churn_file_rows;
        let mut rows = sample_rows();
        rows.extend(sample_churn_file_rows());

        let text = render_table(&rows);
        assert!(text.contains("HIGH-CHURN FILES"));
        assert!(text.contains("Legend (High-Churn Files):"));
        assert!(text.contains("src/hotspot.py"));
        assert!(text.contains("100.00%"));
        assert!(text.contains("src/existing.py"));
        assert!(text.contains("2.00%"));
        // Binary/untrackable file: churn is 0.00%, never N/A.
        assert!(text.contains("assets/logo.png"));
        assert!(text.contains("0.00%"));

        // Must not leak into the main Report section.
        let report_legend_idx = text.find("Legend:").unwrap();
        let churn_idx = text.find("HIGH-CHURN FILES").unwrap();
        assert!(churn_idx > report_legend_idx);

        let churn_legend_idx = text.find("Legend (High-Churn Files):").unwrap();
        assert!(churn_legend_idx > churn_idx);
    }

    // Phase C regression: a `File` row's own weighted change score (not
    // just its parent PR's) must render, now that `row_builders::file_row`
    // populates it from the PR's `per_file` breakdown.
    #[test]
    fn table_renders_weighted_change_score_for_file_row() {
        use super::super::test_fixtures::base_row;
        use crate::rows::{FileInfo, WeightedLocInfo};
        let mut rows = sample_rows();
        let mut f = base_row(RowType::File, "Krishna Addepalli");
        f.identity.pr_id = Some(101);
        f.file = Some(FileInfo {
            path: "src/new_file.py".to_string(),
            status: "added".to_string(),
        });
        f.weighted_loc = Some(WeightedLocInfo {
            status: "ok".to_string(),
            points_added: Some(3.5),
            points_removed: Some(0.0),
            breakdown: None,
            per_file: Vec::new(),
        });
        rows.push(f);

        let text = render_table(&rows);
        assert!(text.contains("weighted change score: +3.50 -0.00 (ok)"));
    }

    // Phase C regression: a `ChurnFile` row's weighted change score must
    // render too (user-confirmed scope extension beyond plain `File`
    // rows), and its presence pulls in the Weighted Change Score legend
    // alongside the High-Churn Files one.
    #[test]
    fn table_renders_weighted_change_score_for_churn_file_row_and_its_legend() {
        use super::super::test_fixtures::sample_churn_file_rows;
        use crate::rows::WeightedLocInfo;
        let mut rows = sample_rows();
        let mut churn_rows = sample_churn_file_rows();
        churn_rows[0].weighted_loc = Some(WeightedLocInfo {
            status: "ok".to_string(),
            points_added: Some(7.25),
            points_removed: Some(1.0),
            breakdown: None,
            per_file: Vec::new(),
        });
        rows.extend(churn_rows);

        let text = render_table(&rows);
        assert!(text.contains("weighted change score: +7.25 -1.00 (ok)"));
        assert!(text.contains("Legend (Weighted Change Score):"));
    }
}
