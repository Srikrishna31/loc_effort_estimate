use clap::Parser;
#[cfg(any(feature = "dashboard", feature = "elm_codegen"))]
use clap::Subcommand;
use std::fmt;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Table,
    Csv,
    Json,
    Xlsx,
    Markdown,
    Html,
}

impl OutputFormat {
    /// Map a file extension (as returned by `Path::extension`, without the
    /// leading dot, already lowercased) to its output format. Returns `None`
    /// for an extension this tool doesn't know how to write.
    fn from_extension(ext: &str) -> Option<Self> {
        match ext {
            "csv" => Some(Self::Csv),
            "json" => Some(Self::Json),
            "xlsx" => Some(Self::Xlsx),
            "md" | "markdown" => Some(Self::Markdown),
            "html" | "htm" => Some(Self::Html),
            "txt" | "text" => Some(Self::Table),
            _ => None,
        }
    }
}

impl fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Table => "table",
            Self::Csv => "csv",
            Self::Json => "json",
            Self::Xlsx => "xlsx",
            Self::Markdown => "markdown",
            Self::Html => "html",
        };
        write!(f, "{name}")
    }
}

/// Which user interface an `.html`/`.htm` outfile renders (see
/// MODERN_HTML_UI_PLAN.md). `Modern` is the multi-page app-style report
/// (`frontend/elm/src/ReportApp.elm`); `Legacy` is the original single-page
/// report (`frontend/elm/src/Main.elm`), kept for comparison. Ignored for
/// every other output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum HtmlUi {
    Modern,
    Legacy,
}

/// Resolve the output format from `--outfile`'s extension: no `--outfile`
/// defaults to the plain-text table on stdout; a recognized extension picks
/// that format; an unrecognized or missing extension is an error so a typo
/// never silently produces the wrong file shape.
pub fn resolve_output_format(outfile: Option<&str>) -> Result<OutputFormat, String> {
    let Some(path) = outfile else {
        return Ok(OutputFormat::Table);
    };

    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_lowercase);

    match ext {
        Some(ext) => OutputFormat::from_extension(&ext).ok_or_else(|| {
            format!(
                "unsupported --outfile extension '.{ext}' (expected one of: \
                 .csv, .json, .xlsx, .md/.markdown, .html/.htm, .txt)"
            )
        }),
        None => Err(format!(
            "--outfile '{path}' has no file extension, so the output format \
             can't be determined (expected one of: .csv, .json, .xlsx, \
             .md/.markdown, .html/.htm, .txt)"
        )),
    }
}

/// Calculate lines-of-code changed from merged Bitbucket Cloud PRs, for a given
/// list of users across a given list of repos.
///
/// Auth: set BB_API_TOKEN in the environment. The token is sent as a Bearer
/// token (scope needed: `pullrequest`, read-only).
///
/// The output format is deciphered from --outfile's extension (.csv, .json,
/// .xlsx, .md/.markdown, .html/.htm, .txt); with no --outfile, the plain
/// table format is printed to stdout.
///
/// Usage:
///   export BB_API_TOKEN=xxxxx
///   bb_loc_report --config report_settings.yaml --outfile report.csv
///
///   # resolve usernames to UUIDs for report_settings.yaml (needs 'account' scope)
///   bb_loc_report --config report_settings.yaml --list-members --filter bhargav
///
///   # export to Excel
///   bb_loc_report --config report_settings.yaml --outfile report.xlsx
#[derive(Debug, Parser)]
#[command(author, version, about, long_about = None, verbatim_doc_comment)]
pub struct Args {
    /// (requires building with `--features dashboard`) run the read-only
    /// dashboard HTTP server instead of a one-shot scan+report; see
    /// DASHBOARD_DESIGN.md. With no subcommand, every flag below behaves
    /// exactly as before (the normal report run)
    #[cfg(any(feature = "dashboard", feature = "elm_codegen"))]
    #[command(subcommand)]
    pub command: Option<Command>,

