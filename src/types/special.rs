use crate::types::{DateStr, ItemList, PoolSize, lenient_enum, lenient_int};

/// Sort direction. Upstream defaults to `desc`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]

pub enum SortOrder {
    /// Ascending.
    Asc,
    /// Descending; the server-side default.
    #[default]
    Desc,
}

impl SortOrder {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }
}

impl std::fmt::Display for SortOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl crate::http_client::QueryValue for SortOrder {
    fn to_query_string(&self) -> String {
        (*self).as_str().to_owned()
    }
}

/// Whitelist of sort fields for the limit-up pool.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum LimitUpSortField {
    /// Latest price; the server-side default.
    #[default]
    LastPrice,
    /// Number of consecutive limit-up days.
    ContinueDayCnt,
    /// Sealing order capital.
    SealMoney,
    /// Time of the limit-up.
    LimitUpTime,
}

/// Whitelist of sort fields for the limit-down pool.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum LimitDownSortField {
    /// Time of the last limit-down; the server-side default.
    #[default]
    LastLimitTime,
    /// Time of the first limit-down.
    FirstLimitTime,
    /// Latest price.
    LastPrice,
    /// Price change rate.
    PriceChangeRatioPct,
    /// Turnover rate.
    TurnoverRatioPct,
}

/// Whitelist of sort fields for the broken-board (limit-break) pool.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum LimitBreakSortField {
    /// Price change rate; the server-side default.
    #[default]
    PriceChangeRatioPct,
    /// Number of times the board broke.
    OpenTimes,
    /// Latest price.
    LastPrice,
    /// Turnover rate.
    TurnoverRatioPct,
    /// Turnover value.
    Turnover,
}

macro_rules! impl_sort_field {
    ($($t:ty => { $([$v:ident, $lit:literal]),+ }),+) => {
        $(
            impl $t{
                #[must_use]
                pub const fn as_str(self) -> &'static str {
                    match self { $(Self::$v => $lit),+ }
                }
            }

            impl std::fmt::Display for $t {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str(self.as_str())
                }
            }

             impl crate::http_client::QueryValue for $t {
                fn to_query_string(&self) -> String {
                    (*self).as_str().to_owned()
                }
            }
        )+
    };
}

impl_sort_field!(
    LimitUpSortField => { [LastPrice, "last_price"], [ContinueDayCnt, "continue_day_cnt"],
                          [SealMoney, "seal_money"], [LimitUpTime, "limit_up_time"] },
     LimitDownSortField => { [LastLimitTime, "last_limit_time"], [FirstLimitTime, "first_limit_time"],
                            [LastPrice, "last_price"], [PriceChangeRatioPct, "price_change_ratio_pct"],
                            [TurnoverRatioPct, "turnover_ratio_pct"] },
    LimitBreakSortField => { [PriceChangeRatioPct, "price_change_ratio_pct"], [OpenTimes, "open_times"],
                             [LastPrice, "last_price"], [TurnoverRatioPct, "turnover_ratio_pct"],
                             [Turnover, "turnover"] }
);

/// Statistics period for the hot stock list.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum HotPeriod {
    /// Daily list (24-hour window); the server-side default.
    #[default]
    Day,
    /// Hourly list.
    Hour,
}

impl HotPeriod {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Hour => "hour",
        }
    }
}

impl std::fmt::Display for HotPeriod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl crate::http_client::QueryValue for HotPeriod {
    fn to_query_string(&self) -> String {
        (*self).as_str().to_owned()
    }
}

/// Abnormal fluctuation (anomaly) tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AnomalyTag {
    /// Limit-up.
    LimitUp,
    /// Limit-down.
    LimitDown,
    /// Sharp rise.
    SharpRise,
    /// Sharp fall.
    SharpFall,
    /// Rapid rally.
    RapidRally,
    /// Rapid decline.
    RapidDecline,
}

impl std::fmt::Display for AnomalyTag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl crate::http_client::QueryValue for AnomalyTag {
    fn to_query_string(&self) -> String {
        (*self).as_str().to_owned()
    }
}

