//! Host 侧新引擎（Native）装配：`xy-reader-net` + `xy-reader-js` + `xy-reader-source`，
//! 并以 `SyncSource` 把 async 源引擎桥接到 Core 的同步发现/章节端口；
//! M5-5 起为唯一在线引擎，旧 `source_bridge` 与 Legacy 回退已在 `pre-e6-m5` tag 归档。

mod cache;
mod chapter;
mod check;
mod discovery;

use std::sync::Arc;

use crate::Clock;
use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::ports::SourceCache;
use xy_reader_net::{NetClient, NetConfig, NetHttpFetcher};
use xy_reader_source::{
    AppScope, EngineConfig, SchedulerConfig, SourceEngine, SourceScheduler, SyncSource,
};
use xy_reader_store::{BlobStore, CacheStore};

use crate::test_support::engine_adapters::{HostRuleBridge, SharedCookieStore};

pub use cache::HostSourceCache;
pub use chapter::NativeChapterSource;
pub use check::NativeSourceCheck;
pub use discovery::NativeBookDiscovery;

/// 生产装配新源引擎：NetClient/NetHttpFetcher → 每 host 请求门 → JsPool（`java.ajax` 同门）→ SourceEngine → SyncSource。
pub fn build_native_engine(
    cache: Arc<dyn SourceCache>,
) -> Result<(Arc<SourceEngine>, Arc<SyncSource>), String> {
    build_native_engine_with_scope(cache, Arc::new(AppScope::new()))
}

/// 显式注入 `AppScope`（M5-3 起由平台 `Lifecycle::scope()` 驱动启停与取消）。
pub fn build_native_engine_with_scope(
    cache: Arc<dyn SourceCache>,
    scope: Arc<AppScope>,
) -> Result<(Arc<SourceEngine>, Arc<SyncSource>), String> {
    let config = EngineConfig::default();
    let scheduler = SourceScheduler::new(SchedulerConfig::from_engine(&config));
    let cookies = Arc::new(SharedCookieStore::new());
    let client = NetClient::new(NetConfig::source_compat(), cookies.clone())
        .map_err(|error| format!("初始化网络客户端失败：{error}"))?;
    let raw_http = Arc::new(
        NetHttpFetcher::new(client).map_err(|error| format!("初始化网络适配器失败：{error}"))?,
    );
    let gated = scheduler.scheduled_fetcher(raw_http.clone());
    let bridge = Arc::new(HostRuleBridge::new());
    let js_pool = JsPool::new(
        JsPoolConfig::default(),
        EnginePorts {
            check_http: None,
            http: Some(gated.clone()),
            cookies: Some(cookies),
            rule: Some(bridge.clone()),
            web_page: None,
        }
        .into_ports(),
    );
    bridge.set_js_pool(Arc::downgrade(&js_pool));
    let engine = SourceEngine::with_parts_and_raw_http(
        config,
        scheduler,
        gated,
        raw_http,
        Some(js_pool),
        Some(cache),
        scope,
    );
    let sync = SyncSource::new(engine.clone())
        .map_err(|error| format!("初始化源引擎同步桥失败：{error}"))?;
    Ok((engine, Arc::new(sync)))
}

/// 生产装配便捷函数：为 Default 配置构建 HostSourceCache + Native 引擎。
pub fn build_native_engine_with_cache(
    store: Arc<dyn CacheStore>,
    blobs: Arc<dyn BlobStore>,
    clock: Arc<dyn Clock>,
) -> Result<(Arc<SourceEngine>, Arc<SyncSource>), String> {
    let cache: Arc<dyn SourceCache> = Arc::new(HostSourceCache::new(store, blobs, clock));
    build_native_engine(cache)
}