    #[command(flatten)]
    pub connection: ConnectionArgs,

    #[command(flatten)]
    pub filters: FilterArgs,

    #[command(flatten)]
    pub output: OutputArgs,

    #[command(flatten)]
    pub features: FeatureFlags,

    #[command(flatten)]
    pub discovery: DiscoveryArgs,

    #[command(flatten)]
    pub verbosity: VerbosityArgs,

    /// (requires building with `--features dashboard`) also write every
    /// scanned PR/open-PR row into this SQLite dashboard database (created
    /// if absent), alongside the normal --outfile report; see
    /// DASHBOARD_DESIGN.md. A plain file path (e.g. "dashboard.sqlite") or
    /// a full sqlx connection URL (e.g. "sqlite://dashboard.sqlite?mode=rwc").
    /// This database also stores the scan cache instead of the standalone cache
    #[cfg(feature = "dashboard")]
    #[arg(long)]
    pub dashboard_db: Option<String>,
}

/// Config file path and repo scan concurrency --
/// how this run talks to Bitbucket/disk, as opposed to what it fetches
/// or how it's shaped.
#[derive(Debug, clap::Args)]
pub struct ConnectionArgs {
    #[arg(long, default_value = "report_settings.yaml")]
    pub config: String,

    /// scan this many repos concurrently; default 1 (fully sequential,
    /// identical to every prior release). Diffstat/diff HTTP fetches
    /// always share one global worker pool across every repo regardless
    /// of this setting, so raising it widens how many repos may be
    /// in-flight at once without multiplying total concurrent Bitbucket
    /// requests -- see ROADMAP.md §4.2
    #[arg(long, default_value_t = 1)]
    pub repo_concurrency: usize,
}

/// Which PRs/files are in scope for this run -- date range plus
/// exclude/test/dest-branch glob overrides layered on top of config.
#[derive(Debug, clap::Args)]
pub struct FilterArgs {
    /// ISO date, overrides config
    #[arg(long)]
    pub since: Option<String>,

    /// ISO date, overrides config
    #[arg(long)]
    pub until: Option<String>,

    /// glob pattern of file paths to exclude from LOC totals (repeatable);
    /// added on top of exclude_patterns from config, which itself defaults
    /// to a built-in list of common build-system files
    #[arg(long)]
    pub exclude: Vec<String>,

    /// glob pattern of file paths to classify as test files (repeatable);
    /// added on top of test_file_patterns from config, which itself
    /// defaults to a built-in list of common test-naming/test-directory
    /// conventions
    #[arg(long = "test-pattern")]
    pub test_pattern: Vec<String>,

    /// glob pattern restricting matched PRs to those merged/declined into a
    /// matching destination branch (repeatable; e.g. "main" or
    /// "release/*"); added on top of dest_branch_patterns from config. No
    /// default: with neither given, every destination branch is matched
    /// (fully backward compatible)
    #[arg(long = "dest-branch")]
    pub dest_branch: Vec<String>,
}

/// Where/how the report is written -- outfile path, charts opt-in, and
/// the LOC-velocity bucket granularity.
#[derive(Debug, clap::Args)]
pub struct OutputArgs {
    /// write output to this file; its extension picks the format (.csv,
    /// .json, .xlsx, .md/.markdown, .html/.htm, .txt); with no --outfile,
    /// the plain table format is printed to stdout
    #[arg(long)]
    pub outfile: Option<String>,

    /// add charts (lines added/removed, PR split, contribution share,
    /// new-vs-modified, avg lines/PR) to an .xlsx outfile's Delivered sheet
    /// or a legacy .html report. Modern HTML always includes charts
    #[arg(long)]
    pub charts: bool,

    /// which UI an .html outfile uses: "modern" (multi-page report with
    /// sidebar navigation; always includes charts, so --charts has no
    /// effect on it) or "legacy" (the original single-page report). Has
    /// no effect on any other output format; defaults to "modern"
    #[arg(long, value_enum, default_value = "modern")]
    pub html_ui: HtmlUi,

