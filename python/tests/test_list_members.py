import pytest
import responses

from bb_loc_report.bitbucket import API_ROOT, BitbucketClient
from bb_loc_report.list_members import list_members


class TestListMembers:
    @responses.activate
    def test_prints_all_members_sorted_by_display_name(self, capsys):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET, f"{API_ROOT}/workspaces/ws/members",
            json={
                "values": [
                    {"user": {"display_name": "Zoe", "username": "zoe", "uuid": "{z}"}},
                    {"user": {"display_name": "Alice", "username": "alice", "uuid": "{a}"}},
                ]
            },
            status=200,
        )
        list_members(client, "ws", None)
        out = capsys.readouterr().out
        assert out.index("Alice") < out.index("Zoe")

    @responses.activate
    def test_filter_restricts_by_display_name_or_username(self, capsys):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET, f"{API_ROOT}/workspaces/ws/members",
            json={
                "values": [
                    {"user": {"display_name": "Alice", "username": "alice", "uuid": "{a}"}},
                    {"user": {"display_name": "Bob", "username": "bob", "uuid": "{b}"}},
                ]
            },
            status=200,
        )
        list_members(client, "ws", "ali")
        out = capsys.readouterr().out
        assert "Alice" in out
        assert "Bob" not in out

    @responses.activate
    def test_filter_is_case_insensitive(self, capsys):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET, f"{API_ROOT}/workspaces/ws/members",
            json={"values": [{"user": {"display_name": "Alice", "username": "alice", "uuid": "{a}"}}]},
            status=200,
        )
        list_members(client, "ws", "ALICE")
        assert "Alice" in capsys.readouterr().out

    @responses.activate
    def test_http_error_exits_with_code_1(self, capsys):
        client = BitbucketClient("tok")
        responses.add(responses.GET, f"{API_ROOT}/workspaces/ws/members", status=403)
        with pytest.raises(SystemExit) as exc_info:
            list_members(client, "ws", None)
        assert exc_info.value.code == 1
        captured = capsys.readouterr()
        assert "ERROR" in captured.err
        assert "account" in captured.err

    @responses.activate
    def test_shown_count_summary_printed(self, capsys):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET, f"{API_ROOT}/workspaces/ws/members",
            json={"values": [{"user": {"display_name": "Alice", "username": "alice", "uuid": "{a}"}}]},
            status=200,
        )
        list_members(client, "ws", None)
        captured = capsys.readouterr()
        assert "1/1 member(s) shown" in captured.err
