//! Base HTTP client for GDELT APIs.

#![allow(dead_code)]

use crate::error::{GdeltError, Result};
use reqwest::{Client, Response};
use std::time::Duration;
use tracing::{debug, instrument, warn};

/// Base URLs for GDELT APIs
pub mod endpoints {
    pub const DOC_API: &str = "https://api.gdeltproject.org/api/v2/doc/doc";
    pub const GEO_API: &str = "https://api.gdeltproject.org/api/v2/geo/geo";
    pub const TV_API: &str = "https://api.gdeltproject.org/api/v2/tv/tv";
    pub const CONTEXT_API: &str = "https://api.gdeltproject.org/api/v2/context/context";

    // Data download URLs
    pub const MASTER_FILE_LIST: &str = "http://data.gdeltproject.org/gdeltv2/masterfilelist.txt";
    pub const MASTER_FILE_LIST_TRANSLATION: &str =
        "http://data.gdeltproject.org/gdeltv2/masterfilelist-translation.txt";
    pub const LAST_UPDATE: &str = "http://data.gdeltproject.org/gdeltv2/lastupdate.txt";
}

/// Configuration for the GDELT HTTP client
#[derive(Debug, Clone)]
pub struct ClientConfig {
    /// Total time allowed for an API or file-list request (connect + headers + body)
    pub timeout: Duration,
    /// Maximum time without progress while reading a data file
    pub download_idle_timeout: Duration,
    /// Time allowed to establish a TCP/TLS connection
    pub connect_timeout: Duration,
    /// Number of retries after the first attempt (0 = no retries)
    pub retries: u32,
    pub user_agent: String,
    /// Wait and retry when rate limited (shows countdown)
    pub wait_on_rate_limit: bool,
    /// Maximum wait time when rate limited (seconds)
    pub max_rate_limit_wait: u64,
    /// Base delay for exponential backoff between retries
    pub backoff_base: Duration,
    /// Upper bound for a single backoff delay
    pub backoff_max: Duration,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(30),
            download_idle_timeout: Duration::from_secs(60),
            connect_timeout: Duration::from_secs(10),
            retries: 3,
            user_agent: format!("gdelt-cli/{}", env!("CARGO_PKG_VERSION")),
            wait_on_rate_limit: false,
            max_rate_limit_wait: 120,
            backoff_base: Duration::from_millis(500),
            backoff_max: Duration::from_secs(10),
        }
    }
}

/// GDELT's documented request interval for the DOC/GEO/TV APIs.
const GDELT_RATE_LIMIT_INTERVAL_SECS: u64 = 5;

/// Rate-limit waits longer than this are not slept through automatically
/// unless `--wait-on-rate-limit` is given; the error is returned instead.
const MAX_AUTO_RATE_LIMIT_WAIT_SECS: u64 = 10;

/// Extra 429 retries allowed when `--wait-on-rate-limit` is given.
const MAX_RATE_LIMIT_RETRIES: u32 = 3;

/// Whether an HTTP status is worth retrying.
pub(crate) fn is_retryable_status(status: reqwest::StatusCode) -> bool {
    matches!(status.as_u16(), 429 | 500 | 502 | 503 | 504)
}

/// Parse a `Retry-After` header value: delta-seconds or an HTTP date.
pub(crate) fn parse_retry_after(value: &str) -> Option<u64> {
    let value = value.trim();
    if let Ok(secs) = value.parse::<u64>() {
        return Some(secs);
    }
    let when = chrono::DateTime::parse_from_rfc2822(value).ok()?;
    let delta = when.with_timezone(&chrono::Utc) - chrono::Utc::now();
    Some(delta.num_seconds().max(0) as u64)
}

/// GDELT sometimes answers an over-eager client with HTTP 200 and a short
/// plain-text body such as "Please limit requests to one every 5 seconds...".
pub(crate) fn is_rate_limit_body(body: &[u8]) -> bool {
    if body.len() > 1024 {
        return false;
    }
    let text = String::from_utf8_lossy(body).to_ascii_lowercase();
    let text = text.trim_start();
    text.starts_with("please limit requests") || text.starts_with("rate limit exceeded")
}

/// Exponential backoff with "equal jitter": half the delay is fixed, half random.
pub(crate) fn backoff_delay(attempt: u32, base: Duration, max: Duration) -> Duration {
    let exp = base
        .saturating_mul(2u32.saturating_pow(attempt.saturating_sub(1)))
        .min(max);
    let half = exp / 2;
    let jitter_range = half.as_millis() as u64;
    let jitter = if jitter_range == 0 {
        0
    } else {
        pseudo_random() % (jitter_range + 1)
    };
    half + Duration::from_millis(jitter)
}

