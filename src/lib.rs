//! An **unofficial** Rust SDK for the THS (Tonghuashun) Fuyao financial data API
//! ([`fuyao.aicubes.cn`](https://fuyao.aicubes.cn)).
//!
//! The upstream service exposes 59 REST endpoints covering A-share quotes,
//! financials, valuations, call-auction data, THS indices, special datasets,
//! funds and full-market Parquet exports. This crate currently ports four
//! domains — **meta**, **A-share** (prices / financials / valuations / calendar /
//! corporate actions), **THS index** and **special data** — see the
//! [endpoint coverage table in the README](https://github.com/tutu702/fuyao-client#readme).
//!
//! # Getting an API key
//!
//! Keys are issued at <https://fuyao.aicubes.cn/admin>. Each request automatically
//! carries the `X-api-key` header; you never set it manually.
//!
//! # Quick start
//!
//! ```no_run
//! use fuyao_client::{ClientBuilder, Error, SearchParams};
//!
//! # async fn demo() -> fuyao_client::Result<()> {
//! let api_key =
//!     std::env::var("FUYAO_API_KEY").map_err(|e| Error::InvalidConfig(e.to_string()))?;
//! let client = ClientBuilder::new(api_key).build()?;
//!
//! let hits = client
//!     .meta()
//!     .search(&SearchParams::new("贵州茅台")?)
//!     .await?;
//! println!("{} → {}", hits.item[0].name, hits.item[0].thscode);
//! # Ok(())
//! # }
//! ```
//!
//! [`FuyaoClient`] is an `Arc`-backed handle: cloning is cheap
//! and it can be shared freely across tasks.
//!
//! # Design notes
//!
//! - **Typed inputs** — newtypes such as [`ThsCode`],
//!   [`CodeList`] and [`TimestampMs`] reject
//!   malformed values at construction time, before any request is sent
//!   ([`Error::InvalidRequest`]).
//! - **Lenient decoding** — halted-session `null` prices and unknown upstream enum
//!   values never fail a whole page of data.
//! - **Structured errors** — [`Error`] distinguishes upstream business codes, HTTP
//!   statuses and transport failures, and exposes [`Error::is_retryable`].
//! - **Rate limiting** — the upstream is QPS-sensitive and may silently return
//!   empty data under load. [`ClientBuilder::interval`] is enforced at the HTTP
//!   layer (per client, ~200–500 ms recommended); you no longer need to throttle
//!   batch loops yourself.

mod client;
mod error;
mod http_client;
mod resources;
mod types;

pub use client::{ClientBuilder, FuyaoClient};
pub use error::{Error, ErrorCode, Result};
pub use http_client::response::Response;
pub use resources::*;
pub use types::*;
