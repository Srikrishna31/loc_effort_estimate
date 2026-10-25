"""Bitbucket Cloud REST API client: auth, retry/backoff, pagination, and
the user/PR-listing endpoints this tool needs.
"""
import sys
import time
from urllib.parse import quote

import requests

API_ROOT = "https://api.bitbucket.org/2.0"
PAGELEN = 50
MAX_RETRIES = 5


class BitbucketClient:
    def __init__(self, token: str):
        self.session = requests.Session()
        self.session.headers.update(
            {"Authorization": f"Bearer {token}", "Accept": "application/json"}
        )

    def _request(self, url: str, params: dict | None = None):
        """GET with retry/backoff on 429 and 5xx; returns the raw Response
        so callers can read either `.json()` or `.text` as needed.
        """
        for attempt in range(1, MAX_RETRIES + 1):
            resp = self.session.get(url, params=params, timeout=30)
            if resp.status_code == 429:
                wait = int(resp.headers.get("Retry-After", 2 ** attempt))
                print(f"  rate limited, waiting {wait}s...", file=sys.stderr)
                time.sleep(wait)
                continue
            if resp.status_code >= 500:
                wait = 2 ** attempt
                print(
                    f"  server error {resp.status_code}, retrying in {wait}s...",
                    file=sys.stderr,
                )
                time.sleep(wait)
                continue
            resp.raise_for_status()
            return resp
        raise RuntimeError(f"Exceeded retries for GET {url}")

    def get(self, url: str, params: dict | None = None) -> dict:
        """GET a JSON endpoint with retry/backoff on 429 and 5xx."""
        return self._request(url, params).json()

    def get_text(self, url: str, params: dict | None = None) -> str:
        """GET a plain-text endpoint (e.g. a raw diff) with the same
        retry/backoff as `get`.
        """
        return self._request(url, params).text

    def paginate(self, url: str, params: dict | None = None, on_page=None):
        """Yield every item across all pages of a paginated endpoint.

        If `on_page` is given, it is called after each page fetch as
        on_page(fetched_so_far, total_size_or_None) so callers can render
        progress without needing to know about pagination internals.
        """
        next_url, next_params = url, params
        fetched = 0
        while next_url:
            data = self.get(next_url, next_params)
            values = data.get("values", [])
            fetched += len(values)
            if on_page:
                on_page(fetched, data.get("size"))
            yield from values
            next_url = data.get("next")
            next_params = None  # `next` already encodes query params

    def resolve_user(self, identifier: str) -> dict:
        """Resolve a username/nickname/UUID to a stable account object.

        Requires the `account` scope on the token. If the config already
        provides a UUID, prefer skipping this call entirely (see
        resolve_identifier below), since matching PR authors only needs the
        `pullrequest` scope.
        """
        url = f"{API_ROOT}/users/{quote(identifier, safe='')}"
        return self.get(url)

    def list_workspace_members(self, workspace: str, on_page=None):
        """Yield {display_name, uuid, ...} for every member of a workspace.

        Requires the `account` scope on the token.
        """
        url = f"{API_ROOT}/workspaces/{quote(workspace, safe='')}/members"
        for entry in self.paginate(url, {"pagelen": PAGELEN}, on_page=on_page):
            yield entry.get("user") or {}

    def build_member_index(self, workspace: str) -> dict:
        """Fetch all workspace members once and index them by lowercased
        username, nickname, and display_name, so multiple username lookups
        don't each re-fetch the whole member list. Requires the `account`
        scope; returns {} (not raised) on 4xx so callers can fall back.
        """
        index = {}
        try:
            for member in self.list_workspace_members(workspace):
                for key in (member.get("username"), member.get("nickname"), member.get("display_name")):
                    if key:
                        index.setdefault(key.lower(), member)
        except requests.HTTPError as e:
            if e.response is not None and 400 <= e.response.status_code < 500:
                return {}
            raise
        return index

    def supports_author_query(self, workspace: str, repo: str, uuids: list[str]) -> bool:
        """Probe whether this Bitbucket instance accepts a BBQL `author.uuid`
        filter on the pull requests list endpoint. Returns False (and lets
        the caller fall back to unfiltered scanning + client-side matching)
        on any 4xx, since BBQL support/field names can vary.
        """
        url = f"{API_ROOT}/repositories/{workspace}/{repo}/pullrequests"
        q = " OR ".join(f'author.uuid="{u}"' for u in uuids)
        try:
            self.get(url, {"state": "MERGED", "pagelen": 1, "q": q})
            return True
        except requests.HTTPError as e:
            if e.response is not None and 400 <= e.response.status_code < 500:
                return False
            raise
