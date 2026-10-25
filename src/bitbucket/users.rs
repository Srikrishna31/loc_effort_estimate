//! User/member resolution: identifier -> account lookup, the
//! workspace-member index used as a fallback, and the raw --list-members
//! listing.
use super::{BitbucketClient, HttpError, PAGELEN};
use anyhow::Result;
use serde_json::Value;
use std::collections::HashMap;

impl BitbucketClient {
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
    pub fn build_member_index(&self, workspace: &str) -> Result<HashMap<String, Value>> {
        let encoded = urlencoding::encode(workspace);
        let url = format!("{}/workspaces/{encoded}/members", self.base_url);
        let params = [("pagelen", PAGELEN.to_string())];

        match self.paginate(&url, &params, |_, _| {}) {
            Ok(entries) => {
                let mut index = HashMap::new();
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
                    return Ok(HashMap::new());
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
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::super::BitbucketClient;
    use mockito::Server;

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
        let http_err = err.downcast_ref::<super::super::HttpError>().unwrap();
        assert!(http_err.is_client_error());
        assert_eq!(http_err.status.as_u16(), 404);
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
