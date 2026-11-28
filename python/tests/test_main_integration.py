import json
import sys
from urllib.parse import parse_qs, urlsplit

import pytest
import requests
import responses

from bb_loc_report import main
from bb_loc_report.bitbucket import API_ROOT

WORKSPACE = "aevainc"
REPO = "eve"


def _config_yaml(path, **overrides):
    content = {
        "workspace": WORKSPACE,
        "repos": [REPO],
        "users": ["{alice-uuid}"],
    }
    content.update(overrides)
    import yaml

    with open(path, "w") as f:
        yaml.safe_dump(content, f)


def _mock_bitbucket_backend(pr_dest_branch="main"):
    responses.add(
        responses.GET,
        f"{API_ROOT}/repositories/{WORKSPACE}/{REPO}/pullrequests",
        json={
            "values": [
                {
                    "id": 1,
                    "state": "MERGED",
                    "updated_on": "2026-01-01T00:00:00Z",
                    "title": "Add feature",
                    "author": {"uuid": "{alice-uuid}", "display_name": "Alice"},
                    "destination": {"branch": {"name": pr_dest_branch}},
                }
            ]
        },
        status=200,
    )
    responses.add(
        responses.GET,
        f"{API_ROOT}/repositories/{WORKSPACE}/{REPO}/pullrequests/1/diffstat",
        json={
            "values": [
                {"status": "added", "lines_added": 20, "lines_removed": 0, "new": {"path": "src/a.py"}},
            ]
        },
        status=200,
    )


@pytest.fixture(autouse=True)
def _bb_token(monkeypatch):
    monkeypatch.setenv("BB_API_TOKEN", "dummy-token")


def _run_main(args, monkeypatch):
    monkeypatch.setattr(sys, "argv", ["bb_loc_report"] + args)
    main()


