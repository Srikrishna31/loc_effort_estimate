use crate::comments::CommentStyleOverride;
use crate::weighted_loc::{EffortWeights, EffortWeightsOverride};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    #[serde(flatten)]
    pub scope: ScopeConfig,
    #[serde(flatten)]
    pub filters: FilterConfig,
    #[serde(flatten)]
    pub output: OutputConfig,
}

/// Who/what this run scans: workspace, repos, tracked users, and the
/// default date range (overridable by `--since`/`--until`).
#[derive(Debug, Clone, Deserialize)]
pub struct ScopeConfig {
    pub workspace: String,
    pub repos: Vec<String>,
    pub users: Vec<String>,
    #[serde(default)]
    pub since: Option<String>,
    #[serde(default)]
    pub until: Option<String>,
}

/// Glob-pattern filters narrowing which files/PRs count, layered under
/// their `--exclude`/`--test-pattern`/`--dest-branch` CLI counterparts.
#[derive(Debug, Clone, Deserialize)]
pub struct FilterConfig {
    /// Glob patterns of file paths to drop from LOC totals. When omitted,
    /// `filters::resolve_exclude_patterns` falls back to a built-in default.
    #[serde(default)]
    pub exclude_patterns: Option<Vec<String>>,
    /// Glob patterns of file paths classified as "test" files (as opposed
    /// to "production"), splitting Lines Added/Removed into Test/Production
    /// totals. When omitted, `filters::resolve_test_file_patterns` falls
    /// back to a built-in default.
    #[serde(default)]
    pub test_file_patterns: Option<Vec<String>>,
    /// Glob patterns restricting matched PRs to those merged/declined into
    /// a matching destination branch (e.g. "main", "release/*"). When
    /// omitted (and `--dest-branch` isn't given either), every destination
    /// branch is matched — see `filters::resolve_dest_branch_patterns`.
    #[serde(default)]
    pub dest_branch_patterns: Option<Vec<String>>,
}

/// How the report is shaped: comment-style overrides, module definitions,
/// and the weighted-LOC scoring overrides.
#[derive(Debug, Clone, Deserialize)]
pub struct OutputConfig {
    /// Extension (key starts with `.`, e.g. `.myext`) or special-filename
    /// (e.g. `dockerfile`) overrides merged on top of the built-in
    /// `--line-stats` comment-style table at startup. See `LINE_STATS.md`
    /// §3 and `comments::CommentStyleTable::with_overrides`.
    #[serde(default)]
    pub comment_styles: HashMap<String, CommentStyleOverride>,
    /// Named module definitions for the optional per-module LOC summary:
    /// each entry maps a human-readable name to one or more glob patterns
    /// (matched the same way as `exclude_patterns`/`test_file_patterns`).
    /// A changed file is classified by the first rule whose pattern
    /// matches; files matching none of them fall into a built-in
    /// "(other)" bucket. Omitted entirely (the default), no module
    /// summary is produced at all -- fully backward compatible. See
    /// `filters::build_module_matchers`/`classify_module` and
    /// `module_stats::build_module_rows`.
    #[serde(default)]
    pub modules: Option<Vec<ModuleRule>>,
    /// Partial override of the `--weighted-loc` scoring model's tunable
    /// weights/thresholds, merged onto `EffortWeights::default()`. Omitted
    /// entirely (the default), the built-in weights from
    /// `WEIGHTED_LOC_PLAN_UPDATED.md` apply unchanged. See
    /// `weighted_loc::EffortWeightsOverride`.
    #[serde(default)]
    pub effort_weights: Option<EffortWeightsOverride>,
}

/// One named module definition from config's `modules:` list -- see
/// `Config::modules`.
#[derive(Debug, Deserialize, Clone)]
pub struct ModuleRule {
    pub name: String,
    pub patterns: Vec<String>,
}

