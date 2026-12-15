use std::sync::Arc;

use crate::http_client::client::HttpClient;
use crate::http_client::{QueryPairs, QueryValue};
use crate::types::{
    AnomalyAnalysisData, AnomalyTag, BoardType, CodeList, DateStr, DragonTigerListData, HotPeriod,
    HotStockHistoryData, HotStockListData, LimitBreakPoolData, LimitBreakSortField,
    LimitDownPoolData, LimitDownSortField, LimitUpLadderData, LimitUpPoolData, LimitUpSortField,
    OneOrMany, PoolQuery, RankTrendData, ThsCode,
};
use crate::{Error, Result};

/// Parameters for a stock's hot-list rank trend
#[derive(Debug, Clone)]
pub struct RankTrendParams {
    thscode: ThsCode,
    start: DateStr,
    end: DateStr,
}

impl RankTrendParams {
    pub fn new(thscode: ThsCode, start: DateStr, end: DateStr) -> Result<Self> {
        if end < start {
            return Err(Error::invalid(
                "specialData.hotStockRankTrend",
                "startDate must be <= endDate",
            ));
        }
        Ok(Self {
            thscode,
            start,
            end,
        })
    }
}

/// Parameters for the Dragon-Tiger list
#[derive(Debug, Clone, Copy, Default)]
pub struct DragonTigerParams {
    board_type: Option<BoardType>,
    date: Option<DateStr>,
}

impl DragonTigerParams {
    /// Default parameters: the `all` board, most recent trading day
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Board type; when omitted the parameter is not sent and the server uses [`BoardType::All`].
    #[must_use]
    pub fn with_board_type(mut self, t: BoardType) -> Self {
        self.board_type = Some(t);
        self
    }

    /// Target trading day.
    ///
    /// When omitted: if today is a trading day, **the previous trading day** is used; otherwise the most recent trading day before today
    #[must_use]
    pub fn with_date(mut self, d: DateStr) -> Self {
        self.date = Some(d);
        self
    }
}

#[derive(Debug, Clone)]
pub struct SpecialDataResource {
    http: Arc<HttpClient>,
}

impl SpecialDataResource {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// Limit-up stock pool
    ///
    /// `GET /api/a-share/special-data/limit-up-pool`
    ///
    /// Default sort field: `last_price`.
    ///
    pub async fn limit_up_pool(&self, q: &PoolQuery<LimitUpSortField>) -> Result<LimitUpPoolData> {
        self.http
            .get("/api/a-share/special-data/limit-up-pool", &pool_pairs(q))
            .await
    }

    /// Limit-down stock pool; default sort field `last_limit_time`
    ///
    /// `GET /api/a-share/special-data/limit-down-pool`
    ///
    pub async fn limit_down_pool(
        &self,
        q: &PoolQuery<LimitDownSortField>,
    ) -> Result<LimitDownPoolData> {
        self.http
            .get("/api/a-share/special-data/limit-down-pool", &pool_pairs(q))
            .await
    }

    /// Limit-break stock pool (stocks that lost their limit-up intraday); default sort field `price_change_ratio_pct`
    ///
    /// `GET /api/a-share/special-data/limit-break-pool`
    ///
    pub async fn limit_break_pool(
        &self,
        q: &PoolQuery<LimitBreakSortField>,
    ) -> Result<LimitBreakPoolData> {
        self.http
            .get("/api/a-share/special-data/limit-break-pool", &pool_pairs(q))
            .await
    }

    /// Limit-up ladder: a "date × consecutive limit-up tier" matrix over the last 30 trading days
    ///
    /// `GET /api/a-share/special-data/limit-up-ladder`
    ///
    pub async fn limit_up_ladder(&self) -> Result<LimitUpLadderData> {
        self.http
            .get(
                "/api/a-share/special-data/limit-up-ladder",
                &QueryPairs::new(),
            )
            .await
    }

    /// Skyrocket list: top 30 surging stocks
    ///
    /// `GET /api/a-share/special-data/skyrocket-list`
    ///
    pub async fn skyrocket_list(&self, period: Option<HotPeriod>) -> Result<HotStockListData> {
        let mut q = QueryPairs::new();
        q.push_opt_ref("period", period.as_ref());
        self.http
            .get("/api/a-share/special-data/skyrocket-list", &q)
            .await
    }

