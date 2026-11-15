//! Resolve configured user identifiers (UUID/username/nickname) to stable
//! UUIDs so PR authors can be matched reliably.
use crate::bitbucket::BitbucketClient;
use crate::config::Config;
use crate::progress::status;
use anyhow::Result;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// Resolve users to stable UUIDs so we match PR authors reliably. A UUID
/// given in config (e.g. "{abc-123-...}") is used as-is (needs no extra
/// scope). A username/nickname is first tried via /users/{id} (exact
/// match); if that fails (wrong case, nickname vs username, etc), fall
/// back to a case-insensitive search across workspace members. Both paths
/// need the `account` scope on the token.
pub(crate) fn resolve_users(
    client: &BitbucketClient,
    config: &Config,
) -> Result<(HashMap<String, String>, HashSet<String>)> {
    status(&format!(
        "Resolving {} user(s)...",
        config.scope.users.len()
    ));
    let mut uuid_to_name: HashMap<String, String> = HashMap::new();
    let mut raw_uuid_idents: HashSet<String> = HashSet::new();
    let mut member_index: Option<HashMap<String, Value>> = None;

    for ident in &config.scope.users {
        if ident.starts_with('{') && ident.ends_with('}') {
            uuid_to_name.insert(ident.clone(), ident.clone());
            raw_uuid_idents.insert(ident.clone());
            continue;
        }

        match client.resolve_user(ident) {
            Ok(acct) => {
                let uuid = acct
                    .get("uuid")
                    .and_then(|v| v.as_str())
                    .unwrap_or(ident)
                    .to_string();
                let name = acct
                    .get("display_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or(ident)
                    .to_string();
                uuid_to_name.insert(uuid, name);
                continue;
            }
            Err(e) => {
                if member_index.is_none() {
                    status(
                        "  direct lookup failed; fetching workspace members to search by name...",
                    );
                    member_index = Some(client.build_member_index(&config.scope.workspace)?);
                }
                // Guaranteed Some: either already populated from a prior
                // iteration, or just assigned above on this one.
                #[allow(clippy::unwrap_used)]
                let index = member_index.as_ref().unwrap();
                if let Some(member) = index.get(&ident.to_lowercase())
                    && let Some(uuid) = member.get("uuid").and_then(|v| v.as_str())
                {
                    let name = member
                        .get("display_name")
                        .and_then(|v| v.as_str())
                        .unwrap_or(ident)
                        .to_string();
                    uuid_to_name.insert(uuid.to_string(), name);
                    continue;
                }

                eprintln!("  WARNING: could not resolve user '{ident}': {e}");
                eprintln!(
                    "    (hint: usernames need the 'account' scope on your token; \
                     or pass the UUID directly in config to skip this lookup. \
                     Use --list-members to search by name.)"
                );
            }
        }
    }

    Ok((uuid_to_name, raw_uuid_idents))
}
