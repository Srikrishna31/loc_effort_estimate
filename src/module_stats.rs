//! Build the optional per-module LOC summary (`RowType::Module` rows): a
//! flat total, across every tracked user/repo's PRs (both delivered/
//! merged and closed, tracked separately), of lines added/removed grouped
//! by which configured module (see
//! `config::Config::modules`/`filters::classify_module`) a changed file's
//! path matched. Pure post-processing over the already-fetched
//! `PrDetail`s built during the scan -- no new API calls, no `scan.rs`
//! changes. Returns an empty `Vec` (no module section at all) when
//! `matchers` is empty, i.e. `modules:` wasn't configured, keeping the
//! feature fully opt-in/backward compatible.
use crate::filters::{ModuleMatcher, OTHER_MODULE, classify_module};
use crate::pr_state::PrState;
use crate::row_builders::{module_row, module_row_no_activity};
use crate::rows::Row;
use crate::stats::PrDetail;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
struct ModuleAccum {
    prs: HashSet<(String, u64)>,
    file_count: u64,
    added: i64,
    removed: i64,
}

/// Walk every user/repo's `PrDetail`s (both merged and closed) and fold
/// each changed file into its classified module's running totals, keeping
/// merged (delivered) and closed PRs in separate accumulator buckets.
/// Module rows are emitted in the order modules were first encountered
/// while walking the data (stable and deterministic given
/// `pr_details`'s iteration, since the caller sorts/sections elsewhere),
/// except `filters::OTHER_MODULE` (the catch-all bucket for files
/// matching no configured rule), which is always moved to the end
/// regardless of when it was first seen -- it's a leftover bucket, not a
/// configured module, so it reads better trailing the real ones. An empty
/// `matchers` list makes this a no-op, returning `Vec::new()`.
///
/// After every module with real activity is emitted, any configured
/// module (`matchers`, in config order) that matched zero files anywhere
/// in the data is appended as a trailing "no activity" row (see
/// `row_builders::module_row_no_activity`), so a configured module always
/// shows up in the Module Summary rather than silently vanishing just
/// because no tracked user happened to touch it. These trailing rows sit
/// after every real module row (`filters::OTHER_MODULE` included, since
/// it's never one of these synthetic rows) and the caller
/// (`emit::shared::module_summary_rows`) appends the GRAND TOTAL after
/// all of this, computed from the real rows only.
pub(crate) fn build_module_rows(
    pr_details: &HashMap<String, HashMap<String, Vec<PrDetail>>>,
    matchers: &[ModuleMatcher],
) -> Vec<Row> {
    if matchers.is_empty() {
        return Vec::new();
    }

    let mut order: Vec<String> = Vec::new();
    let mut delivered_accum: HashMap<String, ModuleAccum> = HashMap::new();
    let mut closed_accum: HashMap<String, ModuleAccum> = HashMap::new();

    for per_repo in pr_details.values() {
        for (repo, prs) in per_repo {
            for pr in prs {
                let accum = match pr.state {
                    PrState::Merged => &mut delivered_accum,
                    PrState::Closed => &mut closed_accum,
                    // Open PRs are scanned via a wholly separate
                    // `pr_details` map (see `open_rows::build_open_rows`)
                    // and never passed into this function, so this arm is
                    // unreachable in practice but still required for
                    // exhaustiveness.
                    PrState::Open => {
                        unreachable!("open PRs never appear in the merged/closed pr_details map")
                    }
                };
                for file in &pr.files {
                    let module = classify_module(&file.path, matchers).to_string();
                    if !order.contains(&module) {
                        order.push(module.clone());
                    }
                    let entry = accum.entry(module).or_default();
                    entry.prs.insert((repo.clone(), pr.id));
                    entry.file_count += 1;
                    entry.added += file.lines_added;
                    entry.removed += file.lines_removed;
                }
            }
        }
    }

    // "(other)" is a catch-all, not a configured module -- always show it
    // last regardless of when its first file was encountered, so the
    // configured modules (in their config order) read as the primary
    // list and "(other)" reads as the trailing leftover bucket.
    if let Some(pos) = order.iter().position(|m| m == OTHER_MODULE) {
        let other = order.remove(pos);
        order.push(other);
    }

    let mut rows: Vec<Row> = order
        .into_iter()
        .map(|module| {
            let d = delivered_accum.remove(&module).unwrap_or_default();
            let c = closed_accum.remove(&module).unwrap_or_default();
            module_row(
                &module,
                d.prs.len() as u64,
                d.file_count,
                d.added,
                d.removed,
                c.prs.len() as u64,
                c.file_count,
                c.added,
                c.removed,
            )
        })
        .collect();

    // Any configured module that never matched a single file isn't in
    // `rows` at all yet (it was never inserted into `order`, since that
    // only grows as files are classified) -- pre-seed it as a trailing
    // "no activity" row, in config order, after every real row.
    let seen: HashSet<String> = rows
        .iter()
        .filter_map(|r| r.module.as_ref().map(|m| m.module.clone()))
        .collect();
    for matcher in matchers {
        if !seen.contains(matcher.name()) {
            rows.push(module_row_no_activity(matcher.name()));
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::bitbucket::DiffstatFile;
    use crate::config::ModuleRule;
    use crate::filters::build_module_matchers;
    use crate::rows::RowType;
    use crate::stats::LineDelta;

    fn file(path: &str, added: i64, removed: i64) -> DiffstatFile {
        DiffstatFile {
            path: path.to_string(),
            status: "modified".to_string(),
            lines_added: added,
            lines_removed: removed,
            old_path: None,
            pre_pr_lines: None,
        }
    }

    fn pr(id: u64, state: PrState, files: Vec<DiffstatFile>) -> PrDetail {
        PrDetail {
            id,
            title: "x".to_string(),
            merged_on: "2026-01-01T00:00:00Z".to_string(),
            created_on: "2026-01-01T00:00:00Z".to_string(),
            state,
            dest_commit_hash: String::new(),
            source_commit_hash: String::new(),
            url: "https://example.com".to_string(),
            total: LineDelta {
                added: files.iter().map(|f| f.lines_added).sum(),
                removed: files.iter().map(|f| f.lines_removed).sum(),
            },
            new: LineDelta::default(),
            modified: LineDelta::default(),
            test: LineDelta::default(),
            production: LineDelta::default(),
            files,
            line_stats: None,
            weighted_loc: None,
        }
    }

    #[test]
    fn empty_matchers_yields_no_rows() {
        let pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        assert!(build_module_rows(&pr_details, &[]).is_empty());
    }

    #[test]
    fn aggregates_merged_only_across_users_and_repos() {
        let rules = vec![ModuleRule {
            name: "Comms".to_string(),
            patterns: vec!["src/comms/**".to_string()],
        }];
        let matchers = build_module_matchers(Some(&rules)).unwrap();

        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("alice".to_string()).or_default().insert(
            "eve".to_string(),
            vec![
                pr(1, PrState::Merged, vec![file("src/comms/handler.c", 10, 2)]),
                pr(2, PrState::Closed, vec![file("src/comms/other.c", 99, 99)]),
            ],
        );
        pr_details.entry("bob".to_string()).or_default().insert(
            "eve2".to_string(),
            vec![pr(
                3,
                PrState::Merged,
                vec![file("src/comms/radio.c", 5, 1)],
            )],
        );

        let rows = build_module_rows(&pr_details, &matchers);
        assert_eq!(rows.len(), 1);
        let r = &rows[0];
        assert!(matches!(r.identity.row_type, RowType::Module));
        let m = r.module.as_ref().unwrap();
        assert_eq!(m.module, "Comms");
        // Total ("worked on") now includes the closed PR #2 too.
        assert_eq!(m.prs, 3, "closed PR #2 must now be counted");
        assert_eq!(m.file_count, 3);
        assert_eq!(r.counts.total.added, 114);
        assert_eq!(r.counts.total.removed, 102);
        assert_eq!(r.counts.total.net, 12);
        assert_eq!(r.counts.total.total_change, 216);
        // Delivered reflects only the two merged PRs (#1, #3).
        assert_eq!(m.delivered.prs, 2);
        assert_eq!(m.delivered.file_count, 2);
        assert_eq!(m.delivered.lines.added, 15);
        assert_eq!(m.delivered.lines.removed, 3);
        assert_eq!(m.delivered.lines.net, 12);
        assert_eq!(m.delivered.lines.total_change, 18);
        // Closed reflects only PR #2.
        assert_eq!(m.closed.prs, 1);
        assert_eq!(m.closed.file_count, 1);
        assert_eq!(m.closed.lines.added, 99);
        assert_eq!(m.closed.lines.removed, 99);
        assert_eq!(m.closed.lines.net, 0);
        assert_eq!(m.closed.lines.total_change, 198);
    }

    #[test]
    fn splits_delivered_vs_closed_vs_totals_for_a_single_module() {
        let rules = vec![ModuleRule {
            name: "Comms".to_string(),
            patterns: vec!["src/comms/**".to_string()],
        }];
        let matchers = build_module_matchers(Some(&rules)).unwrap();

        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("alice".to_string()).or_default().insert(
            "eve".to_string(),
            vec![
                pr(1, PrState::Merged, vec![file("src/comms/handler.c", 20, 5)]),
                pr(2, PrState::Closed, vec![file("src/comms/other.c", 7, 1)]),
            ],
        );

        let rows = build_module_rows(&pr_details, &matchers);
        assert_eq!(rows.len(), 1);
        let r = &rows[0];
        let m = r.module.as_ref().unwrap();
        assert_eq!(m.delivered.prs, 1);
        assert_eq!(m.delivered.file_count, 1);
        assert_eq!(m.delivered.lines.added, 20);
        assert_eq!(m.delivered.lines.removed, 5);
        assert_eq!(m.delivered.lines.net, 15);
        assert_eq!(m.delivered.lines.total_change, 25);
        assert_eq!(m.closed.prs, 1);
        assert_eq!(m.closed.file_count, 1);
        assert_eq!(m.closed.lines.added, 7);
        assert_eq!(m.closed.lines.removed, 1);
        assert_eq!(m.closed.lines.net, 6);
        assert_eq!(m.closed.lines.total_change, 8);
        assert_eq!(m.prs, 2);
        assert_eq!(m.file_count, 2);
        assert_eq!(r.counts.total.added, 27);
        assert_eq!(r.counts.total.removed, 6);
        assert_eq!(r.counts.total.net, 21);
        assert_eq!(r.counts.total.total_change, 33);
    }

    #[test]
    fn unmatched_files_fall_into_other_bucket() {
        let rules = vec![ModuleRule {
            name: "Comms".to_string(),
            patterns: vec!["src/comms/**".to_string()],
        }];
        let matchers = build_module_matchers(Some(&rules)).unwrap();

        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("alice".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(1, PrState::Merged, vec![file("src/misc/util.c", 7, 0)])],
        );

        let rows = build_module_rows(&pr_details, &matchers);
        // "(other)" (real activity) plus a pre-seeded "no activity" row for
        // the configured "Comms" module, which matched zero files here.
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].module.as_ref().map(|m| m.module.as_str()),
            Some("(other)")
        );
        assert_eq!(rows[0].counts.total.added, 7);
        assert!(!rows[0].module.as_ref().unwrap().no_activity);
        assert_eq!(
            rows[1].module.as_ref().map(|m| m.module.as_str()),
            Some("Comms")
        );
        assert!(rows[1].module.as_ref().unwrap().no_activity);
    }

    #[test]
    fn other_bucket_always_sorts_last_even_when_encountered_first() {
        let rules = vec![
            ModuleRule {
                name: "Comms".to_string(),
                patterns: vec!["src/comms/**".to_string()],
            },
            ModuleRule {
                name: "Diagnostics".to_string(),
                patterns: vec!["src/diag/**".to_string()],
            },
        ];
        let matchers = build_module_matchers(Some(&rules)).unwrap();

        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("alice".to_string()).or_default().insert(
            "eve".to_string(),
            vec![
                // "(other)" file touched first, before either configured
                // module, to prove ordering doesn't just fall out of
                // first-seen order.
                pr(1, PrState::Merged, vec![file("src/misc/util.c", 1, 0)]),
                pr(2, PrState::Merged, vec![file("src/diag/report.c", 1, 0)]),
                pr(3, PrState::Merged, vec![file("src/comms/handler.c", 1, 0)]),
            ],
        );

        let rows = build_module_rows(&pr_details, &matchers);
        let names: Vec<&str> = rows
            .iter()
            .filter_map(|r| r.module.as_ref().map(|m| m.module.as_str()))
            .collect();
        assert_eq!(names, vec!["Diagnostics", "Comms", "(other)"]);
    }

    #[test]
    fn same_pr_touching_two_files_in_one_module_counts_the_pr_once() {
        let rules = vec![ModuleRule {
            name: "Comms".to_string(),
            patterns: vec!["src/comms/**".to_string()],
        }];
        let matchers = build_module_matchers(Some(&rules)).unwrap();

        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("alice".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(
                1,
                PrState::Merged,
                vec![file("src/comms/a.c", 1, 0), file("src/comms/b.c", 2, 0)],
            )],
        );

        let rows = build_module_rows(&pr_details, &matchers);
        let m = rows[0].module.as_ref().unwrap();
        assert_eq!(m.prs, 1);
        assert_eq!(m.file_count, 2);
    }

    #[test]
    fn configured_module_with_zero_files_is_pre_seeded_as_no_activity() {
        let rules = vec![
            ModuleRule {
                name: "Comms".to_string(),
                patterns: vec!["src/comms/**".to_string()],
            },
            ModuleRule {
                name: "Util".to_string(),
                patterns: vec!["src/util/**".to_string()],
            },
        ];
        let matchers = build_module_matchers(Some(&rules)).unwrap();

        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("alice".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(1, PrState::Merged, vec![file("src/comms/a.c", 1, 0)])],
        );

        let rows = build_module_rows(&pr_details, &matchers);
        let names: Vec<&str> = rows
            .iter()
            .filter_map(|r| r.module.as_ref().map(|m| m.module.as_str()))
            .collect();
        assert_eq!(names, vec!["Comms", "Util"]);
        let util = rows[1].module.as_ref().unwrap();
        assert!(util.no_activity);
        assert_eq!(util.prs, 0);
        assert_eq!(util.file_count, 0);
        assert_eq!(util.delivered.prs, 0);
        assert_eq!(util.delivered.lines.added, 0);
        assert_eq!(util.closed.prs, 0);
        assert!(!rows[0].module.as_ref().unwrap().no_activity);
    }

    #[test]
    fn no_activity_module_sorts_after_other_bucket() {
        let rules = vec![
            ModuleRule {
                name: "Comms".to_string(),
                patterns: vec!["src/comms/**".to_string()],
            },
            ModuleRule {
                name: "Util".to_string(),
                patterns: vec!["src/util/**".to_string()],
            },
        ];
        let matchers = build_module_matchers(Some(&rules)).unwrap();

        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("alice".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(1, PrState::Merged, vec![file("src/misc/util.c", 1, 0)])],
        );

        let rows = build_module_rows(&pr_details, &matchers);
        let names: Vec<&str> = rows
            .iter()
            .filter_map(|r| r.module.as_ref().map(|m| m.module.as_str()))
            .collect();
        // "src/misc/util.c" matches neither configured rule, so it falls
        // into "(other)"; both "Comms" and "Util" matched zero files and
        // are pre-seeded as trailing no-activity rows, in config order.
        assert_eq!(names, vec!["(other)", "Comms", "Util"]);
    }

    #[test]
    fn all_configured_modules_with_activity_yields_no_pre_seeded_rows() {
        let rules = vec![ModuleRule {
            name: "Comms".to_string(),
            patterns: vec!["src/comms/**".to_string()],
        }];
        let matchers = build_module_matchers(Some(&rules)).unwrap();

        let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        pr_details.entry("alice".to_string()).or_default().insert(
            "eve".to_string(),
            vec![pr(1, PrState::Merged, vec![file("src/comms/a.c", 1, 0)])],
        );

        let rows = build_module_rows(&pr_details, &matchers);
        assert_eq!(rows.len(), 1);
        assert!(!rows[0].module.as_ref().unwrap().no_activity);
    }
}
