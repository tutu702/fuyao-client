mod calendar;
mod corporate_actions;
mod financials;
mod prices;
mod valuations;

pub use calendar::CalendarResource;
pub use corporate_actions::{AdjustmentFactorsParams, CorporateActionsResource};
pub use financials::{FinancialStatementParams, FinancialsResource};
pub use prices::{HistoricalParams, PricesResource, SnapshotParams};
pub use valuations::ValuationsResource;

use std::sync::Arc;

use crate::http_client::client::HttpClient;

#[derive(Debug, Clone)]
pub struct AShareDomain {
    http: Arc<HttpClient>,
}

impl AShareDomain {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// 行情：快照与历史 K 线。
    #[must_use]
    pub fn prices(&self) -> PricesResource {
        PricesResource::new(Arc::clone(&self.http))
    }

    /// 除复权：复权因子事件流
    #[must_use]
    pub fn corporate_actions(&self) -> CorporateActionsResource {
        CorporateActionsResource::new(Arc::clone(&self.http))
    }

    /// 财务报表三表与财务指标
    #[must_use]
    pub fn financials(&self) -> FinancialsResource {
        FinancialsResource::new(Arc::clone(&self.http))
    }

    /// 交易日历
    #[must_use]
    pub fn calendar(&self) -> CalendarResource {
        CalendarResource::new(Arc::clone(&self.http))
    }

    /// 估值快照
    #[must_use]
    pub fn valuations(&self) -> ValuationsResource {
        ValuationsResource::new(Arc::clone(&self.http))
    }
}
