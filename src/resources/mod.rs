mod a_share;
mod index;
mod meta;
mod special_data;

pub use a_share::{
    AShareDomain, FinancialStatementParams, FinancialsResource, HistoricalParams, PricesResource,
    SnapshotParams,
};
pub use index::{IndexHistoricalParams, IndexResource};
pub use meta::{ListTickersParams, MetaResource, SearchParams};
pub use special_data::{DragonTigerParams, RankTrendParams, SpecialDataResource};

/// K 线历史区间的上游硬上限：**10 个自然年**，超出返回 `code=1003`
///
/// - `1_000`：1 秒 = 1000 毫秒；
/// - `86_400`：1 天 = 24 × 60 × 60 秒，即 86_400_000 毫秒/天；
/// - `3_680`：天数 = 365 × 10 + 30，即 10 年（3 650 天）再加 30 天余量；
/// - 乘积 = 317_952_000_000 毫秒，约 10.08 年
///
/// 用 `i64` 存毫秒时间戳量级（约 1.7×10¹²），`i32` 会溢出
pub(crate) const MAX_KLINE_WINDOW_MS: i64 = 3_680 * 86_400 * 1_000;
