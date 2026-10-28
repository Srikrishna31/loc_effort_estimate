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


def test_load_config_parses_modules_when_present(tmp_path):
    p = tmp_path / "report_settings.yaml"
    p.write_text(
        "workspace: aevainc\n"
        "repos: [eve]\n"
        "users: ['{abc-123}']\n"
        "modules:\n"
        "  - name: Comms\n"
        "    patterns: ['src/comms/**']\n"
        "  - name: Diagnostics\n"
        "    patterns: ['src/diag/**', 'src/uds/**']\n"
    )
    config = load_config(str(p))
    modules = config["modules"]
    assert len(modules) == 2
    assert modules[0]["name"] == "Comms"
    assert modules[0]["patterns"] == ["src/comms/**"]
    assert modules[1]["name"] == "Diagnostics"
    assert modules[1]["patterns"] == ["src/diag/**", "src/uds/**"]


def test_load_config_modules_absent_when_not_configured(tmp_path):
    p = tmp_path / "report_settings.yaml"
    p.write_text("workspace: aevainc\nrepos: [eve]\nusers: ['{abc-123}']\n")
    config = load_config(str(p))
    assert config.get("modules") is None