pub fn load_config(path: &str) -> Result<Config> {
    let text = fs::read_to_string(Path::new(path))
        .with_context(|| format!("reading config file {path}"))?;
    let config: Config =
        serde_yaml::from_str(&text).with_context(|| format!("parsing config file {path}"))?;
    for (key, over) in &config.output.comment_styles {
        if let Err(e) = over.validate() {
            bail!("config `comment_styles.{key}`: {e}");
        }
    }
    if let Some(ref over) = config.output.effort_weights {
        if let Err(e) = over.validate() {
            bail!("config `effort_weights`: {e}");
        }
        let merged = over.clone().apply_to(EffortWeights::default());
        if let Err(e) = merged.validate() {
            bail!("config `effort_weights`: {e}");
        }
    }
    Ok(config)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn write_temp(name: &str, contents: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(name);
        fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn loads_full_config_with_since_and_until() {
        let path = write_temp(
            "bb_loc_report_test_config_full.yaml",
            "workspace: aevainc\n\
             repos:\n  - eve\n\
             users:\n  - alice\n  - bob\n\
             since: 2026-01-01\n\
             until: 2026-12-31\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        assert_eq!(config.scope.workspace, "aevainc");
        assert_eq!(config.scope.repos, vec!["eve"]);
        assert_eq!(config.scope.users, vec!["alice", "bob"]);
        assert_eq!(config.scope.since.as_deref(), Some("2026-01-01"));
        assert_eq!(config.scope.until.as_deref(), Some("2026-12-31"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn since_and_until_default_to_none_when_absent() {
        let path = write_temp(
            "bb_loc_report_test_config_minimal.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        assert_eq!(config.scope.since, None);
        assert_eq!(config.scope.until, None);
        assert_eq!(config.filters.exclude_patterns, None);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn loads_exclude_patterns_when_present() {
        let path = write_temp(
            "bb_loc_report_test_config_excludes.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n\
             exclude_patterns:\n  - BUILD\n  - \"*.generated.go\"\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        assert_eq!(
            config.filters.exclude_patterns,
            Some(vec!["BUILD".to_string(), "*.generated.go".to_string()])
        );
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn loads_test_file_patterns_when_present() {
        let path = write_temp(
            "bb_loc_report_test_config_test_patterns.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n\
             test_file_patterns:\n  - \"*_itest.py\"\n  - \"fixtures/**\"\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        assert_eq!(
            config.filters.test_file_patterns,
            Some(vec!["*_itest.py".to_string(), "fixtures/**".to_string()])
        );
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_file_patterns_defaults_to_none_when_absent() {
        let path = write_temp(
            "bb_loc_report_test_config_no_test_patterns.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        assert_eq!(config.filters.test_file_patterns, None);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn loads_dest_branch_patterns_when_present() {
        let path = write_temp(
            "bb_loc_report_test_config_dest_branch_patterns.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n\
             dest_branch_patterns:\n  - main\n  - \"release/*\"\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        assert_eq!(
            config.filters.dest_branch_patterns,
            Some(vec!["main".to_string(), "release/*".to_string()])
        );
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn dest_branch_patterns_defaults_to_none_when_absent() {
        let path = write_temp(
            "bb_loc_report_test_config_no_dest_branch_patterns.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        assert_eq!(config.filters.dest_branch_patterns, None);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn missing_file_is_an_error() {
        let err = load_config("/nonexistent/path/report_settings.yaml").unwrap_err();
        assert!(err.to_string().contains("reading config file"));
    }

    #[test]
    fn loads_comment_styles_when_present() {
        let path = write_temp(
            "bb_loc_report_test_config_comment_styles.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n\
             comment_styles:\n  \".myext\":\n    line_prefixes: [\"//\"]\n    block_start: \"/*\"\n    block_end: \"*/\"\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        let over = config.output.comment_styles.get(".myext").unwrap();
        assert_eq!(over.line_prefixes, Some(vec!["//".to_string()]));
        assert_eq!(over.block_start.as_deref(), Some("/*"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn comment_styles_defaults_to_empty_when_absent() {
        let path = write_temp(
            "bb_loc_report_test_config_no_comment_styles.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        assert!(config.output.comment_styles.is_empty());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn comment_style_override_with_neither_prefixes_nor_block_start_is_rejected() {
        let path = write_temp(
            "bb_loc_report_test_config_invalid_comment_style.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n\
             comment_styles:\n  \".myext\": {}\n",
        );
        let err = load_config(path.to_str().unwrap()).unwrap_err();
        assert!(err.to_string().contains("comment_styles"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn loads_modules_when_present() {
        let path = write_temp(
            "bb_loc_report_test_config_modules.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n\
             modules:\n  - name: Comms\n    patterns: [\"src/comms/**\"]\n  \
             - name: Diagnostics\n    patterns: [\"src/diag/**\", \"src/uds/**\"]\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        let modules = config.output.modules.unwrap();
        assert_eq!(modules.len(), 2);
        assert_eq!(modules[0].name, "Comms");
        assert_eq!(modules[0].patterns, vec!["src/comms/**".to_string()]);
        assert_eq!(modules[1].name, "Diagnostics");
        assert_eq!(
            modules[1].patterns,
            vec!["src/diag/**".to_string(), "src/uds/**".to_string()]
        );
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn modules_defaults_to_none_when_absent() {
        let path = write_temp(
            "bb_loc_report_test_config_no_modules.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        assert!(config.output.modules.is_none());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn malformed_yaml_is_an_error() {
        let path = write_temp(
            "bb_loc_report_test_config_bad.yaml",
            "workspace: [this is not\n  a valid: mapping",
        );
        let err = load_config(path.to_str().unwrap()).unwrap_err();
        assert!(err.to_string().contains("parsing config file"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn effort_weights_defaults_to_none_when_absent() {
        let path = write_temp(
            "bb_loc_report_test_config_no_effort_weights.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        assert!(config.output.effort_weights.is_none());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn loads_effort_weights_partial_override_when_present() {
        let path = write_temp(
            "bb_loc_report_test_config_effort_weights.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n\
             effort_weights:\n  bucket_low: 0.25\n  tokens_per_unit: 8.0\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        let over = config.output.effort_weights.unwrap();
        assert_eq!(over.buckets.bucket_low, Some(0.25));
        assert_eq!(over.complexity.tokens_per_unit, Some(8.0));
        assert_eq!(over.buckets.bucket_high, None);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn effort_weights_out_of_range_field_is_rejected_with_field_name() {
        let path = write_temp(
            "bb_loc_report_test_config_effort_weights_invalid.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n\
             effort_weights:\n  bucket_low: 1.5\n",
        );
        let err = load_config(path.to_str().unwrap()).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("effort_weights"));
        assert!(msg.contains("bucket_low"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn loads_cross_pr_move_override_fields_when_present() {
        let path = write_temp(
            "bb_loc_report_test_config_cross_pr_move.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n\
             effort_weights:\n  cross_pr_move_match_threshold: 0.2\n  \
             cross_pr_move_max_days: 90\n",
        );
        let config = load_config(path.to_str().unwrap()).unwrap();
        let over = config.output.effort_weights.unwrap();
        assert_eq!(
            over.cross_pr_move.cross_pr_move_match_threshold,
            Some(0.2)
        );
        assert_eq!(over.cross_pr_move.cross_pr_move_max_days, Some(90));
        assert_eq!(over.cross_pr_move.cross_pr_move_min_tokens, None);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn cross_pr_move_match_threshold_out_of_range_is_rejected_with_field_name() {
        let path = write_temp(
            "bb_loc_report_test_config_cross_pr_move_invalid.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n\
             effort_weights:\n  cross_pr_move_match_threshold: 1.5\n",
        );
        let err = load_config(path.to_str().unwrap()).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("effort_weights"));
        assert!(msg.contains("cross_pr_move_match_threshold"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn effort_weights_unordered_thresholds_after_merge_is_rejected() {
        let path = write_temp(
            "bb_loc_report_test_config_effort_weights_unordered.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n\
             effort_weights:\n  threshold_medium_low: 0.1\n",
        );
        let err = load_config(path.to_str().unwrap()).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("effort_weights"));
        assert!(msg.contains("threshold_low"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn shipped_report_settings_yaml_traceability_patterns_match_expected_tags() {
        // Guards the real, checked-in config: both the YAML
        // double-quote escaping of `\d+` round-trips to a literal
        // single backslash (not a mangled/garbage pattern), and the
        // resulting regex actually matches the tag family it is meant
        // to capture, generalized over the numeric ID rather than only
        // one literal example.
        let config = load_config("report_settings.yaml").unwrap();
        let over = config
            .output
            .effort_weights
            .expect("effort_weights present");
        let patterns = over
            .traceability
            .traceability_tag_patterns
            .expect("traceability_tag_patterns present");
        assert_eq!(
            patterns,
            vec![
                "MPB_SWUnitVer_\\d+".to_string(),
                "MPB_SWUnitVerTest_\\d+".to_string(),
                "MPB-SWDES-\\d+".to_string(),
            ]
        );
        for (pattern, examples) in [
            (&patterns[0], ["MPB_SWUnitVer_12345", "MPB_SWUnitVer_1"]),
            (
                &patterns[1],
                [
                    "ChecksValue_MPB_SWUnitVerTest_12345",
                    "MPB_SWUnitVerTest_42",
                ],
            ),
            (&patterns[2], ["MPB-SWDES-12345", "MPB-SWDES-42"]),
        ] {
            let re = regex::Regex::new(pattern).unwrap();
            for example in examples {
                assert!(re.is_match(example), "{pattern:?} should match {example:?}");
            }
        }
    }

    #[test]
    fn effort_weights_unknown_field_is_rejected() {
        let path = write_temp(
            "bb_loc_report_test_config_effort_weights_unknown.yaml",
            "workspace: aevainc\nrepos:\n  - eve\nusers:\n  - alice\n\
             effort_weights:\n  not_a_real_field: 1.0\n",
        );
        let err = load_config(path.to_str().unwrap()).unwrap_err();
        assert!(err.to_string().contains("parsing config file"));
        let _ = fs::remove_file(&path);
    }
}