/// Cheap non-cryptographic randomness for jitter (avoids a `rand` dependency).
fn pseudo_random() -> u64 {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut h = RandomState::new().build_hasher();
    h.write_u128(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default(),
    );
    h.finish()
}

/// A successful response body plus its content type.
#[derive(Debug, Clone)]
pub struct Fetched {
    pub body: bytes::Bytes,
    pub content_type: String,
}

/// Why an attempt failed, and whether/when to try again.
enum AttemptError {
    /// Retry after the given delay (None = use exponential backoff).
    Retry(GdeltError, Option<Duration>),
    /// Rate limited; `retry_after` in seconds.
    RateLimited(u64),
    /// Do not retry.
    Fatal(GdeltError),
}

/// Main HTTP client for GDELT APIs
#[derive(Debug, Clone)]
pub struct GdeltClient {
    client: Client,
    download_client: Client,
    config: ClientConfig,
}

impl GdeltClient {
    /// Create a new GDELT client with default configuration
    pub fn new() -> Result<Self> {
        Self::with_config(ClientConfig::default())
    }

    /// Create a new GDELT client with custom configuration
    pub fn with_config(config: ClientConfig) -> Result<Self> {
        let builder = || {
            Client::builder()
                .user_agent(&config.user_agent)
                .gzip(true)
                .brotli(true)
        };
        let client = builder()
            .timeout(config.timeout)
            .connect_timeout(config.connect_timeout.min(config.timeout))
            .build()?;
        let download_client = builder()
            .connect_timeout(config.connect_timeout)
            .read_timeout(config.download_idle_timeout)
            .build()?;

        Ok(Self {
            client,
            download_client,
            config,
        })
    }

    /// Create client with custom timeout
    pub fn with_timeout(timeout: Duration) -> Result<Self> {
        let config = ClientConfig {
            timeout,
            ..ClientConfig::default()
        };
        Self::with_config(config)
    }

    /// Get the underlying HTTP client
    pub fn inner(&self) -> &Client {
        &self.client
    }

    /// Get the client configuration
    pub fn config(&self) -> &ClientConfig {
        &self.config
    }

    /// Execute a GET request with retries and return the raw response.
    ///
    /// Retries cover connection errors, timeouts and retryable statuses, but
    /// not errors while reading the body; prefer [`Self::fetch`] for that.
    #[instrument(skip(self), fields(url = %url))]
    pub async fn get(&self, url: &str) -> Result<Response> {
        self.with_retries(&self.client, url, |resp| async move { Ok(resp) })
            .await
    }

    /// Execute a GET request with retries, reading the whole body inside the
    /// retry loop so that truncated or reset transfers are retried too.
    #[instrument(skip(self), fields(url = %url))]
    pub async fn fetch(&self, url: &str) -> Result<Fetched> {
        self.fetch_with(&self.client, url).await
    }

    async fn fetch_with(&self, client: &Client, url: &str) -> Result<Fetched> {
        self.with_retries(client, url, |resp| async move {
            let content_type = resp
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .to_string();
            let body = resp.bytes().await.map_err(Self::classify_transport)?;
            if !content_type.contains("html") && is_rate_limit_body(&body) {
                return Err(AttemptError::RateLimited(GDELT_RATE_LIMIT_INTERVAL_SECS));
            }
            Ok(Fetched { body, content_type })
        })
        .await
    }

