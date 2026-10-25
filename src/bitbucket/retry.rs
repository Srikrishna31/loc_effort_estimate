//! Low-level HTTP GET with retry/backoff on 429 and 5xx, mirroring the
//! Python client's `_request()`. Every other submodule builds on top of
//! `get`/`get_text` here instead of touching `reqwest` directly.
use super::{BitbucketClient, HttpError};
use anyhow::{Result, anyhow};
use reqwest::blocking::Response;
use serde_json::Value;
use std::thread;
use std::time::Duration;

const MAX_RETRIES: u32 = 5;

impl BitbucketClient {
    /// GET with retry/backoff on 429 and 5xx. Returns the raw `Response` so
    /// callers can read either `.json()` or `.text()` as needed.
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
    pub(super) fn get(&self, url: &str, params: &[(&str, String)]) -> Result<Value> {
        Ok(self.request(url, params)?.json()?)
    }

    /// GET a plain-text endpoint (e.g. a raw diff) with the same
    /// retry/backoff as `get`.
    pub(super) fn get_text(&self, url: &str, params: &[(&str, String)]) -> Result<String> {
        Ok(self.request(url, params)?.text()?)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::super::BitbucketClient;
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
}