    /// time-bucket granularity ("week" or "month") for the "LOC Velocity
    /// by User" pivot (see `loc_velocity_stats::build_loc_velocity_rows`)
    /// -- CLI parity with the dashboard's own `?bucket=week|month` toggle
    /// (§1.2). Has no effect on any other section/sheet; defaults to
    /// "month"
    #[arg(long, value_enum, default_value = "month")]
    pub bucket: crate::loc_velocity_stats::Bucket,
}

/// Which optional/opt-in sections this run computes: per-file details,
/// line-stats/file-churn/weighted-LOC classification, and the module-
/// summary/open-PRs opt-outs.
#[derive(Debug, clap::Args)]
pub struct FeatureFlags {
    /// include one row per changed file (path, status, lines added/removed)
    /// under each PR, in addition to the PR/subtotal/total rows
    #[arg(long)]
    pub file_details: bool,

    /// additionally classify added/removed lines as comment/source/blank
    /// (heuristic, per-file-extension) by fetching each PR's full diff;
    /// slower than the default diffstat-only totals (one extra API call
    /// per PR)
    #[arg(long)]
    pub line_stats: bool,

    /// add the "High-Churn Files" section (see
    /// `churn_stats::build_churn_file_rows`): one ranked row per changed
    /// file across every matched PR, with churn % = (lines added +
    /// removed) / pre-PR file size. Requires one extra API call per
    /// non-zero-churn file (fetching that file's pre-PR raw content) on
    /// top of the default diffstat fetch, so -- like --line-stats -- this
    /// is opt-in rather than on by default
    #[arg(long)]
    pub file_churn: bool,

    /// opt-in: fetch each matched PR's diff and compute a lexical/
    /// heuristic "Weighted Change Score" (see WEIGHTED_LOC_PLAN_UPDATED.md)
    /// instead of raw added/removed line counts -- NOT a calibrated
    /// effort-hours estimate. Requires one extra API call per PR (like
    /// --line-stats/--file-churn)
    #[arg(long)]
    pub weighted_loc: bool,

    /// Embed changed source lines and diff context in modern HTML.
    /// The resulting report contains source code; share it accordingly.
    #[arg(long, requires_all = ["weighted_loc", "file_details", "outfile"])]
    pub embed_source: bool,

    /// with --weighted-loc: write the full per-PR scoring detail (retained
    /// evidence list, by-category/by-artifact breakdown, raw counts,
    /// completeness/limitations, comparison identity) to this path as JSON
    /// -- the deepest level of --weighted-loc output, for the Phase 13
    /// calibration pilot's manual-inspection workflow. Always JSON
    /// regardless of this path's extension; written in addition to
    /// --outfile, not instead of it. Has no effect without --weighted-loc
    /// (nothing to dump)
    #[arg(long = "weighted-loc-detail")]
    pub weighted_loc_detail: Option<String>,

    /// with --weighted-loc: also run the global, post-scan cross-PR move
    /// detector (`CROSS_PR_MOVE_DETECTION_PLAN.md`) -- a block of code
    /// deleted in one PR and re-added near-verbatim in a *different* PR
    /// (same-repo or cross-repo) scores once as a move instead of
    /// double-counting as New in one PR and independently-removed in the
    /// other. Off by default (zero behavior change unless opted in);
    /// rejected at arg-parsing time without --weighted-loc, since there
    /// is nothing for it to run over
    #[arg(long = "cross-pr-move-detect", requires = "weighted_loc")]
    pub cross_pr_move_detect: bool,