impl AnomalyTag {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LimitUp => "LIMIT_UP",
            Self::LimitDown => "LIMIT_DOWN",
            Self::SharpRise => "SHARP_RISE",
            Self::SharpFall => "SHARP_FALL",
            Self::RapidRally => "RAPID_RALLY",
            Self::RapidDecline => "RAPID_DECLINE",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PoolQuery<S> {
    date: Option<DateStr>,
    page: Option<std::num::NonZeroU32>,
    size: Option<PoolSize>,
    sort_field: Option<S>,
    sort_order: Option<SortOrder>,
}

impl<S> Default for PoolQuery<S> {
    fn default() -> Self {
        Self {
            date: None,
            page: None,
            size: None,
            sort_field: None,
            sort_order: None,
        }
    }
}

impl<S> PoolQuery<S> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_date(mut self, date: DateStr) -> Self {
        self.date = Some(date);
        self
    }

    #[must_use]
    pub fn with_page(mut self, page: std::num::NonZeroU32) -> Self {
        self.page = Some(page);
        self
    }

    /// Items per page, `[1, 200]`.
    #[must_use]
    pub fn with_size(mut self, size: PoolSize) -> Self {
        self.size = Some(size);
        self
    }

    #[must_use]
    pub fn with_sort(mut self, field: S) -> Self {
        self.sort_field = Some(field);
        self
    }

    #[must_use]
    pub fn with_order(mut self, order: SortOrder) -> Self {
        self.sort_order = Some(order);
        self
    }
}

impl<S> PoolQuery<S> {
    pub(crate) fn date_ref(&self) -> Option<&DateStr> {
        self.date.as_ref()
    }
    pub(crate) fn page_ref(&self) -> Option<&std::num::NonZeroU32> {
        self.page.as_ref()
    }
    pub(crate) fn size_ref(&self) -> Option<&PoolSize> {
        self.size.as_ref()
    }
    pub(crate) fn sort_field_ref(&self) -> Option<&S> {
        self.sort_field.as_ref()
    }
    pub(crate) fn sort_order_ref(&self) -> Option<&SortOrder> {
        self.sort_order.as_ref()
    }
}

/// Limit-up pool query.
pub type LimitUpQuery = PoolQuery<LimitUpSortField>;
/// Limit-down pool query.
pub type LimitDownQuery = PoolQuery<LimitDownSortField>;
/// Broken-board pool query.
pub type LimitBreakQuery = PoolQuery<LimitBreakSortField>;

/// Pagination information returned by pool endpoints (echoes the request parameters).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct PoolPagination {
    /// Total number of items.
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub total: u64,
    /// Total number of pages.
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub pages: u32,
    /// Current page size (echoes the `size` request parameter).
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub size: u32,
    /// Current page number (echoes the `page` request parameter).
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub page: u32,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PoolPage<T> {
    /// Time when the data became ready.
    #[serde(default)]
    pub timestamp: Option<crate::TimestampMs>,
    /// Pagination information.
    #[serde(default)]
    pub pagination: PoolPagination,
    /// Result items.
    #[serde(default = "Vec::new")]
    pub item: Vec<T>,
}

/// Entry in the limit-up stock pool.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LimitUpPoolItem {
    /// Full stock code (with exchange suffix).
    pub thscode: crate::ThsCode,
    /// Ticker code (without the exchange suffix).
    pub ticker: String,
    /// Stock name.
    pub name: String,
    /// Whether the stock is an ST (special treatment) name.
    #[serde(default)]
    pub is_st: bool,
    /// Whether the stock is a recent IPO (new listing).
    #[serde(default)]
    pub is_new: bool,
    /// Latest price.
    #[serde(default)]
    pub last_price: f64,
    /// Price change rate (**raw percentage value**).
    #[serde(default)]
    pub price_change_ratio_pct: f64,
    /// Time of the limit-up, `HH:MM`.
    #[serde(default)]
    pub limit_up_time: String,
    /// Limit-up reason; upstream normalizes empty strings to `null`.
    #[serde(default)]
    pub limit_up_reason: Option<String>,
    /// Consecutive limit-up text, e.g. "first board" or "4 boards in 5 days".
    #[serde(default)]
    pub continue_day_text: String,
    /// Number of consecutive limit-up days.
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub continue_day_cnt: u32,
    /// Number of times the board broke during the day.
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub open_times: Option<u32>,
    /// Sealing order capital (CNY).
    #[serde(default)]
    pub seal_money: f64,
    /// Largest sealing order capital during the day (CNY).
    #[serde(default)]
    pub max_seal_money: f64,
}

