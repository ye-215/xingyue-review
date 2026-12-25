//! E3→E5 过渡适配：把旧 `xy-net` / 新 `xy-reader-rule` 接到 `xy-reader-js` 的模型端口。
//! 仅 Host 持有这些适配；新引擎 crate 不反向依赖 Host 或旧引擎。

pub mod cookie_store;
pub mod http_fetcher;
pub mod rule_bridge;

pub use cookie_store::SharedCookieStore;
pub use http_fetcher::LegacyHttpFetcher;
pub use rule_bridge::HostRuleBridge;