    /// with --weighted-loc: also run the global, post-scan copy-from-
    /// untouched-code detector (`COPY_FROM_UNTOUCHED_CODE_DETECTION_PLAN.md`)
    /// -- near-verbatim `New`-origin content whose source still exists
    /// elsewhere in the repo tree, untouched by any PR's diff, scores at
    /// the reduced `bucket_copy` rate instead of full `bucket_new`. Runs
    /// after `--cross-pr-move-detect`'s own correction pass, if both are
    /// given, so a span already resolved as a cross-PR move is never
    /// double-evaluated for copy-detection too. Off by default (zero
    /// behavior change unless opted in); rejected at arg-parsing time
    /// without --weighted-loc, since there is nothing for it to run over
    #[arg(long = "copy-detect", requires = "weighted_loc")]
    pub copy_detect: bool,

    /// skip the "Module Summary" section/sheet even when `modules:` is
    /// configured; the module summary is built and rendered by default
    /// whenever `modules:` is present, so this is the opt-out
    #[arg(long)]
    pub no_module_summary: bool,

    /// skip scanning/rendering the "Open/WIP PRs" table (full diffstat for
    /// every tracked user's still-open pull requests, including drafts --
    /// Bitbucket reports a draft PR's state as OPEN too, so this table
    /// already counts them); fetched and shown by default, so this is the
    /// opt-out
    #[arg(long)]
    pub no_open_prs: bool,
}

/// `--list-members` lookup mode -- distinct from the normal scan, exits
/// right after printing.
#[derive(Debug, clap::Args)]
pub struct DiscoveryArgs {
    /// list workspace members (display_name + uuid) and exit; requires the
    /// 'account' scope on BB_API_TOKEN
    #[arg(long)]
    pub list_members: bool,

    /// with --list-members, only show members whose display_name or
    /// username contains this substring (case-insensitive)
    #[arg(long)]
    pub filter: Option<String>,
}

/// stderr verbosity -- mutually exclusive, independent of report content.
#[derive(Debug, clap::Args)]
pub struct VerbosityArgs {
    /// suppress progress/status output on stderr (fatal errors and
    /// warnings are still shown); the report itself (stdout, or --outfile)
    /// is unaffected either way
    #[arg(long, conflicts_with = "verbose")]
    pub quiet: bool,

    /// show extra detail on stderr beyond the default progress output
    /// (currently: per-PR fetch timing)
    #[arg(long, conflicts_with = "quiet")]
    pub verbose: bool,
}

#[cfg(any(feature = "dashboard", feature = "elm_codegen"))]
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Serve the editable PR Board, History, Trends, and last full-scan Report.
    ///
    /// Refresh from the Board to run a background scan. The Report can be
    /// downloaded as standalone HTML without starting a scan. Requires
    /// BB_API_TOKEN; DASHBOARD_API_TOKEN optionally protects the PR feed,
    /// report data, and download.
    #[cfg(feature = "dashboard")]
    Dashboard(DashboardArgs),
    /// (requires building with `--features elm_codegen`) regenerate
    /// `frontend/elm/src/Generated/Types.elm` from the Rust wire-format
    /// structs (`Row`/`WeightedLocBreakdown`/`EffortWeights`) via `elm_rs`,
    /// then exit -- a manual dev-time step
    /// (ELM_FRONTEND_IMPLEMENTATION_PLAN.md Phase 1 task 4), never run as
    /// part of a normal scan/report/dashboard build. The output is
    /// committed like the rest of the Phase 0 build output, not
    /// regenerated at `cargo build` time.
    #[cfg(feature = "elm_codegen")]
    GenElmTypes,
}

#[cfg(feature = "dashboard")]
#[derive(Debug, clap::Args)]
pub struct DashboardArgs {
    /// config for scanning and serving this workspace
    #[arg(long, default_value = "report_settings.yaml")]
    pub config: String,

    /// address:port to listen on; defaults to loopback-only so "local
    /// on-demand" doesn't accidentally become network-exposed before
    /// anyone's thought about auth (see DASHBOARD_DESIGN.md §11)
    #[arg(long, default_value = "127.0.0.1:8080")]
    pub bind: String,

