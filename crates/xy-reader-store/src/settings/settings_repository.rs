use std::sync::Arc;

use xy_reader_model::{
    AppearanceSettings, CacheSettings, Clock, NetworkSettings, ReadingError, ReadingGoal,
    SettingsRepository,
};

use crate::reader::source::ReaderSettingsStore;
use crate::DataError;

/// `app_settings` 中应用外观设置的独立命名空间；与 `reader.settings` 互不覆盖。
pub const APPEARANCE_SETTINGS_KEY: &str = "appearance.settings";
/// 每日阅读目标（VS-20）；与外观/阅读设置互不覆盖。
pub const READING_GOAL_KEY: &str = "reading.goal";
/// 网络代理设置（XY-PLAN-023 Wave 4）；独立命名空间，不新增 schema。
pub const NETWORK_SETTINGS_KEY: &str = "network.settings";
/// 缓存设置（XY-PLAN-025 Phase 1）；独立命名空间，不新增 schema。
pub const CACHE_SETTINGS_KEY: &str = "cache.settings";
/// 日汇总按本地日期归属时使用的时区偏移标记（分钟）；缺失或不一致时全量重算。
pub const STATS_LOCAL_DATE_OFFSET_MIN_KEY: &str = "stats.local_date_offset_min";

fn map_err(error: DataError) -> ReadingError {
    error.into_reading_error()
}

/// 应用设置仓储：复用 `app_settings(key, value_json, updated_at)` 存储。
pub struct DefaultSettingsRepository {
    store: Arc<dyn ReaderSettingsStore>,
    clock: Arc<dyn Clock>,
}

impl DefaultSettingsRepository {
    pub fn new(store: Arc<dyn ReaderSettingsStore>, clock: Arc<dyn Clock>) -> Self {
        Self { store, clock }
    }

    fn now_ms(&self) -> i64 {
        self.clock.now_ms()
    }
}

impl SettingsRepository for DefaultSettingsRepository {
    fn load_appearance(&self) -> Result<AppearanceSettings, ReadingError> {
        let raw = self
            .store
            .get_setting(APPEARANCE_SETTINGS_KEY)
            .map_err(map_err)?;
        match raw {
            None => Ok(AppearanceSettings::default()),
            Some(json) => AppearanceSettings::from_json(&json),
        }
    }

    fn save_appearance(&self, settings: &AppearanceSettings) -> Result<(), ReadingError> {
        let json = settings.to_json()?;
        self.store
            .set_setting(APPEARANCE_SETTINGS_KEY, &json, self.now_ms())
            .map_err(map_err)
    }

    fn load_network_settings(&self) -> Result<NetworkSettings, ReadingError> {
        let raw = self
            .store
            .get_setting(NETWORK_SETTINGS_KEY)
            .map_err(map_err)?;
        match raw {
            None => Ok(NetworkSettings::default()),
            Some(json) => NetworkSettings::from_json(&json),
        }
    }

    fn save_network_settings(&self, settings: &NetworkSettings) -> Result<(), ReadingError> {
        let json = settings.to_json()?;
        self.store
            .set_setting(NETWORK_SETTINGS_KEY, &json, self.now_ms())
            .map_err(map_err)
    }

    fn load_cache_settings(&self) -> Result<CacheSettings, ReadingError> {
        let raw = self
            .store
            .get_setting(CACHE_SETTINGS_KEY)
            .map_err(map_err)?;
        match raw {
            None => Ok(CacheSettings::default()),
            Some(json) => CacheSettings::from_json(&json),
        }
    }

    fn save_cache_settings(&self, settings: &CacheSettings) -> Result<(), ReadingError> {
        let json = settings.to_json()?;
        self.store
            .set_setting(CACHE_SETTINGS_KEY, &json, self.now_ms())
            .map_err(map_err)
    }

    fn load_reading_goal(&self) -> Result<Option<ReadingGoal>, ReadingError> {
        let raw = self.store.get_setting(READING_GOAL_KEY).map_err(map_err)?;
        match raw {
            None => Ok(None),
            Some(json) => {
                if json.trim() == "null" {
                    return Ok(None);
                }
                let goal = ReadingGoal::from_json(&json)?;
                if goal.is_cleared() {
                    Ok(None)
                } else {
                    Ok(Some(goal))
                }
            }
        }
    }

