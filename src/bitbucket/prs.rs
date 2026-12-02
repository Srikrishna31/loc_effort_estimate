//! Pull-request related endpoints: the BBQL author-filter capability
//! probe, diffstat fetch, and raw-diff fetch for --line-stats.
use super::{BitbucketClient, HttpError, PAGELEN};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One file's contribution to a PR's diffstat, normalized down to the
/// fields this tool cares about. `status` is one of "added", "modified",
/// "removed", "renamed" as reported by Bitbucket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffstatFile {
    pub path: String,
    pub status: String,
    pub lines_added: i64,
    pub lines_removed: i64,
    /// The file's path in the PR's *base* (pre-PR/destination) commit,
    /// when it differs from `path` (i.e. a rename) -- `None` for an
    /// unrenamed file. `#[serde(default)]` so cache entries written
    /// before this field existed still deserialize (cache miss-free
    /// upgrade, same convention as `CacheEntry::Legacy`). Used by
    /// `churn_stats`'s pre-PR raw-content fetch to look the file up
    /// under the name it actually had *before* the PR, since fetching a
    /// renamed file's pre-PR size by its new path would always 404.
    #[serde(default)]
    pub old_path: Option<String>,
    /// This file's line count in the PR's pre-PR (`destination.commit`)
    /// version, for the High-Churn Files denominator (`churn_stats`).
    /// `None` until `fetch::fetch_churn_file_content` (only run when
    /// `--file-churn` is set) fills it in; `Some(0)` for a brand-new file
    /// (no pre-PR version -- a 404) or a binary/untrackable file, both of
    /// which get churn % 0 regardless of `lines_added`/`lines_removed`
    /// (see `Row::churn_pct`). `#[serde(default)]` so cache entries
    /// written before this field existed still deserialize.
    #[serde(default)]
    pub pre_pr_lines: Option<i64>,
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
    let old_path = old_path.filter(|p| *p != path).map(str::to_string);
    DiffstatFile {
        path,
        status,
        lines_added,
        lines_removed,
        old_path,
        pre_pr_lines: None,
    }
}

impl BitbucketClient {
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
    /// comment/source/blank classification, and for --weighted-loc's
    /// scoring input -- see `weighted_loc`). One extra API call per PR
    /// beyond the diffstat fetch, so this is only done when requested.
    ///
    /// Comparison semantics (confirmed against Bitbucket **Cloud**, the
    /// only edition this client talks to -- see `API_ROOT` in
    /// `bitbucket/mod.rs`): no `topic` query param is sent here, so this
    /// is Cloud's default **direct two-dot diff** (source commit vs the
    /// destination branch's tip at diff-fetch time), *not* a three-dot
    /// merge-base comparison. `topic=true` would request the latter.
    /// `weighted_loc::DiffAnalysisInput`'s `comparison_mode` must record
    /// `DirectDiff` for any diff fetched by this function unless/until
    /// this call is changed to pass `topic=true`.
    pub fn fetch_pr_diff(&self, workspace: &str, repo: &str, pr_id: u64) -> Result<String> {
        let url = format!(
            "{}/repositories/{workspace}/{repo}/pullrequests/{pr_id}/diff",
            self.base_url
        );
        self.get_text(&url, &[])
    }

    /// Resolve the historical common ancestor of the PR's two immutable refs.
    pub(crate) fn fetch_merge_base(
        &self,
        workspace: &str,
        repo: &str,
        source: &str,
        destination: &str,
    ) -> Result<String> {
        anyhow::ensure!(
            !source.is_empty() && !destination.is_empty(),
            "missing PR commit refs"
        );
        let url = format!(
            "{}/repositories/{workspace}/{repo}/merge-base/{source}..{destination}",
            self.base_url
        );
        self.get(&url, &[])?
            .get("hash")
            .and_then(serde_json::Value::as_str)
            .filter(|hash| !hash.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| anyhow::anyhow!("Bitbucket did not return a merge-base hash"))
    }

    /// Fetch one file's full raw content at `commit` (`GET
    /// /repositories/{ws}/{repo}/src/{commit}/{path}`), for High-Churn
    /// Files' pre-PR line-count denominator (`churn_stats`). Returns
    /// `Ok(None)` on a 404 (file didn't exist at `commit` -- e.g. a
    /// brand-new file with no pre-PR content) rather than erroring, since
    /// that's an expected, meaningful outcome here, not a fetch failure;
    /// any other error (auth, network, 5xx) still propagates via `Err`.
    pub fn fetch_file_content_at(
        &self,
        workspace: &str,
        repo: &str,
        commit: &str,
        path: &str,
    ) -> Result<Option<String>> {
        if commit.is_empty() {
            return Ok(None);
        }
        let url = self.file_url(workspace, repo, commit, path)?;
        match self.get_text(url.as_str(), &[]) {
            Ok(text) => Ok(Some(text)),
            Err(e) => {
                if let Some(http_err) = e.downcast_ref::<HttpError>()
                    && http_err.status.as_u16() == 404
                {
                    return Ok(None);
                }
                Err(e)
            }
        }
    }