/// Entry in the limit-down stock pool.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LimitDownPoolItem {
    /// Full stock code (with exchange suffix).
    pub thscode: crate::ThsCode,
    /// Ticker code (without the exchange suffix).
    pub ticker: String,
    /// Stock name.
    pub name: String,
    /// Latest price.
    #[serde(default)]
    pub last_price: f64,
    /// Price change rate (**raw percentage value**).
    #[serde(default)]
    pub price_change_ratio_pct: f64,
    /// Time of the first limit-down, `HH:MM`.
    #[serde(default)]
    pub first_limit_time: String,
    /// Time of the last limit-down, `HH:MM`.
    #[serde(default)]
    pub last_limit_time: String,
    /// Turnover rate (**raw percentage value**).
    #[serde(default)]
    pub turnover_ratio_pct: f64,
}

/// Entry in the broken-board stock pool.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LimitBreakPoolItem {
    /// Full stock code (with exchange suffix).
    pub thscode: crate::ThsCode,
    /// Ticker code (without the exchange suffix).
    pub ticker: String,
    /// Stock name.
    pub name: String,
    /// Latest price.
    #[serde(default)]
    pub last_price: f64,
    /// Price change rate (**raw percentage value**).
    #[serde(default)]
    pub price_change_ratio_pct: f64,
    /// Number of times the board broke.
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub open_times: Option<u32>,
    /// Turnover rate (**raw percentage value**).
    #[serde(default)]
    pub turnover_ratio_pct: f64,
    /// Turnover value (CNY).
    #[serde(default)]
    pub turnover: f64,
}

/// Limit-up pool data.
pub type LimitUpPoolData = PoolPage<LimitUpPoolItem>;
/// Limit-down pool data.
pub type LimitDownPoolData = PoolPage<LimitDownPoolItem>;
/// Broken-board pool data.
pub type LimitBreakPoolData = PoolPage<LimitBreakPoolItem>;

/// Board-level key of the limit-up ladder (consecutive limit-up ladder).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum LadderBoardKey {
    /// 2 consecutive limit-ups.
    TwoBoard,
    /// 3 consecutive limit-ups.
    ThreeBoard,
    /// 4 consecutive limit-ups.
    FourBoard,
    /// 5 consecutive limit-ups.
    FiveBoard,
    /// 6 consecutive limit-ups.
    SixBoard,
    /// 7 consecutive limit-ups or more.
    SevenOver,
}

impl LadderBoardKey {
    /// All board levels, ordered from lowest to highest.
    pub const ALL: [Self; 6] = [
        Self::TwoBoard,
        Self::ThreeBoard,
        Self::FourBoard,
        Self::FiveBoard,
        Self::SixBoard,
        Self::SevenOver,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TwoBoard => "two_board",
            Self::ThreeBoard => "three_board",
            Self::FourBoard => "four_board",
            Self::FiveBoard => "five_board",
            Self::SixBoard => "six_board",
            Self::SevenOver => "seven_over",
        }
    }
}

impl std::fmt::Display for LadderBoardKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Stocks grouped by board level for a single day.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct LadderBoards {
    /// 2 consecutive limit-ups.
    #[serde(default)]
    pub two_board: Vec<LadderStockItem>,
    /// 3 consecutive limit-ups.
    #[serde(default)]
    pub three_board: Vec<LadderStockItem>,
    /// 4 consecutive limit-ups.
    #[serde(default)]
    pub four_board: Vec<LadderStockItem>,
    /// 5 consecutive limit-ups.
    #[serde(default)]
    pub five_board: Vec<LadderStockItem>,
    /// 6 consecutive limit-ups.
    #[serde(default)]
    pub six_board: Vec<LadderStockItem>,
    /// 7 consecutive limit-ups or more.
    #[serde(default)]
    pub seven_over: Vec<LadderStockItem>,
}

