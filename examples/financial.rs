//! A 股财务报表（利润表 / 资产负债表 / 现金流量表）多期序列与财务指标
//!
//! ```sh
//! FUYAO_API_KEY=xxx cargo run --example financial -- 600519.SH
//! FUYAO_API_KEY=xxx cargo run --example financial -- 600519.SH --statement balance
//! FUYAO_API_KEY=xxx cargo run --example financial -- 600519.SH --period quarterly --limit 8
//! FUYAO_API_KEY=xxx cargo run --example financial -- 600519.SH --start 2022-01-01 --end 2025-12-31
//! FUYAO_API_KEY=xxx cargo run --example financial -- 600519.SH --statement indicators --report 2024-4
//! ```
//!
//! 默认 `--statement all`：打印三张报表，再用利润表最新一期推导财务指标的 `report`
//! `--limit` 与 `--start/--end` 互斥；两者都不给时走服务端默认（最近 4 期）
//!
//! 打印「请求 URL + 原始响应体」需要 `tracing` 特性：
//!
//! ```sh
//! # debug = 方法与 URL、状态码、body 长度；trace = 再加上完整响应体
//! FUYAO_API_KEY=xxx RUST_LOG=fuyao_client=trace \
//!   cargo run --features tracing --example financial -- 600519.SH 2>request.log
//! ```
//!

use fuyao_client::{
    BalanceSheetItem, CashFlowStatementItem, ClientBuilder, Error, FinancialIndicatorsData,
    FinancialPeriod, FinancialStatementParams, FinancialWindow, IncomeStatementItem, ReportPeriod,
    ThsCode, TimestampMs,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Statement {
    Income,
    Balance,
    CashFlow,
    Indicators,
    /// 三表 + 财务指标（默认）
    All,
}

impl Statement {
    fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "income" => Self::Income,
            "balance" => Self::Balance,
            "cashflow" | "cash-flow" => Self::CashFlow,
            "indicators" => Self::Indicators,
            "all" => Self::All,
            _ => return None,
        })
    }
}

#[derive(Debug)]
struct Cli {
    code: ThsCode,
    statement: Statement,
    period: FinancialPeriod,
    window: Option<FinancialWindow>,
    /// 仅财务指标使用；缺省时从利润表最新一期推导
    report: Option<ReportPeriod>,
}

impl Cli {
    fn to_params(&self) -> FinancialStatementParams {
        let mut p = FinancialStatementParams::new(self.code.clone()).with_period(self.period);
        if let Some(w) = self.window {
            p = p.with_window(w);
        }
        p
    }
}

async fn run() -> Result<(), Error> {
    let api_key = std::env::var("FUYAO_API_KEY").map_err(|_| {
        Error::InvalidConfig(
            "请设置 FUYAO_API_KEY（在 https://fuyao.aicubes.cn/admin 签发）".into(),
        )
    })?;

    let client = ClientBuilder::new(api_key).build()?;

    let cli = parse_args(std::env::args().skip(1))?;
    let params = cli.to_params();
    println!("请求参数: {params:?}");

    let financials = client.a_share().financials();

    match cli.statement {
        Statement::Income => {
            let data = financials.income_statements(&params).await?;
            print_income(&data.item);
        }
        Statement::Balance => {
            let data = financials.balance_sheets(&params).await?;
            print_balance(&data.item);
        }
        Statement::CashFlow => {
            let data = financials.cash_flow_statements(&params).await?;
            print_cash_flow(&data.item);
        }
        Statement::Indicators => {
            // 未显式给 --report 时，先用三表里最"轻"的利润表探一次最新报告期
            let report = match cli.report {
                Some(r) => r,
                None => {
                    let income = financials.income_statements(&params).await?;
                    latest_income_report(&income.item).ok_or_else(|| {
                        cli_err(
                            "没有可用报告期，无法推导 `report`；请用 --report yyyy-N 显式指定"
                                .to_owned(),
                        )
                    })?
                }
            };
            let data = financials.indicators(&cli.code, &report).await?;
            print_indicators(&data);
        }
        Statement::All => {
            let income = financials.income_statements(&params).await?;
            print_income(&income.item);

            let balance = financials.balance_sheets(&params).await?;
            print_balance(&balance.item);

            let cash = financials.cash_flow_statements(&params).await?;
            print_cash_flow(&cash.item);

            // 三表按 period_end_ms 降序，第一行即最新一期
            match cli.report.or_else(|| latest_income_report(&income.item)) {
                Some(report) => {
                    let data = financials.indicators(&cli.code, &report).await?;
                    print_indicators(&data);
                }
                None => println!("财务指标: 跳过（没有可用报告期）"),
            }
        }
    }

    Ok(())
}

/// 从利润表最新一期推导财务指标的 `report`（`FY` 与缺省均按年报口径记为 4）
fn latest_income_report(items: &[IncomeStatementItem]) -> Option<ReportPeriod> {
    let meta = &items.first()?.meta;
    let quarter = match meta.fiscal_period.as_str() {
        "Q1" => 1,
        "Q2" => 2,
        "Q3" => 3,
        _ => 4,
    };
    ReportPeriod::parse(&format!("{}-{}", meta.fiscal_year, quarter)).ok()
}

