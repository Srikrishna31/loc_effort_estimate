use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    Table,
    Csv,
    Json,
    Xlsx,
    Markdown,
    Html,
}

/// Calculate lines-of-code changed from merged Bitbucket Cloud PRs, for a given
/// list of users across a given list of repos.
///
/// Auth: set BB_API_TOKEN in the environment. The token is sent as a Bearer
/// token (scope needed: `pullrequest`, read-only).
///
/// Usage:
///   export BB_API_TOKEN=xxxxx
///   bb_loc_report --config report_settings.yaml --output csv
///
///   # resolve usernames to UUIDs for report_settings.yaml (needs 'account' scope)
///   bb_loc_report --config report_settings.yaml --list-members --filter bhargav
///
///   # export to Excel
///   bb_loc_report --config report_settings.yaml --output xlsx --outfile report.xlsx
#[derive(Debug, Parser)]
#[command(author, version, about, long_about = None, verbatim_doc_comment)]
pub struct Args {
    #[arg(long, default_value = "report_settings.yaml")]
    pub config: String,

    /// ISO date, overrides config
    #[arg(long)]
    pub since: Option<String>,

    /// ISO date, overrides config
    #[arg(long)]
    pub until: Option<String>,

    #[arg(long, value_enum, default_value = "table")]
    pub output: OutputFormat,

    /// write output to this file (required for --output xlsx)
    #[arg(long)]
    pub outfile: Option<String>,

    /// path to a JSON cache file for PR diffstats
    #[arg(long)]
    pub cache: Option<String>,

    /// list workspace members (display_name + uuid) and exit; requires the
    /// 'account' scope on BB_API_TOKEN
    #[arg(long)]
    pub list_members: bool,

    /// with --list-members, only show members whose display_name or
    /// username contains this substring (case-insensitive)
    #[arg(long)]
    pub filter: Option<String>,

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

    /// add charts (lines added/removed, PR split, contribution share,
    /// new-vs-modified, avg lines/PR) to --output xlsx's Delivered sheet or
    /// --output html's report; off by default since charts increase file
    /// size and generation time
    #[arg(long)]
    pub charts: bool,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use clap::Parser;

    #[test]
    fn defaults_match_python_argparse_defaults() {
        let args = Args::parse_from(["bb_loc_report"]);
        assert_eq!(args.config, "report_settings.yaml");
        assert_eq!(args.output, OutputFormat::Table);
        assert_eq!(args.since, None);
        assert_eq!(args.until, None);
        assert_eq!(args.outfile, None);
        assert_eq!(args.cache, None);
        assert!(!args.list_members);
        assert_eq!(args.filter, None);
        assert!(args.exclude.is_empty());
        assert!(args.test_pattern.is_empty());
        assert!(!args.file_details);
        assert!(!args.line_stats);
        assert!(!args.charts);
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
            "--output",
            "xlsx",
            "--outfile",
            "report.xlsx",
            "--cache",
            "cache.json",
        ]);
        assert_eq!(args.config, "custom.yaml");
        assert_eq!(args.since.as_deref(), Some("2026-01-01"));
        assert_eq!(args.until.as_deref(), Some("2026-06-30"));
        assert_eq!(args.output, OutputFormat::Xlsx);
        assert_eq!(args.outfile.as_deref(), Some("report.xlsx"));
        assert_eq!(args.cache.as_deref(), Some("cache.json"));
    }

    #[test]
    fn parses_list_members_and_filter() {
        let args = Args::parse_from(["bb_loc_report", "--list-members", "--filter", "bhargav"]);
        assert!(args.list_members);
        assert_eq!(args.filter.as_deref(), Some("bhargav"));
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
            args.exclude,
            vec!["BUILD".to_string(), "*.generated.go".to_string()]
        );
        assert!(args.file_details);
        assert!(args.line_stats);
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
            args.test_pattern,
            vec!["*_itest.py".to_string(), "fixtures/**".to_string()]
        );
    }

    #[test]
    fn parses_charts_flag() {
        let args = Args::parse_from(["bb_loc_report", "--charts"]);
        assert!(args.charts);
    }

    #[test]
    fn rejects_unknown_output_format() {
        let result = Args::try_parse_from(["bb_loc_report", "--output", "yaml"]);
        assert!(result.is_err());
    }

    #[test]
    fn all_output_format_values_are_accepted() {
        for (flag, expected) in [
            ("table", OutputFormat::Table),
            ("csv", OutputFormat::Csv),
            ("json", OutputFormat::Json),
            ("xlsx", OutputFormat::Xlsx),
            ("markdown", OutputFormat::Markdown),
            ("html", OutputFormat::Html),
        ] {
            let args = Args::parse_from(["bb_loc_report", "--output", flag]);
            assert_eq!(args.output, expected);
        }
    }
}