class TestMainEndToEnd:
    @responses.activate
    def test_repeat_run_reuses_finished_diffs_but_refreshes_open_diffs(self, tmp_path, monkeypatch):
        config_path = str(tmp_path / "report_settings.yaml")
        outfile = tmp_path / "report.json"
        _config_yaml(config_path)
        pr_list = f"{API_ROOT}/repositories/{WORKSPACE}/{REPO}/pullrequests"

        def list_prs(request):
            state = parse_qs(urlsplit(request.url).query)["state"]
            is_open = state == ["OPEN"]
            pr = {
                "id": 2 if is_open else 1,
                "state": "OPEN" if is_open else "MERGED",
                "updated_on": "2026-01-01T00:00:00Z",
                "title": "Work in progress" if is_open else "Delivered work",
                "author": {"uuid": "{alice-uuid}", "display_name": "Alice"},
                "destination": {"branch": {"name": "main"}},
            }
            return 200, {}, json.dumps({"values": [pr]})

        responses.add_callback(responses.GET, pr_list, callback=list_prs)
        finished_diff = responses.add(
            responses.GET,
            f"{pr_list}/1/diffstat",
            json={"values": [{"status": "added", "lines_added": 20, "new": {"path": "a.py"}}]},
        )
        open_diff = responses.add(
            responses.GET,
            f"{pr_list}/2/diffstat",
            json={"values": [{"status": "added", "lines_added": 3, "new": {"path": "b.py"}}]},
        )
        args = ["--config", config_path, "--outfile", str(outfile), "--quiet"]
        _run_main(args, monkeypatch)
        assert open_diff.call_count == 1

        responses.replace(
            responses.GET,
            f"{pr_list}/2/diffstat",
            json={"values": [{"status": "added", "lines_added": 8, "new": {"path": "b.py"}}]},
        )
        _run_main(args, monkeypatch)
        assert finished_diff.call_count == 1
        rows = json.loads(outfile.read_text(encoding="utf-8"))
        assert next(r for r in rows if r["row_type"] == "open_pr")["lines_added"] == 8
        cached = json.loads((tmp_path / "report_settings.yaml.python.cache.json").read_text(encoding="utf-8"))
        assert list(cached) == [f"{WORKSPACE}/{REPO}/1"]

    @responses.activate
    def test_default_table_output_to_stdout(self, tmp_path, monkeypatch, capsys):
        config_path = str(tmp_path / "report_settings.yaml")
        _config_yaml(config_path)
        _mock_bitbucket_backend()

        _run_main(["--config", config_path, "--quiet"], monkeypatch)

        out = capsys.readouterr().out
        assert "Alice" in out
        assert "Add feature" in out
        assert "GRAND TOTAL:" in out

    @responses.activate
    def test_json_outfile_end_to_end(self, tmp_path, monkeypatch):
        config_path = str(tmp_path / "report_settings.yaml")
        outfile = str(tmp_path / "report.json")
        _config_yaml(config_path)
        _mock_bitbucket_backend()

        _run_main(["--config", config_path, "--outfile", outfile, "--quiet"], monkeypatch)

        with open(outfile) as f:
            rows = json.load(f)
        assert any(r["row_type"] == "pr" and r["title"] == "Add feature" for r in rows)
        grand_total = next(r for r in rows if r["row_type"] == "grand_total")
        assert grand_total["lines_added"] == 20

    @responses.activate
    def test_csv_outfile_end_to_end(self, tmp_path, monkeypatch):
        config_path = str(tmp_path / "report_settings.yaml")
        outfile = str(tmp_path / "report.csv")
        _config_yaml(config_path)
        _mock_bitbucket_backend()

        _run_main(["--config", config_path, "--outfile", outfile, "--quiet"], monkeypatch)

        with open(outfile) as f:
            text = f.read()
        assert "Add feature" in text
        assert text.startswith("row_type,user,repo")

    @responses.activate
    def test_dest_branch_filter_excludes_non_matching_pr(self, tmp_path, monkeypatch, capsys):
        config_path = str(tmp_path / "report_settings.yaml")
        _config_yaml(config_path)
        _mock_bitbucket_backend(pr_dest_branch="feature/other")
        responses.add(
            responses.GET, f"{API_ROOT}/users/%7Balice-uuid%7D",
            json={"uuid": "{alice-uuid}", "display_name": "Alice"}, status=200,
        )

        _run_main(
            ["--config", config_path, "--dest-branch", "main", "--quiet"], monkeypatch,
        )

        out = capsys.readouterr().out
        assert "Add feature" not in out

    @responses.activate
    def test_exclude_pattern_drops_matching_file_from_totals(self, tmp_path, monkeypatch):
        config_path = str(tmp_path / "report_settings.yaml")
        outfile = str(tmp_path / "report.json")
        _config_yaml(config_path)
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/{WORKSPACE}/{REPO}/pullrequests",
            json={
                "values": [
                    {
                        "id": 1, "state": "MERGED", "updated_on": "2026-01-01T00:00:00Z",
                        "title": "Add feature",
                        "author": {"uuid": "{alice-uuid}", "display_name": "Alice"},
                        "destination": {"branch": {"name": "main"}},
                    }
                ]
            },
            status=200,
        )
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/{WORKSPACE}/{REPO}/pullrequests/1/diffstat",
            json={
                "values": [
                    {"status": "added", "lines_added": 20, "lines_removed": 0, "new": {"path": "src/a.py"}},
                    {"status": "modified", "lines_added": 100, "lines_removed": 50, "new": {"path": "BUILD"}},
                ]
            },
            status=200,
        )

        _run_main(
            ["--config", config_path, "--outfile", outfile, "--exclude", "BUILD", "--quiet"],
            monkeypatch,
        )

        with open(outfile) as f:
            rows = json.load(f)
        grand_total = next(r for r in rows if r["row_type"] == "grand_total")
        assert grand_total["lines_added"] == 20

    @responses.activate
    def test_module_summary_built_by_default_when_modules_configured(
        self, tmp_path, monkeypatch
    ):
        config_path = str(tmp_path / "report_settings.yaml")
        outfile = str(tmp_path / "report.json")
        _config_yaml(
            config_path,
            modules=[{"name": "Src", "patterns": ["src/**"]}],
        )
        _mock_bitbucket_backend()

        _run_main(["--config", config_path, "--outfile", outfile, "--quiet"], monkeypatch)

        with open(outfile) as f:
            rows = json.load(f)
        module_rows = [r for r in rows if r["row_type"] == "module"]
        assert len(module_rows) == 1
        assert module_rows[0]["module"] == "Src"

    @responses.activate
    def test_no_module_summary_flag_skips_module_rows(self, tmp_path, monkeypatch):
        config_path = str(tmp_path / "report_settings.yaml")
        outfile = str(tmp_path / "report.json")
        _config_yaml(
            config_path,
            modules=[{"name": "Src", "patterns": ["src/**"]}],
        )
        _mock_bitbucket_backend()

        _run_main(
            ["--config", config_path, "--outfile", outfile, "--no-module-summary", "--quiet"],
            monkeypatch,
        )

        with open(outfile) as f:
            rows = json.load(f)
        assert not any(r["row_type"] == "module" for r in rows)

    @responses.activate
    def test_verbose_flag_prints_extra_detail(self, tmp_path, monkeypatch, capsys):
        config_path = str(tmp_path / "report_settings.yaml")
        _config_yaml(config_path)
        _mock_bitbucket_backend()

        _run_main(["--config", config_path, "--verbose"], monkeypatch)

        err = capsys.readouterr().err
        assert "Total time" in err

    def test_missing_token_exits_with_error(self, tmp_path, monkeypatch, capsys):
        monkeypatch.delenv("BB_API_TOKEN", raising=False)
        config_path = str(tmp_path / "report_settings.yaml")
        _config_yaml(config_path)

        with pytest.raises(SystemExit) as exc_info:
            _run_main(["--config", config_path], monkeypatch)
        assert exc_info.value.code == 1
        assert "BB_API_TOKEN" in capsys.readouterr().err

    def test_bad_outfile_extension_exits_with_error(self, tmp_path, monkeypatch, capsys):
        config_path = str(tmp_path / "report_settings.yaml")
        _config_yaml(config_path)

        with pytest.raises(SystemExit) as exc_info:
            _run_main(["--config", config_path, "--outfile", "report.yaml"], monkeypatch)
        assert exc_info.value.code == 1
        assert "unsupported" in capsys.readouterr().err

    @responses.activate
    def test_list_members_mode_exits_before_scanning(self, tmp_path, monkeypatch, capsys):
        config_path = str(tmp_path / "report_settings.yaml")
        _config_yaml(config_path)
        responses.add(
            responses.GET,
            f"{API_ROOT}/workspaces/{WORKSPACE}/members",
            json={"values": [{"user": {"display_name": "Alice", "username": "alice", "uuid": "{a}"}}]},
            status=200,
        )

        _run_main(["--config", config_path, "--list-members"], monkeypatch)

        out = capsys.readouterr().out
        assert "Alice" in out
        # No pullrequests endpoint should have been hit.
        assert not any("pullrequests" in c.request.url for c in responses.calls)

    @responses.activate
    def test_unresolvable_user_aborts(self, tmp_path, monkeypatch, capsys):
        config_path = str(tmp_path / "report_settings.yaml")
        _config_yaml(config_path, users=["totally-unknown-user"])
        responses.add(
            responses.GET, f"{API_ROOT}/users/totally-unknown-user", status=404,
        )
        responses.add(
            responses.GET, f"{API_ROOT}/workspaces/{WORKSPACE}/members",
            json={"values": []}, status=200,
        )

        with pytest.raises(SystemExit) as exc_info:
            _run_main(["--config", config_path], monkeypatch)
        assert exc_info.value.code == 1
        assert "no users could be resolved" in capsys.readouterr().err

    @responses.activate
    def test_invalid_comment_styles_config_exits_with_error(self, tmp_path, monkeypatch, capsys):
        config_path = str(tmp_path / "report_settings.yaml")
        _config_yaml(config_path, comment_styles={".bad": {}})

        with pytest.raises(SystemExit) as exc_info:
            _run_main(["--config", config_path], monkeypatch)
        assert exc_info.value.code == 1
        assert "invalid config" in capsys.readouterr().err

    @responses.activate
    def test_raw_uuid_best_effort_lookup_404_falls_back_to_uuid_string(
        self, tmp_path, monkeypatch
    ):
        config_path = str(tmp_path / "report_settings.yaml")
        outfile = str(tmp_path / "report.json")
        _config_yaml(config_path, users=["{alice-uuid}"])
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/{WORKSPACE}/{REPO}/pullrequests",
            json={"values": []},
            status=200,
        )
        responses.add(
            responses.GET, f"{API_ROOT}/users/%7Balice-uuid%7D", status=404,
        )

        _run_main(["--config", config_path, "--outfile", outfile, "--quiet"], monkeypatch)

        with open(outfile) as f:
            rows = json.load(f)
        total_row = next(r for r in rows if r["row_type"] == "total")
        assert total_row["user"] == "{alice-uuid}"

    @responses.activate
    def test_raw_uuid_identifier_gets_best_effort_name_lookup_when_zero_prs_matched(
        self, tmp_path, monkeypatch
    ):
        config_path = str(tmp_path / "report_settings.yaml")
        outfile = str(tmp_path / "report.json")
        _config_yaml(config_path, users=["{alice-uuid}"])
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/{WORKSPACE}/{REPO}/pullrequests",
            json={"values": []},
            status=200,
        )
        responses.add(
            responses.GET, f"{API_ROOT}/users/%7Balice-uuid%7D",
            json={"uuid": "{alice-uuid}", "display_name": "Alice Real Name"}, status=200,
        )

        _run_main(["--config", config_path, "--outfile", outfile, "--quiet"], monkeypatch)

        with open(outfile) as f:
            rows = json.load(f)
        total_row = next(r for r in rows if r["row_type"] == "total")
        assert total_row["user"] == "Alice Real Name"

    @responses.activate
    def test_cache_flushed_per_repo_survives_a_later_repo_crashing(
        self, tmp_path, monkeypatch
    ):
        """Regression test for retry/resume on partial failure: if a later
        repo's scan raises, the cache file on disk must already contain
        every earlier repo's diffstats, not just whatever `save_cache`
        would have written from a single end-of-run call.
        """
        config_path = str(tmp_path / "report_settings.yaml")
        cache_path = tmp_path / "report_settings.yaml.python.cache.json"
        _config_yaml(config_path, repos=["good", "bad"])
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/{WORKSPACE}/good/pullrequests",
            json={
                "values": [
                    {
                        "id": 1, "state": "MERGED", "updated_on": "2026-01-01T00:00:00Z",
                        "title": "Add feature",
                        "author": {"uuid": "{alice-uuid}", "display_name": "Alice"},
                        "destination": {"branch": {"name": "main"}},
                    }
                ]
            },
            status=200,
        )
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/{WORKSPACE}/good/pullrequests/1/diffstat",
            json={"values": [{"status": "added", "lines_added": 20, "lines_removed": 0, "new": {"path": "a.py"}}]},
            status=200,
        )
        responses.add(
            responses.GET,
            f"{API_ROOT}/repositories/{WORKSPACE}/bad/pullrequests",
            status=400,
        )

        with pytest.raises(requests.HTTPError):
            _run_main(["--config", config_path, "--quiet"], monkeypatch)

        with open(cache_path) as f:
            cache = json.load(f)
        assert f"{WORKSPACE}/good/1" in cache

        # The same run still lists PRs but must not fetch the cached
        # diffstat on retry.
        responses.remove(responses.GET, f"{API_ROOT}/repositories/{WORKSPACE}/good/pullrequests/1/diffstat")
        with pytest.raises(requests.HTTPError) as error:
            _run_main(["--config", config_path, "--quiet"], monkeypatch)
        assert error.value.response.url.startswith(f"{API_ROOT}/repositories/{WORKSPACE}/bad/pullrequests")
