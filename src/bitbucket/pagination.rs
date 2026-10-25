//! Cursor-following pagination over Bitbucket's `values`/`next`/`size`
//! paginated list endpoints, shared by every "list X" call in `users.rs`
//! and `prs.rs`.
use super::BitbucketClient;
use anyhow::Result;
use serde_json::Value;

/// A single fetched page: the `values` array plus pagination metadata.
pub(super) struct Page {
    pub values: Vec<Value>,
    pub next: Option<String>,
    pub size: Option<u64>,
}

impl BitbucketClient {
    pub(super) fn get_page(&self, url: &str, params: &[(&str, String)]) -> Result<Page> {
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
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::super::BitbucketClient;
    use mockito::Server;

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
}
