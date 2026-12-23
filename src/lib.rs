//! The official client for the [Wonkka API](https://wonkka.app/developers).
//!
//! ```no_run
//! use wonkka::{OrdersListParams, Wonkka};
//!
//! let wonkka = Wonkka::new(std::env::var("WONKKA_API_KEY").unwrap());
//! let orders = wonkka.orders().list(&OrdersListParams {
//!     status: Some("confirmed".into()),
//!     ..Default::default()
//! })?;
//! # Ok::<(), wonkka::Error>(())
//! ```
//!
//! This file is the hand-written part: one request, sent again when it failed
//! on the way, with the API's errors as [`Error`], a walk over every page of a list and the check of a webhook's
//! signature. Everything that follows the API's contract (the types and one
//! method per endpoint) is generated into `api.rs`.

use std::collections::hash_map::RandomState;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::hash::BuildHasher;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::prelude::{Engine, BASE64_STANDARD};
use hmac::{Hmac, KeyInit, Mac};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use sha2::Sha256;

mod api;
pub use api::*;

/// Where the API lives unless [`WonkkaBuilder::base_url`] says otherwise.
pub const DEFAULT_BASE_URL: &str = "https://api.wonkka.app/v1";

/// How old or how far ahead a webhook may be, in seconds, unless told otherwise.
pub const DEFAULT_WEBHOOK_TOLERANCE_SECS: u64 = 300;

/// The SDK's version, as in `Cargo.toml`. The `User-Agent` carries it.
pub const VERSION: &str = "1.4.0";

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const DEFAULT_MAX_RETRIES: u32 = 2;

/// The statuses that say "send it again": nothing was wrong with the request.
const RETRYABLE: [u16; 6] = [408, 429, 500, 502, 503, 504];
/// The longest the client waits because the API asked it to, in seconds.
const LONGEST_WAIT: f64 = 60.0;

/// The hosts http is allowed towards: the machine itself.
const LOCAL_HOSTS: [&str; 4] = ["localhost", "127.0.0.1", "[::1]", "host.docker.internal"];

/// The client. Its resources are methods: `wonkka.products().list(..)`.
#[derive(Clone)]
pub struct Wonkka {
    api_key: String,
    base_url: String,
    max_retries: u32,
    agent: ureq::Agent,
}

/// Never the key: this is what `{:?}` prints into a log.
impl fmt::Debug for Wonkka {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Wonkka")
            .field("api_key", &"[redacted]")
            .field("base_url", &self.base_url)
            .field("max_retries", &self.max_retries)
            .finish_non_exhaustive()
    }
}

