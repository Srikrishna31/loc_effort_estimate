from bb_loc_report.config import load_config


def test_load_config_parses_yaml(tmp_path):
    p = tmp_path / "report_settings.yaml"
    p.write_text(
        "workspace: aevainc\n"
        "repos:\n"
        "  - eve\n"
        "users:\n"
        "  - '{abc-123}'\n"
    )
    config = load_config(str(p))
    assert config["workspace"] == "aevainc"
    assert config["repos"] == ["eve"]
    assert config["users"] == ["{abc-123}"]


def test_load_config_supports_optional_keys(tmp_path):
    p = tmp_path / "report_settings.yaml"
    p.write_text(
        "workspace: aevainc\n"
        "repos: [eve]\n"
        "users: ['{abc-123}']\n"
        "exclude_patterns: ['*.bzl']\n"
        "dest_branch_patterns: ['main']\n"
    )
    config = load_config(str(p))
    assert config["exclude_patterns"] == ["*.bzl"]
    assert config["dest_branch_patterns"] == ["main"]
