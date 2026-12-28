//! `xy-reader-net`：新引擎网络层（`XY-PLAN-014` E4 / `XY-PLAN-013` M3）。
//! 只依赖 `xy-reader-model` 与第三方库：不依赖旧 `xy-*`、不依赖 JS/rule/source，无平台判断。
//! 异步核心 `NetClient`；`NetHttpFetcher` 是给 `HttpFetcher` 同步端口的适配器（内部独立网络线程，
//! 不在 tokio worker 上阻塞）；内存 `MemoryCookieStore` 与 JS/主客户端共用，不落盘。

mod blocking;
mod challenge;
mod client;
mod content_encoding;
mod cookies;
mod encode;
mod error;
mod proxy;
mod ratelimit;
mod request;
mod response;
mod retry;
mod tls;
mod transport;

pub use blocking::NetHttpFetcher;
pub use challenge::{
    classify_status, classify_transport, detect_html_challenge, ChallengeKind, TransportFailure,
    HTML_CHALLENGE_MARKERS,
};
pub use client::NetClient;
pub use cookies::MemoryCookieStore;
pub use encode::{charset_from_content_type, charset_from_meta, decode_bytes};
pub mod feed;
pub use error::{NetError, NetErrorKind};
pub use proxy::{ProxyHandle, ProxyPolicy};
pub use ratelimit::ConcurrentRate;
pub use request::{
    NetConfig, NetRequest, RequestOptions, UrlOptionIssue, UrlOptionsInput, DEFAULT_UA,
};
pub use response::NetResponse;
pub use retry::{backoff_delay_ms, parse_retry_option, RetryPolicy};
pub use tls::TlsConfig;
