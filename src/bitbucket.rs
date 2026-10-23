use anyhow::{Result, anyhow};
use reqwest::StatusCode;
use reqwest::blocking::{Client, Response};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::thread;
use std::time::Duration;

pub const API_ROOT: &str = "https://api.bitbucket.org/2.0";
pub const PAGELEN: u32 = 50;
const MAX_RETRIES: u32 = 5;

/// Error carrying the HTTP status so callers can distinguish 4xx (treat as
/// "not found / not supported") from other failures, mirroring the Python
/// script's use of `requests.HTTPError` + `e.response.status_code`.
#[derive(Debug)]
pub struct HttpError {
    pub status: StatusCode,
    pub message: String,
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HTTP {}: {}", self.status, self.message)
    }
}
impl std::error::Error for HttpError {}

impl HttpError {
    pub fn is_client_error(&self) -> bool {
        self.status.as_u16() >= 400 && self.status.as_u16() < 500
    }
}

#[derive(Clone)]
pub struct BitbucketClient {
    client: Client,
    base_url: String,
}

/// A single fetched page: the `values` array plus pagination metadata.
struct Page {
    values: Vec<Value>,
    next: Option<String>,
    size: Option<u64>,
}

impl BitbucketClient {
    pub fn new(token: &str) -> Result<Self> {
        Self::with_base_url(token, API_ROOT)
    }

