use crate::{ThsCode, types::common::PagedList};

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
