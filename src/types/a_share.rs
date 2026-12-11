use crate::error::{Error, Result};
use crate::types::{ItemList, PagedList, ReportLimit, TimestampMs};
use crate::{ThsCode, http_client::QueryValue};

/// 复权方式
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum AdjustMode {
    /// 不复权，返回原始价格
    None,
    /// 前复权（以最新日为基准向前调整历史价）
    #[default]
    Forward,
    /// 后复权（以最早日为基准向后调整）
    Backward,
}

impl AdjustMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Forward => "forward",
            Self::Backward => "backward",
        }
    }
}

impl std::fmt::Display for AdjustMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl QueryValue for AdjustMode {
    fn to_query_string(&self) -> String {
        (*self).as_str().to_owned()
    }
}

/// K 线周期
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum Interval {
    /// 日线（`1d`）
    #[default]
    #[serde(rename = "1d")]
    Day,
    /// 周线（`1w`）
    #[serde(rename = "1w")]
    Week,
    /// 月线（`1mo`）
    #[serde(rename = "1mo")]
    Month,
}

impl Interval {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Day => "1d",
            Self::Week => "1w",
            Self::Month => "1mo",
        }
    }
}

impl std::fmt::Display for Interval {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl QueryValue for Interval {
    fn to_query_string(&self) -> String {
        (*self).as_str().to_owned()
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum FinancialPeriod {
    /// 年报口径（`annual`）,默认
    #[default]
    Annual,
    /// 季报口径（`quarterly`）
    Quarterly,
}

impl FinancialPeriod {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Annual => "annual",
            Self::Quarterly => "quarterly",
        }
    }
}

impl std::fmt::Display for FinancialPeriod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl QueryValue for FinancialPeriod {
    fn to_query_string(&self) -> String {
        (*self).as_str().to_owned()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinancialWindow {
    /// 最近 N 期模式。`None` 表示省略 `limit`由服务端取默认的 4 期
    RecentN(Option<ReportLimit>),
    /// 时间区间模式，**闭区间** `[start, end]`；构造时保证 `end >= start`
    Range {
        /// 区间起点（毫秒戳）
        start: TimestampMs,
        /// 区间终点（毫秒戳）
        end: TimestampMs,
    },
}

impl Default for FinancialWindow {
    fn default() -> Self {
        Self::RecentN(None)
    }
}

impl FinancialWindow {
    /// 最近 N 期；`n` 越出 `[1, 20]` 时在**构造期**报错
    pub fn recent(n: u8) -> Result<Self> {
        Ok(Self::RecentN(Some(ReportLimit::new(n)?)))
    }

    /// 最近期数，采用服务端默认（4 期）——即完全不发送 `limit`
    #[must_use]
    pub fn default_recent() -> Self {
        Self::RecentN(None)
    }

    pub fn range(start: TimestampMs, end: TimestampMs) -> Result<Self> {
        if end < start {
            return Err(Error::invalid(
                "FinancialWindow::range",
                "end must be >= start (half-open range is not allowed)",
            ));
        }
        Ok(Self::Range { start, end })
    }
}

/// 财务指标的能力分类
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum FinancialAbility {
    /// 成长能力
    Growth,
    /// 盈利能力
    Profitability,
    /// 偿债能力
    Solvency,
    /// 营运能力
    Operation,
    /// 现金流质量
    #[serde(rename = "cash-flow")]
    CashFlow,
}

impl FinancialAbility {
    pub const ORDER: [Self; 5] = [
        Self::Growth,
        Self::Profitability,
        Self::Solvency,
        Self::Operation,
        Self::CashFlow,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Growth => "growth",
            Self::Profitability => "profitability",
            Self::Solvency => "solvency",
            Self::Operation => "operation",
            Self::CashFlow => "cash-flow",
        }
    }
}

impl std::fmt::Display for FinancialAbility {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PriceSnapshotItem {
    /// 带交易所后缀的完整代码
    pub thscode: ThsCode,
    /// 纯代码（无交易所后缀）
    pub ticker: String,
    /// 最新成交价。停牌 / 未开盘 / 退市整理期为 `null`
    #[serde(default)]
    pub last_price: Option<f64>,
    /// 相对前收盘价的涨跌额
    #[serde(default)]
    pub price_change: Option<f64>,
    /// 涨跌幅**百分数原值**（`1.74` 表示 +1.74%，勿再乘 100）。派生量，可为 `null`
    #[serde(default)]
    pub price_change_ratio_pct: Option<f64>,
    /// 当日开盘价
    #[serde(default)]
    pub open_price: Option<f64>,
    /// 当日最高价
    #[serde(default)]
    pub high_price: Option<f64>,
    /// 当日最低价
    #[serde(default)]
    pub low_price: Option<f64>,
    /// 前收盘价。新上市标的可能为 `null`
    #[serde(default)]
    pub prev_price: Option<f64>,
    /// 成交量（股）
    #[serde(default)]
    pub volume: Option<f64>,
    /// 成交额（原始货币，A 股为元）
    #[serde(default)]
    pub turnover: Option<f64>,
}

pub type PriceSnapshotData = PagedList<PriceSnapshotItem>;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PriceBarItem {
    /// K 线日期（`Asia/Shanghai` 零点毫秒戳）
    pub date_ms: TimestampMs,
    /// 开盘价
    pub open_price: f64,
    /// 最高价
    pub high_price: f64,
    /// 最低价
    pub low_price: f64,
    /// 收盘价
    pub close_price: f64,
    /// 成交量（股）
    pub volume: f64,
    /// 成交额（原始货币）
    pub turnover: f64,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PriceHistoricalData {
    /// 数据就绪时间，为**最新一根 K 线**的上游有效时间
    #[serde(default)]
    pub timestamp: Option<TimestampMs>,
    /// 复权方式回显。A 股为入参 [`AdjustMode`]；**指数历史 K 线恒为 `null`**，
    /// 故为 `Option`。上游新增取值时降级为 `None`
    #[serde(default, with = "crate::lenient_enum")]
    pub adjust: Option<AdjustMode>,
    /// 请求标的回显
    #[serde(default)]
    pub thscode: Option<ThsCode>,
    /// K 线周期回显（`1d`/`1w`/`1mo`；指数与基金恒为 `1d`）
    #[serde(default)]
    pub interval: Option<String>,
    /// K 线序列
    #[serde(default = "Vec::new")]
    pub item: Vec<PriceBarItem>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AdjustmentFactorItem {
    /// 纯代码（无交易所后缀）
    pub ticker: String,
    /// 除权除息日（`Asia/Shanghai` 零点毫秒戳）。整个列表按此字段**降序**
    pub ex_date_ms: TimestampMs,
    /// 每股现金分红（税前，原始货币）；**非现金事件为 `0`**
    pub dividend_per_share: f64,
    /// 每股送股比例（`0.1` 表示 10 送 1）；**纯现金分红事件为 `0`**
    pub per_share_bonus: f64,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AdjustmentFactorsData {
    /// 本次返回所属标的的完整代码
    pub thscode: ThsCode,
    /// 纯代码
    pub ticker: String,
    /// 事件列表，按 `ex_date_ms` 降序（最新在前）
    #[serde(default = "Vec::new")]
    pub item: Vec<AdjustmentFactorItem>,
}

/// 财务报表条目共有的元数据字段
///
/// 三表（利润表 / 资产负债表 / 现金流量表）都通过 `#[serde(flatten)]` 内嵌本结构
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FinancialMeta {
    /// 完整代码
    pub thscode: ThsCode,
    /// 纯代码
    pub ticker: String,
    /// 入参 `period` 回显；上游新增取值时为 `None`
    #[serde(default, with = "crate::lenient_enum")]
    pub period: Option<FinancialPeriod>,
    /// 财年（自然年）
    pub fiscal_year: u16,
    /// 财报期间：`FY` / `Q1` / `Q2` / `Q3` / `Q4`
    pub fiscal_period: String,
    /// 披露日（毫秒）
    pub report_date_ms: TimestampMs,
    /// 报告期末（`Asia/Shanghai` 零点毫秒戳）。序列按此字段**降序**
    pub period_end_ms: TimestampMs,
    /// 币种；A 股恒为 `CNY`
    #[serde(default)]
    pub currency: Option<String>,
}

pub type FinancialList<T> = ItemList<T>;

/// 利润表条目（金额单位：原币元；`basic_eps`：元/股）
///
/// 全部字段可空——上游对未披露或不适用的科目返回 `null`（不补零）
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IncomeStatementItem {
    /// 共有元数据（代码、财年、披露日……）
    #[serde(flatten)]
    pub meta: FinancialMeta,
    /// 营业收入
    #[serde(default)]
    pub operating_income: Option<f64>,
    /// 营业成本
    #[serde(default)]
    pub operating_costs: Option<f64>,
    /// 营业费用
    #[serde(default)]
    pub operating_expenses: Option<f64>,
    /// 销售费用
    #[serde(default)]
    pub sales_fee: Option<f64>,
    /// 管理费用
    #[serde(default)]
    pub manage_fee: Option<f64>,
    /// 研发费用
    #[serde(default)]
    pub research_and_development_expenses: Option<f64>,
    /// 营业利润
    #[serde(default)]
    pub operating_profit: Option<f64>,
    /// 利息支出
    #[serde(default)]
    pub interest_expenses: Option<f64>,
    /// 利润总额
    #[serde(default)]
    pub profit_total: Option<f64>,
    /// 所得税费用
    #[serde(default)]
    pub income_tax_expense: Option<f64>,
    /// 净利润
    #[serde(default)]
    pub net_profit: Option<f64>,
    /// 归属母公司股东的净利润
    #[serde(default)]
    pub parent_holder_net_profit: Option<f64>,
    /// 基本每股收益（元/股）
    #[serde(default)]
    pub basic_eps: Option<f64>,
}

/// 资产负债表条目（金额单位：原币元）
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BalanceSheetItem {
    /// 共有元数据
    #[serde(flatten)]
    pub meta: FinancialMeta,
    /// 资产总计
    #[serde(default)]
    pub assets_total: Option<f64>,
    /// 流动资产合计
    #[serde(default)]
    pub total_current_assets: Option<f64>,
    /// 非流动资产合计
    #[serde(default)]
    pub non_current_nets_total: Option<f64>,
    /// 货币资金
    #[serde(default)]
    pub cash: Option<f64>,
    /// 应收账款
    #[serde(default)]
    pub accounts_receivable: Option<f64>,
    /// 负债合计
    #[serde(default)]
    pub total_debt: Option<f64>,
    /// 股东权益合计
    #[serde(default)]
    pub holder_equity_total: Option<f64>,
}

/// 现金流量表条目（金额单位：原币元）
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CashFlowStatementItem {
    /// 共有元数据
    #[serde(flatten)]
    pub meta: FinancialMeta,
    /// 经营活动现金流净额
    #[serde(default)]
    pub act_cash_flow_net: Option<f64>,
    /// 投资活动现金流净额
    #[serde(default)]
    pub invest_cash_flow_net: Option<f64>,
    /// 筹资活动现金流净额
    #[serde(default)]
    pub financing_cash_flow_net: Option<f64>,
    /// 购建固定资产等支付的现金
    #[serde(default)]
    pub pay_fixed_assets_etc_cash: Option<f64>,
    /// 分配股利、利润或偿付利息支付的现金
    #[serde(default)]
    pub pay_dividends_profits_interest_cash: Option<f64>,
    /// 现金及现金等价物净增加额
    #[serde(default)]
    pub cash_equivalents_net_addition: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FinancialIndicatorEntry {
    /// 指标编号（上游字典码）
    pub index_id: String,
    /// 指标值，**保留精度的原始字符串**；缺失为 `null`
    #[serde(default)]
    pub value: Option<String>,
}

impl FinancialIndicatorEntry {
    /// 把 [`Self::value`] 解析为 `f64`；缺失或非数值返回 `None`
    #[must_use]
    pub fn value_f64(&self) -> Option<f64> {
        self.value.as_deref().and_then(|v| v.trim().parse().ok())
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FinancialAbilityBlock {
    /// 能力分类
    #[serde(default, with = "crate::lenient_enum")]
    pub ability: Option<FinancialAbility>,
    /// 该分类下的指标项
    #[serde(default = "Vec::new")]
    pub indicators: Vec<FinancialIndicatorEntry>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FinancialIndicatorsData {
    pub thscode: ThsCode,
    #[serde(default)]
    pub report: Option<String>,
    #[serde(default = "Vec::new")]
    pub abilities: Vec<FinancialAbilityBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TradingDayItem {
    /// 该交易日 `Asia/Shanghai` 00:00:00 的毫秒戳
    pub date_ms: TimestampMs,
    /// 同一交易日的 `yyyyMMdd` 可读形式
    pub date: String,
}

pub type TradingDaysData = ItemList<TradingDayItem>;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ValuationSnapshotItem {
    /// 完整代码
    pub thscode: ThsCode,
    /// 纯代码
    pub ticker: String,
    /// 本地代码表中的名称；代码表未收录时为 `null`
    #[serde(default)]
    pub name: Option<String>,
    /// 市盈率 TTM
    #[serde(default)]
    pub pe_ttm: Option<f64>,
    /// 市盈率 MRQ
    #[serde(default)]
    pub pe_mrq: Option<f64>,
    /// 市净率 MRQ
    #[serde(default)]
    pub pb_mrq: Option<f64>,
    /// 市销率 TTM
    #[serde(default)]
    pub ps_ttm: Option<f64>,
    /// 市现率 TTM
    #[serde(default)]
    pub pcf_ttm: Option<f64>,
}

pub type ValuationSnapshotData = PagedList<ValuationSnapshotItem>;
#[cfg(test)]
mod tests {
    use crate::http_client::response::Response;
    use crate::types::PriceSnapshotData;

    #[test]
    fn snapshot_tolerates_null_prices() {
        let body = r#"{
            "code": 0,
            "request_id": "r1",
            "data": {
                "timestamp": 1750000000000,
                "total": 2,
                "item": [
                    {"thscode":"600519.SH","ticker":"600519","last_price":1423.0,
                     "price_change":1.74,"price_change_ratio_pct":0.12,
                     "open_price":1420.0,"high_price":1430.0,"low_price":1415.0,
                     "prev_price":1421.26,"volume":3012345.0,"turnover":4.29e9},
                    {"thscode":"600608.SH","ticker":"600608","last_price":null,
                     "price_change":null,"price_change_ratio_pct":null,
                     "open_price":null,"high_price":null,"low_price":null,
                     "prev_price":null,"volume":null,"turnover":null}
                ]
            }
        }"#;

        let page = Response::<PriceSnapshotData>::parse(body, "/p", 200)
            .expect("null prices must decode")
            .into_data("/p")
            .expect("data present");

        assert_eq!(page.item.len(), 2);
        assert_eq!(page.item[1].last_price, None);
        assert_eq!(page.item[1].open_price, None);
        assert_eq!(page.item[0].last_price, Some(1423.0));
    }

    #[test]
    fn snapshot_tolerates_missing_prices() {
        let body = r#"{"code":0,"data":{"item":[{"thscode":"000001.SZ","ticker":"000001"}]}}"#;
        let page = Response::<PriceSnapshotData>::parse(body, "/p", 200)
            .expect("missing prices must decode")
            .into_data("/p")
            .expect("data present");
        assert_eq!(page.item[0].high_price, None);
        assert_eq!(page.item[0].volume, None);
    }

    #[test]
    fn decode_error_carries_response_snippet() {
        let body = r#"{"code":0,"data":{"item":[{"thscode":"000001.SZ","ticker":"000001","last_price":"NaN"}]}}"#;
        let err = Response::<PriceSnapshotData>::parse(body, "/p", 200).unwrap_err();
        let snippet = match &err {
            crate::Error::Decode { snippet, .. } => snippet.clone(),
            other => panic!("expected Decode, got {other:?}"),
        };
        assert!(snippet.contains("NaN"), "snippet was empty: {err}");
        assert_eq!(err.response_snippet(), Some(snippet.as_str()));
    }
}
