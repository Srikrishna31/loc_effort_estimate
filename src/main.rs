mod bitbucket;
mod build_rows;
mod cache;
mod churn_stats;
mod cli;
mod comments;
mod config;
#[cfg(feature = "dashboard")]
mod dashboard;
mod database;
mod dateutil;
#[cfg(feature = "elm_codegen")]
mod elm_codegen;
mod emit;
mod fetch;
mod filters;
mod list_members;
mod loc_velocity_stats;
mod module_stats;
mod monthly_stats;
mod open_rows;
mod pr_state;
mod progress;
mod resolve_users;
mod row_builders;
mod rows;
mod scan;
mod stats;
mod summarize;
mod webtemplates;
mod weighted_loc;
mod weighted_loc_detail;

use anyhow::Result;
use bitbucket::BitbucketClient;
use build_rows::build_rows;
use clap::Parser;
use cli::Args;
use comments::CommentStyleTable;
use dateutil::to_utc_dt;
use filters::{
    ExcludeMatcher, build_module_matchers, resolve_dest_branch_patterns, resolve_exclude_patterns,
    resolve_test_file_patterns,
};
use module_stats::build_module_rows;
use open_rows::build_open_rows;
use progress::{format_duration, set_verbosity, status};
use resolve_users::resolve_users;
use scan::{scan_all_open_repos, scan_all_repos};
use stats::{PrDetail, RepoStats};
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use threadpool::ThreadPool;
use weighted_loc::{
    EffortWeights, WeightedLocConfig, apply_cross_pr_corrections, collect_cross_pr_spans,
    detect_cross_pr_moves, resolved_new_span_locators, run_copy_detect,
};

