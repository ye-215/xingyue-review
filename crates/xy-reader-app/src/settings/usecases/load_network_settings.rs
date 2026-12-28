use std::sync::Arc;

use crate::settings::{NetworkSettings, SettingsRepository};
use crate::ReadingError;

/// 加载网络代理设置（缺失返回默认 System；损坏返回明确错误，不静默覆盖）。
pub struct LoadNetworkSettings {
    settings: Arc<dyn SettingsRepository>,
}

impl LoadNetworkSettings {
    pub fn new(settings: Arc<dyn SettingsRepository>) -> Self {
        Self { settings }
    }

    pub fn execute(&self) -> Result<NetworkSettings, ReadingError> {
        self.settings.load_network_settings()?.validated()
    }
}
