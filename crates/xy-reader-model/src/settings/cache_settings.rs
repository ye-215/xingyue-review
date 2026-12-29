//! 缓存设置（XY-PLAN-025 Phase 1 / XY-SPEC-006）：持久化于 `app_settings["cache.settings"]`。
//!
//! 默认值与范围按 `XY-PLAN-025 v1.1 §3 项 11`；非法值拒绝写入，不静默夹取。

use serde::{Deserialize, Serialize};

use crate::ReadingError;

pub const CACHE_SETTINGS_VERSION: u32 = 1;
pub const DEFAULT_CACHE_QUOTA_MIB: u32 = 512;
pub const MIN_CACHE_QUOTA_MIB: u32 = 256;
pub const MAX_CACHE_QUOTA_MIB: u32 = 4096;
pub const DEFAULT_PREFETCH_NEXT: u32 = 3;
pub const DEFAULT_PREFETCH_PREV: u32 = 1;
pub const MAX_PREFETCH_CHAPTERS: u32 = 5;
pub const DEFAULT_CACHE_THRESHOLD_PERCENT: u32 = 70;
pub const MIN_CACHE_THRESHOLD_PERCENT: u32 = 50;
pub const MAX_CACHE_THRESHOLD_PERCENT: u32 = 95;

fn default_version() -> u32 {
    CACHE_SETTINGS_VERSION
}

fn default_quota_mib() -> u32 {
    DEFAULT_CACHE_QUOTA_MIB
}

fn default_prefetch_next() -> u32 {
    DEFAULT_PREFETCH_NEXT
}

fn default_prefetch_prev() -> u32 {
    DEFAULT_PREFETCH_PREV
}

fn default_threshold_percent() -> u32 {
    DEFAULT_CACHE_THRESHOLD_PERCENT
}

fn default_auto_enabled() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CacheSettings {
    pub version: u32,
    /// 正文缓存配额（MiB）：默认 512，范围 256–4096。
    pub quota_mib: u32,
    /// 后续预取章数：默认 3，范围 0–5。
    pub prefetch_next: u32,
    /// 前文预取章数：默认 1，范围 0–5。
    pub prefetch_prev: u32,
    /// 自动预取触发阅读进度阈值（%）：默认 70，范围 50–95。
    pub threshold_percent: u32,
    /// 自动缓存开关：默认开启。
    pub auto_enabled: bool,
    /// 仅 Wi-Fi 缓存：默认关闭。
    pub wifi_only: bool,
}

impl Default for CacheSettings {
    fn default() -> Self {
        Self {
            version: default_version(),
            quota_mib: default_quota_mib(),
            prefetch_next: default_prefetch_next(),
            prefetch_prev: default_prefetch_prev(),
            threshold_percent: default_threshold_percent(),
            auto_enabled: default_auto_enabled(),
            wifi_only: false,
        }
    }
}

impl CacheSettings {
    pub fn validated(self) -> Result<Self, ReadingError> {
        if self.version != CACHE_SETTINGS_VERSION {
            return Err(ReadingError::InvalidInput(format!(
                "不支持的缓存设置版本：{}",
                self.version
            )));
        }
        if !(MIN_CACHE_QUOTA_MIB..=MAX_CACHE_QUOTA_MIB).contains(&self.quota_mib) {
            return Err(ReadingError::InvalidInput(format!(
                "缓存配额必须在 {MIN_CACHE_QUOTA_MIB}–{MAX_CACHE_QUOTA_MIB} MiB 之间"
            )));
        }
        if self.prefetch_next > MAX_PREFETCH_CHAPTERS {
            return Err(ReadingError::InvalidInput(
                "后续预取章数必须在 0–5 之间".into(),
            ));
        }
        if self.prefetch_prev > MAX_PREFETCH_CHAPTERS {
            return Err(ReadingError::InvalidInput(
                "前文预取章数必须在 0–5 之间".into(),
            ));
        }
        if !(MIN_CACHE_THRESHOLD_PERCENT..=MAX_CACHE_THRESHOLD_PERCENT)
            .contains(&self.threshold_percent)
        {
            return Err(ReadingError::InvalidInput(
                "自动预取触发阈值必须在 50%–95% 之间".into(),
            ));
        }
        Ok(Self {
            version: CACHE_SETTINGS_VERSION,
            ..self
        })
    }

    pub fn from_json(raw: &str) -> Result<Self, ReadingError> {
        let parsed = serde_json::from_str::<Self>(raw)
            .map_err(|error| ReadingError::InvalidInput(format!("缓存设置 JSON 无效：{error}")))?;
        parsed.validated()
    }

    pub fn to_json(&self) -> Result<String, ReadingError> {
        let validated = self.clone().validated()?;
        serde_json::to_string(&validated)
            .map_err(|error| ReadingError::Storage(format!("序列化缓存设置失败：{error}")))
    }

    /// 配额字节数，供缓存占用投影与 LRU 预算计算。
    pub fn quota_bytes(&self) -> u64 {
        u64::from(self.quota_mib) * 1024 * 1024
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_plan_contract() {
        let defaults = CacheSettings::default();
        assert_eq!(defaults.version, 1);
        assert_eq!(defaults.quota_mib, 512);
        assert_eq!(defaults.prefetch_next, 3);
        assert_eq!(defaults.prefetch_prev, 1);
        assert_eq!(defaults.threshold_percent, 70);
        assert!(defaults.auto_enabled);
        assert!(!defaults.wifi_only);
        assert_eq!(defaults.quota_bytes(), 512 * 1024 * 1024);
    }

    #[test]
    fn roundtrip_and_missing_fields_use_defaults() {
        let custom = CacheSettings {
            quota_mib: 1024,
            prefetch_next: 5,
            prefetch_prev: 0,
            threshold_percent: 95,
            auto_enabled: false,
            wifi_only: true,
            ..CacheSettings::default()
        };
        let json = custom.to_json().unwrap();
        assert_eq!(CacheSettings::from_json(&json).unwrap(), custom);
        assert_eq!(
            CacheSettings::from_json(r#"{"quota_mib":256}"#).unwrap(),
            CacheSettings {
                quota_mib: 256,
                ..CacheSettings::default()
            }
        );
    }

    #[test]
    fn rejects_invalid_values_without_clamping() {
        let cases = [
            CacheSettings {
                quota_mib: 255,
                ..CacheSettings::default()
            },
            CacheSettings {
                quota_mib: 4097,
                ..CacheSettings::default()
            },
            CacheSettings {
                prefetch_next: 6,
                ..CacheSettings::default()
            },
            CacheSettings {
                prefetch_prev: 6,
                ..CacheSettings::default()
            },
            CacheSettings {
                threshold_percent: 49,
                ..CacheSettings::default()
            },
            CacheSettings {
                threshold_percent: 96,
                ..CacheSettings::default()
            },
            CacheSettings {
                version: 2,
                ..CacheSettings::default()
            },
        ];
        for case in cases {
            assert!(matches!(
                case.validated(),
                Err(ReadingError::InvalidInput(_))
            ));
        }
        assert!(CacheSettings::from_json("{bad json").is_err());
    }
}