    /// A-share hot stock list: top 30
    ///
    /// `GET /api/a-share/special-data/hot-stock-list`
    ///
    pub async fn hot_stock_list(&self, period: Option<HotPeriod>) -> Result<HotStockListData> {
        let mut q = QueryPairs::new();
        q.push_opt_ref("period", period.as_ref());
        self.http
            .get("/api/a-share/special-data/hot-stock-list", &q)
            .await
    }

    /// Historical hot stock ranking (per calendar day, at most 30 rows)
    ///
    /// `GET /api/a-share/special-data/hot-stock-list-history`
    ///
    pub async fn hot_stock_list_history(&self, date: DateStr) -> Result<HotStockHistoryData> {
        let mut q = QueryPairs::new();
        q.push("date", &date);
        self.http
            .get("/api/a-share/special-data/hot-stock-list-history", &q)
            .await
    }

    /// Per-stock rank trend: hot-list ranks over a calendar-day window, with no top-30 truncation
    ///
    /// `GET /api/a-share/special-data/hot-stock-rank-trend`
    ///
    pub async fn hot_stock_rank_trend(&self, params: &RankTrendParams) -> Result<RankTrendData> {
        let mut q = QueryPairs::new();
        q.push("thscode", &params.thscode);
        q.push("start_date", &params.start);
        q.push("end_date", &params.end);
        self.http
            .get("/api/a-share/special-data/hot-stock-rank-trend", &q)
            .await
    }

    /// Today's abnormal fluctuation list with reasons, optionally filtered by tags (**OR** semantics; the upstream is case-insensitive)
    ///
    /// `GET /api/a-share/special-data/anomaly-analysis-list`
    ///
    pub async fn anomaly_analysis_list(
        &self,
        tags: OneOrMany<AnomalyTag>,
    ) -> Result<AnomalyAnalysisData> {
        let mut q = QueryPairs::new();
        if !tags.is_empty() {
            q.push("tag_codes", &tags);
        }
        self.http
            .get("/api/a-share/special-data/anomaly-analysis-list", &q)
            .await
    }

    /// Look up today's abnormal fluctuations for multiple stocks at once
    ///
    /// `GET /api/a-share/special-data/anomaly-analysis-stock`
    ///
    pub async fn anomaly_analysis_stock(
        &self,
        codes: impl Into<CodeList>,
    ) -> Result<AnomalyAnalysisData> {
        const MAX_TOKENS: usize = 50;
        let codes = codes.into();
        if codes.is_empty() {
            return Err(Error::invalid(
                "specialData.anomalyAnalysisStock",
                "\"thscodes\" is required",
            ));
        }
        if codes.len() > MAX_TOKENS {
            return Err(Error::invalid(
                "specialData.anomalyAnalysisStock",
                format!(
                    "at most {MAX_TOKENS} thscodes per request (counted before dedup), got {}",
                    codes.len()
                ),
            ));
        }
        let mut q = QueryPairs::new();
        q.push("thscodes", &codes);
        self.http
            .get("/api/a-share/special-data/anomaly-analysis-stock", &q)
            .await
    }

    /// Dragon-Tiger list. A single endpoint covers all three boards — all / institutional /
    /// hot money (selected by `board_type`) — and always returns the full list, with no pagination
    ///
    /// `GET /api/a-share/special-data/dragon-tiger-list`
    ///
    pub async fn dragon_tiger_list(
        &self,
        params: &DragonTigerParams,
    ) -> Result<DragonTigerListData> {
        let mut q = QueryPairs::new();
        q.push_opt_ref("board_type", params.board_type.as_ref());
        q.push_opt_ref("date", params.date.as_ref());
        self.http
            .get("/api/a-share/special-data/dragon-tiger-list", &q)
            .await
    }
}

/// Flattens a [`PoolQuery`] into query pairs
fn pool_pairs<S: QueryValue>(q: &PoolQuery<S>) -> QueryPairs {
    let mut pairs = QueryPairs::new();
    if let Some(date) = q.date_ref() {
        pairs.push("date_ms", &date.at_shanghai_midnight());
    }

    pairs.push_opt_ref("page", q.page_ref());
    pairs.push_opt_ref("size", q.size_ref());
    pairs.push_opt_ref("sort_field", q.sort_field_ref());
    pairs.push_opt_ref("sort_dir", q.sort_order_ref());
    pairs
}
