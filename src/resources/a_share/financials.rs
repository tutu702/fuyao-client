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
    /// 单只标的（含交易所后缀，如 `600519.SH`）
    pub(crate) thscode: CodeList,
    /// 报告期类型；默认 [`FinancialPeriod::Annual`]
    pub(crate) period: FinancialPeriod,
    /// 取数窗口；默认「服务端默认期数」
    pub(crate) window: FinancialWindow,
}

impl FinancialStatementParams {
    /// 单只标的构造，默认「年报口径 + 服务端默认期数」
    #[must_use]
    pub fn new(code: ThsCode) -> Self {
        Self {
            thscode: CodeList::single(code),
            period: FinancialPeriod::default(),
            window: FinancialWindow::default(),
        }
    }

    /// 一次取多只标的（逗号拼接下发）
    #[must_use]
    pub fn with_codes(mut self, codes: impl Into<CodeList>) -> Self {
        self.thscode = codes.into();
        self
    }

    /// 报告期类型（年报 / 季报口径）
    #[must_use]
    pub fn with_period(mut self, period: FinancialPeriod) -> Self {
        self.period = period;
        self
    }

    /// 取数窗口；与 [`Self::with_recent`] / [`Self::with_range`] 二选一即可
    #[must_use]
    pub fn with_window(mut self, window: FinancialWindow) -> Self {
        self.window = window;
        self
    }

    /// 最近 `n` 期；`n` 越界时在**构造期**报错
    pub fn with_recent(self, n: u8) -> Result<Self> {
        Ok(self.with_window(FinancialWindow::recent(n)?))
    }

    /// 闭区间 `[start, end]`；`end < start` 时在**构造期**报错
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

    /// 利润表多期序列（按 `period_end_ms` 降序）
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

    /// 资产负债表多期序列（按 `period_end_ms` 降序）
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

    /// 现金流量表多期序列（按 `period_end_ms` 降序）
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

    /// 财务指标：一次返回成长 / 盈利 / 偿债 / 营运 / 现金流五类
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

/// 把取数窗口摊平为 query 参数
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