    /// dashboard SQLite file or connection URL; created if missing
    #[arg(long, default_value = "dashboard.sqlite")]
    pub db: String,

    /// Scan on startup and every N minutes thereafter (0 for manual scans only).
    #[arg(long, default_value_t = 60)]
    pub scan_interval_mins: u32,

    #[command(flatten)]
    pub report: DashboardReportOptions,
}

#[cfg(feature = "dashboard")]
#[derive(Debug, Clone, Copy, Default, clap::Args)]
pub(crate) struct DashboardReportOptions {
    /// Classify source, comment, and blank lines by fetching PR diffs.
    #[arg(long)]
    pub(crate) line_stats: bool,

    /// Include High-churn files; fetches pre-PR file contents.
    #[arg(long)]
    pub(crate) file_churn: bool,

    /// Store changed source and diff context in the served and downloadable
    /// report. Only enable where every report reader may see the source.
    #[arg(long)]
    pub(crate) embed_source: bool,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use clap::Parser;

    #[cfg(feature = "dashboard")]
    #[test]
    fn dashboard_args_defaults() {
        let args = Args::parse_from(["bb_loc_report", "dashboard"]);
        let Some(Command::Dashboard(dashboard_args)) = args.command else {
            panic!("expected the `dashboard` subcommand to parse");
        };
        assert_eq!(dashboard_args.config, "report_settings.yaml");
        assert_eq!(dashboard_args.bind, "127.0.0.1:8080");
        assert_eq!(dashboard_args.db, "dashboard.sqlite");
        assert_eq!(dashboard_args.scan_interval_mins, 60);
    }

    #[test]
    fn defaults_match_python_argparse_defaults() {
        let args = Args::parse_from(["bb_loc_report"]);
        assert_eq!(args.connection.config, "report_settings.yaml");
        assert_eq!(args.filters.since, None);
        assert_eq!(args.filters.until, None);
        assert_eq!(args.output.outfile, None);
        assert!(!args.discovery.list_members);
        assert_eq!(args.discovery.filter, None);
        assert!(args.filters.exclude.is_empty());
        assert!(args.filters.test_pattern.is_empty());
        assert!(args.filters.dest_branch.is_empty());
        assert!(!args.features.file_details);
        assert!(!args.features.line_stats);
        assert!(!args.features.file_churn);
        assert!(!args.features.weighted_loc);
        assert!(!args.features.cross_pr_move_detect);
        assert!(!args.features.copy_detect);
        assert!(!args.output.charts);
        assert!(!args.features.no_module_summary);
        assert!(!args.features.no_open_prs);
        assert!(!args.verbosity.quiet);
        assert!(!args.verbosity.verbose);
        assert_eq!(args.connection.repo_concurrency, 1);
    }

    #[test]
    fn parses_repo_concurrency_flag() {
        let args = Args::parse_from(["bb_loc_report", "--repo-concurrency", "4"]);
        assert_eq!(args.connection.repo_concurrency, 4);
    }

    #[test]
    fn parses_all_long_flags() {
        let args = Args::parse_from([
            "bb_loc_report",
            "--config",
            "custom.yaml",
            "--since",
            "2026-01-01",
            "--until",
            "2026-06-30",
            "--outfile",
            "report.xlsx",
        ]);
        assert_eq!(args.connection.config, "custom.yaml");
        assert_eq!(args.filters.since.as_deref(), Some("2026-01-01"));
        assert_eq!(args.filters.until.as_deref(), Some("2026-06-30"));
        assert_eq!(args.output.outfile.as_deref(), Some("report.xlsx"));
    }

    #[test]
    fn does_not_accept_cache_flags() {
        for args in [vec!["--cache", "old.json"], vec!["--no-cache"]] {
            let err =
                Args::try_parse_from(std::iter::once("bb_loc_report").chain(args)).unwrap_err();
            assert_eq!(err.kind(), clap::error::ErrorKind::UnknownArgument);
        }
    }