/// Whether a base URL would carry the key in the clear: only https is used,
/// except towards the machine itself.
fn insecure(base_url: &str) -> bool {
    let lower = base_url.to_ascii_lowercase();
    if lower.starts_with("https://") {
        return false;
    }
    let Some(rest) = lower.strip_prefix("http://") else {
        return true;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    // What comes after the last "@" is the host; a port follows the last ":"
    // outside an IPv6 address's brackets.
    let host_and_port = authority.rsplit('@').next().unwrap_or("");
    let host = match host_and_port.rfind(':') {
        Some(colon) if !host_and_port[colon..].contains(']') => &host_and_port[..colon],
        _ => host_and_port,
    };
    !LOCAL_HOSTS.contains(&host)
}

/// An id as one segment of a path. `.` and `..` are refused: a URL reads
/// them as "this folder" and "the one above", however they are encoded, so
/// the request would reach another endpoint.
pub(crate) fn segment(id: &str) -> Result<String, Error> {
    if id == "." || id == ".." {
        return Err(Error::Request(format!("\"{id}\" is not an id.")));
    }
    Ok(encode(id))
}

impl Wonkka {
    /// A client for the key, against the production URL with a 30 second
    /// timeout and 2 retries. A key that starts with `wk_test_` talks to the
    /// sandbox.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::builder(api_key).build()
    }

    /// A client with another base URL, timeout or number of retries.
    pub fn builder(api_key: impl Into<String>) -> WonkkaBuilder {
        WonkkaBuilder {
            api_key: api_key.into(),
            base_url: DEFAULT_BASE_URL.to_string(),
            timeout: DEFAULT_TIMEOUT,
            max_retries: DEFAULT_MAX_RETRIES,
        }
    }

    /// One call: the request, sent again while it fails on the way or on
    /// Wonkka's side. A refusal becomes [`Error::Api`], no answer at all
    /// [`Error::Connection`]; the answer is read as `T`.
    pub(crate) fn send<B: Serialize, T: DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        query: Query,
        body: Option<&B>,
    ) -> Result<T, Error> {
        if insecure(&self.base_url) {
            return Err(Error::Request(
                "The base URL must use https (http is only for a local address).".to_string(),
            ));
        }
        let mut url = format!("{}{}", self.base_url, path);
        if !query.0.is_empty() {
            url.push('?');
            url.push_str(&query.0);
        }
        let json = body
            .map(|body| serde_json::to_vec(body).map_err(Error::Decode))
            .transpose()?;
        // One key for every attempt of this call: a write that was applied but
        // whose answer was lost is answered again, never applied twice.
        let idempotency_key = (method != "GET").then(uuid_v4);

        let mut attempt = 0;
        loop {
            let failure =
                match self.attempt(method, &url, json.as_deref(), idempotency_key.as_deref()) {
                    Ok(answer) if (200..300).contains(&answer.status) => {
                        // An empty answer is read as JSON's null, so `()` and
                        // `Option` work.
                        let json = if answer.text.is_empty() {
                            "null"
                        } else {
                            &answer.text
                        };
                        return serde_json::from_str(json).map_err(Error::Decode);
                    }
                    Ok(answer) => {
                        let error = refusal(answer.status, &answer.text, answer.request_id);
                        let again = RETRYABLE.contains(&answer.status)
                            || error.code() == Some("idempotency.in_progress");
                        if !again {
                            return Err(error);
                        }
                        (error, answer.retry_after)
                    }
                    Err(error) => (Error::Connection(error), None),
                };
            let (error, retry_after) = failure;
            if attempt >= self.max_retries {
                return Err(error);
            }
            attempt += 1;
            std::thread::sleep(wait_before(attempt, retry_after.as_deref()));
        }
    }

    /// One attempt: what the API answered, whatever its status.
    fn attempt(
        &self,
        method: &str,
        url: &str,
        json: Option<&[u8]>,
        idempotency_key: Option<&str>,
    ) -> Result<Answer, ConnectionError> {
        let mut request = ureq::http::Request::builder()
            .method(method)
            .uri(url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("User-Agent", format!("wonkka-rust/{VERSION}"));
        if let Some(key) = idempotency_key {
            request = request.header("Idempotency-Key", key);
        }
        let mut response = match json {
            Some(json) => request
                .header("Content-Type", "application/json")
                .body(json)
                .map_err(ConnectionError::new)
                .and_then(|request| self.agent.run(request).map_err(ConnectionError::new)),
            None => request
                .body(())
                .map_err(ConnectionError::new)
                .and_then(|request| self.agent.run(request).map_err(ConnectionError::new)),
        }?;
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
        };
        let request_id = header("x-request-id");
        let retry_after = header("retry-after");
        let text = response
            .body_mut()
            .with_config()
            .limit(MAX_RESPONSE_BYTES)
            .lossy_utf8(true)
            .read_to_string()
            .map_err(ConnectionError::new)?;
        Ok(Answer {
            status: response.status().as_u16(),
            text,
            request_id,
            retry_after,
        })
    }
}

/// What one attempt got back.
struct Answer {
    status: u16,
    text: String,
    request_id: Option<String>,
    retry_after: Option<String>,
}

