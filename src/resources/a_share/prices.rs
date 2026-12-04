use std::sync::Arc;

use crate::ThsCode;
use crate::error::{Error, Result};
use crate::http_client::QueryPairs;
use crate::http_client::client::HttpClient;
use crate::types::{CodeList, PriceSnapshotData};

#[derive(Debug, Clone, Default)]
pub struct SnapshotParams {
    thscodes: Option<CodeList>,
    limit: Option<u32>,
    offset: Option<u64>,
}

impl SnapshotParams {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_code(mut self, code: ThsCode) -> Self {
        self.thscodes = Some(CodeList::single(code));
        self
    }

    #[must_use]
    pub fn with_codes(mut self, codes: impl Into<CodeList>) -> Self {
        self.thscodes = Some(codes.into());
        self
    }

    #[must_use]
    pub fn with_limit(mut self, n: u32) -> Result<Self> {
        if n == 0 {
            return Err(Error::invalid(
                "prices.snapshot",
                "limit must be >= 1 (a zero-size page never terminates)",
            ));
        }
        self.limit = Some(n);
        Ok(self)
    }

    #[must_use]
    pub fn with_offset(mut self, offset: u64) -> Self {
        self.offset = Some(offset);
        self
    }

    fn thscodes_ref(&self) -> Option<&CodeList> {
        self.thscodes.as_ref()
    }
    fn limit_ref(&self) -> Option<&u32> {
        self.limit.as_ref()
    }
    fn offset_ref(&self) -> Option<&u64> {
        self.offset.as_ref()
    }
}

#[derive(Debug, Clone)]
pub struct PricesResource {
    http: Arc<HttpClient>,
}

impl PricesResource {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// A 股行情快照。
    ///
    /// `GET /api/a-share/prices/snapshot`
    ///
    pub async fn snapshot(&self, params: &SnapshotParams) -> Result<PriceSnapshotData> {
        if params.thscodes_ref().is_some_and(CodeList::is_empty) {
            return Err(Error::invalid(
                "prices.snapshot",
                "\"thscodes\" must not be empty; use all_snapshots() for the whole market",
            ));
        }

        let mut q = QueryPairs::new();
        q.push_opt_ref("thscodes", params.thscodes_ref());
        q.push_opt_ref("limit", params.limit_ref());
        q.push_opt_ref("offset", params.offset_ref());

        self.http.get("/api/a-share/prices/snapshot", &q).await
    }
}