    #[test]
    fn parses_list_members_and_filter() {
        let args = Args::parse_from(["bb_loc_report", "--list-members", "--filter", "bhargav"]);
        assert!(args.discovery.list_members);
        assert_eq!(args.discovery.filter.as_deref(), Some("bhargav"));
    }

    #[test]
    fn parses_repeated_exclude_and_file_details() {
        let args = Args::parse_from([
            "bb_loc_report",
            "--exclude",
            "BUILD",
            "--exclude",
            "*.generated.go",
            "--file-details",
            "--line-stats",
        ]);
        assert_eq!(
            args.filters.exclude,
            vec!["BUILD".to_string(), "*.generated.go".to_string()]
        );
        assert!(args.features.file_details);
        assert!(args.features.line_stats);
    }

    #[test]
    fn parses_weighted_loc_flag() {
        let args = Args::parse_from(["bb_loc_report", "--weighted-loc"]);
        assert!(args.features.weighted_loc);
    }

    #[test]
    fn weighted_loc_defaults_to_false_when_absent() {
        let args = Args::parse_from(["bb_loc_report"]);
        assert!(!args.features.weighted_loc);
    }

    #[test]
    fn parses_weighted_loc_detail_flag() {
        let args = Args::parse_from([
            "bb_loc_report",
            "--weighted-loc",
            "--weighted-loc-detail",
            "detail.json",
        ]);
        assert_eq!(
            args.features.weighted_loc_detail.as_deref(),
            Some("detail.json")
        );
    }

    #[test]
    fn weighted_loc_detail_defaults_to_none_when_absent() {
        let args = Args::parse_from(["bb_loc_report"]);
        assert!(args.features.weighted_loc_detail.is_none());
    }

    #[test]
    fn embedding_source_requires_weighted_html_file_details() {
        for missing in ["--weighted-loc", "--file-details", "--outfile"] {
            let mut args = vec!["bb_loc_report", "--embed-source"];
            args.extend(
                ["--weighted-loc", "--file-details"]
                    .into_iter()
                    .filter(|flag| *flag != missing),
            );
            if missing != "--outfile" {
                args.extend(["--outfile", "report.html"]);
            }
            assert!(
                Args::try_parse_from(args).is_err(),
                "accepted without {missing}"
            );
        }
        let args = Args::try_parse_from([
            "bb_loc_report",
            "--embed-source",
            "--weighted-loc",
            "--file-details",
            "--outfile",
            "report.html",
        ])
        .unwrap();
        assert!(args.features.embed_source);
    }

    #[test]
    fn parses_cross_pr_move_detect_flag_alongside_weighted_loc() {
        let args = Args::parse_from(["bb_loc_report", "--weighted-loc", "--cross-pr-move-detect"]);
        assert!(args.features.weighted_loc);
        assert!(args.features.cross_pr_move_detect);
    }

    #[test]
    fn cross_pr_move_detect_without_weighted_loc_is_rejected() {
        let result = Args::try_parse_from(["bb_loc_report", "--cross-pr-move-detect"]);
        assert!(result.is_err());
    }

    #[test]
    fn parses_copy_detect_flag_alongside_weighted_loc() {
        let args = Args::parse_from(["bb_loc_report", "--weighted-loc", "--copy-detect"]);
        assert!(args.features.weighted_loc);
        assert!(args.features.copy_detect);
    }

    #[test]
    fn copy_detect_without_weighted_loc_is_rejected() {
        let result = Args::try_parse_from(["bb_loc_report", "--copy-detect"]);
        assert!(result.is_err());
    }

    #[test]
    fn parses_repeated_test_pattern() {
        let args = Args::parse_from([
            "bb_loc_report",
            "--test-pattern",
            "*_itest.py",
            "--test-pattern",
            "fixtures/**",
        ]);
        assert_eq!(
            args.filters.test_pattern,
            vec!["*_itest.py".to_string(), "fixtures/**".to_string()]
        );
    }

