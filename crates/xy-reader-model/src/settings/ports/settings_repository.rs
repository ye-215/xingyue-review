use crate::settings::{AppearanceSettings, CacheSettings, NetworkSettings, ReadingGoal};
use crate::ReadingError;

/// 应用设置端口：外观设置（`appearance.settings`）、阅读目标（`reading.goal`）
/// 与统计本地日期偏移标记（`stats.local_date_offset_min`）；阅读设置继续走 `ReaderSettingsRepository`。
pub trait SettingsRepository: Send + Sync {
    /// 不存在时返回 `AppearanceSettings::default()`；持久化内容损坏/非法返回错误，不静默覆盖。
    fn load_appearance(&self) -> Result<AppearanceSettings, ReadingError>;
    /// 写入 `app_settings["appearance.settings"]`，`updated_at` 由实现层注入时钟写入。
    fn save_appearance(&self, settings: &AppearanceSettings) -> Result<(), ReadingError>;

    /// 读取 `app_settings["reading.goal"]`；缺失、`null` 或已清除返回 `None`。
    fn load_reading_goal(&self) -> Result<Option<ReadingGoal>, ReadingError>;
    /// 传入 `Some` 写入目标；`None` 表示清除目标（写入 JSON `null`）。非法内容返回错误。
    fn save_reading_goal(&self, goal: Option<&ReadingGoal>) -> Result<(), ReadingError>;

    /// 读取 `app_settings["network.settings"]`；缺失返回默认（System）；损坏/非法返回错误，不静默覆盖。
    fn load_network_settings(&self) -> Result<NetworkSettings, ReadingError> {
        Ok(NetworkSettings::default())
    }
    /// 写入 `app_settings["network.settings"]`，`updated_at` 由实现层注入时钟写入。
    fn save_network_settings(&self, _settings: &NetworkSettings) -> Result<(), ReadingError> {
        Err(ReadingError::Storage(
            "当前设置仓储不支持保存网络设置".into(),
        ))
    }

    /// 读取 `app_settings["cache.settings"]`；缺失返回默认，损坏/越界返回错误，不静默覆盖。
    fn load_cache_settings(&self) -> Result<CacheSettings, ReadingError> {
        Ok(CacheSettings::default())
    }
    /// 写入 `app_settings["cache.settings"]`；非法值由调用方或实现拒绝。
    fn save_cache_settings(&self, _settings: &CacheSettings) -> Result<(), ReadingError> {
        Err(ReadingError::Storage(
            "当前设置仓储不支持保存缓存设置".into(),
        ))
    }

    /// 读取 `app_settings["stats.local_date_offset_min"]`；缺失、损坏或越界返回 `None`（按缺失触发全量重算），存储错误返回 `Err`。
    fn load_stats_local_date_offset_min(&self) -> Result<Option<i32>, ReadingError>;
    /// 写入当前本地时区偏移（分钟），用于判断日汇总是否需按新时区重算。
    fn save_stats_local_date_offset_min(&self, offset_minutes: i32) -> Result<(), ReadingError>;
}
