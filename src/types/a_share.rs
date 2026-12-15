use crate::error::{Error, Result};
use crate::types::{ItemList, PagedList, ReportLimit, TimestampMs};
use crate::{ThsCode, http_client::QueryValue};

/// Price adjustment mode for historical K-lines.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum AdjustMode {
    /// No adjustment; raw prices are returned.
    None,
    /// Forward adjustment: historical prices are revised relative to the latest date.
    #[default]
    Forward,
    /// Backward adjustment: prices are revised forward from the earliest date.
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

/// K-line (candlestick) interval.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum Interval {
    /// Daily K-line (`1d`).
    #[default]
    #[serde(rename = "1d")]
    Day,
    /// Weekly K-line (`1w`).
    #[serde(rename = "1w")]
    Week,
    /// Monthly K-line (`1mo`).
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
    /// Annual reporting basis (`annual`); the default.
    #[default]
    Annual,
    /// Quarterly reporting basis (`quarterly`).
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
    /// Recent-N mode. `None` omits `limit` so the server applies its default of 4 periods.
    RecentN(Option<ReportLimit>),
    /// Time-range mode over a **closed interval** `[start, end]`; construction guarantees `end >= start`.
    Range {
        /// Start of the range (millisecond timestamp).
        start: TimestampMs,
        /// End of the range (millisecond timestamp).
        end: TimestampMs,
    },
}

impl Default for FinancialWindow {
    fn default() -> Self {
        Self::RecentN(None)
    }
}

impl FinancialWindow {
    /// Most recent N periods; an `n` outside `[1, 20]` is rejected **at construction time**.
    pub fn recent(n: u8) -> Result<Self> {
        Ok(Self::RecentN(Some(ReportLimit::new(n)?)))
    }

    /// Recent-period count using the server default (4 periods) — i.e. `limit` is not sent at all.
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

/// Capability category of a financial indicator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum FinancialAbility {
    /// Growth.
    Growth,
    /// Profitability.
    Profitability,
    /// Solvency (ability to service debt).
    Solvency,
    /// Operating efficiency.
    Operation,
    /// Cash-flow quality.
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
    /// Full code including the exchange suffix.
    pub thscode: ThsCode,
    /// Bare code without the exchange suffix.
    pub ticker: String,
    /// Latest traded price. `null` during a trading halt, before the session opens, or in the delisting-arrangement period.
    #[serde(default)]
    pub last_price: Option<f64>,
    /// Price change relative to the previous close.
    #[serde(default)]
    pub price_change: Option<f64>,
    /// Percentage change as a **raw percent value** (`1.74` means +1.74%; do not multiply by 100). Derived, and may be `null`.
    #[serde(default)]
    pub price_change_ratio_pct: Option<f64>,
    /// Opening price of the session.
    #[serde(default)]
    pub open_price: Option<f64>,
    /// Highest price of the session.
    #[serde(default)]
    pub high_price: Option<f64>,
    /// Lowest price of the session.
    #[serde(default)]
    pub low_price: Option<f64>,
    /// Previous closing price. May be `null` for newly listed securities.
    #[serde(default)]
    pub prev_price: Option<f64>,
    /// Volume (shares).
    #[serde(default)]
    pub volume: Option<f64>,
    /// Turnover (traded value) in the native currency, yuan for A-shares.
    #[serde(default)]
    pub turnover: Option<f64>,
}