    #[test]
    fn parses_charts_flag() {
        let args = Args::parse_from(["bb_loc_report", "--charts"]);
        assert!(args.output.charts);
    }

    #[test]
    fn html_ui_defaults_to_modern() {
        let args = Args::parse_from(["bb_loc_report"]);
        assert_eq!(args.output.html_ui, HtmlUi::Modern);
    }

    #[test]
    fn parses_html_ui_flag() {
        let args = Args::parse_from(["bb_loc_report", "--html-ui", "legacy"]);
        assert_eq!(args.output.html_ui, HtmlUi::Legacy);
        let args = Args::parse_from(["bb_loc_report", "--html-ui=modern"]);
        assert_eq!(args.output.html_ui, HtmlUi::Modern);
    }

    #[test]
    fn rejects_unknown_html_ui() {
        assert!(Args::try_parse_from(["bb_loc_report", "--html-ui", "fancy"]).is_err());
    }

    #[test]
    fn parses_no_module_summary_flag() {
        let args = Args::parse_from(["bb_loc_report", "--no-module-summary"]);
        assert!(args.features.no_module_summary);
    }

    #[test]
    fn parses_no_open_prs_flag() {
        let args = Args::parse_from(["bb_loc_report", "--no-open-prs"]);
        assert!(args.features.no_open_prs);
    }

    #[test]
    fn parses_repeated_dest_branch() {
        let args = Args::parse_from([
            "bb_loc_report",
            "--dest-branch",
            "main",
            "--dest-branch",
            "release/*",
        ]);
        assert_eq!(
            args.filters.dest_branch,
            vec!["main".to_string(), "release/*".to_string()]
        );
    }

    #[test]
    fn bucket_defaults_to_month() {
        let args = Args::parse_from(["bb_loc_report"]);
        assert_eq!(args.output.bucket, crate::loc_velocity_stats::Bucket::Month);
    }

    #[test]
    fn parses_bucket_flag() {
        let args = Args::parse_from(["bb_loc_report", "--bucket", "week"]);
        assert_eq!(args.output.bucket, crate::loc_velocity_stats::Bucket::Week);
    }

    #[test]
    fn parses_quiet_and_verbose_flags() {
        let args = Args::parse_from(["bb_loc_report", "--quiet"]);
        assert!(args.verbosity.quiet);
        assert!(!args.verbosity.verbose);

        let args = Args::parse_from(["bb_loc_report", "--verbose"]);
        assert!(!args.verbosity.quiet);
        assert!(args.verbosity.verbose);
    }

    #[test]
    fn quiet_and_verbose_are_mutually_exclusive() {
        let result = Args::try_parse_from(["bb_loc_report", "--quiet", "--verbose"]);
        assert!(result.is_err());
    }

    #[test]
    fn no_outfile_defaults_to_table() {
        assert_eq!(resolve_output_format(None).unwrap(), OutputFormat::Table);
    }

    #[test]
    fn every_known_extension_resolves_to_its_format() {
        for (path, expected) in [
            ("report.csv", OutputFormat::Csv),
            ("report.json", OutputFormat::Json),
            ("report.xlsx", OutputFormat::Xlsx),
            ("report.md", OutputFormat::Markdown),
            ("report.markdown", OutputFormat::Markdown),
            ("report.html", OutputFormat::Html),
            ("report.htm", OutputFormat::Html),
            ("report.txt", OutputFormat::Table),
            ("REPORT.CSV", OutputFormat::Csv),
            ("dir/with.dots/report.XLSX", OutputFormat::Xlsx),
        ] {
            assert_eq!(resolve_output_format(Some(path)).unwrap(), expected);
        }
    }

    #[test]
    fn rejects_unknown_extension() {
        let result = resolve_output_format(Some("report.yaml"));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("unsupported"));
    }

    #[test]
    fn rejects_outfile_with_no_extension() {
        let result = resolve_output_format(Some("report"));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("no file extension"));
    }
}
