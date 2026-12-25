//! E3→E5 过渡适配：E4 起 Cookie 与 HTTP 适配已切到 `xy-reader-net`
//! （`MemoryCookieStore` / `NetHttpFetcher`），仅保留 `HostRuleBridge` 过渡；
//! 新引擎 crate 不反向依赖 Host 或旧引擎。

pub mod rule_bridge;

pub use rule_bridge::HostRuleBridge;
pub use xy_reader_net::{MemoryCookieStore as SharedCookieStore, NetHttpFetcher};
