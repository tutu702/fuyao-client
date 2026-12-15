mod a_share;
mod common;
mod index;
mod meta;
mod scalar;
mod special;

pub use a_share::{
    AdjustMode, AdjustmentFactorsData, BalanceSheetItem, CashFlowStatementItem,
    FinancialIndicatorsData, FinancialList, FinancialPeriod, FinancialWindow, IncomeStatementItem,
    Interval, PriceBarItem, PriceHistoricalData, PriceSnapshotData, PriceSnapshotItem,
    TradingDaysData, ValuationSnapshotData,
};
pub use common::{ItemList, PagedList};
pub use index::{IndexConstituentItem, IndexListData, ThsIndexListItem, ThsIndexTag};
pub use meta::{TickerItem, TickerListData};
pub use scalar::{
    CodeList, DateStr, OneOrMany, PoolSize, Quarter, ReportLimit, ReportPeriod, ThsCode,
    TimestampMs, lenient_enum, lenient_int,
};
pub use special::{
    AnomalyAnalysisData, AnomalyAnalysisItem, AnomalyTag, BoardType, ConceptRef,
    DragonTigerHotMoneyItem, DragonTigerListData, DragonTigerStockItem, HistoryHotStockItem,
    HotPeriod, HotStockHistoryData, HotStockListData, HotStockRankItem, LadderBoardCaps,
    LadderBoardKey, LadderBoards, LadderDayItem, LadderStockItem, LadderWindow, LimitBreakPoolData,
    LimitBreakQuery, LimitBreakSortField, LimitDownPoolData, LimitDownQuery, LimitDownSortField,
    LimitUpLadderData, LimitUpPoolData, LimitUpPoolItem, LimitUpQuery, LimitUpSortField, PoolPage,
    PoolPagination, PoolQuery, RankTrendData, RankTrendDirection, RankTrendPoint, SortOrder,
};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum AssetType {
    /// A-shares (`a-share`).
    AShare,
    /// A-share indices (`a-share-index`).
    AShareIndex,
    /// Over-the-counter (off-exchange) funds (`fund-otc`).
    FundOtc,
    /// Exchange-traded ETFs (`fund-etf`).
    FundEtf,
    /// Exchange-traded LOFs (`fund-lof`).
    FundLof,
}

impl AssetType {
    /// The upstream literal representation.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AShare => "a-share",
            Self::AShareIndex => "a-share-index",
            Self::FundOtc => "fund-otc",
            Self::FundEtf => "fund-etf",
            Self::FundLof => "fund-lof",
        }
    }
}

impl std::fmt::Display for AssetType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl crate::http_client::QueryValue for AssetType {
    fn to_query_string(&self) -> String {
        (*self).as_str().to_owned()
    }
}

// 泛型的 `impl<T> From<T> for OneOrMany<T>` 会与 std 的 reflexive `From<T> for T`
// 冲突，故按 `CodeList` 的先例为具体类型补实现，使 `with_asset_type` 可直接传单值。
impl From<AssetType> for OneOrMany<AssetType> {
    fn from(asset_type: AssetType) -> Self {
        OneOrMany::one(asset_type)
    }
}

/// Exchange suffix
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Exchange {
    /// Shanghai Stock Exchange.
    SH,
    /// Shenzhen Stock Exchange.
    SZ,
    /// Beijing Stock Exchange.
    BJ,
}

impl Exchange {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SH => "SH",
            Self::SZ => "SZ",
            Self::BJ => "BJ",
        }
    }
}

impl std::fmt::Display for Exchange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl crate::http_client::QueryValue for Exchange {
    fn to_query_string(&self) -> String {
        (*self).as_str().to_owned()
    }
}
