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

    /// Quotes: snapshots and historical K-lines.
    #[must_use]
    pub fn prices(&self) -> PricesResource {
        PricesResource::new(Arc::clone(&self.http))
    }

    /// Ex-rights & adjustments: adjustment factor event stream
    #[must_use]
    pub fn corporate_actions(&self) -> CorporateActionsResource {
        CorporateActionsResource::new(Arc::clone(&self.http))
    }

    /// The three financial statements and financial indicators
    #[must_use]
    pub fn financials(&self) -> FinancialsResource {
        FinancialsResource::new(Arc::clone(&self.http))
    }

    /// Trading calendar
    #[must_use]
    pub fn calendar(&self) -> CalendarResource {
        CalendarResource::new(Arc::clone(&self.http))
    }

    /// Valuation snapshots
    #[must_use]
    pub fn valuations(&self) -> ValuationsResource {
        ValuationsResource::new(Arc::clone(&self.http))
    }
}
