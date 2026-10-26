import re

import pytest
import requests
import responses

from bb_loc_report.bitbucket import API_ROOT, BitbucketClient


@pytest.fixture
def client():
    return BitbucketClient("fake-token")


class TestAuthHeaders:
    def test_session_sends_bearer_token(self, client):
        assert client.session.headers["Authorization"] == "Bearer fake-token"
        assert client.session.headers["Accept"] == "application/json"


class TestGet:
    @responses.activate
    def test_get_returns_json(self, client):
        responses.add(responses.GET, f"{API_ROOT}/foo", json={"ok": True}, status=200)
        assert client.get(f"{API_ROOT}/foo") == {"ok": True}

    @responses.activate
    def test_get_text_returns_raw_text(self, client):
        responses.add(responses.GET, f"{API_ROOT}/foo", body="plain text diff", status=200)
        assert client.get_text(f"{API_ROOT}/foo") == "plain text diff"

    @responses.activate
    def test_raises_on_4xx(self, client):
        responses.add(responses.GET, f"{API_ROOT}/foo", json={"error": "nope"}, status=404)
        with pytest.raises(requests.HTTPError):
            client.get(f"{API_ROOT}/foo")


class TestRetryBehavior:
    @responses.activate
    def test_retries_on_429_then_succeeds(self, client, monkeypatch):
        monkeypatch.setattr("time.sleep", lambda s: None)
        responses.add(responses.GET, f"{API_ROOT}/foo", status=429, headers={"Retry-After": "1"})
        responses.add(responses.GET, f"{API_ROOT}/foo", json={"ok": True}, status=200)
        assert client.get(f"{API_ROOT}/foo") == {"ok": True}

    @responses.activate
    def test_retries_on_500_then_succeeds(self, client, monkeypatch):
        monkeypatch.setattr("time.sleep", lambda s: None)
        responses.add(responses.GET, f"{API_ROOT}/foo", status=503)
        responses.add(responses.GET, f"{API_ROOT}/foo", json={"ok": True}, status=200)
        assert client.get(f"{API_ROOT}/foo") == {"ok": True}

    @responses.activate
    def test_exceeds_retries_raises_runtime_error(self, client, monkeypatch):
        monkeypatch.setattr("time.sleep", lambda s: None)
        for _ in range(6):
            responses.add(responses.GET, f"{API_ROOT}/foo", status=503)
        with pytest.raises(RuntimeError, match="Exceeded retries"):
            client.get(f"{API_ROOT}/foo")

    @responses.activate
    def test_429_without_retry_after_header_uses_backoff(self, client, monkeypatch):
        slept = []
        monkeypatch.setattr("time.sleep", lambda s: slept.append(s))
        responses.add(responses.GET, f"{API_ROOT}/foo", status=429)
        responses.add(responses.GET, f"{API_ROOT}/foo", json={"ok": True}, status=200)
        client.get(f"{API_ROOT}/foo")
        assert slept == [2]  # 2**1 on first attempt


class TestPaginate:
    @responses.activate
    def test_single_page_yields_all_values(self, client):
        responses.add(
            responses.GET, f"{API_ROOT}/items",
            json={"values": [{"id": 1}, {"id": 2}], "size": 2},
            status=200,
        )
        result = list(client.paginate(f"{API_ROOT}/items", {"pagelen": 50}))
        assert result == [{"id": 1}, {"id": 2}]

    @responses.activate
    def test_follows_next_link_across_pages(self, client):
        responses.add(
            responses.GET, f"{API_ROOT}/items",
            json={"values": [{"id": 1}], "size": 2, "next": f"{API_ROOT}/items?page=2"},
            status=200,
        )
        responses.add(
            responses.GET, f"{API_ROOT}/items?page=2",
            json={"values": [{"id": 2}], "size": 2},
            status=200,
        )
        result = list(client.paginate(f"{API_ROOT}/items", {"pagelen": 50}))
        assert result == [{"id": 1}, {"id": 2}]

    @responses.activate
    def test_on_page_callback_invoked_with_fetched_and_total(self, client):
        responses.add(
            responses.GET, f"{API_ROOT}/items",
            json={"values": [{"id": 1}, {"id": 2}], "size": 2},
            status=200,
        )
        calls = []
        list(client.paginate(f"{API_ROOT}/items", {}, on_page=lambda f, t: calls.append((f, t))))
        assert calls == [(2, 2)]

    @responses.activate
    def test_empty_values_returns_nothing(self, client):
        responses.add(responses.GET, f"{API_ROOT}/items", json={"values": []}, status=200)
        assert list(client.paginate(f"{API_ROOT}/items", {})) == []


