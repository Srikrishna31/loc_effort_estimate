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
}