/// How long to wait before retry number `attempt` (1, 2, ...): what the API
/// asked for, or a wait that grows with each retry.
fn wait_before(attempt: u32, retry_after: Option<&str>) -> Duration {
    let asked = retry_after
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|seconds| seconds.is_finite() && *seconds >= 0.0);
    if let Some(seconds) = asked {
        return Duration::from_secs_f64(seconds.min(LONGEST_WAIT));
    }
    let ceiling = (0.5 * 2_f64.powi(attempt.saturating_sub(1).min(16) as i32)).min(8.0);
    // 53 random bits make a fraction between 0 and 1.
    let fraction = (random_u64() >> 11) as f64 / (1_u64 << 53) as f64;
    Duration::from_secs_f64(ceiling * (0.5 + fraction / 2.0))
}

/// 64 random bits. Each `RandomState` is keyed from the system's randomness,
/// so its hash of anything is as unpredictable as the key.
fn random_u64() -> u64 {
    RandomState::new().hash_one(std::thread::current().id())
}

/// A random UUID (version 4), for a call's `Idempotency-Key`.
fn uuid_v4() -> String {
    let high = random_u64().to_be_bytes();
    let low = random_u64().to_be_bytes();
    let mut bytes = [0_u8; 16];
    bytes[..8].copy_from_slice(&high);
    bytes[8..].copy_from_slice(&low);
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

/// A list of a big catalog can be heavier than ureq's own 10 MB limit.
const MAX_RESPONSE_BYTES: u64 = 256 * 1024 * 1024;

/// What the API said when it refused. A body that is not the API's JSON (a
/// proxy's HTML page, say) still gives an error, with code `server.error`.
fn refusal(status: u16, text: &str, header_request_id: Option<String>) -> Error {
    let answer: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    let field = |name: &str| {
        answer
            .get(name)
            .and_then(|value| value.as_str())
            .map(str::to_string)
    };
    Error::Api {
        code: field("code").unwrap_or_else(|| "server.error".to_string()),
        message: field("message")
            .unwrap_or_else(|| format!("The request failed with status {status}.")),
        status,
        request_id: field("request_id")
            .filter(|id| !id.is_empty())
            .or(header_request_id),
        issues: answer
            .get("issues")
            .and_then(|issues| Vec::<Issue>::deserialize(issues).ok())
            .unwrap_or_default(),
    }
}

/// The options of a client: `Wonkka::builder(key).base_url(url).build()`.
#[derive(Clone)]
pub struct WonkkaBuilder {
    api_key: String,
    base_url: String,
    timeout: Duration,
    max_retries: u32,
}

/// Never the key: this is what `{:?}` prints into a log.
impl fmt::Debug for WonkkaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WonkkaBuilder")
            .field("api_key", &"[redacted]")
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .field("max_retries", &self.max_retries)
            .finish()
    }
}

impl WonkkaBuilder {
    /// Another address for the API, without the trailing slash.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// How long to wait for each answer before giving up on it. 30 seconds
    /// unless set.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// How many times a request that failed on the way or on Wonkka's side is
    /// sent again. 2 unless set; 0 never retries.
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    pub fn build(self) -> Wonkka {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(self.timeout))
            // A refusal is read with its body, not turned into a bare status.
            .http_status_as_error(false)
            .build()
            .new_agent();
        Wonkka {
            api_key: self.api_key,
            base_url: self.base_url.trim_end_matches('/').to_string(),
            max_retries: self.max_retries,
            agent,
        }
    }
}

/// Why a call failed.
#[derive(Debug)]
pub enum Error {
    /// The API refused the request. Branch on `code`, never on the message.
    Api {
        code: String,
        message: String,
        status: u16,
        request_id: Option<String>,
        issues: Vec<Issue>,
    },
    /// The request never got an answer, on any attempt.
    Connection(ConnectionError),
    /// The answer (or the body to send) is not the JSON that was expected.
    Decode(serde_json::Error),
    /// The request was not sent: an id that cannot be one, or a base URL
    /// that would carry the key in the clear.
    Request(String),
}

