use std::{borrow::Cow, sync::Arc};

use crate::error::{Error, Result};
use crate::http_client::QueryPairs;
use crate::http_client::client::HttpClient;
use crate::types::{AssetType, Exchange, OneOrMany, TickerListData};

#[derive(Debug, Clone, Default)]
pub struct SearchParams<'a> {
    query: Cow<'a, str>,
    exchange: Option<Exchange>,
    asset_type: Option<OneOrMany<AssetType>>,
    limit: Option<u32>,
}

impl<'a> SearchParams<'a> {
    pub fn new(q: impl Into<Cow<'a, str>>) -> Result<Self> {
        let query = q.into();
        if query.trim().is_empty() {
            return Err(Error::invalid("meta.search", "\"q\" is required"));
        }

        Ok(Self {
            query,
            exchange: None,
            asset_type: None,
            limit: None,
        })
    }

    /// Restrict the search to one exchange; note that OTC funds are not covered by this filter
    #[must_use]
    pub fn with_exchange(mut self, exchange: Exchange) -> Self {
        self.exchange = Some(exchange);
        self
    }

    /// Restrict the asset type. Accepts a single [`AssetType`] or a list.
    #[must_use]
    pub fn with_asset_type(mut self, asset_type: impl Into<OneOrMany<AssetType>>) -> Self {
        self.asset_type = Some(asset_type.into());
        self
    }

    /// Maximum 50; out-of-range values are rejected at construction time
    pub fn with_limit(mut self, n: u32) -> Result<Self> {
        if n == 0 || n > 50 {
            return Err(Error::invalid(
                "meta.search",
                "limit must be within [1, 50]",
            ));
        }
        self.limit = Some(n);
        Ok(self)
    }

    pub(crate) fn query_string(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.query)
    }
    pub(crate) fn exchange_ref(&self) -> Option<&Exchange> {
        self.exchange.as_ref()
    }
    pub(crate) fn asset_type_ref(&self) -> Option<&OneOrMany<AssetType>> {
        self.asset_type.as_ref()
    }
    pub(crate) fn limit_ref(&self) -> Option<&u32> {
        self.limit.as_ref()
    }
}

/// Parameters for [`MetaResource::list_tickers`].
#[non_exhaustive]
#[derive(Debug, Clone, Default)]
pub struct ListTickersParams {
    /// Asset type filter; all types are returned when omitted.
    pub(crate) asset_type: Option<OneOrMany<AssetType>>,
    /// Page size; defaults to 1000, maximum 10000
    pub(crate) limit: Option<u32>,
    /// Pagination offset; defaults to 0. Increment it in a loop until the page returns fewer than `limit` items, which signals exhaustion
    pub(crate) offset: Option<u32>,
}

impl ListTickersParams {
    /// Default parameters: all asset types, default page size.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_asset_type(mut self, asset_type: impl Into<OneOrMany<AssetType>>) -> Self {
        self.asset_type = Some(asset_type.into());
        self
    }

    #[must_use]
    pub fn with_offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn with_limit(mut self, n: u32) -> Result<Self> {
        if n == 0 || n > 10_000 {
            return Err(Error::invalid(
                "meta.listTickers",
                "limit must be within [1, 10000]",
            ));
        }
        self.limit = Some(n);
        Ok(self)
    }
}

#[derive(Debug, Clone)]
pub struct MetaResource {
    http: Arc<HttpClient>,
}

impl MetaResource {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// Ticker search: disambiguate tickers across markets by keyword
    ///
    /// `GET /api/meta/tickers/search`
    ///
    pub async fn search(&self, params: &SearchParams<'_>) -> Result<TickerListData> {
        let mut q = QueryPairs::new();
        q.push("q", params.query_string().as_ref());
        q.push_opt_ref("exchange", params.exchange_ref());
        q.push_opt_ref("asset_type", params.asset_type_ref());
        q.push_opt_ref("limit", params.limit_ref());
        self.http.get("/api/meta/tickers/search", &q).await
    }

    /// Ticker list: fetch the ticker table in pages, filtered by asset type
    ///
    /// `GET /api/meta/tickers/list`
    ///
    pub async fn list_tickers(&self, params: &ListTickersParams) -> Result<TickerListData> {
        let mut q = QueryPairs::new();
        q.push_opt_ref("asset_type", params.asset_type.as_ref());
        q.push_opt("limit", params.limit);
        q.push_opt("offset", params.offset);
        self.http.get("/api/meta/tickers/list", &q).await
    }
}
