# fuyao-client

同花顺金融数据 API（`fuyao.aicubes.cn`）的**非官方** Rust SDK。

上游共提供 59 个 REST 端点（A 股行情/财务/估值/集合竞价、同花顺指数、特色数据、基金全量业务、
全市场 Parquet 导出等），本项目按域逐步移植，当前已覆盖 **元信息** 与 **A 股行情** 两个域，
详见[端点覆盖](#端点覆盖)。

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

尚未发布到 crates.io，以 git 依赖引入：

```toml
[dependencies]
fuyao-client = { git = "https://github.com/tutu702/fuyao-client", branch = "main" }
```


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
        .build()
        .unwrap();
}
```

| 选项 | 默认值 | 说明 |
|---|---|---|
| `base_url` | `https://fuyao.aicubes.cn` | 必须为 http/https，构造期校验 |
| `timeout` | 30s | 每请求超时；connect 超时取其与 10s 的较小值 |
| `interval` | 0 | **暂未生效**，见下文限流注意事项 |

认证方式：每个请求自动附带 `X-api-key` 头，无需手动设置。

## 限流注意事项

⚠ 上游对 QPS 敏感：批量取数过快会触发 `code=4001`，甚至**间歇返回空数据或 5003**（不报错、
数据却缺失，比报错更危险）。建议请求间隔 200–500ms。

当前 `ClientBuilder::interval` 仅为预留接口，**客户端尚未实施节流**——批量循环请自行
`tokio::time::sleep`，直到该参数在 HTTP 层接线（见 Roadmap）。

## Cargo 特性

| 特性 | 说明 |
|---|---|
| `rustls-tls`（默认） | 纯 Rust TLS，免系统依赖 |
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

### Roadmap

- [ ] A 股：除复权因子、财务三表、日历、估值、集合竞价
- [ ] 同花顺指数域、特色数据域（涨跌停、热榜、异动、龙虎榜）
- [ ] 基金域（场内/场外）与全市场 Parquet 导出
- [ ] 发布到 crates.io

## 开发

```sh
cargo build
cargo test              # 含响应解码的单元测试（不联网）
cargo clippy
```

## License

[MIT](LICENSE)
