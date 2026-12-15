use crate::types::{DateStr, ItemList, PoolSize, lenient_enum, lenient_int};

/// 排序方向。上游默认 `desc`。
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]

pub enum SortOrder {
    /// 升序
    Asc,
    /// 降序，服务端默认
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

/// 涨停池排序字段白名单
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum LimitUpSortField {
    /// 最新价，服务端默认
    #[default]
    LastPrice,
    /// 连板天数
    ContinueDayCnt,
    /// 封板资金
    SealMoney,
    /// 涨停时间
    LimitUpTime,
}

/// 跌停池排序字段白名单
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum LimitDownSortField {
    /// 最后跌停时间，服务端默认
    #[default]
    LastLimitTime,
    /// 首次跌停时间
    FirstLimitTime,
    /// 最新价
    LastPrice,
    /// 涨跌幅
    PriceChangeRatioPct,
    /// 换手率。
    TurnoverRatioPct,
}

/// 炸板池排序字段白名单
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum LimitBreakSortField {
    /// 涨跌幅，服务端默认
    #[default]
    PriceChangeRatioPct,
    /// 炸板次数
    OpenTimes,
    /// 最新价
    LastPrice,
    /// 换手率
    TurnoverRatioPct,
    /// 成交额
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

/// 热榜统计周期
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum HotPeriod {
    /// 日榜（24 小时级别），服务端默认
    #[default]
    Day,
    /// 小时榜。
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

/// 异动标签
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AnomalyTag {
    /// 涨停
    LimitUp,
    /// 跌停
    LimitDown,
    /// 急涨
    SharpRise,
    /// 急跌
    SharpFall,
    /// 快速拉升
    RapidRally,
    /// 快速下跌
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

    /// 单页条数，`[1, 200]`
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

/// 涨停池查询
pub type LimitUpQuery = PoolQuery<LimitUpSortField>;
/// 跌停池查询
pub type LimitDownQuery = PoolQuery<LimitDownSortField>;
/// 炸板池查询
pub type LimitBreakQuery = PoolQuery<LimitBreakSortField>;

/// 池类接口的分页信息（回显请求参数）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct PoolPagination {
    /// 总条数
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub total: u64,
    /// 总页数
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub pages: u32,
    /// 当前分页大小（回显 `size` 入参）
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub size: u32,
    /// 当前页码（回显 `page` 入参）
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub page: u32,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PoolPage<T> {
    /// 数据就绪时间
    #[serde(default)]
    pub timestamp: Option<crate::TimestampMs>,
    /// 分页信息
    #[serde(default)]
    pub pagination: PoolPagination,
    /// 条目
    #[serde(default = "Vec::new")]
    pub item: Vec<T>,
}

/// 涨停股票池条目
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LimitUpPoolItem {
    /// 完整代码
    pub thscode: crate::ThsCode,
    /// 纯代码
    pub ticker: String,
    /// 名称
    pub name: String,
    /// 是否 ST
    #[serde(default)]
    pub is_st: bool,
    /// 是否新股（次新）
    #[serde(default)]
    pub is_new: bool,
    /// 最新价
    #[serde(default)]
    pub last_price: f64,
    /// 涨跌幅（**百分数原值**）
    #[serde(default)]
    pub price_change_ratio_pct: f64,
    /// 涨停时间 `HH:MM`
    #[serde(default)]
    pub limit_up_time: String,
    /// 涨停原因；上游把空字符串标准化为 `null`
    #[serde(default)]
    pub limit_up_reason: Option<String>,
    /// 连板文本，如「首板」「5天4板」
    #[serde(default)]
    pub continue_day_text: String,
    /// 连板天数
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub continue_day_cnt: u32,
    /// 当日开板（炸板）次数
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub open_times: Option<u32>,
    /// 封板资金（元）
    #[serde(default)]
    pub seal_money: f64,
    /// 当日最大封板资金（元）
    #[serde(default)]
    pub max_seal_money: f64,
}

/// 跌停股票池条目
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LimitDownPoolItem {
    /// 完整代码
    pub thscode: crate::ThsCode,
    /// 纯代码
    pub ticker: String,
    /// 名称
    pub name: String,
    /// 最新价
    #[serde(default)]
    pub last_price: f64,
    /// 涨跌幅（**百分数原值**）
    #[serde(default)]
    pub price_change_ratio_pct: f64,
    /// 首次跌停时间 `HH:MM`
    #[serde(default)]
    pub first_limit_time: String,
    /// 最后跌停时间 `HH:MM`
    #[serde(default)]
    pub last_limit_time: String,
    /// 换手率（**百分数原值**）
    #[serde(default)]
    pub turnover_ratio_pct: f64,
}

/// 炸板股票池条目。
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LimitBreakPoolItem {
    /// 完整代码
    pub thscode: crate::ThsCode,
    /// 纯代码
    pub ticker: String,
    /// 名称
    pub name: String,
    /// 最新价
    #[serde(default)]
    pub last_price: f64,
    /// 涨跌幅（**百分数原值**）
    #[serde(default)]
    pub price_change_ratio_pct: f64,
    /// 炸板次数
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub open_times: Option<u32>,
    /// 换手率（**百分数原值**）
    #[serde(default)]
    pub turnover_ratio_pct: f64,
    /// 成交额（元）
    #[serde(default)]
    pub turnover: f64,
}

/// 涨停池数据
pub type LimitUpPoolData = PoolPage<LimitUpPoolItem>;
/// 跌停池数据
pub type LimitDownPoolData = PoolPage<LimitDownPoolItem>;
/// 炸板池数据
pub type LimitBreakPoolData = PoolPage<LimitBreakPoolItem>;

/// 连板天梯的板位键
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum LadderBoardKey {
    /// 2 连板
    TwoBoard,
    /// 3 连板
    ThreeBoard,
    /// 4 连板
    FourBoard,
    /// 5 连板
    FiveBoard,
    /// 6 连板
    SixBoard,
    /// 7 板及以上
    SevenOver,
}

impl LadderBoardKey {
    /// 全部板位，按由低到高排列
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

/// 单日各板位的股票列表
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct LadderBoards {
    /// 2 连板
    #[serde(default)]
    pub two_board: Vec<LadderStockItem>,
    /// 3 连板
    #[serde(default)]
    pub three_board: Vec<LadderStockItem>,
    /// 4 连板
    #[serde(default)]
    pub four_board: Vec<LadderStockItem>,
    /// 5 连板
    #[serde(default)]
    pub five_board: Vec<LadderStockItem>,
    /// 6 连板
    #[serde(default)]
    pub six_board: Vec<LadderStockItem>,
    /// 7 板及以上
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

/// 连板天梯单个板位上的股票
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LadderStockItem {
    /// 完整代码
    pub thscode: crate::ThsCode,
    /// 纯代码
    #[serde(default)]
    pub ticker: String,
    /// 名称
    #[serde(default)]
    pub name: String,
    /// 连板数
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub board_num: u32,
    /// 次一交易日是否继续封板，**最近一个交易日固定为 `null`**（尚无次日数据）
    #[serde(default)]
    pub seal_nextday: Option<bool>,
    /// 封板强度等级
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub sign_level: u32,
}

/// 连板天梯单日矩阵
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct LadderDayItem {
    /// 交易日期 `yyyyMMdd`（**无分隔符**）
    #[serde(default)]
    pub date: String,
    /// 六个板位的股票列表
    #[serde(default)]
    pub boards: LadderBoards,
}

/// 各板位的高度上限
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct LadderBoardCaps {
    /// 2 连板上限
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub two_board: Option<u32>,
    /// 3 连板上限
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub three_board: Option<u32>,
    /// 4 连板上限
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub four_board: Option<u32>,
    /// 5 连板上限
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub five_board: Option<u32>,
    /// 6 连板上限
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub six_board: Option<u32>,
    /// 7 板及以上上限
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub seven_over: Option<u32>,
}

impl LadderBoardCaps {
    /// 按键取上限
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

/// 连板天梯的统计窗口
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct LadderWindow {
    /// 窗口长度（交易日数）
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub length: u32,
    /// 窗口内的交易日序列，`yyyyMMdd`
    #[serde(default = "Vec::new")]
    pub date_list: Vec<String>,
    /// 各板位高度上限
    #[serde(default)]
    pub board_caps: LadderBoardCaps,
}

/// 连板天梯数据容器
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct LimitUpLadderData {
    /// 数据就绪时间
    #[serde(default)]
    pub timestamp: Option<crate::TimestampMs>,
    /// 统计窗口
    #[serde(default)]
    pub window: LadderWindow,
    /// 逐日矩阵
    #[serde(default = "Vec::new")]
    pub item: Vec<LadderDayItem>,
}

/// 热榜排名变化方向
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum RankTrendDirection {
    /// 排名上升
    Up,
    /// 排名下降
    Down,
    /// 持平
    Flat,
    /// 无法判定（新上榜等）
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

/// 飙升榜 / 热股榜单条目
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HotStockRankItem {
    /// 完整代码
    pub thscode: crate::ThsCode,
    /// 纯代码
    #[serde(default)]
    pub ticker: String,
    /// 名称
    #[serde(default)]
    pub name: String,
    /// 名次（1 起）
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub rank: u32,
    /// 热度值，**保留上游原始字符串**（可能是 `"123.4万"` 一类带单位的形态，
    /// 强转 f64 会丢信息），需要数值时用 [`Self::heat_f64`] 尽力解析
    #[serde(default)]
    pub heat: String,
    /// 排名变化绝对值；上游缺失时为 `null`
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub rank_change: Option<u32>,
    /// 排名趋势；上游新增取值时为 `None`
    #[serde(default, with = "lenient_enum")]
    pub rank_trend: Option<RankTrendDirection>,
}

impl HotStockRankItem {
    /// 从 [`Self::heat`] 中尽力提取数值（保留「万」为 ×1e4 语义）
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

/// 飙升榜 / 热股榜单容器（固定 Top30）
pub type HotStockListData = ItemList<HotStockRankItem>;

/// 历史热股排行条目
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HistoryHotStockItem {
    /// 完整代码
    pub thscode: crate::ThsCode,
    /// 纯代码
    #[serde(default)]
    pub ticker: String,
    /// 名称
    #[serde(default)]
    pub name: String,
    /// 名次
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub rank: u32,
}

/// 历史热股排行容器。
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct HotStockHistoryData {
    /// 查询自然日 `yyyy-MM-dd`
    #[serde(default)]
    pub date: Option<String>,
    /// 查询自然日上海零点毫秒戳
    #[serde(default)]
    pub date_ms: Option<crate::TimestampMs>,
    /// 榜单（最多 30 条）
    #[serde(default = "Vec::new")]
    pub item: Vec<HistoryHotStockItem>,
}

/// 个股排名走势点位
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RankTrendPoint {
    /// 完整代码
    pub thscode: crate::ThsCode,
    /// 纯代码
    #[serde(default)]
    pub ticker: String,
    /// 自然日 `yyyy-MM-dd`
    #[serde(default)]
    pub date: Option<String>,
    /// 该自然日上海零点毫秒戳
    #[serde(default)]
    pub date_ms: Option<crate::TimestampMs>,
    /// 当日名次
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub rank: u32,
}

/// 个股排名走势容器。`timestamp` 为**起始**自然日的上海零点毫秒戳
pub type RankTrendData = ItemList<RankTrendPoint>;

/// 个股异动原因条目
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AnomalyAnalysisItem {
    /// 股票名称
    #[serde(default)]
    pub stock_name: String,
    /// 异动解读正文
    #[serde(default)]
    pub analysis_content: String,
    /// 关键词列表
    #[serde(default = "Vec::new")]
    pub keyword_list: Vec<String>,
    /// 完整代码
    pub thscode: crate::ThsCode,
    /// 异动标签的展示名（中文，非 [`AnomalyTag`] 的字面量）
    #[serde(default)]
    pub tag_name: String,
}

/// 个股异动原因容器
pub type AnomalyAnalysisData = ItemList<AnomalyAnalysisItem>;

/// 榜单类型（龙虎榜）
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum BoardType {
    /// 全部（`all`）
    #[default]
    All,
    /// 机构榜（`org`）
    Org,
    /// 游资榜（`hot_money`）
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

/// 概念引用（龙虎榜 `concept_list` 的元素）
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ConceptRef {
    /// 概念名称
    #[serde(default)]
    pub name: String,
}

/// 龙虎榜个股维度条目
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DragonTigerStockItem {
    /// 完整代码
    #[serde(default)]
    pub thscode: Option<crate::ThsCode>,
    /// 纯代码
    #[serde(default)]
    pub ticker: String,
    /// 名称
    #[serde(default)]
    pub name: String,
    /// 所属概念列表
    #[serde(default = "Vec::new")]
    pub concept_list: Vec<ConceptRef>,
    /// 当日涨跌幅，**小数形式**（`0.0998` = +9.98%）
    #[serde(default)]
    pub change: f64,
    /// 净买入金额（元）
    #[serde(default)]
    pub net_value: f64,
    /// 净买入占比，**小数形式**（同 [`Self::change`]，非百分数）
    #[serde(default)]
    pub net_rate: f64,
    /// 同花顺人气排名，越小越靠前
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub hot_rank: u32,
    /// 龙虎榜买入金额（元）
    #[serde(default)]
    pub buy_value: f64,
    /// 龙虎榜卖出金额（元）
    #[serde(default)]
    pub sell_value: f64,
    /// 上榜原因
    #[serde(default)]
    pub limit_reason: Option<String>,
    /// 上榜区间天数：`1` = 当日榜，`3` = 三日榜
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub range_days: u32,
    /// 机构净买入（元），仅机构相关榜单返回
    #[serde(default)]
    pub org_net_value: Option<f64>,
    /// 机构净买入占比，**小数形式**
    #[serde(default)]
    pub org_net_rate: Option<f64>,
    /// 机构买入笔数
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub org_buy_num: Option<u32>,
    /// 机构卖出笔数
    #[serde(default, deserialize_with = "lenient_int::optional")]
    pub org_sell_num: Option<u32>,
    /// 成交金额（元）
    #[serde(default)]
    pub amount: Option<f64>,
    /// 游资净买入（元）
    #[serde(default)]
    pub hot_money_net_value: Option<f64>,
    /// 游资净买入占比，**小数形式**
    #[serde(default)]
    pub hot_money_net_rate: Option<f64>,
    /// 游资席位净买入（元）
    #[serde(default)]
    pub hot_money_item_net_value: Option<f64>,
    /// 游资席位净买入占比，**小数形式**
    #[serde(default)]
    pub hot_money_item_net_rate: Option<f64>,
}

/// 龙虎榜游资维度聚合条目
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DragonTigerHotMoneyItem {
    /// 游资（营业部）名称
    #[serde(default)]
    pub name: String,
    /// 聚合净买入金额（元）
    #[serde(default)]
    pub buying: f64,
    /// 关联股票
    #[serde(default = "Vec::new")]
    pub rows: Vec<DragonTigerStockItem>,
}

/// 龙虎榜数据容器
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DragonTigerListData {
    /// 目标交易日上海零点毫秒戳
    #[serde(default)]
    pub timestamp: Option<crate::TimestampMs>,
    /// 榜单类型回显；上游新增类型时为 `None`
    #[serde(default, with = "lenient_enum")]
    pub board_type: Option<BoardType>,
    /// 目标交易日 `yyyy-MM-dd`
    #[serde(default)]
    pub trade_date: Option<String>,
    /// 上游记录数（同一股票可同时出现在当日榜与 3 日榜，故 ≥ [`Self::stock_count`]）
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub count: u32,
    /// 股票去重数量
    #[serde(default, deserialize_with = "lenient_int::number")]
    pub stock_count: u32,
    /// 股票维度榜单，查询 `hot_money` 榜时为**空数组**
    #[serde(default = "Vec::new")]
    pub stock_items: Vec<DragonTigerStockItem>,
    /// 游资维度聚合榜单，普通榜时为**空数组**
    #[serde(default = "Vec::new")]
    pub hot_money_items: Vec<DragonTigerHotMoneyItem>,
}
