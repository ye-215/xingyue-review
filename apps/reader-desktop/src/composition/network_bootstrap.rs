//! 启动期网络代理装配（XY-PLAN-023 Wave 4）：从持久化设置恢复共享 ProxyHandle。

use std::sync::Arc;

use xy_reader_app::Clock;
use xy_reader_model::{NetworkSettings, SettingsRepository};
use xy_reader_net::{ProxyHandle, ProxyPolicy};
use xy_reader_store::{DefaultSettingsRepository, ReaderSettingsStore};

pub(super) fn initial_proxy_handle(
    store: Arc<dyn ReaderSettingsStore>,
    clock: Arc<dyn Clock>,
) -> ProxyHandle {
    // 设置损坏时安全回落 System；错误会在打开维护页时由 NetworkSettingsFeature 展示。
    let initial_network = DefaultSettingsRepository::new(store, clock)
        .load_network_settings()
        .unwrap_or_default();
    ProxyHandle::new(ProxyPolicy::from_settings(&initial_network))
}

pub(super) fn initial_browser_assist_enabled(
    store: Arc<dyn ReaderSettingsStore>,
    clock: Arc<dyn Clock>,
) -> bool {
    DefaultSettingsRepository::new(store, clock)
        .load_network_settings()
        .map(|settings| settings.browser_assist_enabled)
        .unwrap_or(false)
}

/// 保存网络设置后立即应用共享代理策略（Binder 只透传设置对象，不直接构造 ProxyPolicy）。
pub(crate) fn apply_proxy_policy(proxy: &ProxyHandle, settings: &NetworkSettings) {
    proxy.set(ProxyPolicy::from_settings(settings));
}
