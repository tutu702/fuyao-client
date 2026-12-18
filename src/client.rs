use std::{sync::Arc, time::Duration};

use url::Url;

use crate::{
    IndexResource, SpecialDataResource,
    error::{Error, Result},
    http_client::{DEFAULT_BASE_URL, DEFAULT_TIMEOUT, client::HttpClient},
    resources::{AShareDomain, MetaResource},
};

/// Entry point of the SDK: a cheap-to-clone, thread-safe handle to the Fuyao API.
///
/// Construct with [`FuyaoClient::new`] or [`ClientBuilder`]. The inner HTTP client
/// is behind an `Arc`, so clones share one connection pool and can be moved freely
/// across tasks.
#[derive(Debug, Clone)]
pub struct FuyaoClient {
    http: Arc<HttpClient>,
}

impl FuyaoClient {
    /// Creates a client with default settings (see [`ClientBuilder`]).
    ///
    /// Fails only on invalid configuration, e.g. an empty API key — see [`Error::InvalidConfig`].
    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        Self::builder(api_key).build()
    }

    /// Returns a [`ClientBuilder`] for customizing base URL, timeouts and TLS options.
    #[must_use]
    pub fn builder(api_key: impl Into<String>) -> ClientBuilder {
        ClientBuilder::new(api_key)
    }

    /// Meta domain: ticker search and listing.
    #[must_use]
    pub fn meta(&self) -> MetaResource {
        MetaResource::new(Arc::clone(&self.http))
    }

    /// A-share domain: prices, corporate actions, financials, calendar and valuations.
    #[must_use]
    pub fn a_share(&self) -> AShareDomain {
        AShareDomain::new(Arc::clone(&self.http))
    }

    /// THS index domain: index catalog, constituents, snapshots and historical K-lines.
    #[must_use]
    pub fn index(&self) -> IndexResource {
        IndexResource::new(Arc::clone(&self.http))
    }

    /// Special-data domain: limit-up/down pools, consecutive limit-up ladder,
    /// hot stock lists, abnormal-fluctuation analysis and the Dragon-Tiger list.
    #[must_use]
    pub fn special_data(&self) -> SpecialDataResource {
        SpecialDataResource::new(Arc::clone(&self.http))
    }

    /// The effective base URL in use.
    #[must_use]
    pub fn base_url(&self) -> &str {
        self.http.base_url_str()
    }

    /// The effective per-request timeout (excludes rate-limiter queueing).
    #[must_use]
    pub fn timeout(&self) -> Duration {
        self.http.timeout()
    }

    /// The effective minimum interval between requests; [`Duration::ZERO`] means no throttling.
    #[must_use]
    pub fn interval(&self) -> Duration {
        self.http.interval()
    }

    /// Raw GET escape hatch: sends a request to `path` (must start with `/`,
    /// e.g. `"/api/meta/tickers/search"`) and decodes the response envelope
    /// as [`Response<T>`], for endpoints not yet covered by the typed APIs.
    pub async fn get_response<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<crate::Response<T>> {
        self.http.get_response(path, &Self::pairs_from(query)).await
    }

    /// Converts the caller's `(key, value)` slice into internal ordered pairs
    fn pairs_from(query: &[(&str, &str)]) -> crate::http_client::QueryPairs {
        let mut pairs = crate::http_client::QueryPairs::new();
        for (k, v) in query {
            pairs.push_owned(k, v);
        }
        pairs
    }
}

/// Builder for [`FuyaoClient`].
///
/// All options are validated in [`ClientBuilder::build`]; configuration mistakes
/// surface as [`Error::InvalidConfig`] instead of failing on the first request.
#[derive(Debug, Clone)]
pub struct ClientBuilder {
    api_key: String,
    base_url: String,
    timeout: Duration,
    interval: Duration,
    reqwest_client: Option<reqwest::Client>,
}

impl ClientBuilder {
    /// Starts a builder with the given API key and default options.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            base_url: DEFAULT_BASE_URL.to_owned(),
            timeout: DEFAULT_TIMEOUT,
            interval: Duration::ZERO,
            reqwest_client: None,
        }
    }

    /// Overrides the API base URL. Must be an `http` or `https` URL; validated in [`build`](Self::build).
    ///
    /// Defaults to the public endpoint `https://fuyao.aicubes.cn`.
    #[must_use]
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into();
        self
    }

    /// Sets the per-request timeout. Defaults to 30s; must be non-zero.
    ///
    /// The connect timeout is `min(timeout, 10s)`. Note this bounds each **sent
    /// request** only: time spent queueing behind [`interval`] throttling is not
    /// counted, so a request's wall-clock latency can reach `queue + timeout`.
    #[must_use]
    pub fn timeout(mut self, d: Duration) -> Self {
        self.timeout = d;
        self
    }

    /// Enforces a minimum interval between the send moments of consecutive
    /// requests. Enforced at the HTTP layer, shared by all clones of the same
    /// client (per-`FuyaoClient`, not per-process); concurrent callers queue up.
    /// `Duration::ZERO` (the default) disables throttling.
    ///
    /// Queue time does not count toward [`timeout`](Self::timeout).
    #[must_use]
    pub fn interval(mut self, d: Duration) -> Self {
        self.interval = d;
        self
    }

    /// Injects a custom `reqwest::Client` (proxies, connection pool, TLS backend, etc.)
    #[must_use]
    pub fn reqwest_client(mut self, client: reqwest::Client) -> Self {
        self.reqwest_client = Some(client);
        self
    }

    /// Validates the configuration and constructs the [`FuyaoClient`].
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidConfig`] if the API key is empty, the timeout is zero,
    /// the base URL is invalid, or the underlying HTTP client cannot be built.
    pub fn build(self) -> Result<FuyaoClient> {
        if self.api_key.trim().is_empty() {
            return Err(Error::InvalidConfig(
                "apiKey is required and must not be empty".into(),
            ));
        }

        if self.timeout.is_zero() {
            return Err(Error::InvalidConfig("timeout must be non-zero".into()));
        }

        let trimmed = self.base_url.trim_end_matches('/');
        if trimmed.is_empty() {
            return Err(Error::InvalidConfig(
                "baseUrl must be a non-empty string".into(),
            ));
        }

        let mut parsed = Url::parse(trimmed)
            .map_err(|e| Error::InvalidConfig(format!("baseUrl is not a valid URL: {e}")))?;

        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(Error::InvalidConfig(format!(
                "baseUrl scheme must be http or https, got {:?}",
                parsed.scheme()
            )));
        }

        if parsed.path() == "" {
            parsed.set_path("/");
        }

        let http = match self.reqwest_client {
            Some(c) => c,
            None => reqwest::Client::builder()
                .connect_timeout(self.timeout.min(Duration::from_secs(10)))
                .build()
                .map_err(|e| Error::InvalidConfig(format!("failed to build HTTP client: {e}")))?,
        };

        Ok(FuyaoClient {
            http: Arc::new(HttpClient::new(
                http,
                parsed,
                self.api_key,
                self.timeout,
                self.interval,
            )),
        })
    }
}
