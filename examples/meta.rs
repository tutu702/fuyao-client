//! 标的基础信息（meta）：关键词检索 + 分页批量拉取代码表。
//!
//! ```sh
//! FUYAO_API_KEY=xxx cargo run --example meta                    # 检索 + 拉一页列表
//! FUYAO_API_KEY=xxx cargo run --example meta -- --limit 5       # 检索/列表各取前 5 条
//! ```

use fuyao_client::{AssetType, ClientBuilder, Error, FuyaoClient, ListTickersParams, SearchParams};
use std::time::Duration;

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("错误: {e}");
        if let Some(path) = e.path() {
            eprintln!("  path = {path}");
        }
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Error> {
    let Ok(api_key) = std::env::var("FUYAO_API_KEY") else {
        return Err(Error::InvalidConfig(
            "请设置 FUYAO_API_KEY（在 https://fuyao.aicubes.cn/admin 签发）".into(),
        ));
    };

    let limit = std::env::args()
        .position(|a| a == "--limit")
        .and_then(|i| std::env::args().nth(i + 1))
        .and_then(|v| v.parse::<u32>().ok());

    let client = ClientBuilder::new(api_key)
        .interval(Duration::from_millis(300))
        .build()?;

    demo_search(&client, limit).await?;
    demo_list_tickers(&client, limit).await?;

    Ok(())
}

/// 标的检索
async fn demo_search(client: &FuyaoClient, limit: Option<u32>) -> Result<(), Error> {
    let mut params = SearchParams::new("中国平安")?;
    if let Some(n) = limit {
        params = params.with_limit(n)?;
    }

    let res = client.meta().search(&params).await?;

    if res.item.is_empty() {
        println!("无匹配结果");
        return Ok(());
    }

    println!(
        "search 共 {} 条（timestamp = {:?}）",
        res.item.len(),
        res.timestamp
    );
    for item in &res.item {
        println!("{item:#?}");
    }

    Ok(())
}

/// 标的列表：分页拉取 A 股代码表。
async fn demo_list_tickers(client: &FuyaoClient, limit: Option<u32>) -> Result<(), Error> {
    // 单页规模：受 --limit 提前截止，默认拉一页 100 条（上限 1000）
    let limit = limit.unwrap_or(100).clamp(1, 1000);

    let params = ListTickersParams::new()
        .with_asset_type(AssetType::AShare)
        .with_limit(limit)?;

    let res = client.meta().list_tickers(&params).await?;

    println!("list_tickers: 共获取 {} 条", res.item.len());
    for item in &res.item {
        println!(
            "  {:<12} {:<16} {}",
            item.thscode,
            item.name,
            item.exchange.as_deref().unwrap_or("-"),
        );
    }

    Ok(())
}
