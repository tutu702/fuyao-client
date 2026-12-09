use std::sync::Arc;

use crate::{
    Result,
    http_client::{QueryPairs, client::HttpClient},
    types::{AdjustmentFactorsData, DateStr, ThsCode},
};

#[derive(Debug, Clone)]
pub struct AdjustmentFactorsParams {
    thscode: ThsCode,
    from: Option<DateStr>,
    to: Option<DateStr>,
}

impl AdjustmentFactorsParams {
    #[must_use]
    pub fn new(thscode: ThsCode) -> Self {
        Self {
            thscode,
            from: None,
            to: None,
        }
    }

    /// 事件起始日（`yyyy-MM-dd`）
    #[must_use]
    pub fn with_from(mut self, d: DateStr) -> Self {
        self.from = Some(d);
        self
    }

    /// 事件截止日（`yyyy-MM-dd`）
    #[must_use]
    pub fn with_to(mut self, d: DateStr) -> Self {
        self.to = Some(d);
        self
    }
}

#[derive(Debug, Clone)]
pub struct CorporateActionsResource {
    http: Arc<HttpClient>,
}

impl CorporateActionsResource {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// 复权因子事件流（分红 / 送股原始事件）
    ///
    /// `GET /api/a-share/corporate-actions/adjustment-factors`
    ///
    pub async fn adjustment_factors(
        &self,
        params: &AdjustmentFactorsParams,
    ) -> Result<AdjustmentFactorsData> {
        let mut q = QueryPairs::new();
        q.push("thiscode", &params.thscode);
        q.push_opt_ref("from", params.from.as_ref());
        q.push_opt_ref("to", params.to.as_ref());
        self.http
            .get("/api/a-share/corporate-actions/adjustment-factors", &q)
            .await
    }
}
