//! 网络代理设置状态机（XY-PLAN-023 Wave 4 / CHAIN-04）。
//! 只维护设置值与安全提示；ProxyHandle 由桌面壳层持有并在此成功后切换。

use crate::{
    safe_error_text, LoadNetworkSettings, NetworkSettings, ProxyMode, ReadingError,
    SaveNetworkSettings, NETWORK_SETTINGS_VERSION,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkSettingsStatus {
    Idle,
    Ready,
    Error,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NetworkSettingsState {
    pub settings: NetworkSettings,
    pub status: NetworkSettingsStatus,
    pub error: Option<String>,
    pub message: Option<String>,
}

/// 网络代理设置 Feature：与外观/阅读设置独立命名空间，互不覆盖。
pub struct NetworkSettingsFeature {
    load: LoadNetworkSettings,
    save: SaveNetworkSettings,
    settings: NetworkSettings,
    status: NetworkSettingsStatus,
    error: Option<String>,
    message: Option<String>,
}

impl NetworkSettingsFeature {
    pub fn new(load: LoadNetworkSettings, save: SaveNetworkSettings) -> Self {
        Self {
            load,
            save,
            settings: NetworkSettings::default(),
            status: NetworkSettingsStatus::Idle,
            error: None,
            message: None,
        }
    }

    pub fn state(&self) -> NetworkSettingsState {
        NetworkSettingsState {
            settings: self.settings.clone(),
            status: self.status,
            error: self.error.clone(),
            message: self.message.clone(),
        }
    }

    pub fn settings(&self) -> &NetworkSettings {
        &self.settings
    }

    pub fn status(&self) -> NetworkSettingsStatus {
        self.status
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// 打开维护页/启动时加载：损坏设置保留默认并显示错误，不写回覆盖原值。
    pub fn load(&mut self) -> Result<NetworkSettings, ReadingError> {
        match self.load.execute() {
            Ok(settings) => {
                self.settings = settings.clone();
                self.status = NetworkSettingsStatus::Ready;
                self.error = None;
                Ok(settings)
            }
            Err(error) => {
                self.status = NetworkSettingsStatus::Error;
                self.error = Some(safe_error_text(&error, "加载网络设置失败，请检查后重试"));
                Err(error)
            }
        }
    }

    /// 保存用户选择的模式与手动地址；成功后更新快照并清空旧错误。
    pub fn save(
        &mut self,
        mode: ProxyMode,
        manual_proxy_url: Option<String>,
    ) -> Result<NetworkSettings, ReadingError> {
        self.message = None;
        let candidate = NetworkSettings {
            version: NETWORK_SETTINGS_VERSION,
            proxy_mode: mode,
            manual_proxy_url,
            browser_assist_enabled: self.settings.browser_assist_enabled,
        };
        match self.save.execute(candidate) {
            Ok(saved) => {
                self.settings = saved.clone();
                self.status = NetworkSettingsStatus::Ready;
                self.error = None;
                self.message = Some("网络代理设置已保存".to_string());
                Ok(saved)
            }
            Err(error) => {
                // 失败不改内存设置，界面继续显示上次生效值并给出安全中文原因。
                self.status = NetworkSettingsStatus::Error;
                self.error = Some(safe_error_text(&error, "保存网络设置失败，请稍后重试"));
                Err(error)
            }
        }
    }

    /// Wave 5D：仅切换可选浏览器验证组件开关，保留当前代理模式/地址并持久化。
    pub fn set_browser_assist(&mut self, enabled: bool) -> Result<NetworkSettings, ReadingError> {
        let candidate = NetworkSettings {
            version: NETWORK_SETTINGS_VERSION,
            proxy_mode: self.settings.proxy_mode,
            manual_proxy_url: self.settings.manual_proxy_url.clone(),
            browser_assist_enabled: enabled,
        };
        match self.save.execute(candidate) {
            Ok(saved) => {
                self.settings = saved.clone();
                self.status = NetworkSettingsStatus::Ready;
                self.error = None;
                self.message = Some(if enabled {
                    "浏览器验证辅助已开启".to_string()
                } else {
                    "浏览器验证辅助已关闭".to_string()
                });
                Ok(saved)
            }
            Err(error) => {
                self.status = NetworkSettingsStatus::Error;
                self.error = Some(safe_error_text(
                    &error,
                    "保存浏览器验证设置失败，请稍后重试",
                ));
                Err(error)
            }
        }
    }
}