impl LadderBoards {
    #[must_use]
    pub fn get(&self, key: LadderBoardKey) -> &[LadderStockItem] {
        match key {
            LadderBoardKey::TwoBoard => &self.two_board,
            LadderBoardKey::ThreeBoard => &self.three_board,
            LadderBoardKey::FourBoard => &self.four_board,
            LadderBoardKey::FiveBoard => &self.five_board,
            LadderBoardKey::SixBoard => &self.six_board,
            LadderBoardKey::SevenOver => &self.seven_over,
        }
    }
}

/// A stock sitting on one board level of the limit-up ladder.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LadderStockItem {
    /// Full stock code (with exchange suffix).
    pub thscode: crate::ThsCode,
    /// Ticker code (without the exchange suffix).
    #[serde(default)]
    pub ticker: String,
    /// Stock name.
    #[serde(default)]
    pub name: String,
    /// Number of consecutive limit-ups.
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub board_num: u32,
    /// Whether the stock keeps its seal on the next trading day;
    /// **always `null` for the most recent trading day** (no next-day data exists yet).
    #[serde(default)]
    pub seal_nextday: Option<bool>,
    /// Sealing strength level.
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub sign_level: u32,
}

/// Single-day matrix of the limit-up ladder.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct LadderDayItem {
    /// Trading date, `yyyyMMdd` (**no separators**).
    #[serde(default)]
    pub date: String,
    /// Stock lists for the six board levels.
    #[serde(default)]
    pub boards: LadderBoards,
}

/// Height caps for each board level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct LadderBoardCaps {
    /// Height cap at the 2 consecutive limit-ups level.
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub two_board: Option<u32>,
    /// Height cap at the 3 consecutive limit-ups level.
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub three_board: Option<u32>,
    /// Height cap at the 4 consecutive limit-ups level.
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub four_board: Option<u32>,
    /// Height cap at the 5 consecutive limit-ups level.
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub five_board: Option<u32>,
    /// Height cap at the 6 consecutive limit-ups level.
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub six_board: Option<u32>,
    /// Height cap at the 7-or-more consecutive limit-ups level.
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub seven_over: Option<u32>,
}

impl LadderBoardCaps {
    /// Returns the height cap for a given board-level key.
    #[must_use]
    pub fn get(&self, key: LadderBoardKey) -> Option<u32> {
        match key {
            LadderBoardKey::TwoBoard => self.two_board,
            LadderBoardKey::ThreeBoard => self.three_board,
            LadderBoardKey::FourBoard => self.four_board,
            LadderBoardKey::FiveBoard => self.five_board,
            LadderBoardKey::SixBoard => self.six_board,
            LadderBoardKey::SevenOver => self.seven_over,
        }
    }
}

/// Statistics window of the limit-up ladder.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct LadderWindow {
    /// Window length (number of trading days).
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub length: u32,
    /// Trading-day sequence within the window, `yyyyMMdd`.
    #[serde(default = "Vec::new")]
    pub date_list: Vec<String>,
    /// Height caps for each board level.
    #[serde(default)]
    pub board_caps: LadderBoardCaps,
}

/// Container for limit-up ladder data.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct LimitUpLadderData {
    /// Time when the data became ready.
    #[serde(default)]
    pub timestamp: Option<crate::TimestampMs>,
    /// Statistics window.
    #[serde(default)]
    pub window: LadderWindow,
    /// Day-by-day matrix.
    #[serde(default = "Vec::new")]
    pub item: Vec<LadderDayItem>,
}

/// Rank movement direction on the hot stock list.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum RankTrendDirection {
    /// Ranking moved up.
    Up,
    /// Ranking moved down.
    Down,
    /// Ranking unchanged.
    Flat,
    /// Movement undeterminable (newly listed, etc.).
    #[default]
    Unknown,
}

impl RankTrendDirection {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Flat => "flat",
            Self::Unknown => "unknown",
        }
    }
}

impl std::fmt::Display for RankTrendDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl crate::http_client::QueryValue for RankTrendDirection {
    fn to_query_string(&self) -> String {
        (*self).as_str().to_owned()
    }
}