fn print_income(items: &[IncomeStatementItem]) {
    println!("利润表: {} 期（金额单位: 亿元）", items.len());
    for it in items {
        println!(
            "  {:>4} {:<3} 披露 {:<10} 营收={:>10}  净利润={:>10}  归母={:>10}  EPS={:>7}",
            it.meta.fiscal_year,
            it.meta.fiscal_period,
            sh_date(it.meta.report_date_ms),
            yi(it.operating_income),
            yi(it.net_profit),
            yi(it.parent_holder_net_profit),
            num(it.basic_eps),
        );
    }
}

fn print_balance(items: &[BalanceSheetItem]) {
    println!("资产负债表: {} 期（金额单位: 亿元）", items.len());
    for it in items {
        println!(
            "  {:>4} {:<3} 披露 {:<10} 总资产={:>10}  总负债={:>10}  权益={:>10}  货币资金={:>10}",
            it.meta.fiscal_year,
            it.meta.fiscal_period,
            sh_date(it.meta.report_date_ms),
            yi(it.assets_total),
            yi(it.total_debt),
            yi(it.holder_equity_total),
            yi(it.cash),
        );
    }
}

fn print_cash_flow(items: &[CashFlowStatementItem]) {
    println!("现金流量表: {} 期（金额单位: 亿元）", items.len());
    for it in items {
        println!(
            "  {:>4} {:<3} 披露 {:<10} 经营={:>10}  投资={:>10}  筹资={:>10}  现金净增={:>10}",
            it.meta.fiscal_year,
            it.meta.fiscal_period,
            sh_date(it.meta.report_date_ms),
            yi(it.act_cash_flow_net),
            yi(it.invest_cash_flow_net),
            yi(it.financing_cash_flow_net),
            yi(it.cash_equivalents_net_addition),
        );
    }
}

fn print_indicators(data: &FinancialIndicatorsData) {
    println!(
        "财务指标（report = {}）",
        data.report.as_deref().unwrap_or("-")
    );
    for block in &data.abilities {
        let label = block
            .ability
            .map_or_else(|| "未知".to_owned(), |a| a.to_string());
        println!("  [{label}]");
        for entry in &block.indicators {
            println!(
                "    {:<28} {}",
                entry.index_id,
                entry.value.as_deref().unwrap_or("-")
            );
        }
    }
}

/// 元 → 亿元。`null` 渲染为 `-`：未披露科目补零会被下游当成真实数据
fn yi(v: Option<f64>) -> String {
    v.map_or_else(|| "-".to_owned(), |x| format!("{:.2}亿", x / 1e8))
}

fn num(v: Option<f64>) -> String {
    v.map_or_else(|| "-".to_owned(), |x| format!("{x:.2}"))
}

/// 位置参数为标的代码（仅支持一只），其余为选项：
/// `--statement` / `--period` / `--limit` / `--start` / `--end` / `--report`
fn parse_args(args: impl Iterator<Item = String>) -> Result<Cli, Error> {
    let mut codes: Vec<ThsCode> = Vec::new();
    let mut statement = Statement::All;
    let mut period = FinancialPeriod::default();
    let mut limit: Option<u8> = None;
    let mut start: Option<TimestampMs> = None;
    let mut end: Option<TimestampMs> = None;
    let mut report: Option<ReportPeriod> = None;

    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        let mut need_value = |flag: &str| -> Result<String, Error> {
            args.next()
                .ok_or_else(|| cli_err(format!("\"{flag}\" 缺少取值")))
        };
        match arg.as_str() {
            "--statement" => {
                let v = need_value(&arg)?;
                statement = Statement::parse(&v)
                    .ok_or_else(|| cli_err(format!("--statement 取值无效 \"{v}\"")))?;
            }
            "--period" => {
                let v = need_value(&arg)?;
                period = match v.as_str() {
                    "annual" => FinancialPeriod::Annual,
                    "quarterly" => FinancialPeriod::Quarterly,
                    other => return Err(cli_err(format!("--period 取值无效 \"{other}\""))),
                };
            }
            "--limit" => {
                let v = need_value(&arg)?;
                limit =
                    Some(v.trim().parse::<u8>().map_err(|_| {
                        cli_err(format!("--limit 需要 1..=20 的整数，got \"{v}\""))
                    })?);
            }
            "--start" => {
                let v = need_value(&arg)?;
                start = Some(parse_date_ms(&v)?);
            }
            "--end" => {
                let v = need_value(&arg)?;
                end = Some(parse_date_ms(&v)?);
            }
            "--report" => {
                let v = need_value(&arg)?;
                report = Some(ReportPeriod::parse(v.trim())?);
            }
            other if other.starts_with('-') => {
                return Err(cli_err(format!("未知参数 \"{other}\"")));
            }
            other => {
                codes.push(ThsCode::new(other.trim())?);
            }
        }
    }

    let code = match codes.as_slice() {
        [one] => one.clone(),
        [] => return Err(cli_err("缺少标的代码，例如: 600519.SH".to_owned())),
        _ => return Err(cli_err("此示例仅支持一只标的".to_owned())),
    };

    let window = match (limit, start, end) {
        (Some(_), Some(_), _) | (Some(_), _, Some(_)) => {
            return Err(cli_err("--limit 与 --start/--end 互斥".to_owned()));
        }
        (Some(n), None, None) => Some(FinancialWindow::recent(n)?),
        (None, None, None) => None,
        (None, Some(s), Some(e)) => Some(FinancialWindow::range(s, e)?),
        (None, Some(_), None) | (None, None, Some(_)) => {
            return Err(cli_err("--start 与 --end 必须成对出现".to_owned()));
        }
    };

    Ok(Cli {
        code,
        statement,
        period,
        window,
        report,
    })
}

