//! Scan evidence for modern HTML. Source text is only attached on request.
use crate::bitbucket::BitbucketClient;
use crate::filters::ExcludeMatcher;
use crate::stats::PrDetail;
use crate::weighted_loc::{Bucket, COPY_INCOMPLETE, CopySource, EffortWeights, SpanOrigin, TokenKind};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::mpsc;
use threadpool::ThreadPool;

pub(crate) mod source;

/// Exact input and allowlist for on-demand line review in a hosted snapshot.
/// File classification must come from the original scan, not today's config.
#[cfg(feature = "dashboard")]
#[derive(Debug, Serialize, serde::Deserialize)]
pub(crate) struct ReviewInput {
    pub(crate) repo: String,
    pub(crate) pr_id: u64,
    pub(crate) fingerprint: String,
    pub(crate) source_commit_hash: String,
    pub(crate) dest_commit_hash: String,
    pub(crate) files: BTreeMap<String, bool>,
}

#[cfg(feature = "dashboard")]
pub(crate) fn review_inputs(
    details: &HashMap<String, HashMap<String, Vec<PrDetail>>>,
    tests: &ExcludeMatcher,
) -> Vec<ReviewInput> {
    let mut inputs: Vec<_> = details
        .values()
        .flat_map(|repos| repos.iter())
        .flat_map(|(repo, prs)| prs.iter().map(move |pr| (repo, pr)))
        .filter_map(|(repo, pr)| {
            let fingerprint = pr
                .weighted_loc
                .as_ref()?
                .provenance
                .diff_fingerprint
                .clone()?;
            if pr.files.is_empty() {
                return None;
            }
            Some(ReviewInput {
                repo: repo.clone(),
                pr_id: pr.id,
                fingerprint,
                source_commit_hash: pr.source_commit_hash.clone(),
                dest_commit_hash: pr.dest_commit_hash.clone(),
                files: pr
                    .files
                    .iter()
                    .map(|file| (file.path.clone(), tests.is_test_file(&file.path)))
                    .collect(),
            })
        })
        .collect();
    inputs.sort_by(|a, b| (&a.repo, a.pr_id).cmp(&(&b.repo, b.pr_id)));
    inputs
}

#[derive(Debug, Serialize)]
pub(crate) struct PrEvidence<'a> {
    pub(crate) repo: &'a str,
    pub(crate) pr_id: u64,
    pub(crate) files: BTreeMap<&'a str, Vec<ScoredRange<'a>>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    removals: BTreeMap<&'a str, BTreeMap<u64, Vec<RemovalShare>>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    justifications: BTreeMap<&'a str, crate::weighted_loc::JustificationTotals>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) copy_warnings: Vec<&'a str>,
    #[serde(skip)]
    paths: Vec<&'a str>,
    #[serde(skip)]
    fingerprint: Option<&'a str>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    source: BTreeMap<String, source::FileDiff>,
}

#[derive(Debug, Serialize)]
struct RemovalShare {
    line_tokens: usize,
    range_tokens: usize,
    range_points: f64,
}

#[derive(Debug, Serialize)]
pub(crate) struct ScoredRange<'a> {
    pub(crate) start: u64,
    pub(crate) end: u64,
    bucket: Bucket,
    size_units: f64,
    weight: f64,
    complexity: f64,
    points: f64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    whole_file_move: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    move_weight_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    moved_from: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) copy_sources: Vec<CopySourceLink<'a>>,
}

#[derive(Debug, Serialize)]
pub(crate) struct CopySourceLink<'a> {
    #[serde(flatten)]
    pub(crate) source: &'a CopySource,
    pub(crate) url: String,
}

fn copy_source_url(workspace: &str, repo: &str, source: &CopySource) -> String {
    let segments = [workspace, repo, "src", &source.commit]
        .into_iter()
        .chain(source.path.split('/'))
        .map(urlencoding::encode)
        .collect::<Vec<_>>()
        .join("/");
    format!(
        "https://bitbucket.org/{segments}#lines-{}",
        source.line_range.0
    )
}

pub(crate) fn collect<'a>(
    details: &'a HashMap<String, HashMap<String, Vec<PrDetail>>>,
    weights: &EffortWeights,
    include_source: bool,
    workspace: &str,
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
                let mut files: BTreeMap<&str, Vec<ScoredRange<'_>>> = BTreeMap::new();
                let copy_warnings: Vec<_> = scoring
                    .metadata
                    .limitations
                    .iter()
                    .filter(|message| message.starts_with(COPY_INCOMPLETE))
                    .map(String::as_str)
                    .collect();
                for evidence in &scoring.provenance.evidence {
                    if !paths.contains(evidence.path.as_str()) {
                        continue;
                    }
                    let (start, end) = evidence.line_range;
                    let move_scale = evidence.move_weight_scale();
                    let weight = weights.buckets.weight(evidence.bucket) * move_scale;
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
                        move_weight_scale: (move_scale != 1.0).then_some(move_scale),
                        moved_from: evidence
                            .move_pairing
                            .as_ref()
                            .filter(|_| move_scale != 1.0)
                            .map(|pair| pair.other_path.as_str()),
                        copy_sources: evidence
                            .copy_sources
                            .iter()
                            .map(|source| CopySourceLink {
                                source,
                                url: copy_source_url(workspace, repo, source),
                            })
                            .collect(),
                    });
                }
                let mut removals: BTreeMap<&str, BTreeMap<u64, Vec<RemovalShare>>> =
                    BTreeMap::new();
                for span in &scoring.metadata.unresolved_spans {
                    if span.origin != SpanOrigin::Old
                        || span.charged_points <= 0.0
                        || !paths.contains(span.file_path.as_str())
                    {
                        continue;
                    }
                    // This is the scorer's substantive-token count for a
                    // pure deletion. Mixed edits already charge the new side.
                    let tokens = span.tokens.iter().filter(|t| t.kind != TokenKind::Structural);
                    let count = tokens.clone().count();
                    if count == 0 {
                        continue;
                    }
                    let mut line_counts = BTreeMap::<u64, usize>::new();
                    for token in tokens {
                        let number = span.line_range.0 + token.line_offset as u64;
                        if number <= span.line_range.1 {
                            *line_counts.entry(number).or_default() += 1;
                        }
                    }
                    let lines = removals.entry(&span.file_path).or_default();
                    for (number, line_tokens) in line_counts {
                        lines.entry(number).or_default().push(RemovalShare {
                            line_tokens,
                            range_tokens: count,
                            range_points: span.charged_points,
                        });
                    }
                }
                let justifications: BTreeMap<_, _> = scoring
                    .result
                    .per_file
                    .iter()
                    .filter_map(|(path, file)| {
                        let totals = file.by_artifact.justifications;
                        (totals.polyspace_lines > 0 || totals.ctc_lines > 0)
                            .then_some((path.as_str(), totals))
                    })
                    .collect();
                if !files.is_empty()
                    || (include_source && !paths.is_empty())
                    || !copy_warnings.is_empty()
                    || !removals.is_empty()
                    || !justifications.is_empty()
                {
                    for ranges in files.values_mut() {
                        ranges.sort_by_key(|r| (r.start, r.end));
                    }
                    output.push(PrEvidence {
                        repo,
                        pr_id: pr.id,
                        files,
                        removals,
                        justifications,
                        copy_warnings,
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