impl Error {
    /// The API's code of a refusal: `"order.cannot_move"`.
    pub fn code(&self) -> Option<&str> {
        match self {
            Error::Api { code, .. } => Some(code),
            _ => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api { code, message, .. } => write!(f, "{message} ({code})"),
            Error::Connection(error) => error.fmt(f),
            Error::Decode(error) => write!(f, "unexpected JSON: {error}"),
            Error::Request(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Api { .. } | Error::Request(_) => None,
            Error::Connection(error) => Some(error),
            Error::Decode(error) => Some(error),
        }
    }
}

/// The request never got an answer: the connection failed, or the answer took
/// longer than the client's timeout. Its source is the cause.
#[derive(Debug)]
pub struct ConnectionError(Box<dyn std::error::Error + Send + Sync>);

impl ConnectionError {
    fn new(cause: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self(Box::new(cause))
    }
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "The request to Wonkka got no answer: {}", self.0)
    }
}

impl std::error::Error for ConnectionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.0.as_ref())
    }
}

/// One field the API did not accept, in [`Error::Api`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Issue {
    pub path: String,
    pub message: String,
}

/// The query string of a request, built by the generated methods.
#[derive(Default)]
pub(crate) struct Query(String);

impl Query {
    /// Adds `name=value`, unless the value is absent.
    pub(crate) fn push(&mut self, name: &str, value: &impl QueryValue) {
        let Some(text) = value.text() else { return };
        if !self.0.is_empty() {
            self.0.push('&');
        }
        self.0.push_str(&encode(name));
        self.0.push('=');
        self.0.push_str(&encode(&text));
    }
}

/// How a query value is written: booleans as `true`/`false`, as JSON does.
pub(crate) trait QueryValue {
    fn text(&self) -> Option<String>;
}

impl QueryValue for String {
    fn text(&self) -> Option<String> {
        Some(self.clone())
    }
}

impl QueryValue for i64 {
    fn text(&self) -> Option<String> {
        Some(self.to_string())
    }
}

impl QueryValue for f64 {
    fn text(&self) -> Option<String> {
        Some(self.to_string())
    }
}

impl QueryValue for bool {
    fn text(&self) -> Option<String> {
        Some(self.to_string())
    }
}

impl QueryValue for serde_json::Value {
    fn text(&self) -> Option<String> {
        match self {
            serde_json::Value::Null => None,
            serde_json::Value::String(text) => Some(text.clone()),
            other => Some(other.to_string()),
        }
    }
}

impl<T: QueryValue> QueryValue for Option<T> {
    fn text(&self) -> Option<String> {
        self.as_ref().and_then(QueryValue::text)
    }
}

/// Percent-encodes everything but RFC 3986's unreserved characters, so an id
/// like `ext:A/1` stays one path segment and one query value.
pub(crate) fn encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                encoded.push(byte as char)
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

/// A request without a body, for the generated methods.
pub(crate) const NO_BODY: Option<&()> = None;

/// Reads a field that may be left out, set or cleared: a `null` in the JSON
/// becomes `Some(None)`, where serde alone would read it as left out.
pub(crate) fn nullable<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

/// One page of a list. Every `...List` of the API is one.
pub trait Page {
    type Item;

    /// The page's items and the cursor of the next page, if there is one.
    fn into_page(self) -> (Vec<Self::Item>, Option<String>);
}

/// Every item of a list, page after page. `fetch` is given the cursor of the
/// page to ask for (`None` for the first):
///
/// ```no_run
/// # use wonkka::{paginate, ProductsListParams, Wonkka};
/// # let wonkka = Wonkka::new("wk_test_...");
/// for product in paginate(|cursor| {
///     wonkka.products().list(&ProductsListParams {
///         limit: Some(100),
///         cursor,
///         ..Default::default()
///     })
/// }) {
///     println!("{}", product?.name);
/// }
/// # Ok::<(), wonkka::Error>(())
/// ```
///
/// A failed request is yielded once as `Err`, and the walk ends there.
pub fn paginate<P, F>(fetch: F) -> Paginate<P, F>
where
    P: Page,
    F: FnMut(Option<String>) -> Result<P, Error>,
{
    Paginate {
        fetch,
        cursor: None,
        items: Vec::new().into_iter(),
        done: false,
    }
}

/// The iterator of [`paginate`].
pub struct Paginate<P: Page, F> {
    fetch: F,
    cursor: Option<String>,
    items: std::vec::IntoIter<P::Item>,
    done: bool,
}

