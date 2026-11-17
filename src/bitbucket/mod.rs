//! Bitbucket Cloud REST API client: construction, auth, and the small
//! pieces (`HttpError`, the normalized `DiffstatFile`) shared across the
//! retry/pagination/users/PR submodules.
mod pagination;
mod prs;
mod retry;
mod users;

use anyhow::Result;
use reqwest::StatusCode;
use reqwest::blocking::Client;
use std::time::Duration;

pub use prs::{DiffstatFile, TreeEntryKind};

pub const API_ROOT: &str = "https://api.bitbucket.org/2.0";
pub const PAGELEN: u32 = 50;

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

/// Default per-request timeout (connect + read). Requests that exceed this
/// are treated as retryable, the same as a 429/5xx response (see
/// `retry::request`), since Bitbucket occasionally stalls on large diffstats
/// rather than returning an error status.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

impl BitbucketClient {
    pub fn new(token: &str) -> Result<Self> {
        Self::with_base_url(token, API_ROOT, DEFAULT_TIMEOUT)
    }

    /// Construct a client pointed at an arbitrary base URL instead of the
    /// real Bitbucket API, so unit tests can exercise retry/pagination/error
    /// handling against a local mock server.
    fn with_base_url(token: &str, base_url: &str, timeout: Duration) -> Result<Self> {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::AUTHORIZATION,
            format!("Bearer {token}").parse()?,
        );
        headers.insert(reqwest::header::ACCEPT, "application/json".parse()?);
        let client = Client::builder()
            .default_headers(headers)
            .timeout(timeout)
            .build()?;
        Ok(Self {
            client,
            base_url: base_url.to_string(),
        })
    }

    #[cfg(test)]
    pub fn for_tests(token: &str, base_url: &str) -> Result<Self> {
        Self::with_base_url(token, base_url, DEFAULT_TIMEOUT)
    }

    /// Same as `for_tests` but with a caller-supplied timeout, so tests can
    /// exercise the client-side-timeout retry path without waiting out the
    /// real 30s default.
    #[cfg(test)]
    pub(crate) fn for_tests_with_timeout(
        token: &str,
        base_url: &str,
        timeout: Duration,
    ) -> Result<Self> {
        Self::with_base_url(token, base_url, timeout)
    }

    /// This client's configured base URL (`API_ROOT` in production, a
    /// mock server's URL under `for_tests`), so callers outside this
    /// module (e.g. `scan::match_prs_in_repo`) can build request URLs
    /// without hardcoding `API_ROOT` and silently bypassing test mocking.
    pub(crate) fn base_url(&self) -> &str {
        &self.base_url
    }
}
