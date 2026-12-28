//! Platform 层（M5-3 收口后）：只保留系统能力与平台生命周期/浏览器接口占位。
//!
//! 目录：clock / local_date / system_theme / lifecycle / browser；
//! DB/备份/诊断/缓存存储已迁入 `xy-reader-store`，旧 `source_bridge` 已移除。

pub mod browser;
mod clock;
pub mod files;
mod files_dialogs;
pub mod fonts;
pub mod lifecycle;
mod local_date;
pub mod system_theme;

pub use browser::assist_control::BrowserAssistControl;
pub use browser::{
    degraded_browser_solver, BrowserError, BrowserSolveRequest, BrowserSolveResponse,
    BrowserSolver, UnsupportedBrowserSolver,
};
pub use clock::SystemClock;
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
pub use system_theme::DesktopSystemThemeSource;
