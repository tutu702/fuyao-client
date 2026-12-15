/// Instrument information entry, shared by the instrument search and instrument list endpoints.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TickerItem {
    /// Full code, e.g. `600519.SH`.
    pub thscode: String,
    /// Bare code without the exchange suffix, e.g. `600519`.
    pub ticker: String,
    /// Display name.
    pub name: String,
    /// Exchange suffix (`SH`/`SZ`/`BJ`).
    ///
    /// **`null` for OTC funds** — `.OF` is not an exchange; this is an upstream contract, not missing data.
    #[serde(default)]
    pub exchange: Option<String>,
    /// Normalized asset type; `None` for types new to upstream.
    #[serde(default, with = "crate::lenient_enum")]
    pub asset_type: Option<crate::AssetType>,
    /// Currency code, currently always `CNY`.
    #[serde(default)]
    pub currency: Option<String>,
    /// Listing date in `yyyy-MM-dd` form.
    #[serde(default)]
    pub list_date: Option<String>,
    /// Delisting / maturity date; `null` for instruments still actively listed.
    #[serde(default)]
    pub end_date: Option<String>,
    /// Last trading day (meaningful for trading halts, delistings, etc.).
    #[serde(default)]
    pub last_trade_date: Option<String>,
    /// Last delivery date (for futures and bond-type instruments).
    #[serde(default)]
    pub last_delivery_date: Option<String>,
}

impl TickerItem {}

pub type TickerListData = crate::ItemList<TickerItem>;
