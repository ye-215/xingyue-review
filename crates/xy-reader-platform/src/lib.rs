//! Platform 层（M5-3 收口后）：只保留系统能力与平台生命周期/浏览器接口占位。
//!
//! 目录：clock / local_date / system_theme / lifecycle / browser；
//! DB/备份/诊断/缓存存储已迁入 `xy-reader-store`，旧 `source_bridge` 已移除。

pub mod background;
pub mod browser;
mod clock;
pub mod download;
pub mod external_url;
pub mod files;
mod files_dialogs;
pub mod fonts;
pub mod lifecycle;
mod local_date;
pub mod logging;
pub mod paths;
pub mod single_instance;
pub mod system_theme;
pub mod window_work_area;

pub use background::{
    resolve_auto_cache_route, resolve_manual_cache_route, BackgroundPlatform, CacheExecutionRoute,
    NotificationPermission,
};
pub use browser::assist_control::BrowserAssistControl;
pub use browser::{
    degraded_browser_solver, BrowserError, BrowserSolveRequest, BrowserSolveResponse,
    BrowserSolver, UnsupportedBrowserSolver,
};
pub use clock::SystemClock;
pub use download::{host_key, DownloadCoordinator, DownloadGate, DownloadPermit};
pub use external_url::{is_web_url, open_external_url};
pub use files::{
    decode_text, pick_directory, pick_files, pick_save_path, pick_single_file, pick_text_file,
    read_binary_limited, read_text_limited, write_atomic, FileDialogFilter, FileDialogOptions,
    FileToolError, MAX_TEXT_FILE_BYTES,
};
pub use fonts::{
    builtin_license_text, official_builtin_specs, pick_font_file, resolve_system_default_font,
    BuiltinFontSpec, FontDownloadTransport, FontEntry, FontError, FontManager, FontStatus,
    ImportedFont,
};
pub use lifecycle::{Lifecycle, LifecyclePhase};
pub use local_date::DefaultLocalDateProvider;
pub use paths::{
    check_data_dir_available, clear_data_root_pointer, default_data_dir, platform_config_dir,
    platform_pointer_path, resolve_data_root, resolve_data_root_read_only,
    storage_location_change_supported, write_data_root_pointer_to, DataDirLock, DataRoot,
    DataRootSource, StoragePathError, DATA_DIR_ENV, DATA_LOCK_FILE_NAME, DEV_DATA_DIR_ENV,
    LEGACY_DEV_DATA_DIR_ENV, POINTER_FILE_NAME,
};
pub use single_instance::{acquire_single_instance, SingleInstance, SingleInstanceGuard};
pub use system_theme::DesktopSystemThemeSource;
pub use window_work_area::{primary_work_area, work_areas, WorkArea};
