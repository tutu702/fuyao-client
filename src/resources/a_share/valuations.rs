use std::sync::Arc;

use crate::http_client::QueryPairs;
use crate::http_client::client::HttpClient;
use crate::types::{CodeList, ValuationSnapshotData};
use crate::{Error, Result};

/// Exposed via [`AShareDomain::valuations`](super::AShareDomain::valuations).
#[derive(Debug, Clone)]
pub struct ValuationsResource {
    http: Arc<HttpClient>,
}

impl ValuationsResource {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// Latest valuation snapshots for multiple tickers (PE TTM / PE MRQ / PB MRQ / PS TTM / PCF TTM)
    ///
    /// `GET /api/a-share/valuations/snapshot`
    ///
    pub async fn snapshot(&self, codes: impl Into<CodeList>) -> Result<ValuationSnapshotData> {
        let codes = codes.into();
        if codes.is_empty() {
            return Err(Error::invalid(
                "valuations.snapshot",
                "\"thscodes\" is required and must not be empty",
            ));
        }

        let mut q = QueryPairs::new();
        q.push("thscodes", &codes);

        self.http.get("/api/a-share/valuations/snapshot", &q).await
    }
}