    /// Construct a client pointed at an arbitrary base URL instead of the
    /// real Bitbucket API, so unit tests can exercise retry/pagination/error
    /// handling against a local mock server.
    fn with_base_url(token: &str, base_url: &str) -> Result<Self> {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::AUTHORIZATION,
            format!("Bearer {token}").parse()?,
        );
        headers.insert(reqwest::header::ACCEPT, "application/json".parse()?);
        let client = Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(30))
            .build()?;
        Ok(Self {
            client,
            base_url: base_url.to_string(),
        })
    }

    #[cfg(test)]
    pub fn for_tests(token: &str, base_url: &str) -> Result<Self> {
        Self::with_base_url(token, base_url)
    }

    /// GET with retry/backoff on 429 and 5xx, mirroring the Python client's
    /// `_request()`. Returns the raw `Response` so callers can read either
    /// `.json()` or `.text()` as needed.
    fn request(&self, url: &str, params: &[(&str, String)]) -> Result<Response> {
        for attempt in 1..=MAX_RETRIES {
            let resp: Response = self.client.get(url).query(&params.to_vec()).send()?;
            let status = resp.status();

            if status.as_u16() == 429 {
                let wait = resp
                    .headers()
                    .get("Retry-After")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or_else(|| 2u64.pow(attempt));
                eprintln!("  rate limited, waiting {wait}s...");
                thread::sleep(Duration::from_secs(wait));
                continue;
            }
            if status.as_u16() >= 500 {
                let wait = 2u64.pow(attempt);
                eprintln!("  server error {status}, retrying in {wait}s...");
                thread::sleep(Duration::from_secs(wait));
                continue;
            }
            if !status.is_success() {
                let message = resp.text().unwrap_or_default();
                return Err(HttpError { status, message }.into());
            }
            return Ok(resp);
        }
        Err(anyhow!("Exceeded retries for GET {url}"))
    }

    /// GET a JSON endpoint with retry/backoff on 429 and 5xx.
    fn get(&self, url: &str, params: &[(&str, String)]) -> Result<Value> {
        Ok(self.request(url, params)?.json()?)
    }

    /// GET a plain-text endpoint (e.g. a raw diff) with the same
    /// retry/backoff as `get`.
    fn get_text(&self, url: &str, params: &[(&str, String)]) -> Result<String> {
        Ok(self.request(url, params)?.text()?)
    }

    fn get_page(&self, url: &str, params: &[(&str, String)]) -> Result<Page> {
        let data = self.get(url, params)?;
        let values = data
            .get("values")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let next = data
            .get("next")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let size = data.get("size").and_then(|v| v.as_u64());
        Ok(Page { values, next, size })
    }

    /// Fetch every page of a paginated endpoint, calling `on_page(fetched_so_far,
    /// total_size)` after each page, mirroring the Python generator `paginate()`.
    pub fn paginate(
        &self,
        url: &str,
        params: &[(&str, String)],
        mut on_page: impl FnMut(usize, Option<u64>),
    ) -> Result<Vec<Value>> {
        let mut all = Vec::new();
        self.paginate_stream(url, params, &mut on_page, |v| {
            all.push(v.clone());
            true
        })?;
        Ok(all)
    }

    /// Stream every page of a paginated endpoint, calling `on_page(fetched_so_far,
    /// total_size)` once per page (before items from that page are visited,
    /// matching the Python generator's ordering) and `on_item(&value)` for
    /// each item. `on_item` returning `false` stops iteration immediately
    /// and skips fetching any further pages, mirroring a `break` inside the
    /// Python `for pr in client.paginate(...)` loop.
    pub fn paginate_stream(
        &self,
        url: &str,
        params: &[(&str, String)],
        mut on_page: impl FnMut(usize, Option<u64>),
        mut on_item: impl FnMut(&Value) -> bool,
    ) -> Result<()> {
        let mut next_url = url.to_string();
        let mut next_params: Vec<(&str, String)> = params.to_vec();
        let mut first = true;
        let mut fetched = 0usize;

        loop {
            let page = if first {
                first = false;
                self.get_page(&next_url, &next_params)
            } else {
                // `next` already encodes query params as a full URL.
                self.get_page(&next_url, &[])
            }?;
            fetched += page.values.len();
            on_page(fetched, page.size);

            let mut stop = false;
            for v in &page.values {
                if !on_item(v) {
                    stop = true;
                    break;
                }
            }
            if stop {
                break;
            }
            match page.next {
                Some(n) => {
                    next_url = n;
                    next_params = Vec::new();
                }
                None => break,
            }
        }
        Ok(())
    }

    /// Resolve a username/nickname/UUID to a stable account object.
    /// Requires the `account` scope on the token.
    pub fn resolve_user(&self, identifier: &str) -> Result<Value> {
        let encoded = urlencoding::encode(identifier);
        let url = format!("{}/users/{encoded}", self.base_url);
        self.get(&url, &[])
    }

    /// Fetch all workspace members once and index them by lowercased
    /// username, nickname, and display_name, so multiple username lookups
    /// don't each re-fetch the whole member list. Requires the `account`
    /// scope; returns an empty map (not an error) on 4xx so callers can
    /// fall back, mirroring the Python `build_member_index`.
    pub fn build_member_index(
        &self,
        workspace: &str,
    ) -> Result<std::collections::HashMap<String, Value>> {
        let encoded = urlencoding::encode(workspace);
        let url = format!("{}/workspaces/{encoded}/members", self.base_url);
        let params = [("pagelen", PAGELEN.to_string())];

        match self.paginate(&url, &params, |_, _| {}) {
            Ok(entries) => {
                let mut index = std::collections::HashMap::new();
                for entry in entries {
                    let member = entry.get("user").cloned().unwrap_or(Value::Null);
                    for key_field in ["username", "nickname", "display_name"] {
                        if let Some(key) = member.get(key_field).and_then(|v| v.as_str()) {
                            index
                                .entry(key.to_lowercase())
                                .or_insert_with(|| member.clone());
                        }
                    }
                }
                Ok(index)
            }
            Err(e) => {
                if let Some(http_err) = e.downcast_ref::<HttpError>()
                    && http_err.is_client_error()
                {
                    return Ok(std::collections::HashMap::new());
                }
                Err(e)
            }
        }
    }

    /// List every member of a workspace as raw JSON `user` objects, for
    /// the --list-members CLI mode. Requires the `account` scope.
    pub fn list_workspace_members(
        &self,
        workspace: &str,
        mut on_page: impl FnMut(usize, Option<u64>),
    ) -> Result<Vec<Value>> {
        let encoded = urlencoding::encode(workspace);
        let url = format!("{}/workspaces/{encoded}/members", self.base_url);
        let params = [("pagelen", PAGELEN.to_string())];
        let entries = self.paginate(&url, &params, &mut on_page)?;
        Ok(entries
            .into_iter()
            .map(|e| e.get("user").cloned().unwrap_or(Value::Null))
            .collect())
    }

    /// Probe whether this Bitbucket instance accepts a BBQL `author.uuid`
    /// filter on the pull requests list endpoint. Returns false (and lets
    /// the caller fall back to unfiltered scanning + client-side matching)
    /// on any 4xx, since BBQL support/field names can vary.
    pub fn supports_author_query(
        &self,
        workspace: &str,
        repo: &str,
        uuids: &[String],
    ) -> Result<bool> {
        let url = format!(
            "{}/repositories/{workspace}/{repo}/pullrequests",
            self.base_url
        );
        let q = uuids
            .iter()
            .map(|u| format!("author.uuid=\"{u}\""))
            .collect::<Vec<_>>()
            .join(" OR ");
        let params = [
            ("state", "MERGED".to_string()),
            ("pagelen", "1".to_string()),
            ("q", q),
        ];
        match self.get(&url, &params) {
            Ok(_) => Ok(true),
            Err(e) => {
                if let Some(http_err) = e.downcast_ref::<HttpError>()
                    && http_err.is_client_error()
                {
                    return Ok(false);
                }
                Err(e)
            }
        }
    }

    /// Fetch every file's raw diffstat entry for a PR, unfiltered — exclude
    /// patterns are applied later by `summarize_diffstat`, not here, so a
    /// cached copy can be re-summarized if exclude patterns change between
    /// runs.
    pub fn fetch_diffstat_entries(
        &self,
        workspace: &str,
        repo: &str,
        pr_id: u64,
    ) -> Result<Vec<DiffstatFile>> {
        let url = format!(
            "{}/repositories/{workspace}/{repo}/pullrequests/{pr_id}/diffstat",
            self.base_url
        );
        let params = [("pagelen", PAGELEN.to_string())];
        let entries = self.paginate(&url, &params, |_, _| {})?;
        Ok(entries.iter().map(extract_diffstat_file).collect())
    }

    /// Fetch a PR's full unified diff as plain text (for --line-stats
    /// comment/source/blank classification). One extra API call per PR
    /// beyond the diffstat fetch, so this is only done when requested.
    pub fn fetch_pr_diff(&self, workspace: &str, repo: &str, pr_id: u64) -> Result<String> {
        let url = format!(
            "{}/repositories/{workspace}/{repo}/pullrequests/{pr_id}/diff",
            self.base_url
        );
        self.get_text(&url, &[])
    }
}

