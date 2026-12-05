//! A 股行情快照。
//!
//! ```sh
//! FUYAO_API_KEY=xxx cargo run --example snapshot                      # 全市场
//! FUYAO_API_KEY=xxx cargo run --example snapshot -- 600519.SH         # 单只
//! FUYAO_API_KEY=xxx cargo run --example snapshot -- 600519.SH,000001.SZ --limit 5
//! ```
//!
//! 打印「请求 URL + 原始响应体」需要 `tracing` 特性：
//!
//! ```sh
//! # debug = 方法与 URL、状态码、body 长度；trace = 再加上完整响应体
//! FUYAO_API_KEY=xxx RUST_LOG=fuyao_client=trace \
//!   cargo run --features tracing --example snapshot -- 600519.SH 2>request.log
//! ```
//!

use fuyao_client::{ClientBuilder, CodeList, Error, SnapshotParams, ThsCode};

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

    let params = parse_args(std::env::args().skip(1))?;
    println!("请求参数: {params:?}");

    let data = match client.a_share().prices().snapshot(&params).await {
        Ok(data) => data,
        Err(e) => {
            eprintln!("请求失败: {e}");
            eprintln!(
                "  可重试 = {}，request_id = {:?}",
                e.is_retryable(),
                e.request_id()
            );
            return Err(e);
        }
    };

    println!(
        "共 {} 条（timestamp = {:?}）",
        data.total.map_or_else(|| "-".to_owned(), |t| t.to_string()),
        data.timestamp
    );
    for item in data.item.iter().take(20) {
        println!(
            "  {}  last={:>9}  open={:>9}  high={:>9}  low={:>9}  vol={:>14}",
            item.thscode,
            fmt_opt(item.last_price),
            fmt_opt(item.open_price),
            fmt_opt(item.high_price),
            fmt_opt(item.low_price),
            fmt_opt(item.volume),
        );
    }

    Ok(())
}

/// `null` 渲染为 `-`：把"停牌无价"显示成 `0.00` 是会被下游当成真实行情的。
fn fmt_opt(v: Option<f64>) -> String {
    v.map_or_else(|| "-".to_owned(), |x| format!("{x:.2}"))
}

/// 位置参数为标的代码（支持逗号分隔），`--limit` / `--offset` 为分页参数。
fn parse_args(args: impl Iterator<Item = String>) -> Result<SnapshotParams, Error> {
    let mut codes: Vec<ThsCode> = Vec::new();
    let mut limit: Option<u32> = None;
    let mut offset: Option<u64> = None;

    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--limit" | "--offset" => {
                let raw = args
                    .next()
                    .ok_or_else(|| wrap_err(format!("\"{arg}\" 缺少取值")))?;
                let value = raw.trim();
                if arg == "--limit" {
                    limit =
                        Some(value.parse::<u32>().map_err(|_| {
                            wrap_err(format!("--limit 需要非负整数，got \"{value}\""))
                        })?);
                } else {
                    offset = Some(value.parse::<u64>().map_err(|_| {
                        wrap_err(format!("--offset 需要非负整数，got \"{value}\""))
                    })?);
                }
            }
            other if other.starts_with('-') => {
                return Err(wrap_err(format!("未知参数 \"{other}\"")));
            }
            other => {
                for token in other.split(',') {
                    let token = token.trim();
                    if !token.is_empty() {
                        codes.push(ThsCode::new(token)?);
                    }
                }
            }
        }
    }

    // 注意：空 CodeList 会被 snapshot() 拒绝，因此无代码时传 default()（全市场）。
    let mut params = if codes.is_empty() {
        SnapshotParams::default()
    } else {
        SnapshotParams::new().with_codes(CodeList::from(codes))
    };

    if let Some(n) = limit {
        params = params.with_limit(n)?;
    }
    if let Some(n) = offset {
        params = params.with_offset(n);
    }

    Ok(params)
}

fn wrap_err(reason: String) -> Error {
    Error::InvalidRequest {
        context: "cli".to_owned(),
        reason,
    }
}
