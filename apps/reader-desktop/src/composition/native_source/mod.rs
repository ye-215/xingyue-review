//! Host 侧新引擎（Native）装配：`xy-reader-net` + `xy-reader-js` + `xy-reader-source`，
//! 并以 `SyncSource` 把 async 源引擎桥接到 Core 的同步发现/章节端口；
//! M5-5 起为唯一在线引擎，旧 `source_bridge` 与 Legacy 回退已在 `pre-e6-m5` tag 归档。

mod cache;
mod chapter;
mod check;
mod discovery;
mod explore;

use std::sync::Arc;

use xy_reader_app::Clock;
use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::ports::SourceCache;
use xy_reader_net::{NetClient, NetConfig, NetHttpFetcher, ProxyHandle};
use xy_reader_platform::BrowserAssistControl;
use xy_reader_source::{
    AppScope, EngineConfig, RequestClass, SchedulerConfig, SourceEngine, SourceScheduler,
    SyncSource,
};
use xy_reader_store::{BlobStore, CacheStore};

use crate::composition::engine_adapters::{HostRuleBridge, SharedCookieStore};
use crate::composition::tier::low_memory_tier;

pub use cache::HostSourceCache;
pub use chapter::NativeChapterSource;
pub use check::NativeSourceCheck;
pub use discovery::NativeBookDiscovery;
pub use explore::composite_explore_source;

/// 生产装配新源引擎：NetClient/NetHttpFetcher → 每 host 请求门 → JsPool（`java.ajax` 同门）→ SourceEngine → SyncSource。
/// 显式注入 `AppScope`（M5-3 起由平台 `Lifecycle::scope()` 驱动启停与取消）。
pub fn build_native_engine_with_scope(
    cache: Arc<dyn SourceCache>,
    scope: Arc<AppScope>,
    proxy: ProxyHandle,
    browser_assist: BrowserAssistControl,
) -> Result<(Arc<SourceEngine>, Arc<SyncSource>), String> {
    // 桌面端书源数量可达数百～上千：提高在途并发、编译缓存容量并收紧默认单请求超时，
    // 避免 4 个在途源排队导致搜索/发现长时间无结果或反复重编译。
    let low_memory = low_memory_tier();
    let mut config = EngineConfig::default();
    config.low_memory = low_memory;
    config.cpu_workers = if low_memory { 2 } else { 4 };
    config.max_inflight_sources = 32;
    config.max_requests_per_host = 32;
    config.default_timeout_ms = 15_000;
    config.compiled_source_capacity = 1024;
    let scheduler = SourceScheduler::new(SchedulerConfig::from_engine(&config));
    let cookies = Arc::new(SharedCookieStore::new());
    let client = NetClient::new_with_proxy(NetConfig::source_compat(), cookies.clone(), proxy)
        .map_err(|error| format!("初始化网络客户端失败：{error}"))?
        .with_challenge_solver(browser_assist.solver());
    let raw_http = Arc::new(
        NetHttpFetcher::new(client).map_err(|error| format!("初始化网络适配器失败：{error}"))?,
    );
    let gated = scheduler.scheduled_fetcher(raw_http.clone());
    // P6-05：JS 内 `java.ajax` 的校验请求走独立 Check host gate 2；搜索/换源仍走 `gated`（host gate 5）。
    let check_gated = scheduler.scheduled_fetcher_for(RequestClass::Check, raw_http.clone());
    let bridge = Arc::new(HostRuleBridge::new());
    // XY-ADR-0021：WebView 页面执行端口与挑战端口分离，共享平台开关/并发门禁；非 Windows 由端口返回 Unsupported。
    let web_page = browser_assist.page_fetcher();
    let js_pool = JsPool::new(
        JsPoolConfig::for_low_memory(low_memory),
        EnginePorts {
            check_http: Some(check_gated),
            http: Some(gated.clone()),
            cookies: Some(cookies),
            rule: Some(bridge.clone()),
            web_page: Some(web_page.clone()),
        }
        .into_ports(),
    );
    bridge.set_js_pool(Arc::downgrade(&js_pool));
    let engine = SourceEngine::with_parts_and_raw_http_web_page(
        config,
        scheduler,
        gated,
        raw_http,
        Some(js_pool),
        Some(cache),
        scope,
        Some(web_page),
    );
    let sync = SyncSource::new(engine.clone())
        .map_err(|error| format!("初始化源引擎同步桥失败：{error}"))?;
    Ok((engine, Arc::new(sync)))
}

/// 壳层便捷入口：构造 `HostSourceCache` 并共享平台 `AppScope`。
pub fn build_native_engine_with_cache_and_scope(
    store: Arc<dyn CacheStore>,
    blobs: Arc<dyn BlobStore>,
    clock: Arc<dyn Clock>,
    scope: Arc<AppScope>,
    proxy: ProxyHandle,
    browser_assist: BrowserAssistControl,
) -> Result<(Arc<SourceEngine>, Arc<SyncSource>), String> {
    let cache: Arc<dyn SourceCache> = Arc::new(HostSourceCache::new(store, blobs, clock));
    build_native_engine_with_scope(cache, scope, proxy, browser_assist)
}
