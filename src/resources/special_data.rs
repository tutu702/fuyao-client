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

/// 个股排名走势入参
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

/// 龙虎榜入参
#[derive(Debug, Clone, Copy, Default)]
pub struct DragonTigerParams {
    board_type: Option<BoardType>,
    date: Option<DateStr>,
}

impl DragonTigerParams {
    /// 默认参数：`all` 榜、最近交易日
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 榜单类型，省略时不发送，服务端取 [`BoardType::All`]。
    #[must_use]
    pub fn with_board_type(mut self, t: BoardType) -> Self {
        self.board_type = Some(t);
        self
    }

    /// 目标交易日。
    ///
    /// 省略时：今天为交易日则取**上一交易日**，否则取今天之前最近的交易日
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

    /// 涨停股票池
    ///
    /// `GET /api/a-share/special-data/limit-up-pool`
    ///
    /// 默认排序字段 `last_price`。
    ///
    pub async fn limit_up_pool(&self, q: &PoolQuery<LimitUpSortField>) -> Result<LimitUpPoolData> {
        self.http
            .get("/api/a-share/special-data/limit-up-pool", &pool_pairs(q))
            .await
    }

    /// 跌停股票池，默认排序字段 `last_limit_time`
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

    /// 炸板股票池，默认排序字段 `price_change_ratio_pct`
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

    /// 连板天梯：近 30 个交易日的「日期 × 板位」矩阵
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

    /// 飙升榜 Top30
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

    /// A 股热股榜单 Top30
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

    /// 历史热股排行（按自然日，最多 30 条）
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

    /// 个股排名走势（一段自然日窗口内的热榜排名，不做 Top30 截断）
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

    /// 当日个股异动原因列表，可按标签过滤（**OR** 关系，上游大小写不敏感）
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

    /// 按股票批量查当日异动原因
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

    /// 龙虎榜。一个端点覆盖全部 / 机构 / 游资三种榜（`board_type` 区分），
    /// 固定全量返回、不分页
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

/// 把 [`PoolQuery`] 摊平为 query pairs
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
