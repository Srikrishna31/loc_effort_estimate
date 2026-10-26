import responses

from bb_loc_report.bitbucket import API_ROOT, BitbucketClient
from bb_loc_report.resolve_users import resolve_users


class TestResolveUsers:
    def test_uuid_identifiers_used_as_is(self):
        client = BitbucketClient("tok")
        uuid_to_name, raw_uuid_idents = resolve_users(client, "ws", ["{abc-123}"])
        assert uuid_to_name == {"{abc-123}": "{abc-123}"}
        assert raw_uuid_idents == {"{abc-123}"}

    @responses.activate
    def test_username_resolves_via_direct_lookup(self):
        client = BitbucketClient("tok")
        responses.add(
            responses.GET, f"{API_ROOT}/users/alice",
            json={"uuid": "{a}", "display_name": "Alice"}, status=200,
        )
        uuid_to_name, raw_uuid_idents = resolve_users(client, "ws", ["alice"])
        assert uuid_to_name == {"{a}": "Alice"}
        assert raw_uuid_idents == set()

    @responses.activate
    def test_username_falls_back_to_member_index_on_404(self):
        client = BitbucketClient("tok")
        responses.add(responses.GET, f"{API_ROOT}/users/weirdcase", status=404)
        responses.add(
            responses.GET, f"{API_ROOT}/workspaces/ws/members",
            json={"values": [{"user": {"username": "WeirdCase", "uuid": "{w}", "display_name": "Weird Case"}}]},
            status=200,
        )
        uuid_to_name, _ = resolve_users(client, "ws", ["weirdcase"])
        assert uuid_to_name == {"{w}": "Weird Case"}

    @responses.activate
    def test_member_index_built_once_for_multiple_lookups(self):
        client = BitbucketClient("tok")
        responses.add(responses.GET, f"{API_ROOT}/users/alice", status=404)
        responses.add(responses.GET, f"{API_ROOT}/users/bob", status=404)
        responses.add(
            responses.GET, f"{API_ROOT}/workspaces/ws/members",
            json={
                "values": [
                    {"user": {"username": "alice", "uuid": "{a}", "display_name": "Alice"}},
                    {"user": {"username": "bob", "uuid": "{b}", "display_name": "Bob"}},
                ]
            },
            status=200,
        )
        uuid_to_name, _ = resolve_users(client, "ws", ["alice", "bob"])
        assert uuid_to_name == {"{a}": "Alice", "{b}": "Bob"}
        # Only one call to the members endpoint, even though two usernames
        # needed the fallback.
        member_calls = [c for c in responses.calls if "/members" in c.request.url]
        assert len(member_calls) == 1

    @responses.activate
    def test_unresolvable_user_prints_warning_and_is_skipped(self, capsys):
        client = BitbucketClient("tok")
        responses.add(responses.GET, f"{API_ROOT}/users/ghost", status=404)
        responses.add(
            responses.GET, f"{API_ROOT}/workspaces/ws/members",
            json={"values": []}, status=200,
        )
        uuid_to_name, _ = resolve_users(client, "ws", ["ghost"])
        assert uuid_to_name == {}
        captured = capsys.readouterr()
        assert "WARNING" in captured.err
        assert "ghost" in captured.err

    def test_empty_identifiers_list_returns_empty(self):
        client = BitbucketClient("tok")
        uuid_to_name, raw_uuid_idents = resolve_users(client, "ws", [])
        assert uuid_to_name == {}
        assert raw_uuid_idents == set()

    def test_status_line_printed_with_user_count(self, capsys):
        client = BitbucketClient("tok")
        resolve_users(client, "ws", ["{a}", "{b}"])
        captured = capsys.readouterr()
        assert "Resolving 2 user(s)" in captured.err