/// Entry in the skyrocket list / hot stock list.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HotStockRankItem {
    /// Full stock code (with exchange suffix).
    pub thscode: crate::ThsCode,
    /// Ticker code (without the exchange suffix).
    #[serde(default)]
    pub ticker: String,
    /// Stock name.
    #[serde(default)]
    pub name: String,
    /// Rank (1-based).
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub rank: u32,
    /// Heat value, kept as the **raw upstream string** (it may carry a unit like
    /// `"123.4万"`, and coercing it to f64 would lose information). Use
    /// [`Self::heat_f64`] for a best-effort numeric parse.
    #[serde(default)]
    pub heat: String,
    /// Absolute rank change; `null` when missing upstream.
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub rank_change: Option<u32>,
    /// Rank trend; `None` for values newly added upstream.
    #[serde(default, with = "lenient_enum")]
    pub rank_trend: Option<RankTrendDirection>,
}

impl HotStockRankItem {
    /// Best-effort numeric extraction from [`Self::heat`], interpreting the `万`
    /// (ten-thousand) unit as ×1e4.
    #[must_use]
    pub fn heat_f64(&self) -> Option<f64> {
        let raw = self.heat.trim().trim_end_matches('%');
        if let Some(rest) = raw.strip_suffix('万') {
            return rest.trim().parse::<f64>().ok().map(|v| v * 1e4);
        }
        if let Some(rest) = raw.strip_suffix('亿') {
            return rest.trim().parse::<f64>().ok().map(|v| v * 1e8);
        }
        raw.parse::<f64>().ok()
    }
}

/// Skyrocket list / hot stock list container (fixed Top 30).
pub type HotStockListData = ItemList<HotStockRankItem>;

/// Entry in the historical hot stock ranking.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HistoryHotStockItem {
    /// Full stock code (with exchange suffix).
    pub thscode: crate::ThsCode,
    /// Ticker code (without the exchange suffix).
    #[serde(default)]
    pub ticker: String,
    /// Stock name.
    #[serde(default)]
    pub name: String,
    /// Rank.
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub rank: u32,
}

/// Container for the historical hot stock ranking.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct HotStockHistoryData {
    /// Queried calendar day, `yyyy-MM-dd`.
    #[serde(default)]
    pub date: Option<String>,
    /// Millisecond timestamp of midnight in Shanghai on the queried calendar day.
    #[serde(default)]
    pub date_ms: Option<crate::TimestampMs>,
    /// Ranking list (at most 30 entries).
    #[serde(default = "Vec::new")]
    pub item: Vec<HistoryHotStockItem>,
}

/// One point in a stock's rank trend series.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RankTrendPoint {
    /// Full stock code (with exchange suffix).
    pub thscode: crate::ThsCode,
    /// Ticker code (without the exchange suffix).
    #[serde(default)]
    pub ticker: String,
    /// Calendar day, `yyyy-MM-dd`.
    #[serde(default)]
    pub date: Option<String>,
    /// Millisecond timestamp of midnight in Shanghai on that calendar day.
    #[serde(default)]
    pub date_ms: Option<crate::TimestampMs>,
    /// Rank on that day.
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub rank: u32,
}

/// Container for a stock's rank trend series. `timestamp` is the millisecond
/// timestamp of midnight in Shanghai on the **starting** calendar day.
pub type RankTrendData = ItemList<RankTrendPoint>;

/// Per-stock anomaly reason entry.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AnomalyAnalysisItem {
    /// Stock name.
    #[serde(default)]
    pub stock_name: String,
    /// Anomaly interpretation text.
    #[serde(default)]
    pub analysis_content: String,
    /// List of keywords.
    #[serde(default = "Vec::new")]
    pub keyword_list: Vec<String>,
    /// Full stock code (with exchange suffix).
    pub thscode: crate::ThsCode,
    /// Display name of the anomaly tag (Chinese text, not the [`AnomalyTag`] literal).
    #[serde(default)]
    pub tag_name: String,
}

/// Container for per-stock anomaly reasons.
pub type AnomalyAnalysisData = ItemList<AnomalyAnalysisItem>;

/// Board type (Dragon-Tiger list).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum BoardType {
    /// All boards (`all`).
    #[default]
    All,
    /// Institutional board (`org`).
    Org,
    /// Hot money board (`hot_money`).
    HotMoney,
}

impl BoardType {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Org => "org",
            Self::HotMoney => "hot_money",
        }
    }
}

impl std::fmt::Display for BoardType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl crate::http_client::QueryValue for BoardType {
    fn to_query_string(&self) -> String {
        (*self).as_str().to_owned()
    }
}