class TestResolveUser:
    @responses.activate
    def test_resolves_by_identifier(self, client):
        responses.add(
            responses.GET, f"{API_ROOT}/users/alice",
            json={"uuid": "{abc}", "display_name": "Alice"}, status=200,
        )
        result = client.resolve_user("alice")
        assert result["uuid"] == "{abc}"

    @responses.activate
    def test_quotes_identifier_with_special_chars(self, client):
        responses.add(
            responses.GET, re.compile(rf"{re.escape(API_ROOT)}/users/.*"),
            json={"uuid": "{abc}"}, status=200,
        )
        result = client.resolve_user("{abc-123}")
        assert result["uuid"] == "{abc}"


class TestListWorkspaceMembers:
    @responses.activate
    def test_yields_user_objects(self, client):
        responses.add(
            responses.GET, f"{API_ROOT}/workspaces/ws/members",
            json={"values": [{"user": {"uuid": "{a}", "display_name": "Alice"}}]},
            status=200,
        )
        members = list(client.list_workspace_members("ws"))
        assert members == [{"uuid": "{a}", "display_name": "Alice"}]

    @responses.activate
    def test_missing_user_key_yields_empty_dict(self, client):
        responses.add(
            responses.GET, f"{API_ROOT}/workspaces/ws/members",
            json={"values": [{}]},
            status=200,
        )
        members = list(client.list_workspace_members("ws"))
        assert members == [{}]


class TestBuildMemberIndex:
    @responses.activate
    def test_indexes_by_username_nickname_display_name(self, client):
        responses.add(
            responses.GET, f"{API_ROOT}/workspaces/ws/members",
            json={
                "values": [
                    {"user": {"username": "Alice123", "nickname": "Ally", "display_name": "Alice Smith", "uuid": "{a}"}},
                ]
            },
            status=200,
        )
        index = client.build_member_index("ws")
        assert index["alice123"]["uuid"] == "{a}"
        assert index["ally"]["uuid"] == "{a}"
        assert index["alice smith"]["uuid"] == "{a}"

    @responses.activate
    def test_4xx_returns_empty_dict_instead_of_raising(self, client):
        responses.add(responses.GET, f"{API_ROOT}/workspaces/ws/members", status=403)
        assert client.build_member_index("ws") == {}

    @responses.activate
    def test_5xx_propagates_after_retries_exhausted(self, client, monkeypatch):
        monkeypatch.setattr("time.sleep", lambda s: None)
        for _ in range(6):
            responses.add(responses.GET, f"{API_ROOT}/workspaces/ws/members", status=503)
        with pytest.raises(RuntimeError):
            client.build_member_index("ws")

    def test_non_4xx_http_error_is_reraised(self, client, monkeypatch):
        # build_member_index's except-clause only swallows 4xx; anything
        # else (defensively, e.g. a 3xx that somehow raised) must propagate.
        import requests as requests_mod

        class _FakeResponse:
            status_code = 500

        def _raise(*_a, **_k):
            err = requests_mod.HTTPError("boom")
            err.response = _FakeResponse()
            raise err

        monkeypatch.setattr(client, "list_workspace_members", _raise)
        with pytest.raises(requests_mod.HTTPError):
            client.build_member_index("ws")


class TestSupportsAuthorQuery:
    @responses.activate
    def test_returns_true_when_query_accepted(self, client):
        responses.add(
            responses.GET, f"{API_ROOT}/repositories/ws/repo/pullrequests",
            json={"values": []}, status=200,
        )
        assert client.supports_author_query("ws", "repo", ["{a}"]) is True

    @responses.activate
    def test_returns_false_on_4xx(self, client):
        responses.add(
            responses.GET, f"{API_ROOT}/repositories/ws/repo/pullrequests",
            status=400,
        )
        assert client.supports_author_query("ws", "repo", ["{a}"]) is False

    @responses.activate
    def test_propagates_5xx_after_retries(self, client, monkeypatch):
        monkeypatch.setattr("time.sleep", lambda s: None)
        for _ in range(6):
            responses.add(
                responses.GET, f"{API_ROOT}/repositories/ws/repo/pullrequests",
                status=503,
            )
        with pytest.raises(RuntimeError):
            client.supports_author_query("ws", "repo", ["{a}"])

    def test_non_4xx_http_error_is_reraised(self, client, monkeypatch):
        import requests as requests_mod

        class _FakeResponse:
            status_code = 500

        def _raise(*_a, **_k):
            err = requests_mod.HTTPError("boom")
            err.response = _FakeResponse()
            raise err

        monkeypatch.setattr(client, "get", _raise)
        with pytest.raises(requests_mod.HTTPError):
            client.supports_author_query("ws", "repo", ["{a}"])