pub type PriceSnapshotData = PagedList<PriceSnapshotItem>;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PriceBarItem {
    /// K-line date (millisecond timestamp at midnight in `Asia/Shanghai`).
    pub date_ms: TimestampMs,
    /// Opening price.
    pub open_price: f64,
    /// Highest price.
    pub high_price: f64,
    /// Lowest price.
    pub low_price: f64,
    /// Closing price of the session.
    pub close_price: f64,
    /// Volume (shares).
    pub volume: f64,
    /// Turnover (traded value, native currency).
    pub turnover: f64,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PriceHistoricalData {
    /// Data-ready time: the upstream effective time of the **latest K-line bar**.
    #[serde(default)]
    pub timestamp: Option<TimestampMs>,
    /// Echo of the adjustment mode: the requested [`AdjustMode`] for A-shares; **index K-line
    /// history is always `null`**, hence `Option`. Unknown new upstream values degrade to `None`.
    #[serde(default, with = "crate::lenient_enum")]
    pub adjust: Option<AdjustMode>,
    /// Echo of the requested instrument.
    #[serde(default)]
    pub thscode: Option<ThsCode>,
    /// Echo of the K-line interval (`1d`/`1w`/`1mo`; always `1d` for indices and funds).
    #[serde(default)]
    pub interval: Option<String>,
    /// The K-line series.
    #[serde(default = "Vec::new")]
    pub item: Vec<PriceBarItem>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AdjustmentFactorItem {
    /// Bare code without the exchange suffix.
    pub ticker: String,
    /// Ex-rights / ex-dividend date (millisecond timestamp at midnight in `Asia/Shanghai`). The whole list is sorted **descending** by this field.
    pub ex_date_ms: TimestampMs,
    /// Cash dividend per share, pre-tax, in the native currency; **non-cash events report `0`**.
    pub dividend_per_share: f64,
    /// Bonus-share ratio (`0.1` means 1 free share per 10 held); **pure cash-dividend events report `0`**.
    pub per_share_bonus: f64,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AdjustmentFactorsData {
    /// Full code of the instrument this response belongs to.
    pub thscode: ThsCode,
    /// Bare code (no exchange suffix).
    pub ticker: String,
    /// Event list, sorted by `ex_date_ms` descending (newest first).
    #[serde(default = "Vec::new")]
    pub item: Vec<AdjustmentFactorItem>,
}

/// Metadata fields shared by financial-statement entries.
///
/// All three statements (income statement / balance sheet / cash flow statement) embed this struct via `#[serde(flatten)]`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FinancialMeta {
    /// Full code (with exchange suffix).
    pub thscode: ThsCode,
    /// Bare code (no exchange suffix).
    pub ticker: String,
    /// Echo of the requested `period`; `None` for values new to upstream.
    #[serde(default, with = "crate::lenient_enum")]
    pub period: Option<FinancialPeriod>,
    /// Fiscal year (calendar year).
    pub fiscal_year: u16,
    /// Reporting period: `FY` / `Q1` / `Q2` / `Q3` / `Q4`.
    pub fiscal_period: String,
    /// Disclosure date (millisecond timestamp).
    pub report_date_ms: TimestampMs,
    /// End of the reporting period (millisecond timestamp at midnight in `Asia/Shanghai`). The series is sorted **descending** by this field.
    pub period_end_ms: TimestampMs,
    /// Currency; always `CNY` for A-shares.
    #[serde(default)]
    pub currency: Option<String>,
}

pub type FinancialList<T> = ItemList<T>;

/// Income statement entry (amounts in native-currency yuan; `basic_eps` in yuan per share).
///
/// Every field is nullable — upstream returns `null` for undisclosed or not-applicable line items (never zero-filled).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IncomeStatementItem {
    /// Shared metadata (codes, fiscal year, disclosure date, …).
    #[serde(flatten)]
    pub meta: FinancialMeta,
    /// Operating revenue.
    #[serde(default)]
    pub operating_income: Option<f64>,
    /// Operating cost.
    #[serde(default)]
    pub operating_costs: Option<f64>,
    /// Operating expenses.
    #[serde(default)]
    pub operating_expenses: Option<f64>,
    /// Selling expenses.
    #[serde(default)]
    pub sales_fee: Option<f64>,
    /// Administrative expenses.
    #[serde(default)]
    pub manage_fee: Option<f64>,
    /// Research and development expenses.
    #[serde(default)]
    pub research_and_development_expenses: Option<f64>,
    /// Operating profit.
    #[serde(default)]
    pub operating_profit: Option<f64>,
    /// Interest expenses.
    #[serde(default)]
    pub interest_expenses: Option<f64>,
    /// Total profit.
    #[serde(default)]
    pub profit_total: Option<f64>,
    /// Income tax expense.
    #[serde(default)]
    pub income_tax_expense: Option<f64>,
    /// Net profit.
    #[serde(default)]
    pub net_profit: Option<f64>,
    /// Net profit attributable to shareholders of the parent company.
    #[serde(default)]
    pub parent_holder_net_profit: Option<f64>,
    /// Basic earnings per share (yuan per share).
    #[serde(default)]
    pub basic_eps: Option<f64>,
}

/// Balance sheet entry (amounts in native-currency yuan).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BalanceSheetItem {
    /// Shared metadata.
    #[serde(flatten)]
    pub meta: FinancialMeta,
    /// Total assets.
    #[serde(default)]
    pub assets_total: Option<f64>,
    /// Total current assets.
    #[serde(default)]
    pub total_current_assets: Option<f64>,
    /// Total non-current assets.
    #[serde(default)]
    pub non_current_nets_total: Option<f64>,
    /// Cash and bank balances.
    #[serde(default)]
    pub cash: Option<f64>,
    /// Accounts receivable.
    #[serde(default)]
    pub accounts_receivable: Option<f64>,
    /// Total liabilities.
    #[serde(default)]
    pub total_debt: Option<f64>,
    /// Total shareholders' equity.
    #[serde(default)]
    pub holder_equity_total: Option<f64>,
}

