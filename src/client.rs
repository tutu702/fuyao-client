use std::{sync::Arc, time::Duration};

use url::Url;

use crate::{
    IndexResource, SpecialDataResource,
    error::{Error, Result},
    http_client::{DEFAULT_BASE_URL, DEFAULT_TIMEOUT, client::HttpClient},
    resources::{AShareDomain, MetaResource},
};

#[derive(Debug, Clone)]
pub struct FuyaoClient {
    http: Arc<HttpClient>,
}

impl FuyaoClient {
    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        Self::builder(api_key).build()
    }

    #[must_use]
    pub fn builder(api_key: impl Into<String>) -> ClientBuilder {
        ClientBuilder::new(api_key)
    }

    /// 元信息域：标的检索
    #[must_use]
    pub fn meta(&self) -> MetaResource {
        MetaResource::new(Arc::clone(&self.http))
    }

    /// A 股域：行情、除复权、财务、日历、估值、集合竞价
    #[must_use]
    pub fn a_share(&self) -> AShareDomain {
        AShareDomain::new(Arc::clone(&self.http))
    }

    /// 同花顺指数域：目录、成分股、行情快照与历史 K 线
    #[must_use]
    pub fn index(&self) -> IndexResource {
        IndexResource::new(Arc::clone(&self.http))
    }

    /// 特色数据域：涨跌停池、连板天梯、热榜、异动、龙虎榜
    #[must_use]
    pub fn special_data(&self) -> SpecialDataResource {
        SpecialDataResource::new(Arc::clone(&self.http))
    }
}

#[derive(Debug, Clone)]
pub struct ClientBuilder {
    api_key: String,
    base_url: String,
    timeout: Duration,
    interval: Duration,
    reqwest_client: Option<reqwest::Client>,
}

impl ClientBuilder {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            base_url: DEFAULT_BASE_URL.to_owned(),
            timeout: DEFAULT_TIMEOUT,
            interval: Duration::ZERO,
            reqwest_client: None,
        }
    }

    #[must_use]
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into();
        self
    }

    #[must_use]
    pub fn timeout(mut self, d: Duration) -> Self {
        self.timeout = d;
        self
    }

    #[must_use]
    pub fn interval(mut self, d: Duration) -> Self {
        self.interval = d;
        self
    }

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
            http: Arc::new(HttpClient::new(http, parsed, self.api_key, self.timeout)),
        })
    }
}
