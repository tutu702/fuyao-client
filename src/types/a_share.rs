use crate::types::{PagedList, TimestampMs};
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