    async fn with_retries<T, F, Fut>(&self, client: &Client, url: &str, read: F) -> Result<T>
    where
        F: Fn(Response) -> Fut,
        Fut: std::future::Future<Output = std::result::Result<T, AttemptError>>,
    {
        let mut attempt: u32 = 0;
        let mut rate_limit_waits: u32 = 0;

        loop {
            let outcome = match client.get(url).send().await {
                Ok(response) => Self::classify_response(response, &read).await,
                Err(e) => Err(Self::classify_transport(e)),
            };

            let err = match outcome {
                Ok(value) => return Ok(value),
                Err(err) => err,
            };

            match err {
                AttemptError::Fatal(e) => return Err(e),
                AttemptError::RateLimited(retry_after) => {
                    if self.config.wait_on_rate_limit && rate_limit_waits < MAX_RATE_LIMIT_RETRIES {
                        rate_limit_waits += 1;
                        let wait = retry_after.min(self.config.max_rate_limit_wait).max(1);
                        Self::countdown(wait, rate_limit_waits).await;
                        continue;
                    }
                    if attempt < self.config.retries && retry_after <= MAX_AUTO_RATE_LIMIT_WAIT_SECS
                    {
                        attempt += 1;
                        let backoff = backoff_delay(
                            attempt,
                            self.config.backoff_base,
                            self.config.backoff_max,
                        );
                        let wait = Duration::from_secs(retry_after).max(backoff);
                        warn!(
                            "Rate limited by GDELT; retrying in {:.1}s (attempt {}/{})",
                            wait.as_secs_f64(),
                            attempt,
                            self.config.retries
                        );
                        tokio::time::sleep(wait).await;
                        continue;
                    }
                    return Err(GdeltError::RateLimited {
                        retry_after_secs: retry_after,
                    });
                }
                AttemptError::Retry(e, delay) => {
                    if attempt >= self.config.retries {
                        return Err(e);
                    }
                    attempt += 1;
                    let backoff =
                        backoff_delay(attempt, self.config.backoff_base, self.config.backoff_max);
                    // Honour Retry-After on 5xx, but never wait longer than backoff_max.
                    let wait =
                        delay.map_or(backoff, |d| d.min(self.config.backoff_max).max(backoff));
                    warn!(
                        "{}; retrying in {:.1}s (attempt {}/{})",
                        e,
                        wait.as_secs_f64(),
                        attempt,
                        self.config.retries
                    );
                    tokio::time::sleep(wait).await;
                }
            }
        }
    }

    async fn classify_response<T, F, Fut>(
        response: Response,
        read: &F,
    ) -> std::result::Result<T, AttemptError>
    where
        F: Fn(Response) -> Fut,
        Fut: std::future::Future<Output = std::result::Result<T, AttemptError>>,
    {
        let status = response.status();
        let retry_after = response
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(parse_retry_after);

        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err(AttemptError::RateLimited(
                retry_after.unwrap_or(GDELT_RATE_LIMIT_INTERVAL_SECS),
            ));
        }

        if !status.is_success() {
            let err = GdeltError::Api {
                message: format!("Request failed: {}", status),
                status_code: Some(status.as_u16()),
            };
            return Err(if is_retryable_status(status) {
                AttemptError::Retry(err, retry_after.map(Duration::from_secs))
            } else {
                AttemptError::Fatal(err)
            });
        }

        read(response).await
    }

    fn classify_transport(e: reqwest::Error) -> AttemptError {
        if e.is_timeout() || e.is_connect() || e.is_body() || e.is_request() {
            debug!("Transient transport error: {}", e);
            AttemptError::Retry(GdeltError::Network(e), None)
        } else {
            AttemptError::Fatal(GdeltError::Network(e))
        }
    }

    async fn countdown(wait_time: u64, attempt: u32) {
        eprintln!(
            "Rate limited. Waiting {}s before retrying... (attempt {}/{})",
            wait_time, attempt, MAX_RATE_LIMIT_RETRIES
        );
        for remaining in (1..=wait_time).rev() {
            if remaining % 10 == 0 || remaining <= 5 {
                eprint!("\r  {} seconds remaining...  ", remaining);
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        eprintln!("\r  Retrying now...              ");
    }

    /// Execute a GET request and parse JSON response
    pub async fn get_json<T: serde::de::DeserializeOwned>(&self, url: &str) -> Result<T> {
        let fetched = self.fetch(url).await?;
        parse_json_body(&fetched.body, &fetched.content_type)
    }

    /// Execute a GET request and return text
    pub async fn get_text(&self, url: &str) -> Result<String> {
        let fetched = self.fetch(url).await?;
        Ok(String::from_utf8_lossy(&fetched.body).into_owned())
    }

    /// Execute a GET request and return bytes
    pub async fn get_bytes(&self, url: &str) -> Result<bytes::Bytes> {
        Ok(self.fetch(url).await?.body)
    }

    /// Download a data file with an idle timeout that resets on each read.
    pub async fn download_file(&self, url: &str) -> Result<bytes::Bytes> {
        Ok(self.fetch_with(&self.download_client, url).await?.body)
    }

    /// Build a URL with query parameters
    pub fn build_url(base: &str, params: &[(&str, &str)]) -> String {
        if params.is_empty() {
            return base.to_string();
        }

        let query: Vec<String> = params
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| format!("{}={}", k, urlencoding::encode(v)))
            .collect();

        if query.is_empty() {
            base.to_string()
        } else {
            format!("{}?{}", base, query.join("&"))
        }
    }
}

