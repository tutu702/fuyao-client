//! A 股特殊数据示例：涨停股票池 / 热股榜单 / 龙虎榜
//!
//! ```sh
//! FUYAO_API_KEY=xxx cargo run --example special
//! ```
//!
//! 三个端点均省略日期，走服务端默认（当日 / 最近交易日）。
//!
//! 打印「请求 URL + 原始响应体」需要 `tracing` 特性：
//!
//! ```sh
//! FUYAO_API_KEY=xxx RUST_LOG=fuyao_client=trace \
//!   cargo run --features tracing --example special 2>request.log
//! ```
//!

use fuyao_client::{
    ClientBuilder, DragonTigerListData, DragonTigerParams, Error, HotStockListData,
    LimitUpPoolData, LimitUpSortField, PoolQuery, SortOrder, SpecialDataResource,
};

#[tokio::main]
async fn main() {
    init_logging();

    if let Err(e) = run().await {
        eprintln!("错误: {e}");
        if let Some(path) = e.path() {
            eprintln!("  path = {path}");
        }
        if let Some(snippet) = e.response_snippet() {
            eprintln!("  原始响应片段: {snippet}");
        }
        std::process::exit(1);
    }
}

/// 启用 `tracing` 特性时按 `RUST_LOG` 输出；未启用时日志调用整体消失，零开销。
#[cfg(feature = "tracing")]
fn init_logging() {
    use tracing_subscriber::EnvFilter;

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("warn,fuyao_client=debug"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();
}

#[cfg(not(feature = "tracing"))]
fn init_logging() {}

async fn run() -> Result<(), Error> {
    let api_key = std::env::var("FUYAO_API_KEY").map_err(|_| {
        Error::InvalidConfig(
            "请设置 FUYAO_API_KEY（在 https://fuyao.aicubes.cn/admin 签发）".into(),
        )
    })?;

    let client = ClientBuilder::new(api_key).build()?;
    let special = client.special_data();

    demo_limit_up_pool(&special).await?;
    demo_hot_stock_list(&special).await?;
    demo_dragon_tiger_list(&special).await?;

    Ok(())
}

/// 涨停股票池：按连板天数降序取前 10
async fn demo_limit_up_pool(special: &SpecialDataResource) -> Result<(), Error> {
    let q = PoolQuery::new()
        .with_sort(LimitUpSortField::ContinueDayCnt)
        .with_order(SortOrder::Desc);

    let data = special.limit_up_pool(&q).await?;
    print_limit_up_pool(&data);
    Ok(())
}

/// A 股热股榜单（日榜 Top30）
async fn demo_hot_stock_list(special: &SpecialDataResource) -> Result<(), Error> {
    let data = special.hot_stock_list(None).await?;
    print_hot_stock_list(&data);
    Ok(())
}

/// 龙虎榜：默认 `all` 榜、最近交易日
async fn demo_dragon_tiger_list(special: &SpecialDataResource) -> Result<(), Error> {
    let data = special.dragon_tiger_list(&DragonTigerParams::new()).await?;
    print_dragon_tiger_list(&data);
    Ok(())
}

fn print_limit_up_pool(data: &LimitUpPoolData) {
    let p = &data.pagination;
    println!(
        "涨停股票池: 共 {} 只，第 {}/{} 页",
        p.total, p.page, p.pages
    );
    for it in &data.item {
        println!(
            "  {:<10} {:<8} {:>4} 封板 {:<8} 封单 {:>10}  {}",
            it.thscode,
            it.name,
            it.continue_day_text,
            it.limit_up_time,
            wan(it.seal_money),
            it.limit_up_reason.as_deref().unwrap_or("-"),
        );
    }
}

fn print_hot_stock_list(data: &HotStockListData) {
    println!("热股榜单（日榜）: {} 条", data.item.len());
    for it in &data.item {
        println!(
            "  {:>2}. {:<10} {:<8} 热度 {:>10}",
            it.rank, it.thscode, it.name, it.heat,
        );
    }
}

fn print_dragon_tiger_list(data: &DragonTigerListData) {
    println!(
        "龙虎榜（{} / {}）: {} 条记录、{} 只股票",
        data.board_type
            .map_or_else(|| "-".to_owned(), |b| b.to_string()),
        data.trade_date.as_deref().unwrap_or("-"),
        data.count,
        data.stock_count,
    );
    for it in &data.stock_items {
        println!(
            "  {:<10} {:<8} 涨跌 {:>7}  净买入 {:>10}  {}",
            it.thscode
                .as_ref()
                .map_or_else(|| "-".to_owned(), |c| c.to_string()),
            it.name,
            pct(it.change),
            wan(it.net_value),
            it.limit_reason.as_deref().unwrap_or("-"),
        );
    }
}

/// 元 → 万/亿 自适应
fn wan(v: f64) -> String {
    let a = v.abs();
    if a >= 1e8 {
        format!("{:.2}亿", v / 1e8)
    } else {
        format!("{:.0}万", v / 1e4)
    }
}

/// 小数涨跌幅 → 百分数（龙虎榜 `change` 为小数形式）
fn pct(v: f64) -> String {
    format!("{:+.2}%", v * 100.0)
}
