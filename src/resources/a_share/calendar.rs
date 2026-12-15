use std::sync::Arc;

use crate::{
    Result, TradingDaysData,
    http_client::{QueryPairs, client::HttpClient},
};

#[derive(Debug, Clone)]
pub struct CalendarResource {
    http: Arc<HttpClient>,
}

impl CalendarResource {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// Trading-day sequence for the past year.
    ///
    /// `GET /api/a-share/calendar/trading-days`
    ///
    pub async fn trading_days(&self) -> Result<TradingDaysData> {
        self.http
            .get("/api/a-share/calendar/trading-days", &QueryPairs::new())
            .await
    }
}
