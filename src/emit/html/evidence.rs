//! Scan evidence for modern HTML. Source text is only attached on request.
use crate::bitbucket::BitbucketClient;
use crate::filters::ExcludeMatcher;
use crate::stats::PrDetail;
use crate::weighted_loc::{Bucket, EffortWeights};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::mpsc;
use threadpool::ThreadPool;

mod source;

#[derive(Debug, Serialize)]
pub(crate) struct PrEvidence<'a> {
    repo: &'a str,
    pr_id: u64,
    files: BTreeMap<&'a str, Vec<ScoredRange>>,
    #[serde(skip)]
    paths: Vec<&'a str>,
    #[serde(skip)]
    fingerprint: Option<&'a str>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    source: BTreeMap<String, source::FileDiff>,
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
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    whole_file_move: bool,
}

pub(crate) fn collect<'a>(
    details: &'a HashMap<String, HashMap<String, Vec<PrDetail>>>,
    weights: &EffortWeights,
    include_source: bool,
) -> Vec<PrEvidence<'a>> {
    let mut output = Vec::new();
    for repos in details.values() {
        for (repo, prs) in repos {
            for pr in prs {
                let Some(scoring) = &pr.weighted_loc else {
                    continue;
                };
                let paths: HashSet<&str> = pr.files.iter().map(|f| f.path.as_str()).collect();
                let renamed: HashSet<&str> = pr
                    .files
                    .iter()
                    .filter(|file| file.old_path.is_some())
                    .map(|file| file.path.as_str())
                    .collect();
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
                        // The scorer's rename-with-edits pass records one
                        // whole-file envelope for the untouched content.
                        // Don't allocate it to a coincident changed range.
                        whole_file_move: evidence.bucket == Bucket::Move
                            && start == 1
                            && renamed.contains(evidence.path.as_str())
                            && evidence.edit_fraction == Some(0.0),
                    });
                }
                if !files.is_empty() || (include_source && !paths.is_empty()) {
                    for ranges in files.values_mut() {
                        ranges.sort_by_key(|r| (r.start, r.end));
                    }
                    output.push(PrEvidence {
                        repo,
                        pr_id: pr.id,
                        files,
                        paths: paths.into_iter().collect(),
                        fingerprint: scoring.provenance.diff_fingerprint.as_deref(),
                        source: BTreeMap::new(),
                    });
                }
            }
        }
    }
    output.sort_by_key(|pr| (pr.repo, pr.pr_id));
    output
}

pub(crate) fn attach_source(
    records: &mut [PrEvidence<'_>],
    client: &BitbucketClient,
    workspace: &str,
    tests: &ExcludeMatcher,
    pool: &ThreadPool,
) {
    let (tx, rx) = mpsc::channel();
    for (index, record) in records.iter().enumerate() {
        let Some(fingerprint) = record.fingerprint.map(str::to_owned) else {
            continue;
        };
        let client = client.clone();
        let workspace = workspace.to_owned();
        let repo = record.repo.to_owned();
        let pr_id = record.pr_id;
        let tx = tx.clone();
        pool.execute(move || {
            let result = client.fetch_pr_diff(&workspace, &repo, pr_id).map(|diff| {
                (crate::weighted_loc::diff_fingerprint(&diff) == fingerprint).then_some(diff)
            });
            let _ = tx.send((index, result));
        });
    }
    drop(tx);
    for (index, result) in rx {
        let record = &mut records[index];
        match result {
            Ok(Some(diff)) => {
                record.source = source::parse(&diff, &record.paths, tests);
            }
            Ok(None) => eprintln!(
                "WARNING: source omitted for {}/#{}: the diff differs from the scored version",
                record.repo, record.pr_id
            ),
            Err(error) => eprintln!(
                "WARNING: source omitted for {}/#{}: {error:#}",
                record.repo, record.pr_id
            ),
        }
    }
}
