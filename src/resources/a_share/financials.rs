use std::sync::Arc;

use serde::de::DeserializeOwned;

use crate::Result;
use crate::http_client::QueryPairs;
use crate::http_client::client::HttpClient;
use crate::types::{
    BalanceSheetItem, CashFlowStatementItem, CodeList, FinancialIndicatorsData, FinancialList,
    FinancialPeriod, FinancialWindow, IncomeStatementItem, ReportPeriod, ThsCode, TimestampMs,
};

#[derive(Debug, Clone)]
pub struct FinancialStatementParams {
    /// A single ticker (with exchange suffix, e.g. `600519.SH`)
    pub(crate) thscode: CodeList,
    /// Report period type; defaults to [`FinancialPeriod::Annual`]
    pub(crate) period: FinancialPeriod,
    /// Data window; defaults to the server's default number of periods
    pub(crate) window: FinancialWindow,
}

impl FinancialStatementParams {
    /// Builds parameters for a single ticker, defaulting to annual reports with the server's default number of periods
    #[must_use]
    pub fn new(code: ThsCode) -> Self {
        Self {
            thscode: CodeList::single(code),
            period: FinancialPeriod::default(),
            window: FinancialWindow::default(),
        }
    }

    /// Fetch multiple tickers at once (sent as a comma-joined list)
    #[must_use]
    pub fn with_codes(mut self, codes: impl Into<CodeList>) -> Self {
        self.thscode = codes.into();
        self
    }

    /// Report period type (annual / quarterly basis)
    #[must_use]
    pub fn with_period(mut self, period: FinancialPeriod) -> Self {
        self.period = period;
        self
    }

    /// Data window; use either [`Self::with_recent`] or [`Self::with_range`]
    #[must_use]
    pub fn with_window(mut self, window: FinancialWindow) -> Self {
        self.window = window;
        self
    }

    /// Most recent `n` periods; an out-of-range `n` fails **at construction time**
    pub fn with_recent(self, n: u8) -> Result<Self> {
        Ok(self.with_window(FinancialWindow::recent(n)?))
    }

    /// Closed range `[start, end]`; `end < start` fails **at construction time**
    pub fn with_range(self, start: TimestampMs, end: TimestampMs) -> Result<Self> {
        Ok(self.with_window(FinancialWindow::range(start, end)?))
    }
}

#[derive(Debug, Clone)]
pub struct FinancialsResource {
    http: Arc<HttpClient>,
}

impl FinancialsResource {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// Income statements over multiple periods (sorted by `period_end_ms` descending)
    ///
    /// `GET /api/a-share/financials/income-statements`
    ///
    pub async fn income_statements(
        &self,
        params: &FinancialStatementParams,
    ) -> Result<FinancialList<IncomeStatementItem>> {
        self.fetch("/api/a-share/financials/income-statements", params)
            .await
    }

    /// Balance sheets over multiple periods (sorted by `period_end_ms` descending)
    ///
    /// `GET /api/a-share/financials/balance-sheets`
    ///
    pub async fn balance_sheets(
        &self,
        params: &FinancialStatementParams,
    ) -> Result<FinancialList<BalanceSheetItem>> {
        self.fetch("/api/a-share/financials/balance-sheets", params)
            .await
    }

    /// Cash flow statements over multiple periods (sorted by `period_end_ms` descending)
    ///
    /// `GET /api/a-share/financials/cash-flow-statements`
    ///
    pub async fn cash_flow_statements(
        &self,
        params: &FinancialStatementParams,
    ) -> Result<FinancialList<CashFlowStatementItem>> {
        self.fetch("/api/a-share/financials/cash-flow-statements", params)
            .await
    }

    /// Financial indicators: one call returns all five categories — growth / profitability / solvency / operations / cash flow
    ///
    /// `GET /api/a-share/financials/indicators`
    ///
    pub async fn indicators(
        &self,
        thscode: &ThsCode,
        report: &ReportPeriod,
    ) -> Result<FinancialIndicatorsData> {
        let mut q = QueryPairs::new();
        q.push("thscode", thscode);
        q.push("report", report);
        self.http
            .get("/api/a-share/financials/indicators", &q)
            .await
    }

    async fn fetch<T>(
        &self,
        path: &'static str,
        p: &FinancialStatementParams,
    ) -> Result<FinancialList<T>>
    where
        T: DeserializeOwned,
    {
        let mut q = QueryPairs::new();
        q.push("thscode", &p.thscode);
        q.push("period", &p.period);
        push_window(&mut q, &p.window);
        self.http.get(path, &q).await
    }
}

/// Flattens a data window into query parameters
fn push_window(q: &mut QueryPairs, window: &FinancialWindow) {
    match window {
        // 省略 limit ⇒ 服务端默认 4 期
        FinancialWindow::RecentN(None) => {}
        FinancialWindow::RecentN(Some(limit)) => {
            q.push("limit", limit);
        }
        FinancialWindow::Range { start, end } => {
            q.push("start", start);
            q.push("end", end);
        }
    }
}