    fn save_reading_goal(&self, goal: Option<&ReadingGoal>) -> Result<(), ReadingError> {
        let json = match goal {
            Some(goal) => goal.to_json()?,
            None => "null".to_string(),
        };
        self.store
            .set_setting(READING_GOAL_KEY, &json, self.now_ms())
            .map_err(map_err)
    }

    fn load_stats_local_date_offset_min(&self) -> Result<Option<i32>, ReadingError> {
        let raw = self
            .store
            .get_setting(STATS_LOCAL_DATE_OFFSET_MIN_KEY)
            .map_err(map_err)?;
        match raw {
            None => Ok(None),
            Some(json) => Ok(serde_json::from_str::<Option<i32>>(&json)
                .ok()
                .flatten()
                .filter(|offset| (-720..=840).contains(offset))),
        }
    }

    fn save_stats_local_date_offset_min(&self, offset_minutes: i32) -> Result<(), ReadingError> {
        let json = serde_json::to_string(&offset_minutes)
            .map_err(|error| ReadingError::Storage(format!("序列化本地日期偏移失败：{error}")))?;
        self.store
            .set_setting(STATS_LOCAL_DATE_OFFSET_MIN_KEY, &json, self.now_ms())
            .map_err(map_err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SqliteReaderStore;
    use xy_reader_model::{CacheSettings, NetworkSettings, ProxyMode};

    struct FixedClock(i64);
    impl Clock for FixedClock {
        fn now_ms(&self) -> i64 {
            self.0
        }
    }

    #[test]
    fn network_settings_roundtrip_is_isolated_and_corruption_is_rejected() {
        let store = Arc::new(SqliteReaderStore::open_in_memory().unwrap());
        let repo =
            DefaultSettingsRepository::new(store.clone(), Arc::new(FixedClock(1_700_000_000)));
        assert_eq!(
            repo.load_network_settings().unwrap(),
            NetworkSettings::default()
        );
        let manual = NetworkSettings {
            proxy_mode: ProxyMode::Manual,
            manual_proxy_url: Some("http://127.0.0.1:7890".into()),
            ..NetworkSettings::default()
        };
        repo.save_network_settings(&manual).unwrap();
        assert_eq!(repo.load_network_settings().unwrap(), manual);
        assert_eq!(
            repo.load_appearance().unwrap(),
            AppearanceSettings::default()
        );

        store
            .set_setting(NETWORK_SETTINGS_KEY, "{broken", 1_700_000_001)
            .unwrap();
        assert!(repo.load_network_settings().is_err());
        // 网络设置损坏不得影响外观命名空间。
        assert_eq!(
            repo.load_appearance().unwrap(),
            AppearanceSettings::default()
        );
    }

    #[test]
    fn cache_settings_roundtrip_is_isolated_and_invalid_values_are_rejected() {
        let store = Arc::new(SqliteReaderStore::open_in_memory().unwrap());
        let repo =
            DefaultSettingsRepository::new(store.clone(), Arc::new(FixedClock(1_700_000_000)));
        assert_eq!(
            repo.load_cache_settings().unwrap(),
            CacheSettings::default()
        );
        let custom = CacheSettings {
            quota_mib: 1024,
            prefetch_next: 5,
            prefetch_prev: 0,
            threshold_percent: 80,
            auto_enabled: false,
            wifi_only: true,
            ..CacheSettings::default()
        };
        repo.save_cache_settings(&custom).unwrap();
        assert_eq!(repo.load_cache_settings().unwrap(), custom);
        assert_eq!(
            repo.load_network_settings().unwrap(),
            NetworkSettings::default()
        );

        let invalid = CacheSettings {
            quota_mib: 100,
            ..CacheSettings::default()
        };
        assert!(repo.save_cache_settings(&invalid).is_err());
        assert_eq!(repo.load_cache_settings().unwrap(), custom);

        store
            .set_setting(CACHE_SETTINGS_KEY, "{broken", 1_700_000_001)
            .unwrap();
        assert!(repo.load_cache_settings().is_err());
        assert_eq!(
            repo.load_appearance().unwrap(),
            AppearanceSettings::default()
        );
    }
}
