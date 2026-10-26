use crate::bitbucket::{BitbucketClient, HttpError};
use crate::progress::{progress, progress_done, status};

pub fn list_members(client: &BitbucketClient, workspace: &str, name_filter: Option<&str>) {
    status(&format!("Listing members of workspace '{workspace}'..."));

    let members = match client.list_workspace_members(workspace, |fetched, total| {
        let total_str = total
            .map(|t| t.to_string())
            .unwrap_or_else(|| "?".to_string());
        progress(&format!("  fetched: {fetched}/{total_str}"));
    }) {
        Ok(m) => m,
        Err(e) => {
            progress_done();
            eprintln!("ERROR: could not list members: {e}");
            if e.downcast_ref::<HttpError>().is_some() {
                eprintln!("  (hint: this endpoint needs the 'account' scope on your token)");
            }
            std::process::exit(1);
        }
    };
    progress_done();

    let needle = name_filter.map(|s| s.to_lowercase());
    let mut sorted = members.clone();
    sorted.sort_by_key(|m| {
        m.get("display_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_lowercase()
    });

    let mut shown = 0usize;
    for m in &sorted {
        let display_name = m.get("display_name").and_then(|v| v.as_str()).unwrap_or("");
        let username = m
            .get("username")
            .and_then(|v| v.as_str())
            .or_else(|| m.get("nickname").and_then(|v| v.as_str()))
            .unwrap_or("");
        let uuid = m.get("uuid").and_then(|v| v.as_str()).unwrap_or("");

        if let Some(needle) = &needle
            && !display_name.to_lowercase().contains(needle.as_str())
            && !username.to_lowercase().contains(needle.as_str())
        {
            continue;
        }
        shown += 1;
        println!("{display_name:<30} {username:<25} {uuid}");
    }

    status(&format!("\n{shown}/{} member(s) shown.", sorted.len()));
}