fn main() {
    if let Err(e) = run() {
        // The alternate format includes underlying causes (e.g. a TLS
        // failure or TCP reset underneath reqwest's send error).
        eprintln!("ERROR: {e:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let start = Instant::now();
    let args = Args::parse();
    set_verbosity(args.verbosity.quiet, args.verbosity.verbose);

    #[cfg(feature = "dashboard")]
    if let Some(cli::Command::Dashboard(dashboard_args)) = &args.command {
        return run_dashboard_server(dashboard_args);
    }

    #[cfg(feature = "elm_codegen")]
    if let Some(cli::Command::GenElmTypes) = &args.command {
        return elm_codegen::generate();
    }

    let fmt = match cli::resolve_output_format(args.output.outfile.as_deref()) {
        Ok(fmt) => fmt,
        Err(e) => {
            eprintln!("ERROR: {e}");
            std::process::exit(1);
        }
    };

    anyhow::ensure!(
        !args.features.embed_source
            || (fmt == cli::OutputFormat::Html && args.output.html_ui == cli::HtmlUi::Modern),
        "--embed-source requires a modern HTML outfile"
    );
    let config = config::load_config(&args.connection.config)?;

    let token = std::env::var("BB_API_TOKEN").ok();
    let Some(token) = token else {
        eprintln!("ERROR: set BB_API_TOKEN in the environment");
        std::process::exit(1);
    };

    let client = BitbucketClient::new(&token)?;

    if args.discovery.list_members {
        list_members::list_members(
            &client,
            &config.scope.workspace,
            args.discovery.filter.as_deref(),
        );
        return Ok(());
    }

    let since = to_utc_dt(
        args.filters
            .since
            .as_deref()
            .or(config.scope.since.as_deref()),
    )?;
    let until = to_utc_dt(
        args.filters
            .until
            .as_deref()
            .or(config.scope.until.as_deref()),
    )?;

    let exclude_patterns = resolve_exclude_patterns(
        config.filters.exclude_patterns.as_deref(),
        &args.filters.exclude,
    );
    let matcher = ExcludeMatcher::new(&exclude_patterns)?;
    let test_file_patterns = resolve_test_file_patterns(
        config.filters.test_file_patterns.as_deref(),
        &args.filters.test_pattern,
    );
    let test_matcher = ExcludeMatcher::new(&test_file_patterns)?;
    let dest_branch_patterns = resolve_dest_branch_patterns(
        config.filters.dest_branch_patterns.as_deref(),
        &args.filters.dest_branch,
    );
    let dest_branch_matcher = if dest_branch_patterns.is_empty() {
        None
    } else {
        Some(ExcludeMatcher::new(&dest_branch_patterns)?)
    };
    let comment_styles = CommentStyleTable::with_overrides(&config.output.comment_styles);

    let effort_weights = match config.output.effort_weights.clone() {
        Some(over) => over.apply_to(EffortWeights::default()),
        None => EffortWeights::default(),
    };
    let mut weighted_loc = WeightedLocConfig::new(args.features.weighted_loc, effort_weights)
        .map_err(|e| anyhow::anyhow!("config `effort_weights`: {e}"))?;
    weighted_loc.require_diff_fingerprint = args.features.embed_source;

    let (cache_path, legacy_cache_path) =
        cache::paths_for_config(std::path::Path::new(&args.connection.config))?;
    #[cfg(feature = "dashboard")]
    let dashboard_db = args.dashboard_db.as_deref();
    #[cfg(not(feature = "dashboard"))]
    let dashboard_db: Option<&str> = None;
    if dashboard_db.is_some() && args.features.weighted_loc {
        weighted_loc.require_diff_fingerprint = true;
    }
    // Both outputs use the same scan, but the dashboard snapshot always
    // keeps files, even when the requested CLI output is a summary.
    let modern_html = fmt == cli::OutputFormat::Html && args.output.html_ui == cli::HtmlUi::Modern;
    let standalone_file_rows =
        args.features.file_details || (modern_html && args.features.copy_detect);
    let collect_file_rows = standalone_file_rows || dashboard_db.is_some();
    let cache_options = match dashboard_db {
        Some(db) => database::options(db)?,
        None => database::path_options(&cache_path),
    };
    for output in [
        args.output.outfile.as_deref(),
        args.features.weighted_loc_detail.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        cache::reject_output_path(cache_options.get_filename(), std::path::Path::new(output))?;
    }

    let (mut uuid_to_name, mut raw_uuid_idents) = resolve_users(&client, &config)?;
    if uuid_to_name.is_empty() {
        eprintln!("ERROR: no users could be resolved, aborting");
        std::process::exit(1);
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let db_pool = runtime.block_on(database::connect(cache_options))?;
    let (mut checkpoint, mut cache) = runtime.block_on(async {
        database::migrate(&db_pool).await?;
        if dashboard_db.is_some() {
            cache::ScanCheckpoint::load(db_pool.clone(), &config.scope.workspace).await
        } else {
            cache::ScanCheckpoint::load_with_import(
                db_pool.clone(),
                &config.scope.workspace,
                &legacy_cache_path,
            )
            .await
        }
    })?;

    // results[uuid][repo] = RepoStats (merged + closed totals)
    let mut results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
    // pr_details[uuid][repo] = Vec<PrDetail>
    let mut pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();

    let tracked_uuids: Vec<String> = uuid_to_name.keys().cloned().collect();

    // One diffstat/diff-fetch worker pool shared across every repo in both
    // scan passes below -- including repos scanned concurrently via
    // --repo-concurrency -- so raising repo concurrency widens how many
    // repos run at once without multiplying total in-flight Bitbucket
    // requests (ROADMAP.md §4.2's "global shared pool" choice).
    let pool = ThreadPool::new(fetch::MAX_WORKERS);

    scan_all_repos(
        &client,
        &config.scope.workspace,
        &config.scope.repos,
        &tracked_uuids,
        &mut uuid_to_name,
        &mut raw_uuid_idents,
        since,
        until,
        &matcher,
        &test_matcher,
        dest_branch_matcher.as_ref(),
        &comment_styles,
        &mut cache,
        &mut results,
        &mut pr_details,
        args.features.line_stats,
        args.features.file_churn,
        &weighted_loc,
        &pool,
        args.connection.repo_concurrency,
        |cache| runtime.block_on(checkpoint.save(cache)),
        || {},
    )?;

    // Global, post-scan cross-PR move detection (opt-in --cross-pr-move-detect,
    // CROSS_PR_MOVE_DETECTION_PLAN.md step 5): must run after scan_all_repos
    // has filled in every PR's weighted_loc summary (UnresolvedSpans only
    // exist once scoring has happened) and before build_rows consumes
    // pr_details, since this mutates the matched PRs' WeightedLocSummary
    // totals in place. clap's `requires = "weighted_loc"` on the CLI flag
    // means this is unreachable without --weighted-loc also being set;
    // never runs over the open-PR scan (that pass never scores weighted-loc
    // at all, see weighted_loc/mod.rs's module doc).
    let mut resolved_by_cross_pr_move = HashSet::new();
    if args.features.cross_pr_move_detect {
        let spans = collect_cross_pr_spans(&pr_details);
        let outcomes = detect_cross_pr_moves(
            &spans,
            &weighted_loc.weights.cross_pr_move,
            &weighted_loc.weights,
        );
        resolved_by_cross_pr_move = resolved_new_span_locators(&spans, &outcomes);
        apply_cross_pr_corrections(&mut pr_details, &spans, &outcomes, &weighted_loc.weights);
    }

    // Global, post-scan copy-from-untouched-code detection (opt-in
    // --copy-detect, COPY_FROM_UNTOUCHED_CODE_DETECTION_PLAN.md step 7):
    // must run after the cross-PR-move block above so a span already
    // resolved as a cross-PR move (`resolved_by_cross_pr_move`) is never
    // also evaluated for copy-detection -- the plan's documented
    // ordering requirement. Same `requires = "weighted_loc"` CLI
    // guarantee as cross-pr-move-detect above.
    if args.features.copy_detect {
        run_copy_detect(
            &client,
            &config.scope.workspace,
            &mut pr_details,
            &matcher,
            &weighted_loc.weights,
            &pool,
            &mut cache,
            &resolved_by_cross_pr_move,
        );
        runtime.block_on(checkpoint.save(&cache))?;
    }

    // Any UUID with zero matching merged PRs never got a display_name from
    // an author object. Try one best-effort lookup (needs the 'account'
    // scope); if that fails too, fall back to showing the UUID as-is.
    for uuid in raw_uuid_idents.iter().cloned().collect::<Vec<_>>() {
        if let Ok(acct) = client.resolve_user(&uuid) {
            let name = acct
                .get("display_name")
                .and_then(|v| v.as_str())
                .unwrap_or(&uuid)
                .to_string();
            uuid_to_name.insert(uuid, name);
        }
    }

    let mut rows = build_rows(
        &uuid_to_name,
        &results,
        &mut pr_details,
        collect_file_rows,
        args.features.line_stats,
        args.features.weighted_loc,
    );

    if let Some(path) = args.features.weighted_loc_detail.as_deref() {
        if !args.features.weighted_loc {
            eprintln!(
                "WARNING: --weighted-loc-detail has no effect without --weighted-loc (nothing to dump)"
            );
        }
        let count =
            weighted_loc_detail::write_weighted_loc_detail(path, &uuid_to_name, &pr_details)?;
        status(&format!(
            "Weighted-LOC detail: wrote {count} PR record(s) to {path}"
        ));
    }

    if !args.features.no_module_summary {
        let module_matchers = build_module_matchers(config.output.modules.as_deref())?;
        rows.extend(build_module_rows(&pr_details, &module_matchers));
    }

    let mut trend_open_pr_details: Option<HashMap<String, HashMap<String, Vec<PrDetail>>>> = None;
    if !args.features.no_open_prs {
        // A wholly separate scan pass/maps from the merged+closed one
        // above, so the Report/Delivered/Module Summary sections above
        // are completely unaffected either way.
        let mut open_results: HashMap<String, HashMap<String, RepoStats>> = HashMap::new();
        let mut open_pr_details: HashMap<String, HashMap<String, Vec<PrDetail>>> = HashMap::new();
        // Open diffs can change between runs, and can later become merged
        // PRs. Keep them out of the finished-PR checkpoint.
        let mut open_cache = cache::Cache::new();

        scan_all_open_repos(
            &client,
            &config.scope.workspace,
            &config.scope.repos,
            &tracked_uuids,
            &mut uuid_to_name,
            &mut raw_uuid_idents,
            since,
            until,
            &matcher,
            &test_matcher,
            dest_branch_matcher.as_ref(),
            &comment_styles,
            &mut open_cache,
            &mut open_results,
            &mut open_pr_details,
            args.features.line_stats,
            &pool,
            args.connection.repo_concurrency,
            |_| Ok(()),
            || {},
        )?;

        rows.extend(build_open_rows(
            &uuid_to_name,
            &open_results,
            &mut open_pr_details,
            collect_file_rows,
        ));
        trend_open_pr_details = Some(open_pr_details);
    }

    rows.extend(monthly_stats::build_monthly_trend_rows(
        &pr_details,
        trend_open_pr_details.as_ref(),
        since,
        until,
    ));

    rows.extend(loc_velocity_stats::build_loc_velocity_rows(
        &pr_details,
        trend_open_pr_details.as_ref(),
        &uuid_to_name,
        args.output.bucket,
    ));

    if args.features.file_churn {
        rows.extend(churn_stats::build_churn_file_rows(
            &pr_details,
            &uuid_to_name,
            args.features.weighted_loc,
        ));
    }

    let xlsx_copies = fmt == cli::OutputFormat::Xlsx && args.features.copy_detect;
    let mut file_evidence = ((((modern_html || dashboard_db.is_some()) && collect_file_rows)
        || xlsx_copies)
        && args.features.weighted_loc)
        .then(|| {
            emit::evidence::collect(
                &pr_details,
                &weighted_loc.weights,
                args.features.embed_source,
                &config.scope.workspace,
            )
        });

    #[cfg(feature = "dashboard")]
    if let Some(db) = dashboard_db {
        let count = runtime.block_on(dashboard::sync::publish_scan(
            &db_pool,
            &config.scope.workspace,
            &rows,
            &weighted_loc.weights,
            dashboard::sync::ReportScope {
                repos: &config.scope.repos,
                since,
                until,
                includes_open: !args.features.no_open_prs,
            },
            dashboard::sync::ReportEvidence {
                files: file_evidence
                    .as_ref()
                    .map(serde_json::to_value)
                    .transpose()?,
                review_inputs: if args.features.weighted_loc {
                    emit::evidence::review_inputs(&pr_details, &test_matcher)
                } else {
                    Vec::new()
                },
            },
        ))?;
        status(&format!("Dashboard: wrote {count} PR row(s) to {db}"));
    }

    if collect_file_rows && !standalone_file_rows {
        rows.retain(|row| {
            !matches!(
                row.identity.row_type,
                rows::RowType::File | rows::RowType::OpenFile
            )
        });
        if !xlsx_copies {
            file_evidence = None;
        }
    }

    // CLI source embedding is for the explicit outfile, not the shared
    // dashboard snapshot. Publish ranges above before attaching source.
    if let Some(evidence) = &mut file_evidence
        && args.features.embed_source
    {
        status("Fetching matching diff source for the HTML report ...");
        emit::evidence::attach_source(
            evidence,
            &client,
            &config.scope.workspace,
            &test_matcher,
            &pool,
        );
    }

    status(&format!(
        "Total time: {}",
        format_duration(start.elapsed().as_secs_f64())
    ));

    emit::emit(
        &rows,
        fmt,
        args.output.outfile.as_deref(),
        args.output.charts,
        args.output.html_ui,
        &weighted_loc.weights,
        file_evidence.as_deref(),
    )?;
    Ok(())
}

/// `bb_loc_report dashboard ...`: loads the same config a normal scan
/// would, then hands off to the `axum` server (`dashboard::server::serve`)
/// on a multithreaded Tokio runtime. `BB_API_TOKEN` is
/// required up front (not just lazily on the first `POST /api/scan`)
/// since a server that can never honor "Refresh" isn't worth starting.
/// `DASHBOARD_API_TOKEN` optionally gates the PR feed and report snapshot.
///
/// The `BitbucketClient` (wrapping a `reqwest::blocking::Client`) is
/// built here, *before* the Tokio runtime exists -- `reqwest::blocking`
/// refuses (panics, in debug builds) to construct or drive a client from
/// a thread that already has a Tokio runtime entered, so `serve()` must
/// receive an already-built client rather than building one itself.
#[cfg(feature = "dashboard")]
fn run_dashboard_server(args: &cli::DashboardArgs) -> Result<()> {
    let config = config::load_config(&args.config)?;
    let database_url = &args.db;

    let token = std::env::var("BB_API_TOKEN").ok();
    let Some(token) = token else {
        eprintln!("ERROR: set BB_API_TOKEN in the environment");
        std::process::exit(1);
    };
    let client = BitbucketClient::new(&token)?;
    let api_token = std::env::var("DASHBOARD_API_TOKEN").ok();

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(dashboard::server::serve(
        &args.bind,
        database_url,
        config,
        &args.config,
        client,
        api_token,
        args.report,
        args.scan_interval_mins,
    ))
}