impl<P, F> Iterator for Paginate<P, F>
where
    P: Page,
    F: FnMut(Option<String>) -> Result<P, Error>,
{
    type Item = Result<P::Item, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(item) = self.items.next() {
                return Some(Ok(item));
            }
            if self.done {
                return None;
            }
            match (self.fetch)(self.cursor.take()) {
                Ok(page) => {
                    let (items, next_cursor) = page.into_page();
                    // The events feed keeps its cursor on an empty page:
                    // nothing is left.
                    self.done = items.is_empty() || next_cursor.is_none();
                    self.cursor = next_cursor;
                    self.items = items.into_iter();
                }
                Err(error) => {
                    self.done = true;
                    return Some(Err(error));
                }
            }
        }
    }
}

/// Why a webhook was not accepted.
#[derive(Debug)]
pub enum WebhookError {
    /// `webhook-id`, `webhook-timestamp` or `webhook-signature` is missing.
    MissingHeaders,
    /// The timestamp is not a number, or is further than the tolerance from now.
    Timestamp,
    /// The secret is empty, or is not `whsec_` followed by base64.
    Secret,
    /// No signature of the request matches: it does not come from Wonkka, or
    /// its body was altered.
    Signature,
    /// The signature is right, but the body is not an event.
    Body(serde_json::Error),
}

impl fmt::Display for WebhookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WebhookError::MissingHeaders => {
                f.write_str("The webhook is missing its signature headers.")
            }
            WebhookError::Timestamp => f.write_str("The webhook is too old."),
            WebhookError::Secret => f.write_str("The webhook secret is not valid."),
            WebhookError::Signature => f.write_str("The webhook's signature does not match."),
            WebhookError::Body(error) => write!(f, "The webhook's body is not an event: {error}"),
        }
    }
}

impl std::error::Error for WebhookError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            WebhookError::Body(error) => Some(error),
            _ => None,
        }
    }
}

/// The headers of a webhook request, in whatever shape the server has them:
/// a map or a list of pairs of strings.
pub trait WebhookHeaders {
    /// The value of a header. `name` is lowercase; the lookup must not care
    /// about the case the request used.
    fn header(&self, name: &str) -> Option<&str>;
}

fn find<'a, K, V>(pairs: impl IntoIterator<Item = (&'a K, &'a V)>, name: &str) -> Option<&'a str>
where
    K: AsRef<str> + 'a,
    V: AsRef<str> + 'a,
{
    pairs
        .into_iter()
        .find(|(key, _)| key.as_ref().eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_ref())
}

impl<K: AsRef<str>, V: AsRef<str>, S: BuildHasher> WebhookHeaders for HashMap<K, V, S> {
    fn header(&self, name: &str) -> Option<&str> {
        find(self, name)
    }
}

impl<K: AsRef<str>, V: AsRef<str>> WebhookHeaders for BTreeMap<K, V> {
    fn header(&self, name: &str) -> Option<&str> {
        find(self, name)
    }
}

impl<K: AsRef<str>, V: AsRef<str>> WebhookHeaders for [(K, V)] {
    fn header(&self, name: &str) -> Option<&str> {
        find(self.iter().map(|(key, value)| (key, value)), name)
    }
}

impl<K: AsRef<str>, V: AsRef<str>, const N: usize> WebhookHeaders for [(K, V); N] {
    fn header(&self, name: &str) -> Option<&str> {
        self.as_slice().header(name)
    }
}

impl<K: AsRef<str>, V: AsRef<str>> WebhookHeaders for Vec<(K, V)> {
    fn header(&self, name: &str) -> Option<&str> {
        self.as_slice().header(name)
    }
}