/// Concept reference (element of the Dragon-Tiger list `concept_list`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ConceptRef {
    /// Concept name.
    #[serde(default)]
    pub name: String,
}

/// Per-stock entry on the Dragon-Tiger list.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DragonTigerStockItem {
    /// Full stock code (with exchange suffix).
    #[serde(default)]
    pub thscode: Option<crate::ThsCode>,
    /// Ticker code (without the exchange suffix).
    #[serde(default)]
    pub ticker: String,
    /// Stock name.
    #[serde(default)]
    pub name: String,
    /// Concepts the stock belongs to.
    #[serde(default = "Vec::new")]
    pub concept_list: Vec<ConceptRef>,
    /// Daily price change, **decimal form** (`0.0998` = +9.98%).
    #[serde(default)]
    pub change: f64,
    /// Net buy amount (CNY).
    #[serde(default)]
    pub net_value: f64,
    /// Net buy ratio, **decimal form** (same as [`Self::change`], not a percentage).
    #[serde(default)]
    pub net_rate: f64,
    /// THS (Tonghuashun) popularity rank; smaller means higher popularity.
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub hot_rank: u32,
    /// Dragon-Tiger list buy amount (CNY).
    #[serde(default)]
    pub buy_value: f64,
    /// Dragon-Tiger list sell amount (CNY).
    #[serde(default)]
    pub sell_value: f64,
    /// Reason for making the list.
    #[serde(default)]
    pub limit_reason: Option<String>,
    /// Listing window in days: `1` = daily board, `3` = three-day board.
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub range_days: u32,
    /// Institutional net buy (CNY); returned only on institution-related boards.
    #[serde(default)]
    pub org_net_value: Option<f64>,
    /// Institutional net buy ratio, **decimal form**.
    #[serde(default)]
    pub org_net_rate: Option<f64>,
    /// Number of institutional buy transactions.
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub org_buy_num: Option<u32>,
    /// Number of institutional sell transactions.
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub org_sell_num: Option<u32>,
    /// Traded amount (CNY).
    #[serde(default)]
    pub amount: Option<f64>,
    /// Hot money net buy (CNY).
    #[serde(default)]
    pub hot_money_net_value: Option<f64>,
    /// Hot money net buy ratio, **decimal form**.
    #[serde(default)]
    pub hot_money_net_rate: Option<f64>,
    /// Hot money seat net buy (CNY).
    #[serde(default)]
    pub hot_money_item_net_value: Option<f64>,
    /// Hot money seat net buy ratio, **decimal form**.
    #[serde(default)]
    pub hot_money_item_net_rate: Option<f64>,
}

/// Hot money aggregate entry on the Dragon-Tiger list.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DragonTigerHotMoneyItem {
    /// Hot money (brokerage branch) name.
    #[serde(default)]
    pub name: String,
    /// Aggregated net buy amount (CNY).
    #[serde(default)]
    pub buying: f64,
    /// Related stocks.
    #[serde(default = "Vec::new")]
    pub rows: Vec<DragonTigerStockItem>,
}

/// Container for Dragon-Tiger list data.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DragonTigerListData {
    /// Millisecond timestamp of midnight in Shanghai on the target trading day.
    #[serde(default)]
    pub timestamp: Option<crate::TimestampMs>,
    /// Echo of the requested board type; `None` for types newly added upstream.
    #[serde(default, with = "lenient_enum")]
    pub board_type: Option<BoardType>,
    /// Target trading day, `yyyy-MM-dd`.
    #[serde(default)]
    pub trade_date: Option<String>,
    /// Upstream record count (the same stock can appear on both the daily and the
    /// 3-day boards, so this is ≥ [`Self::stock_count`]).
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub count: u32,
    /// Number of unique stocks.
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub stock_count: u32,
    /// Per-stock board; an **empty array** when querying the `hot_money` board.
    #[serde(default = "Vec::new")]
    pub stock_items: Vec<DragonTigerStockItem>,
    /// Hot money aggregate board; an **empty array** for regular boards.
    #[serde(default = "Vec::new")]
    pub hot_money_items: Vec<DragonTigerHotMoneyItem>,
}