/// `yyyy-mm-dd` → `Asia/Shanghai` 零点的毫秒戳
fn parse_date_ms(s: &str) -> Result<TimestampMs, Error> {
    let bad = || cli_err(format!("非法日期 \"{s}\"，需要 yyyy-mm-dd"));
    let mut parts = s.split('-');
    let (Some(ys), Some(ms), Some(ds)) = (parts.next(), parts.next(), parts.next()) else {
        return Err(bad());
    };
    if parts.next().is_some() || ys.len() != 4 {
        return Err(bad());
    }
    let y: i64 = ys.parse().map_err(|_| bad())?;
    let m: u32 = ms.parse().map_err(|_| bad())?;
    let d: u32 = ds.parse().map_err(|_| bad())?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err(bad());
    }
    Ok(TimestampMs::from_millis(
        days_from_civil(y, m, d) * 86_400_000 - 8 * 3_600_000,
    ))
}

/// 毫秒戳 → `Asia/Shanghai` 语义下的 `yyyy-mm-dd`（示例不带 chrono，手算日历）
fn sh_date(ms: TimestampMs) -> String {
    let days = (ms.as_millis() + 8 * 3_600_000).div_euclid(86_400_000);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

// Howard Hinnant 的 civil-calendar 算法，epoch = 1970-01-01
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let mp = u64::from(if m > 2 { m - 3 } else { m + 9 });
    let doy = (153 * mp + 2) / 5 + u64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

fn civil_from_days(z0: i64) -> (i64, u32, u32) {
    let z = z0 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn cli_err(reason: String) -> Error {
    Error::InvalidRequest {
        context: "cli".to_owned(),
        reason,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_roundtrip() {
        for s in [
            "1970-01-01",
            "2000-02-29",
            "2024-02-29",
            "2025-12-31",
            "1999-12-31",
        ] {
            let ms = parse_date_ms(s).expect("valid date");
            assert_eq!(sh_date(ms), s, "roundtrip failed for {s}");
        }
    }

    #[test]
    fn shanghai_midnight_is_utc_1600_prev_day() {
        // 2024-12-31 Asia/Shanghai 零点 = 2024-12-30 16:00 UTC
        let ms = parse_date_ms("2024-12-31").unwrap();
        assert_eq!(ms.as_millis(), 1_735_574_400_000);
    }

    #[test]
    fn rejects_bad_dates() {
        assert!(parse_date_ms("2024-13-01").is_err());
        assert!(parse_date_ms("24-01-01").is_err());
        assert!(parse_date_ms("2024-01").is_err());
        assert!(parse_date_ms("2024-01-01-01").is_err());
    }

    #[test]
    fn parses_windows_and_flags() {
        let cli = parse_args(
            [
                "600519.SH".into(),
                "--limit".into(),
                "8".into(),
                "--period".into(),
                "quarterly".into(),
            ]
            .into_iter(),
        )
        .unwrap();
        assert_eq!(cli.period, FinancialPeriod::Quarterly);
        assert_eq!(
            cli.window,
            Some(FinancialWindow::RecentN(Some(
                fuyao_client::ReportLimit::new(8).unwrap()
            )))
        );

        let cli = parse_args(
            [
                "600519.SH".into(),
                "--start".into(),
                "2022-01-01".into(),
                "--end".into(),
                "2025-12-31".into(),
            ]
            .into_iter(),
        )
        .unwrap();
        assert!(matches!(cli.window, Some(FinancialWindow::Range { .. })));

        assert!(
            parse_args(
                [
                    "600519.SH".into(),
                    "--limit".into(),
                    "4".into(),
                    "--start".into(),
                    "2022-01-01".into(),
                    "--end".into(),
                    "2025-01-01".into()
                ]
                .into_iter()
            )
            .is_err()
        );
        assert!(
            parse_args(["600519.SH".into(), "--statement".into(), "bogus".into()].into_iter())
                .is_err()
        );
        assert!(parse_args(Vec::<String>::new().into_iter()).is_err());
    }
}
