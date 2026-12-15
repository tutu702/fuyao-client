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

/// Hard upstream cap on the K-line history window: **10 calendar years**; exceeding it returns `code=1003`.
///
/// - `1_000`: 1 second = 1000 milliseconds;
/// - `86_400`: 1 day = 24 × 60 × 60 seconds, i.e. 86_400_000 ms per day;
/// - `3_680`: days = 365 × 10 + 30, i.e. 10 years (3,650 days) plus a 30-day margin;
/// - product = 317_952_000_000 ms, roughly 10.08 years
///
/// Kept as `i64`: millisecond timestamps are on the order of ~1.7 × 10¹², which would overflow `i32`
pub(crate) const MAX_KLINE_WINDOW_MS: i64 = 3_680 * 86_400 * 1_000;
