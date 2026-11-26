//! `--weighted-loc-detail <path>`: dumps the full per-PR `--weighted-loc`
//! scoring detail (evidence list, raw `by_category`/`by_artifact` maps, raw
//! counts, completeness/limitations, comparison identity) as a JSON sidecar
//! file -- the deepest level of `--weighted-loc` output, for the Phase 13
//! calibration pilot's manual-inspection workflow. Distinct from
//! `Row::weighted_loc_breakdown` (a flattened, legend-documented rollup
//! surfaced in the XLSX/HTML report itself): this is always JSON regardless
//! of `--outfile`'s own format, and is written in addition to it, not
//! instead of it.
use crate::stats::PrDetail;
use crate::weighted_loc::WeightedLocSummary;
use anyhow::{Context, Result};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize)]
struct WeightedLocDetailRecord<'a> {
    user: &'a str,
    repo: &'a str,
    pr_id: u64,
    title: &'a str,
    state: &'static str,
    url: &'a str,
    weighted_loc: &'a WeightedLocSummary,
}

/// Collect one record per PR with a `weighted_loc` summary (PRs scored
/// "unavailable", i.e. `None`, are skipped -- there's no evidence to dump)
/// and write them as pretty-printed JSON, sorted by repo then PR id for a
/// deterministic diff-friendly file rather than `HashMap` iteration order.
pub(crate) fn write_weighted_loc_detail(
    path: &str,
    uuid_to_name: &HashMap<String, String>,
    pr_details: &HashMap<String, HashMap<String, Vec<PrDetail>>>,
) -> Result<usize> {
    let mut records = Vec::new();
    for (uuid, per_repo) in pr_details {
        let user = uuid_to_name.get(uuid).map(String::as_str).unwrap_or(uuid);
        for (repo, prs) in per_repo {
            for pr in prs {
                let Some(weighted_loc) = pr.weighted_loc.as_ref() else {
                    continue;
                };
                records.push(WeightedLocDetailRecord {
                    user,
                    repo: repo.as_str(),
                    pr_id: pr.id,
                    title: &pr.title,
                    state: pr.state.as_str(),
                    url: &pr.url,
                    weighted_loc,
                });
            }
        }
    }

    records.sort_by(|a, b| (a.repo, a.pr_id).cmp(&(b.repo, b.pr_id)));
    let count = records.len();

    let json = serde_json::to_string_pretty(&records)
        .context("serializing --weighted-loc-detail output")?;
    std::fs::write(path, json)
        .with_context(|| format!("writing --weighted-loc-detail file '{path}'"))?;
    Ok(count)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::weighted_loc::{
        BaselineScope, ComparisonIdentity, ComparisonMode, ExcludedCounts, InputCompleteness,
        RawCounts, ScoringMetadata, ScoringProvenance, ScoringResult,
    };

    fn sample_weighted_loc_summary() -> WeightedLocSummary {
        WeightedLocSummary {
            result: ScoringResult {
                added_points: 12.5,
                removed_points: 1.0,
                by_category: HashMap::new(),
                by_artifact: Default::default(),
                raw_grid: HashMap::new(),
                raw_grid_by_shape: HashMap::new(),
                neutral_content_grid: HashMap::new(),
                per_file: HashMap::new(),
            },
            provenance: ScoringProvenance {
                evidence: Vec::new(),
                diff_fingerprint: None,
                comparison: ComparisonIdentity {
                    source_commit_hash: "src123".to_string(),
                    dest_commit_hash: "dst456".to_string(),
                    mode: ComparisonMode::DirectDiff,
                },
                algorithm_version: 1,
                config_fingerprint: 0,
            },
            metadata: ScoringMetadata {
                raw_counts: RawCounts::default(),
                moved_lines: 0,
                moved_lines_cross_pr: 0,
                copied_lines: 0,
                pr_touched_lines: 0,
                baseline_scope: BaselineScope::default(),
                completeness: InputCompleteness::default(),
                excluded_counts: ExcludedCounts::default(),
                limitations: Vec::new(),
                unresolved_spans: Vec::new(),
                block_content_ratios: Vec::new(),
            },
        }
    }

    fn pr(id: u64, weighted_loc: Option<WeightedLocSummary>) -> PrDetail {
        PrDetail {
            id,
            title: format!("PR {id}"),
            merged_on: "2024-01-01".to_string(),
            created_on: "2024-01-01".to_string(),
            state: crate::pr_state::PrState::Merged,
            dest_commit_hash: "abc123".to_string(),
            source_commit_hash: "src123".to_string(),
            url: format!("https://example.test/pr/{id}"),
            total: crate::stats::LineDelta::default(),
            new: crate::stats::LineDelta::default(),
            modified: crate::stats::LineDelta::default(),
            test: crate::stats::LineDelta::default(),
            production: crate::stats::LineDelta::default(),
            files: Vec::new(),
            line_stats: None,
            weighted_loc,
        }
    }

    #[test]
    fn writes_only_prs_with_a_weighted_loc_summary() {
        let mut uuid_to_name = HashMap::new();
        uuid_to_name.insert("uuid-1".to_string(), "Alice".to_string());

        let mut per_repo = HashMap::new();
        per_repo.insert(
            "repo-a".to_string(),
            vec![pr(201, Some(sample_weighted_loc_summary())), pr(202, None)],
        );
        let mut pr_details = HashMap::new();
        pr_details.insert("uuid-1".to_string(), per_repo);

        let dir = std::env::temp_dir().join(format!(
            "bb_loc_report_weighted_loc_detail_test_{}",
            std::process::id()
        ));
        let path = dir.with_extension("json");
        let count = write_weighted_loc_detail(
            path.to_str().expect("path is valid utf-8"),
            &uuid_to_name,
            &pr_details,
        )
        .expect("write should succeed");
        assert_eq!(count, 1);

        let contents = std::fs::read_to_string(&path).expect("file should exist");
        std::fs::remove_file(&path).ok();
        assert!(contents.contains("\"pr_id\": 201"));
        assert!(!contents.contains("\"pr_id\": 202"));
        assert!(contents.contains("\"user\": \"Alice\""));
        assert!(contents.contains("\"evidence\""));
    }
}
