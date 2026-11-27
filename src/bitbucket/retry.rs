//! Low-level HTTP GET with retry/backoff on 429, 5xx, and client-side
//! request timeouts, mirroring the Python client's `_request()`. Every
//! other submodule builds on top of `get`/`get_text` here instead of
//! touching `reqwest` directly.
use super::{BitbucketClient, HttpError};
use anyhow::{Result, anyhow};
use reqwest::blocking::Response;
use serde_json::Value;
use std::thread;
use std::time::Duration;

// Cold-cache re-scoring can hit sustained rate limits even with bounded
// concurrency. Give throttling more attempts without extending 5xx or
// timeout retries, and honor Bitbucket's Retry-After when supplied.
const MAX_RATE_LIMIT_ATTEMPTS: u32 = 10;
const MAX_RETRIES: u32 = 5;

impl BitbucketClient {
    /// GET with retry/backoff on 429, 5xx, and client-side timeouts.
    /// Returns the response body as raw bytes (fully read within the retry
    /// loop) so callers can decode either JSON or text; see `get`/`get_text`.
    fn request(&self, url: &str, params: &[(&str, String)]) -> Result<Vec<u8>> {
        for attempt in 1..=MAX_RATE_LIMIT_ATTEMPTS {
            let resp: Response = match self.client.get(url).query(&params.to_vec()).send() {
                Ok(resp) => resp,
                // A timed-out send() never reaches the status checks below,
                // so without this arm a single slow request (e.g. a large
                // diffstat) would fail the whole scan on the spot instead of
                // being retried like a 429/5xx.
                Err(e) if e.is_timeout() => {
                    if attempt >= MAX_RETRIES {
                        break;
                    }
                    retry_after_timeout(attempt);
                    continue;
                }
                Err(e) => return Err(e.into()),
            };
            let status = resp.status();

            if status.as_u16() == 429 {
                if attempt == MAX_RATE_LIMIT_ATTEMPTS {
                    return Err(anyhow!("Bitbucket rate limit (HTTP 429) persisted after {attempt} attempts"));
                }
                let wait = resp
                    .headers()
                    .get("Retry-After")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or_else(|| 2u64.pow(attempt.min(5)));
                eprintln!("  rate limited, waiting {wait}s...");
                thread::sleep(Duration::from_secs(wait));
                continue;
            }
            if status.as_u16() >= 500 {
                if attempt >= MAX_RETRIES {
                    break;
                }
                let wait = 2u64.pow(attempt);
                eprintln!("  server error {status}, retrying in {wait}s...");
                thread::sleep(Duration::from_secs(wait));
                continue;
            }
            if !status.is_success() {
                let message = resp.text().unwrap_or_default();
                return Err(HttpError { status, message }.into());
            }
            // The deadline set by the client's `.timeout()` covers the whole
            // request, so a stall can also surface here while reading the
            // body (e.g. a slow/huge diffstat) rather than from `send()`.
            match resp.bytes() {
                Ok(bytes) => return Ok(bytes.to_vec()),
                Err(e) if e.is_timeout() => {
                    if attempt >= MAX_RETRIES {
                        break;
                    }
                    retry_after_timeout(attempt);
                    continue;
                }
                Err(e) => return Err(e.into()),
            }
        }
        Err(anyhow!("Exceeded retries for GET {url}"))
    }

    /// GET a JSON endpoint with retry/backoff on 429, 5xx, and timeouts.
    pub(super) fn get(&self, url: &str, params: &[(&str, String)]) -> Result<Value> {
        Ok(serde_json::from_slice(&self.request(url, params)?)?)
    }

    /// GET a plain-text endpoint (e.g. a raw diff) with the same
    /// retry/backoff as `get`.
    pub(super) fn get_text(&self, url: &str, params: &[(&str, String)]) -> Result<String> {
        Ok(String::from_utf8(self.request(url, params)?)?)
    }
}

/// Shared backoff for a client-side request timeout, mirroring the
/// 5xx backoff (`2^attempt` seconds) since Bitbucket gave us no
/// `Retry-After` to honor.
fn retry_after_timeout(attempt: u32) {
    let wait = 2u64.pow(attempt);
    eprintln!("  request timed out, retrying in {wait}s...");
    thread::sleep(Duration::from_secs(wait));
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::super::BitbucketClient;
    use mockito::Server;
    use std::thread;
    use std::time::Duration;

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
    fn get_retries_on_timeout_then_succeeds() {
        let mut server = Server::new();
        let slow = server
            .mock("GET", "/users/alice")
            .with_chunked_body(|w| {
                thread::sleep(Duration::from_millis(300));
                w.write_all(b"too slow to matter")
            })
            .expect(1)
            .create();
        let ok = server
            .mock("GET", "/users/alice")
            .with_status(200)
            .with_body(r#"{"uuid": "{abc}"}"#)
            .expect(1)
            .create();

        let client = BitbucketClient::for_tests_with_timeout(
            "tok",
            &server.url(),
            Duration::from_millis(50),
        )
        .unwrap();
        let user = client.resolve_user("alice").unwrap();

        slow.assert();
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
}