impl Default for GdeltClient {
    fn default() -> Self {
        Self::new().expect("Failed to create default GDELT client")
    }
}

/// Turn a GDELT API response body into `T`, mapping GDELT's plain-text and
/// HTML error pages to API errors instead of opaque JSON parse failures.
pub(crate) fn parse_json_body<T: serde::de::DeserializeOwned>(
    body: &[u8],
    content_type: &str,
) -> Result<T> {
    let text = String::from_utf8_lossy(body);
    let trimmed = text.trim();

    // If response is HTML, it's likely an error page
    let lower_head: String = trimmed
        .chars()
        .take(16)
        .collect::<String>()
        .to_ascii_lowercase();
    if content_type.contains("text/html")
        || lower_head.starts_with("<!doctype")
        || lower_head.starts_with("<html")
    {
        return Err(GdeltError::Api {
            message:
                "API returned HTML instead of JSON. The endpoint may be unavailable or deprecated."
                    .to_string(),
            status_code: None,
        });
    }

    // GDELT returns an empty body when a query matches nothing in some modes.
    if trimmed.is_empty() {
        return serde_json::from_str("{}").map_err(GdeltError::Json);
    }

    // If response is plain text (not JSON), it's likely an API error message
    if !trimmed.starts_with('{') && !trimmed.starts_with('[') {
        // Truncate long error messages (on a char boundary)
        let display_msg = if trimmed.chars().count() > 200 {
            format!("{}...", trimmed.chars().take(200).collect::<String>())
        } else {
            trimmed.to_string()
        };
        return Err(GdeltError::Api {
            message: format!("API error: {}", display_msg),
            status_code: None,
        });
    }

    serde_json::from_str(trimmed).map_err(GdeltError::Json)
}

/// URL encoding helper
mod urlencoding {
    pub fn encode(s: &str) -> String {
        url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_url_no_params() {
        let url = GdeltClient::build_url("https://example.com", &[]);
        assert_eq!(url, "https://example.com");
    }

    #[test]
    fn test_build_url_with_params() {
        let url = GdeltClient::build_url("https://example.com", &[("q", "test"), ("n", "10")]);
        assert_eq!(url, "https://example.com?q=test&n=10");
    }

    #[test]
    fn retry_after_parses_seconds_and_http_dates() {
        assert_eq!(parse_retry_after("17"), Some(17));
        assert_eq!(parse_retry_after(" 3 "), Some(3));
        assert_eq!(
            parse_retry_after("Wed, 21 Oct 2015 07:28:00 GMT"),
            Some(0),
            "past dates mean now"
        );
        let future = (chrono::Utc::now() + chrono::Duration::seconds(90)).to_rfc2822();
        let secs = parse_retry_after(&future).unwrap();
        assert!((85..=90).contains(&secs), "got {secs}");
        assert_eq!(parse_retry_after("soon"), None);
    }

    #[test]
    fn backoff_grows_and_is_capped_with_jitter() {
        let base = Duration::from_millis(100);
        let max = Duration::from_millis(1000);
        for _ in 0..50 {
            let d1 = backoff_delay(1, base, max);
            assert!(
                d1 >= Duration::from_millis(50) && d1 <= Duration::from_millis(100),
                "{d1:?}"
            );
            let d3 = backoff_delay(3, base, max);
            assert!(
                d3 >= Duration::from_millis(200) && d3 <= Duration::from_millis(400),
                "{d3:?}"
            );
            let d10 = backoff_delay(10, base, max);
            assert!(d10 >= Duration::from_millis(500) && d10 <= max, "{d10:?}");
        }
    }

    #[test]
    fn retryable_statuses() {
        use reqwest::StatusCode;
        for s in [429u16, 500, 502, 503, 504] {
            assert!(is_retryable_status(StatusCode::from_u16(s).unwrap()), "{s}");
        }
        for s in [400u16, 401, 403, 404, 501] {
            assert!(
                !is_retryable_status(StatusCode::from_u16(s).unwrap()),
                "{s}"
            );
        }
    }

    #[test]
    fn detects_gdelt_rate_limit_text() {
        assert!(is_rate_limit_body(
            b"Please limit requests to one every 5 seconds."
        ));
        assert!(!is_rate_limit_body(b"{\"articles\": []}"));
        assert!(!is_rate_limit_body(&vec![b'P'; 4096]));
    }

    #[test]
    fn test_build_url_encodes_spaces() {
        let url = GdeltClient::build_url("https://example.com", &[("q", "hello world")]);
        assert_eq!(url, "https://example.com?q=hello+world");
    }
}
