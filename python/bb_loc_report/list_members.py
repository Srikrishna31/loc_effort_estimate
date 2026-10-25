"""--list-members CLI mode: list workspace members for copying into
report_settings.yaml's `users:` list.
"""
import sys

import requests

from .bitbucket import BitbucketClient
from .progress import progress, progress_done


def list_members(client: BitbucketClient, workspace: str, name_filter: str | None):
    """Print every workspace member's display_name, username, and uuid so
    they can be copied into report_settings.yaml's `users:` list. Requires
    the 'account' scope on BB_API_TOKEN.
    """
    print(f"Listing members of workspace '{workspace}'...", file=sys.stderr)
    state = {"fetched": 0, "total": None}

    def on_page(fetched, total):
        state["fetched"] = fetched
        state["total"] = total
        progress(f"  fetched: {fetched}/{total if total is not None else '?'}")

    try:
        members = list(client.list_workspace_members(workspace, on_page=on_page))
    except requests.HTTPError as e:
        progress_done()
        print(f"ERROR: could not list members: {e}", file=sys.stderr)
        print(
            "  (hint: this endpoint needs the 'account' scope on your token)",
            file=sys.stderr,
        )
        sys.exit(1)
    progress_done()

    needle = name_filter.lower() if name_filter else None
    shown = 0
    for m in sorted(members, key=lambda m: (m.get("display_name") or "").lower()):
        display_name = m.get("display_name", "")
        username = m.get("username") or m.get("nickname", "")
        uuid = m.get("uuid", "")
        if needle and needle not in display_name.lower() and needle not in username.lower():
            continue
        shown += 1
        print(f"{display_name:<30} {username:<25} {uuid}")

    print(f"\n{shown}/{len(members)} member(s) shown.", file=sys.stderr)
