/// 标的信息条目，标的检索与标的列表两个端点共用
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TickerItem {
    /// 完整代码，如 `600519.SH`
    pub thscode: String,
    /// 纯代码（无交易所后缀），如 `600519`
    pub ticker: String,
    /// 展示名称
    pub name: String,
    /// 交易所后缀（`SH`/`SZ`/`BJ`）
    ///
    /// **场外基金为 `null`**——`.OF` 不是交易所，这是上游契约而非数据缺失
    #[serde(default)]
    pub exchange: Option<String>,
    /// 规范化资产类型。上游新增类型时为 `None`
    #[serde(default, with = "crate::lenient_enum")]
    pub asset_type: Option<crate::AssetType>,
    /// 币种代码，当前统一为 `CNY`
    #[serde(default)]
    pub currency: Option<String>,
    /// 上市日期 `yyyy-MM-dd`
    #[serde(default)]
    pub list_date: Option<String>,
    /// 摘牌/到期日期。正常存续的标的为 `null`
    #[serde(default)]
    pub end_date: Option<String>,
    /// 最后交易日（停牌、退市等场景有意义）
    #[serde(default)]
    pub last_trade_date: Option<String>,
    /// 最后交收日（期货/债券类品种用）
    #[serde(default)]
    pub last_delivery_date: Option<String>,
}

impl TickerItem {}

pub type TickerListData = crate::ItemList<TickerItem>;
