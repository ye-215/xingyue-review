use std::sync::Arc;

use crate::settings::{NetworkSettings, SettingsRepository};
use crate::ReadingError;

/// 校验并保存网络代理设置；非法地址拒绝写入，保留上次成功值。
pub struct SaveNetworkSettings {
    settings: Arc<dyn SettingsRepository>,
}

impl SaveNetworkSettings {
    pub fn new(settings: Arc<dyn SettingsRepository>) -> Self {
        Self { settings }
    }

    pub fn execute(&self, settings: NetworkSettings) -> Result<NetworkSettings, ReadingError> {
        let settings = settings.validated()?;
        self.settings.save_network_settings(&settings)?;
        Ok(settings)
    }
}
