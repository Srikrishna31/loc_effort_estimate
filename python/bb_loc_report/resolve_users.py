"""Resolve configured user identifiers (UUID/username/nickname) to stable
UUIDs so PR authors can be matched reliably.
"""
import sys

import requests

from .bitbucket import BitbucketClient


def resolve_users(client: BitbucketClient, workspace: str, user_identifiers: list[str]):
    """Resolve users to stable UUIDs so we match PR authors reliably. A
    UUID given in config (e.g. "{abc-123-...}") is used as-is (needs no
    extra scope). A username/nickname is first tried via /users/{id}
    (exact match); if that 404s (wrong case, nickname vs username, etc),
    fall back to a case-insensitive search across workspace members. Both
    paths need the `account` scope on the token.

    Returns (uuid_to_name, raw_uuid_idents) where raw_uuid_idents is the
    set of UUIDs given as-is in config, pending a real display name.
    """
    print(f"Resolving {len(user_identifiers)} user(s)...", file=sys.stderr)
    uuid_to_name = {}
    raw_uuid_idents = set()
    member_index = None  # built lazily, only if a plain username needs it

    for ident in user_identifiers:
        if ident.startswith("{") and ident.endswith("}"):
            uuid_to_name[ident] = ident
            raw_uuid_idents.add(ident)
            continue

        try:
            acct = client.resolve_user(ident)
            uuid_to_name[acct["uuid"]] = acct.get("display_name", ident)
            continue
        except requests.HTTPError as e:
            first_error = e

        # Exact lookup failed (wrong case, nickname vs username, etc).
        # Fall back to a case-insensitive search across workspace members,
        # built once and reused for every identifier that needs it.
        if member_index is None:
            print("  direct lookup failed; fetching workspace members to search by name...", file=sys.stderr)
            member_index = client.build_member_index(workspace)

        member = member_index.get(ident.lower())
        if member and member.get("uuid"):
            uuid_to_name[member["uuid"]] = member.get("display_name", ident)
            continue

        print(f"  WARNING: could not resolve user '{ident}': {first_error}", file=sys.stderr)
        print(
            "    (hint: usernames need the 'account' scope on your token;"
            " or pass the UUID directly in config to skip this lookup."
            " Use --list-members to search by name.)",
            file=sys.stderr,
        )

    return uuid_to_name, raw_uuid_idents