    fn file_url(
        &self,
        workspace: &str,
        repo: &str,
        commit: &str,
        path: &str,
    ) -> Result<reqwest::Url> {
        let mut url = reqwest::Url::parse(&self.base_url)?;
        url.path_segments_mut()
            .map_err(|()| anyhow::anyhow!("invalid Bitbucket API URL"))?
            .pop_if_empty()
            .extend(["repositories", workspace, repo, "src", commit])
            .extend(path.split('/'));
        Ok(url)
    }

    /// List the direct (non-recursive) children of `path` in `repo`'s
    /// tree at `commit` -- the directory-listing form of the same `GET
    /// /repositories/{ws}/{repo}/src/{commit}/{path}` endpoint
    /// `fetch_file_content_at` uses for file content; Bitbucket picks
    /// which form to serve based on whether `path` resolves to a file or
    /// a directory. For `COPY_FROM_UNTOUCHED_CODE_DETECTION_PLAN.md`'s
    /// tree-walk (`weighted_loc::copy_detect`). Recursing into
    /// subdirectories is deliberately the caller's job, not this
    /// endpoint's own `max_depth` query param -- Bitbucket's own docs
    /// warn that a `max_depth` set too high can time out (`555`) on a
    /// large repo, so the copy-detect walk always lists one directory
    /// at a time and follows each `commit_directory` entry's own `path`
    /// back into another call.
    #[allow(dead_code)] // reserved for copy-detect Step 4/5 wiring, not called from the scan pipeline yet
    pub fn fetch_tree_entries(
        &self,
        workspace: &str,
        repo: &str,
        commit: &str,
        path: &str,
    ) -> Result<Vec<TreeEntry>> {
        // Bitbucket requires a trailing slash to get the directory form
        // of this endpoint, including at the repo root (`path` empty)
        // -- without one, the same URL is instead treated as a file path
        // and 404s.
        let path = if path.is_empty() || path.ends_with('/') {
            path.to_string()
        } else {
            format!("{path}/")
        };
        let url = self.file_url(workspace, repo, commit, &path)?;
        let params = [("pagelen", PAGELEN.to_string())];
        let entries = self.paginate(url.as_str(), &params, |_, _| {})?;
        Ok(entries.iter().filter_map(extract_tree_entry).collect())
    }
}

/// One entry (file or directory) from a repo tree directory listing --
/// normalized down to the fields `weighted_loc::copy_detect`'s tree walk
/// needs. See `BitbucketClient::fetch_tree_entries`.
#[allow(dead_code)] // reserved for copy-detect Step 4/5 wiring, not constructed outside tests yet
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeEntry {
    /// Full path from the repo root (e.g. `"aeva/math/vec3.rs"`), not
    /// just the basename -- what `ExcludeMatcher::is_excluded` and the
    /// next recursive `fetch_tree_entries` call both expect.
    pub path: String,
    pub kind: TreeEntryKind,
    /// `true` when Bitbucket's own per-entry `attributes` list tags this
    /// file `"binary"` -- checked before any content fetch is attempted,
    /// since MinHashing binary content is meaningless and the content
    /// fetch itself is the expensive part of the tree walk.
    pub is_binary: bool,
}

#[allow(dead_code)] // reserved for copy-detect Step 4/5 wiring, not matched on outside tests yet
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeEntryKind {
    File,
    Directory,
}