/// Cash flow statement entry (amounts in native-currency yuan).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CashFlowStatementItem {
    /// Shared metadata.
    #[serde(flatten)]
    pub meta: FinancialMeta,
    /// Net cash flow from operating activities.
    #[serde(default)]
    pub act_cash_flow_net: Option<f64>,
    /// Net cash flow from investing activities.
    #[serde(default)]
    pub invest_cash_flow_net: Option<f64>,
    /// Net cash flow from financing activities.
    #[serde(default)]
    pub financing_cash_flow_net: Option<f64>,
    /// Cash paid to acquire fixed assets and other long-term assets.
    #[serde(default)]
    pub pay_fixed_assets_etc_cash: Option<f64>,
    /// Cash paid for dividends, profit distributions and interest.
    #[serde(default)]
    pub pay_dividends_profits_interest_cash: Option<f64>,
    /// Net increase in cash and cash equivalents.
    #[serde(default)]
    pub cash_equivalents_net_addition: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FinancialIndicatorEntry {
    /// Indicator id (upstream dictionary code).
    pub index_id: String,
    /// Indicator value as a **raw string that preserves precision**; `null` when missing.
    #[serde(default)]
    pub value: Option<String>,
}

impl FinancialIndicatorEntry {
    /// Parses [`Self::value`] as an `f64`; returns `None` when missing or non-numeric.
    #[must_use]
    pub fn value_f64(&self) -> Option<f64> {
        self.value.as_deref().and_then(|v| v.trim().parse().ok())
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FinancialAbilityBlock {
    /// Capability category.
    #[serde(default, with = "crate::lenient_enum")]
    pub ability: Option<FinancialAbility>,
    /// Indicator entries under this category.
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
    /// Millisecond timestamp of `Asia/Shanghai` 00:00:00 for this trading day.
    pub date_ms: TimestampMs,
    /// Human-readable `yyyyMMdd` form of the same trading day.
    pub date: String,
}

pub type TradingDaysData = ItemList<TradingDayItem>;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ValuationSnapshotItem {
    /// Full code (with exchange suffix).
    pub thscode: ThsCode,
    /// Bare code (no exchange suffix).
    pub ticker: String,
    /// Name from the local code table; `null` when the code is not listed there.
    #[serde(default)]
    pub name: Option<String>,
    /// PE ratio (TTM).
    #[serde(default)]
    pub pe_ttm: Option<f64>,
    /// PE ratio (MRQ).
    #[serde(default)]
    pub pe_mrq: Option<f64>,
    /// PB ratio (MRQ).
    #[serde(default)]
    pub pb_mrq: Option<f64>,
    /// Price-to-sales ratio (TTM).
    #[serde(default)]
    pub ps_ttm: Option<f64>,
    /// Price-to-cash-flow ratio (TTM).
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