/// One file's contribution to a PR's diffstat, normalized down to the
/// fields this tool cares about. `status` is one of "added", "modified",
/// "removed", "renamed" as reported by Bitbucket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffstatFile {
    pub path: String,
    pub status: String,
    pub lines_added: i64,
    pub lines_removed: i64,
}

fn extract_diffstat_file(entry: &Value) -> DiffstatFile {
    let new_path = entry.pointer("/new/path").and_then(|v| v.as_str());
    let old_path = entry.pointer("/old/path").and_then(|v| v.as_str());
    let path = new_path.or(old_path).unwrap_or("").to_string();
    let status = entry
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("modified")
        .to_string();
    // binary files report null for these fields
    let lines_added = entry
        .get("lines_added")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let lines_removed = entry
        .get("lines_removed")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    DiffstatFile {
        path,
        status,
        lines_added,
        lines_removed,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use mockito::Server;

    #[test]
    fn get_sends_bearer_auth_and_accept_headers() {
        let mut server = Server::new();
        let mock = server
            .mock("GET", "/users/alice")
            .match_header("authorization", "Bearer secret-token")
            .match_header("accept", "application/json")
            .with_status(200)
            .with_body(r#"{"uuid": "{abc}", "display_name": "Alice"}"#)
            .create();

        let client = BitbucketClient::for_tests("secret-token", &server.url()).unwrap();
        let user = client.resolve_user("alice").unwrap();

        mock.assert();
        assert_eq!(
            user.get("display_name").and_then(|v| v.as_str()),
            Some("Alice")
        );
    }

    #[test]
    fn resolve_user_url_encodes_identifier() {
        let mut server = Server::new();
        let mock = server
            .mock("GET", "/users/alice%40example.com")
            .with_status(200)
            .with_body(r#"{"uuid": "{abc}"}"#)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        client.resolve_user("alice@example.com").unwrap();

        mock.assert();
    }

    #[test]
    fn resolve_user_404_is_client_error() {
        let mut server = Server::new();
        server
            .mock("GET", "/users/ghost")
            .with_status(404)
            .with_body(r#"{"error": {"message": "not found"}}"#)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let err = client.resolve_user("ghost").unwrap_err();
        let http_err = err.downcast_ref::<HttpError>().unwrap();
        assert!(http_err.is_client_error());
        assert_eq!(http_err.status.as_u16(), 404);
    }

    #[test]
    fn paginate_follows_next_links_across_pages() {
        let mut server = Server::new();
        let page1_mock = server
            .mock("GET", mockito::Matcher::Regex(r"^/repositories/ws/repo/pullrequests.*".into()))
            .match_query(mockito::Matcher::UrlEncoded("pagelen".into(), "2".into()))
            .with_status(200)
            .with_body(format!(
                r#"{{"values": [{{"id": 1}}, {{"id": 2}}], "next": "{}/repositories/ws/repo/pullrequests?page=2", "size": 3}}"#,
                server.url()
            ))
            .create();
        let page2_mock = server
            .mock("GET", "/repositories/ws/repo/pullrequests")
            .match_query(mockito::Matcher::UrlEncoded("page".into(), "2".into()))
            .with_status(200)
            .with_body(r#"{"values": [{"id": 3}], "size": 3}"#)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let url = format!("{}/repositories/ws/repo/pullrequests", server.url());
        let params = [("pagelen", "2".to_string())];
        let mut page_sizes = Vec::new();
        let all = client
            .paginate(&url, &params, |fetched, total| {
                page_sizes.push((fetched, total))
            })
            .unwrap();

        page1_mock.assert();
        page2_mock.assert();
        assert_eq!(all.len(), 3);
        assert_eq!(all[0].get("id").and_then(|v| v.as_u64()), Some(1));
        assert_eq!(all[2].get("id").and_then(|v| v.as_u64()), Some(3));
        assert_eq!(page_sizes, vec![(2, Some(3)), (3, Some(3))]);
    }

    #[test]
    fn paginate_stream_stops_early_when_on_item_returns_false() {
        let mut server = Server::new();
        // A second page must never be requested once on_item halts iteration.
        let page1_mock = server
            .mock("GET", "/repositories/ws/repo/pullrequests")
            .with_status(200)
            .with_body(format!(
                r#"{{"values": [{{"id": 1}}, {{"id": 2}}], "next": "{}/repositories/ws/repo/pullrequests?page=2"}}"#,
                server.url()
            ))
            .create();
        let page2_mock = server
            .mock("GET", "/repositories/ws/repo/pullrequests")
            .match_query(mockito::Matcher::UrlEncoded("page".into(), "2".into()))
            .with_status(200)
            .with_body(r#"{"values": [{"id": 3}]}"#)
            .expect(0)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let url = format!("{}/repositories/ws/repo/pullrequests", server.url());
        let mut seen = Vec::new();
        client
            .paginate_stream(
                &url,
                &[],
                |_, _| {},
                |item| {
                    seen.push(item.get("id").and_then(|v| v.as_u64()).unwrap());
                    false
                },
            )
            .unwrap();

        page1_mock.assert();
        page2_mock.assert();
        assert_eq!(seen, vec![1]);
    }

    #[test]
    fn get_retries_on_429_then_succeeds() {
        let mut server = Server::new();
        let rate_limited = server
            .mock("GET", "/users/alice")
            .with_status(429)
            .with_header("Retry-After", "0")
            .with_body("rate limited")
            .expect(1)
            .create();
        let ok = server
            .mock("GET", "/users/alice")
            .with_status(200)
            .with_body(r#"{"uuid": "{abc}"}"#)
            .expect(1)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let user = client.resolve_user("alice").unwrap();

        rate_limited.assert();
        ok.assert();
        assert_eq!(user.get("uuid").and_then(|v| v.as_str()), Some("{abc}"));
    }

    #[test]
    fn get_retries_on_server_error_then_succeeds() {
        let mut server = Server::new();
        let failing = server
            .mock("GET", "/users/alice")
            .with_status(503)
            .with_body("unavailable")
            .expect(1)
            .create();
        let ok = server
            .mock("GET", "/users/alice")
            .with_status(200)
            .with_body(r#"{"uuid": "{abc}"}"#)
            .expect(1)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let user = client.resolve_user("alice").unwrap();

        failing.assert();
        ok.assert();
        assert_eq!(user.get("uuid").and_then(|v| v.as_str()), Some("{abc}"));
    }

    #[test]
    fn build_member_index_indexes_by_username_nickname_and_display_name() {
        let mut server = Server::new();
        server
            .mock("GET", "/workspaces/ws/members")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [{"user": {"uuid": "{u1}", "username": "alice.a", "nickname": "ali", "display_name": "Alice Anderson"}}]}"#,
            )
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let index = client.build_member_index("ws").unwrap();

        for key in ["alice.a", "ali", "alice anderson"] {
            assert_eq!(
                index
                    .get(key)
                    .and_then(|m| m.get("uuid"))
                    .and_then(|v| v.as_str()),
                Some("{u1}"),
                "missing index entry for {key}"
            );
        }
    }

    #[test]
    fn build_member_index_returns_empty_map_on_client_error() {
        let mut server = Server::new();
        server
            .mock("GET", "/workspaces/ws/members")
            .match_query(mockito::Matcher::Any)
            .with_status(403)
            .with_body(r#"{"error": {"message": "forbidden"}}"#)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let index = client.build_member_index("ws").unwrap();
        assert!(index.is_empty());
    }

    #[test]
    fn supports_author_query_true_on_200() {
        let mut server = Server::new();
        server
            .mock("GET", "/repositories/ws/repo/pullrequests")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(r#"{"values": []}"#)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let supported = client
            .supports_author_query("ws", "repo", &["{u1}".to_string()])
            .unwrap();
        assert!(supported);
    }

    #[test]
    fn supports_author_query_false_on_4xx() {
        let mut server = Server::new();
        server
            .mock("GET", "/repositories/ws/repo/pullrequests")
            .match_query(mockito::Matcher::Any)
            .with_status(400)
            .with_body(r#"{"error": {"message": "invalid query"}}"#)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let supported = client
            .supports_author_query("ws", "repo", &["{u1}".to_string()])
            .unwrap();
        assert!(!supported);
    }

    #[test]
    fn fetch_diffstat_entries_normalizes_fields_across_files() {
        let mut server = Server::new();
        server
            .mock("GET", "/repositories/ws/repo/pullrequests/42/diffstat")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"status": "added", "new": {"path": "src/new.rs"}, "lines_added": 10, "lines_removed": 0},
                    {"status": "modified", "new": {"path": "src/old.rs"}, "old": {"path": "src/old.rs"}, "lines_added": 5, "lines_removed": null}
                ]}"#,
            )
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let files = client.fetch_diffstat_entries("ws", "repo", 42).unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].path, "src/new.rs");
        assert_eq!(files[0].status, "added");
        assert_eq!(files[0].lines_added, 10);
        assert_eq!(files[0].lines_removed, 0);
        assert_eq!(files[1].path, "src/old.rs");
        assert_eq!(files[1].status, "modified");
        assert_eq!(files[1].lines_added, 5);
        assert_eq!(files[1].lines_removed, 0);
    }

    #[test]
    fn fetch_pr_diff_returns_raw_text_body() {
        let mut server = Server::new();
        let mock = server
            .mock("GET", "/repositories/ws/repo/pullrequests/42/diff")
            .with_status(200)
            .with_header("content-type", "text/plain")
            .with_body("diff --git a/foo.py b/foo.py\n+print(1)\n")
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let text = client.fetch_pr_diff("ws", "repo", 42).unwrap();

        mock.assert();
        assert!(text.contains("+print(1)"));
    }

    #[test]
    fn list_workspace_members_unwraps_user_objects() {
        let mut server = Server::new();
        server
            .mock("GET", "/workspaces/ws/members")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(r#"{"values": [{"user": {"uuid": "{u1}", "display_name": "Alice"}}]}"#)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let members = client.list_workspace_members("ws", |_, _| {}).unwrap();
        assert_eq!(members.len(), 1);
        assert_eq!(
            members[0].get("display_name").and_then(|v| v.as_str()),
            Some("Alice")
        );
    }
}