fn extract_tree_entry(entry: &Value) -> Option<TreeEntry> {
    let path = entry.get("path").and_then(|v| v.as_str())?.to_string();
    let kind = match entry.get("type").and_then(|v| v.as_str())? {
        "commit_directory" => TreeEntryKind::Directory,
        "commit_file" => TreeEntryKind::File,
        // "commit_symlink" and anything else Bitbucket might add aren't
        // indexable content -- skipped rather than mis-filed as a file.
        _ => return None,
    };
    let is_binary = entry
        .get("attributes")
        .and_then(|v| v.as_array())
        .is_some_and(|attrs| attrs.iter().any(|a| a.as_str() == Some("binary")));
    Some(TreeEntry {
        path,
        kind,
        is_binary,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::super::BitbucketClient;
    use mockito::Server;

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
    fn fetch_file_content_at_returns_text_on_200() {
        let mut server = Server::new();
        let mock = server
            .mock("GET", "/repositories/ws/repo/src/abc123/src/foo.py")
            .with_status(200)
            .with_header("content-type", "text/plain")
            .with_body("line1\nline2\nline3\n")
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let text = client
            .fetch_file_content_at("ws", "repo", "abc123", "src/foo.py")
            .unwrap();

        mock.assert();
        assert_eq!(text, Some("line1\nline2\nline3\n".to_string()));
    }

    #[test]
    fn fetch_file_content_at_returns_none_on_404() {
        let mut server = Server::new();
        let mock = server
            .mock("GET", "/repositories/ws/repo/src/abc123/src/new_file.py")
            .with_status(404)
            .with_body(r#"{"error": {"message": "not found"}}"#)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let text = client
            .fetch_file_content_at("ws", "repo", "abc123", "src/new_file.py")
            .unwrap();

        mock.assert();
        assert_eq!(text, None);
    }

    #[test]
    fn fetch_file_content_at_returns_none_without_a_request_when_commit_is_empty() {
        // An empty `dest_commit_hash` means the PR list response never
        // carried a destination commit (shouldn't normally happen, but
        // must not crash) -- skip the request entirely rather than firing
        // a malformed URL at Bitbucket.
        let server = Server::new();
        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let text = client
            .fetch_file_content_at("ws", "repo", "", "src/foo.py")
            .unwrap();
        assert_eq!(text, None);
    }

    #[test]
    fn fetch_tree_entries_normalizes_files_and_directories() {
        use super::TreeEntryKind;

        let mut server = Server::new();
        let mock = server
            .mock("GET", "/repositories/ws/repo/src/abc123/aeva/")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"type": "commit_directory", "path": "aeva/math"},
                    {"type": "commit_file", "path": "aeva/README.md"},
                    {"type": "commit_file", "path": "aeva/logo.png", "attributes": ["binary"]}
                ]}"#,
            )
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let entries = client
            .fetch_tree_entries("ws", "repo", "abc123", "aeva")
            .unwrap();

        mock.assert();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].path, "aeva/math");
        assert_eq!(entries[0].kind, TreeEntryKind::Directory);
        assert!(!entries[0].is_binary);
        assert_eq!(entries[1].path, "aeva/README.md");
        assert_eq!(entries[1].kind, TreeEntryKind::File);
        assert!(!entries[1].is_binary);
        assert_eq!(entries[2].path, "aeva/logo.png");
        assert_eq!(entries[2].kind, TreeEntryKind::File);
        assert!(entries[2].is_binary);
    }

    #[test]
    fn fetch_tree_entries_requests_trailing_slash_for_the_root_path() {
        // Root path is "" -- must still request a trailing-slash URL
        // (`.../src/{commit}/`), not a bare `.../src/{commit}` (which
        // Bitbucket would 404 against, since without the slash it's
        // treated as a file path).
        let mut server = Server::new();
        let mock = server
            .mock("GET", "/repositories/ws/repo/src/abc123/")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(r#"{"values": []}"#)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let entries = client
            .fetch_tree_entries("ws", "repo", "abc123", "")
            .unwrap();

        mock.assert();
        assert!(entries.is_empty());
    }

    #[test]
    fn fetch_tree_entries_merges_across_pages() {
        let mut server = Server::new();
        let page1 = server
            .mock("GET", "/repositories/ws/repo/src/abc123/aeva/")
            .match_query(mockito::Matcher::UrlEncoded("pagelen".into(), "50".into()))
            .with_status(200)
            .with_body(format!(
                r#"{{"values": [{{"type": "commit_file", "path": "aeva/a.rs"}}], "next": "{}/repositories/ws/repo/src/abc123/aeva/?page=2"}}"#,
                server.url()
            ))
            .create();
        let page2 = server
            .mock("GET", "/repositories/ws/repo/src/abc123/aeva/")
            .match_query(mockito::Matcher::UrlEncoded("page".into(), "2".into()))
            .with_status(200)
            .with_body(r#"{"values": [{"type": "commit_file", "path": "aeva/b.rs"}]}"#)
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let entries = client
            .fetch_tree_entries("ws", "repo", "abc123", "aeva")
            .unwrap();

        page1.assert();
        page2.assert();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path, "aeva/a.rs");
        assert_eq!(entries[1].path, "aeva/b.rs");
    }

    #[test]
    fn fetch_tree_entries_skips_unrecognized_entry_types() {
        let mut server = Server::new();
        server
            .mock("GET", "/repositories/ws/repo/src/abc123/aeva/")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(
                r#"{"values": [
                    {"type": "commit_symlink", "path": "aeva/link"},
                    {"type": "commit_file", "path": "aeva/a.rs"}
                ]}"#,
            )
            .create();

        let client = BitbucketClient::for_tests("tok", &server.url()).unwrap();
        let entries = client
            .fetch_tree_entries("ws", "repo", "abc123", "aeva")
            .unwrap();

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, "aeva/a.rs");
    }
}
