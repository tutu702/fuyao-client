# fuyao-client

[![crates.io](https://img.shields.io/crates/v/fuyao-client.svg)](https://crates.io/crates/fuyao-client)
[![docs.rs](https://img.shields.io/docsrs/fuyao-client)](https://docs.rs/fuyao-client)
![MSRV](https://img.shields.io/badge/rust-1.85%2B-orange.svg)
![LICENSE MIT](https://img.shields.io/badge/license-MIT-blue.svg)

同花顺金融数据 API（`fuyao.aicubes.cn`）的**非官方** Rust SDK。

上游共提供（A 股行情/财务/估值/集合竞价、同花顺指数、特色数据、基金全量业务、
全市场 Parquet 导出等），本项目按域逐步移植，当前已覆盖 **元信息**、**A 股**（行情 / 财务 /
估值 / 日历 / 公司行为）、**同花顺指数** 与 **特色数据** 四个域，详见[端点覆盖](#端点覆盖)。

> 本项目与同花顺 / fuyao.aicubes.cn 无隶属关系，仅是社区移植。API Key 需在
> <https://fuyao.aicubes.cn/admin> 自行签发。

## 特性

- **类型化入参**：`ThsCode` / `CodeList` / `TimestampMs` 等新类型在构造期拦截非法值，
  参数校验（分页边界、区间方向等）发生在发请求之前，以 `Error::InvalidRequest` 返回。
- **宽容反序列化**：停牌 `null` 价格、上游新增枚举值（`lenient_enum`）都不会让整页数据解码失败。
- **结构化的错误模型**：区分上游业务码 / HTTP 状态 / 传输层错误，携带 `path`、`request_id`、
  响应体片段，并提供 `Error::is_retryable()` 判定。
- **异步、无运行时绑定**：基于 `reqwest` + tokio 的最小依赖面，TLS 后端可切换。
- **可选日志**：启用 `tracing` 特性后按 `RUST_LOG` 输出请求 URL、状态码与响应体，未启用时零开销。

## 安装

```toml
[dependencies]
fuyao-client = "0.1"
```

MSRV：Rust 1.85（edition 2024）。如需未发布的最新改动，可改用 git 依赖：

```toml
[dependencies]
fuyao-client = { git = "https://github.com/tutu702/fuyao-client", branch = "main" }
```

完整 API 文档见 [docs.rs/fuyao-client](https://docs.rs/fuyao-client)。


## 快速开始

```rust
use fuyao_client::{ClientBuilder, Error, SearchParams};

#[tokio::main]
async fn main() -> fuyao_client::Result<()> {
    let api_key =
        std::env::var("FUYAO_API_KEY").map_err(|e| Error::InvalidConfig(e.to_string()))?;
    let client = ClientBuilder::new(api_key).build()?;

    let hits = client
        .meta()
        .search(&SearchParams::new("贵州茅台")?)
        .await?;
    println!("{} → {}", hits.item[0].name, hits.item[0].thscode);
    Ok(())
}
```

`FuyaoClient` 内部为 `Arc` 包装，`Clone` 开销极低，可在任务间随意共享。

### Builder 选项

```rust
use fuyao_client::ClientBuilder;
use std::time::Duration;

fn demo() {
    let client = ClientBuilder::new("your-api-key")
        .base_url("https://fuyao.aicubes.cn") // 默认值，可指向自建网关
        .timeout(Duration::from_secs(30)) // 单次请求超时，默认 30s
        .interval(Duration::from_millis(300)) // 全局最小请求间隔，默认 0（不限速）
        .build()
        .unwrap();
}
```

| 选项 | 默认值 | 说明 |
|---|---|---|
| `base_url` | `https://fuyao.aicubes.cn` | 必须为 http/https，构造期校验 |
| `timeout` | 30s | 每请求超时；connect 超时取其与 10s 的较小值 |
| `interval` | 0（不限速） | 已生效：同一 client 内所有请求按此间隔串行排队，见下文限流注意事项 |

认证方式：每个请求自动附带 `X-api-key` 头，无需手动设置。

## 限流注意事项

⚠ 上游对 QPS 敏感：批量取数过快会触发 `code=4001`，甚至**间歇返回空数据或 5003**（不报错、
数据却缺失，比报错更危险）。建议请求间隔 200–500ms。

`ClientBuilder::interval` 已在 HTTP 层生效：设置后，同一个 client（含其所有 `Clone`）的
请求会按该最小间隔自动排队发送，批量循环**无需**再自行 `sleep`（重复节流会使节奏翻倍）。
注意两点作用域：限速按 client 实例计，进程内多个 client 各自独立；排队时间不计入
`timeout`，单个请求的实际墙钟耗时上界约为「排队 + 超时」。

## Cargo 特性

| 特性 | 说明 |
|---|---|
| `rustls`（默认） | 纯 Rust TLS 栈 |
| `native-tls` | 改用平台 TLS（OpenSSL / SChannel / Security.framework） |
| `tracing` | 输出请求/响应日志，未启用时代码整体编译掉 |

```sh
cargo build --no-default-features --features native-tls
```

## 端点覆盖

| 域 | 端点 | 状态 |
|---|---|---|
| `meta` | `GET /api/meta/tickers/search` | ✅ |
| `meta` | `GET /api/meta/tickers/list` | ✅ |
| `a-share / prices` | `GET /api/a-share/prices/snapshot` | ✅ |
| `a-share / prices` | `GET /api/a-share/prices/historical` | ✅ |
| `a-share / corporate-actions` | `GET /api/a-share/corporate-actions/adjustment-factors` | ✅ |
| `a-share / financials` | `GET /api/a-share/financials/income-statements` | ✅ |
| `a-share / financials` | `GET /api/a-share/financials/balance-sheets` | ✅ |
| `a-share / financials` | `GET /api/a-share/financials/cash-flow-statements` | ✅ |
| `a-share / financials` | `GET /api/a-share/financials/indicators` | ✅ |
| `a-share / valuations` | `GET /api/a-share/valuations/snapshot` | ✅ |
| `a-share / calendar` | `GET /api/a-share/calendar/trading-days` | ✅ |
| `index` | `GET /api/a-share-index/catalog/ths-index-list` | ✅ |
| `index` | `GET /api/a-share-index/constituents/ths-stock-list` | ✅ |
| `index` | `GET /api/a-share-index/prices/snapshot` | ✅ |
| `index` | `GET /api/a-share-index/prices/historical` | ✅ |
| `special-data` | `GET /api/a-share/special-data/limit-up-pool` | ✅ |
| `special-data` | `GET /api/a-share/special-data/limit-down-pool` | ✅ |
| `special-data` | `GET /api/a-share/special-data/limit-break-pool` | ✅ |
| `special-data` | `GET /api/a-share/special-data/limit-up-ladder` | ✅ |
| `special-data` | `GET /api/a-share/special-data/skyrocket-list` | ✅ |
| `special-data` | `GET /api/a-share/special-data/hot-stock-list` | ✅ |
| `special-data` | `GET /api/a-share/special-data/hot-stock-list-history` | ✅ |
| `special-data` | `GET /api/a-share/special-data/hot-stock-rank-trend` | ✅ |
| `special-data` | `GET /api/a-share/special-data/anomaly-analysis-list` | ✅ |
| `special-data` | `GET /api/a-share/special-data/anomaly-analysis-stock` | ✅ |
| `special-data` | `GET /api/a-share/special-data/dragon-tiger-list` | ✅ |

域入口：`client.meta()`、`client.a_share()`（下分 `prices()` / `financials()` /
`valuations()` / `calendar()` / `corporate_actions()`）、`client.index()`、
`client.special_data()`。可运行示例见 [examples/](examples/)。

### Roadmap

- [x] 发布到 crates.io
- [ ] A 股：集合竞价等剩余端点
- [ ] 基金域（场内/场外）与全市场 Parquet 导出
- [x] HTTP 层接线 `interval` 节流

## 开发

```sh
cargo build
cargo test              # 含响应解码的单元测试（不联网）
cargo clippy
```

## License

[MIT](LICENSE)
