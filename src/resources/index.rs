use std::sync::Arc;

use crate::http_client::{QueryPairs, client::HttpClient};
use crate::resources::MAX_KLINE_WINDOW_MS;
use crate::types::{
    CodeList, IndexConstituentItem, IndexListData, PriceHistoricalData, PriceSnapshotData, ThsCode,
    ThsIndexListItem, ThsIndexTag, TimestampMs,
};
use crate::{Error, Result};

/// Parameters for a single index's historical K-lines
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct IndexHistoricalParams {
    thscode: ThsCode,
    start: TimestampMs,
    end: TimestampMs,
}

impl IndexHistoricalParams {
    pub fn new(
        thscode: ThsCode,
        start: TimestampMs,
        end: TimestampMs,
    ) -> std::result::Result<Self, Error> {
        if end < start {
            return Err(Error::invalid(
                "index.pricesHistorical",
                "end must be >= start",
            ));
        }

        if end.as_millis() - start.as_millis() > MAX_KLINE_WINDOW_MS {
            return Err(Error::invalid(
                "index.pricesHistorical",
                "window exceeds 10 years (server returns code=1003)",
            ));
        }

        Ok(Self {
            thscode,
            start,
            end,
        })
    }
}

#[derive(Debug, Clone)]
pub struct IndexResource {
    http: Arc<HttpClient>,
}

impl IndexResource {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// THS index list: returns every index for the given tag
    ///
    /// `GET /api/a-share-index/catalog/ths-index-list`
    ///
    pub async fn catalog_ths_index_list(
        &self,
        tag: Option<ThsIndexTag>,
    ) -> Result<IndexListData<ThsIndexListItem>> {
        let mut q = QueryPairs::new();

        q.push_opt_ref("tag", tag.as_ref());
        self.http
            .get("/api/a-share-index/catalog/ths-index-list", &q)
            .await
    }

    /// Index constituents (supports THS indexes as well as standard indexes such as the CSI 300)
    ///
    /// `GET /api/a-share-index/constituents/ths-stock-list`
    ///
    pub async fn constituents_ths_stock_list(
        &self,
        thscode: &ThsCode,
    ) -> Result<IndexListData<IndexConstituentItem>> {
        let mut q = QueryPairs::new();
        q.push("thscode", thscode);
        self.http
            .get("/api/a-share-index/constituents/ths-stock-list", &q)
            .await
    }

    /// Index quote snapshot.
    ///
    /// `GET /api/a-share-index/prices/snapshot`
    ///
    pub async fn prices_snapshot(&self, codes: impl Into<CodeList>) -> Result<PriceSnapshotData> {
        let codes = codes.into();
        if codes.is_empty() {
            return Err(Error::invalid(
                "index.pricesSnapshot",
                "\"thscodes\" is required; this endpoint cannot enumerate all indexes",
            ));
        }

        let mut q = QueryPairs::new();
        q.push("thscodes", &codes);
        self.http
            .get("/api/a-share-index/prices/snapshot", &q)
            .await
    }

    /// Historical K-lines for a single index (daily bars only, range mode only).
    ///
    /// `GET /api/a-share-index/prices/historical`
    ///
    pub async fn prices_historical(
        &self,
        params: &IndexHistoricalParams,
    ) -> Result<PriceHistoricalData> {
        let mut q = QueryPairs::new();
        q.push("thscode", &params.thscode);
        q.push("interval", &"1d");
        q.push("start", &params.start);
        q.push("end", &params.end);
        self.http
            .get("/api/a-share-index/prices/historical", &q)
            .await
    }
}