/// The event of a webhook, once its signature is checked. `body` is the raw
/// request body, before any parsing; `tolerance_secs` is how far from now its
/// timestamp may be ([`DEFAULT_WEBHOOK_TOLERANCE_SECS`]).
///
/// Fails when the request does not come from Wonkka, was altered, or is
/// older than the tolerance.
pub fn verify_webhook<H: WebhookHeaders + ?Sized>(
    body: impl AsRef<[u8]>,
    headers: &H,
    secret: &str,
    tolerance_secs: u64,
) -> Result<Event, WebhookError> {
    let body = body.as_ref();
    let present = |name: &str| headers.header(name).filter(|value| !value.is_empty());
    let (Some(id), Some(timestamp), Some(signatures)) = (
        present("webhook-id"),
        present("webhook-timestamp"),
        present("webhook-signature"),
    ) else {
        return Err(WebhookError::MissingHeaders);
    };
    let sent_at: i64 = timestamp.parse().map_err(|_| WebhookError::Timestamp)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64);
    if now.abs_diff(sent_at) > tolerance_secs {
        return Err(WebhookError::Timestamp);
    }
    let key = BASE64_STANDARD
        .decode(secret.strip_prefix("whsec_").unwrap_or(secret))
        .map_err(|_| WebhookError::Secret)?;
    // An empty key would accept a signature anyone can compute.
    if key.is_empty() {
        return Err(WebhookError::Secret);
    }
    let mut mac = Hmac::<Sha256>::new_from_slice(&key).map_err(|_| WebhookError::Secret)?;
    mac.update(id.as_bytes());
    mac.update(b".");
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(body);
    // The header may carry several signatures while a secret is rotated.
    let matches = signatures.split(' ').any(|entry| {
        entry
            .strip_prefix("v1,")
            .and_then(|signature| BASE64_STANDARD.decode(signature).ok())
            // `verify_slice` compares in constant time.
            .is_some_and(|signature| mac.clone().verify_slice(&signature).is_ok())
    });
    if !matches {
        return Err(WebhookError::Signature);
    }
    serde_json::from_slice(body).map_err(WebhookError::Body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_is_the_manifests() {
        assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn an_idempotency_key_is_a_random_uuid() {
        let key = uuid_v4();
        let shape: Vec<usize> = key.split('-').map(str::len).collect();
        assert_eq!(shape, [8, 4, 4, 4, 12]);
        assert_eq!(&key[14..15], "4");
        assert!(matches!(&key[19..20], "8" | "9" | "a" | "b"));
        assert_ne!(key, uuid_v4());
    }

    #[test]
    fn a_retry_waits_what_the_api_asked_or_a_growing_while() {
        assert_eq!(wait_before(1, Some("1")), Duration::from_secs(1));
        assert_eq!(wait_before(1, Some("600")), Duration::from_secs(60));
        for (attempt, ceiling) in [(1, 0.5), (2, 1.0), (3, 2.0), (9, 8.0)] {
            let waited = wait_before(attempt, None).as_secs_f64();
            assert!(waited >= ceiling / 2.0 && waited <= ceiling);
            // A `Retry-After` that is not a number is not followed.
            assert!(wait_before(attempt, Some("soon")).as_secs_f64() <= ceiling);
        }
    }

    #[test]
    fn a_field_is_left_out_set_or_cleared() {
        let write = CustomerWrite {
            name: Some(Some("Paula".into())),
            email: Some(None),
            ..Default::default()
        };
        let json = serde_json::to_string(&write).unwrap();
        assert_eq!(json, r#"{"name":"Paula","email":null}"#);
        assert_eq!(serde_json::from_str::<CustomerWrite>(&json).unwrap(), write);
    }

    #[test]
    fn a_query_leaves_out_what_is_absent_and_encodes_the_rest() {
        let mut query = Query::default();
        query.push("limit", &Some(2_i64));
        query.push("cursor", &None::<String>);
        query.push("active", &Some(true));
        query.push("date", &"2026-01-01T10:00:00+03:00".to_string());
        assert_eq!(
            query.0,
            "limit=2&active=true&date=2026-01-01T10%3A00%3A00%2B03%3A00"
        );
        assert_eq!(encode("ext:A/1 ñ"), "ext%3AA%2F1%20%C3%B1");
    }

    #[test]
    fn a_refusal_that_is_not_json_is_still_an_error() {
        let error = refusal(502, "<html>Bad gateway</html>", Some("req_1".into()));
        let Error::Api {
            code,
            status,
            request_id,
            issues,
            ..
        } = error
        else {
            panic!("not an API error");
        };
        assert_eq!(
            (code.as_str(), status, request_id.as_deref()),
            ("server.error", 502, Some("req_1"))
        );
        assert!(issues.is_empty());
    }

    #[test]
    fn a_refusal_carries_what_the_api_said() {
        let body = r#"{"code":"request.invalid","message":"No.","request_id":"req_2",
            "issues":[{"path":"limit","message":"Too big."}]}"#;
        let Error::Api {
            code,
            request_id,
            issues,
            ..
        } = refusal(400, body, Some("req_header".into()))
        else {
            panic!("not an API error");
        };
        assert_eq!(code, "request.invalid");
        assert_eq!(request_id.as_deref(), Some("req_2"));
        assert_eq!(issues[0].path, "limit");
    }

    fn page(names: &[&str], next_cursor: Option<&str>) -> ProductList {
        ProductList {
            data: names
                .iter()
                .map(|name| Product {
                    name: name.to_string(),
                    ..Default::default()
                })
                .collect(),
            next_cursor: next_cursor.map(str::to_string),
            ..Default::default()
        }
    }

    #[test]
    fn every_page_is_walked_until_the_cursor_ends() {
        let mut asked = Vec::new();
        let names: Vec<String> = paginate(|cursor| {
            asked.push(cursor.clone());
            Ok(match cursor.as_deref() {
                None => page(&["a", "b"], Some("c1")),
                _ => page(&["c"], None),
            })
        })
        .map(|product| product.unwrap().name)
        .collect();
        assert_eq!(names, ["a", "b", "c"]);
        assert_eq!(asked, [None, Some("c1".to_string())]);
    }

    #[test]
    fn an_empty_page_ends_the_walk_even_with_a_cursor() {
        let mut calls = 0;
        let count = paginate(|_| {
            calls += 1;
            Ok(page(&[], Some("same")))
        })
        .count();
        assert_eq!((count, calls), (0, 1));
    }

    #[test]
    fn a_failed_page_is_yielded_once() {
        let mut pages = paginate(|_| -> Result<ProductList, Error> { Err(refusal(500, "", None)) });
        assert!(matches!(pages.next(), Some(Err(Error::Api { .. }))));
        assert!(pages.next().is_none());
    }

    fn signed(secret: &str, id: &str, timestamp: i64, body: &str) -> String {
        let key = BASE64_STANDARD
            .decode(secret.trim_start_matches("whsec_"))
            .unwrap();
        let mut mac = Hmac::<Sha256>::new_from_slice(&key).unwrap();
        mac.update(format!("{id}.{timestamp}.{body}").as_bytes());
        format!("v1,{}", BASE64_STANDARD.encode(mac.finalize().into_bytes()))
    }

    fn now() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64
    }

    #[test]
    fn a_webhook_is_accepted_only_with_its_signature() {
        let secret = format!("whsec_{}", BASE64_STANDARD.encode(b"a secret of the test"));
        let other = format!("whsec_{}", BASE64_STANDARD.encode(b"another secret"));
        let body = r#"{"id":"evt_1","type":"order.created"}"#;
        let timestamp = now();
        let signature = signed(&secret, "evt_1", timestamp, body);
        // Headers in any case, the right signature among others.
        let headers = [
            ("Webhook-Id".to_string(), "evt_1".to_string()),
            ("WEBHOOK-TIMESTAMP".to_string(), timestamp.to_string()),
            (
                "webhook-signature".to_string(),
                format!("v1,AAAA v2,zzz {signature}"),
            ),
        ];
        let event = verify_webhook(body, &headers, &secret, 300).unwrap();
        assert_eq!(event.r#type, "order.created");
        assert!(matches!(
            verify_webhook(format!("{body} "), &headers, &secret, 300),
            Err(WebhookError::Signature)
        ));
        assert!(matches!(
            verify_webhook(body, &headers, &other, 300),
            Err(WebhookError::Signature)
        ));
        assert!(matches!(
            verify_webhook(body, &headers[..1], &secret, 300),
            Err(WebhookError::MissingHeaders)
        ));
    }

    #[test]
    fn a_webhook_is_refused_when_the_secret_is_empty() {
        let body = r#"{"id":"evt_1","type":"order.created"}"#;
        let timestamp = now();
        // What anyone can compute: the event signed with a key of no bytes.
        let headers = [
            ("webhook-id".to_string(), "evt_1".to_string()),
            ("webhook-timestamp".to_string(), timestamp.to_string()),
            (
                "webhook-signature".to_string(),
                signed("whsec_", "evt_1", timestamp, body),
            ),
        ];
        for secret in ["", "whsec_"] {
            assert!(matches!(
                verify_webhook(body, &headers, secret, 300),
                Err(WebhookError::Secret)
            ));
        }
    }

    #[test]
    fn a_webhook_whose_timestamp_is_not_a_number_is_refused() {
        let secret = format!("whsec_{}", BASE64_STANDARD.encode(b"a secret of the test"));
        for timestamp in ["soon", "NaN", "1e3", " "] {
            let headers = [
                ("webhook-id", "evt_1"),
                ("webhook-timestamp", timestamp),
                ("webhook-signature", "v1,bm9wZQ=="),
            ];
            assert!(matches!(
                verify_webhook("{}", &headers, &secret, 300),
                Err(WebhookError::Timestamp)
            ));
        }
    }

    #[test]
    fn the_key_goes_only_over_https_or_to_this_machine() {
        for base_url in [
            "http://api.wonkka.app/v1",
            "http://localhost.example.com/v1",
            "http://user@127.0.0.1.example.com/v1",
            "http://localhost@example.com/v1",
            "ftp://localhost/v1",
            "localhost",
        ] {
            assert!(insecure(base_url), "{base_url}");
            let wonkka = Wonkka::builder("wk_test_1").base_url(base_url).build();
            assert!(matches!(
                wonkka.account().retrieve(),
                Err(Error::Request(_))
            ));
        }
        for base_url in [
            "https://api.wonkka.app/v1",
            "HTTPS://api.wonkka.app/v1",
            "http://localhost:8787/api/v1",
            "http://127.0.0.1:8787",
            "http://[::1]:8787/api/v1",
            "http://[::1]",
            "http://host.docker.internal:8787/api/v1",
        ] {
            assert!(!insecure(base_url), "{base_url}");
        }
    }

    #[test]
    fn an_id_that_would_change_the_path_is_not_sent() {
        assert_eq!(segment("ext:A/1").unwrap(), "ext%3AA%2F1");
        assert_eq!(segment("...").unwrap(), "...");
        let wonkka = Wonkka::new("wk_test_1");
        for id in [".", ".."] {
            assert!(matches!(segment(id), Err(Error::Request(_))));
            assert!(matches!(
                wonkka.customers().retrieve(id),
                Err(Error::Request(_))
            ));
        }
    }

    #[test]
    fn a_client_prints_without_its_key() {
        let builder = Wonkka::builder("wk_live_secret");
        let printed = format!("{builder:?} {:?} {:#?}", builder.clone().build(), builder);
        assert!(!printed.contains("wk_live_secret"), "{printed}");
        assert!(printed.contains("[redacted]"));
    }

    #[test]
    fn a_webhook_far_from_now_is_refused() {
        let secret = format!("whsec_{}", BASE64_STANDARD.encode(b"a secret of the test"));
        let body = "{}";
        for timestamp in [now() - 301, now() + 400] {
            let headers = HashMap::from([
                ("webhook-id", "evt_1".to_string()),
                ("webhook-timestamp", timestamp.to_string()),
                (
                    "webhook-signature",
                    signed(&secret, "evt_1", timestamp, body),
                ),
            ]);
            assert!(matches!(
                verify_webhook(body, &headers, &secret, 300),
                Err(WebhookError::Timestamp)
            ));
            assert!(verify_webhook(body, &headers, &secret, 3600).is_ok());
        }
    }
}
