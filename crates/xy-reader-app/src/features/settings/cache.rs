//! 缓存设置状态机（XY-PLAN-025 Phase 6 / XY-SPEC-003 §2.13.4）。
//! 只维护 `cache.settings` 的成功快照与可读错误；数值校验由模型/保存用例负责，
//! 非法值拒绝写入并保留上次成功值，不静默夹取。

use crate::{safe_error_text, CacheSettings, LoadCacheSettings, ReadingError, SaveCacheSettings};

pub struct CacheSettingsFeature {
    load: LoadCacheSettings,
    save: SaveCacheSettings,
    settings: CacheSettings,
    error: Option<String>,
}

impl CacheSettingsFeature {
    pub fn new(load: LoadCacheSettings, save: SaveCacheSettings) -> Self {
        Self {
            load,
            save,
            settings: CacheSettings::default(),
            error: None,
        }
    }

    pub fn settings(&self) -> &CacheSettings {
        &self.settings
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// 启动/打开设置时加载：损坏时保留默认并显示错误，不写回覆盖原值。
    pub fn load(&mut self) -> Result<CacheSettings, ReadingError> {
        match self.load.execute() {
            Ok(settings) => {
                self.settings = settings.clone();
                self.error = None;
                Ok(settings)
            }
            Err(error) => {
                self.error = Some(safe_error_text(&error, "加载缓存设置失败，请检查后重试"));
                Err(error)
            }
        }
    }

    fn save_candidate(&mut self, candidate: CacheSettings) -> Result<CacheSettings, ReadingError> {
        match self.save.execute(candidate) {
            Ok(saved) => {
                self.settings = saved.clone();
                self.error = None;
                Ok(saved)
            }
            Err(error) => {
                self.error = Some(safe_error_text(&error, "保存缓存设置失败，请稍后重试"));
                Err(error)
            }
        }
    }

    fn update(
        &mut self,
        transform: impl FnOnce(CacheSettings) -> CacheSettings,
    ) -> Result<CacheSettings, ReadingError> {
        let candidate = transform(self.settings.clone());
        self.save_candidate(candidate)
    }

    pub fn set_auto_enabled(&mut self, enabled: bool) -> Result<CacheSettings, ReadingError> {
        self.update(|mut settings| {
            settings.auto_enabled = enabled;
            settings
        })
    }

    pub fn set_wifi_only(&mut self, enabled: bool) -> Result<CacheSettings, ReadingError> {
        self.update(|mut settings| {
            settings.wifi_only = enabled;
            settings
        })
    }

    pub fn set_prefetch_next(&mut self, value: i32) -> Result<CacheSettings, ReadingError> {
        let value = u32::try_from(value)
            .map_err(|_| ReadingError::InvalidInput("后续预取章数必须在 0–5 之间".to_string()))?;
        self.update(|mut settings| {
            settings.prefetch_next = value;
            settings
        })
    }

    pub fn set_prefetch_prev(&mut self, value: i32) -> Result<CacheSettings, ReadingError> {
        let value = u32::try_from(value)
            .map_err(|_| ReadingError::InvalidInput("前文预取章数必须在 0–5 之间".to_string()))?;
        self.update(|mut settings| {
            settings.prefetch_prev = value;
            settings
        })
    }

    pub fn set_threshold_percent(&mut self, value: i32) -> Result<CacheSettings, ReadingError> {
        let value = u32::try_from(value).map_err(|_| {
            ReadingError::InvalidInput("自动预取触发阈值必须在 50%–95% 之间".to_string())
        })?;
        self.update(|mut settings| {
            settings.threshold_percent = value;
            settings
        })
    }

    pub fn set_quota_mib(&mut self, value: i32) -> Result<CacheSettings, ReadingError> {
        let value = u32::try_from(value).map_err(|_| {
            ReadingError::InvalidInput("缓存配额必须在 256–4096 MiB 之间".to_string())
        })?;
        self.update(|mut settings| {
            settings.quota_mib = value;
            settings
        })
    }
}

impl crate::host::ReaderSliceHost {
    pub fn cache_settings(&self) -> &crate::CacheSettingsFeature {
        &self.cache_settings
    }

    pub fn cache_settings_mut(&mut self) -> &mut crate::CacheSettingsFeature {
        &mut self.cache_settings
    }
}
