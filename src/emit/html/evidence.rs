//! The small, source-text-free slice of scan evidence used by modern HTML.
use crate::stats::PrDetail;
use crate::weighted_loc::{Bucket, EffortWeights};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Serialize)]
pub(crate) struct PrEvidence<'a> {
    repo: &'a str,
    pr_id: u64,
    files: BTreeMap<&'a str, Vec<ScoredRange>>,
}

#[derive(Debug, Serialize)]
struct ScoredRange {
    start: u64,
    end: u64,
    bucket: Bucket,
    size_units: f64,
    weight: f64,
    complexity: f64,
    points: f64,
}

pub(crate) fn collect<'a>(
    details: &'a HashMap<String, HashMap<String, Vec<PrDetail>>>,
    weights: &EffortWeights,
) -> Vec<PrEvidence<'a>> {
    let mut output = Vec::new();
    for repos in details.values() {
        for (repo, prs) in repos {
            for pr in prs {
                let Some(scoring) = &pr.weighted_loc else {
                    continue;
                };
                let paths: HashSet<&str> = pr.files.iter().map(|f| f.path.as_str()).collect();
                let mut files: BTreeMap<&str, Vec<ScoredRange>> = BTreeMap::new();
                for evidence in &scoring.provenance.evidence {
                    if !paths.contains(evidence.path.as_str()) {
                        continue;
                    }
                    let (start, end) = evidence.line_range;
                    let weight = weights.buckets.weight(evidence.bucket);
                    files.entry(&evidence.path).or_default().push(ScoredRange {
                        start,
                        end,
                        bucket: evidence.bucket,
                        size_units: evidence.size_units,
                        weight,
                        complexity: evidence.complexity_multiplier,
                        points: evidence.size_units * weight * evidence.complexity_multiplier,
                    });
                }
                if !files.is_empty() {
                    for ranges in files.values_mut() {
                        ranges.sort_by_key(|r| (r.start, r.end));
                    }
                    output.push(PrEvidence {
                        repo,
                        pr_id: pr.id,
                        files,
                    });
                }
            }
        }
    }
    output.sort_by_key(|pr| (pr.repo, pr.pr_id));
    output
}
