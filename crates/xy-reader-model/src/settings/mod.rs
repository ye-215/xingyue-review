//! 应用设置域：外观设置（VS-19）与阅读目标（VS-20）。

pub mod appearance_settings;
pub mod cache_settings;
pub mod font_scale;
pub mod network_settings;
pub mod ports;
pub mod reading_goal;
pub mod shelf_density;
pub mod theme_mode;

pub use appearance_settings::{AppearanceSettings, APPEARANCE_SETTINGS_VERSION};
pub use cache_settings::{
    CacheSettings, CACHE_SETTINGS_VERSION, DEFAULT_CACHE_QUOTA_MIB,
    DEFAULT_CACHE_THRESHOLD_PERCENT, DEFAULT_PREFETCH_NEXT, DEFAULT_PREFETCH_PREV,
    MAX_CACHE_QUOTA_MIB, MAX_CACHE_THRESHOLD_PERCENT, MAX_PREFETCH_CHAPTERS, MIN_CACHE_QUOTA_MIB,
    MIN_CACHE_THRESHOLD_PERCENT,
};
pub use font_scale::{FontScale, FONT_SCALE_LARGE, FONT_SCALE_NORMAL, FONT_SCALE_SMALL};
pub use network_settings::{
    normalize_http_proxy_url, normalize_proxy_url, NetworkSettings, ProxyMode,
    NETWORK_SETTINGS_VERSION,
};
pub use ports::{resolve_dark_mode, SettingsRepository, SystemTheme, SystemThemeSource};
pub use reading_goal::{
    GoalProgress, ReadingGoal, MAX_DAILY_MINUTES, MAX_DAILY_WORDS, MIN_DAILY_MINUTES,
    MIN_DAILY_WORDS, READING_GOAL_VERSION,
};
pub use shelf_density::ShelfDensity;
pub use theme_mode::ThemeMode;
