//! 平台字体注册表、下载管理与系统默认字体解析（XY-PLAN-015 Phase 3）。

mod download;
mod import;
mod manager;
mod picker;
mod spec;
mod state;
mod system;

pub use download::FontDownloadTransport;
pub use manager::{
    FontError, FontManager, MAX_IMPORT_FONT_BYTES, MAX_IMPORT_FONT_COUNT, MAX_IMPORT_TOTAL_BYTES,
};
pub use picker::pick_font_file;
pub use spec::{
    builtin_license_text, official_builtin_specs, BuiltinFontSpec, FontEntry, FontStatus,
};
pub use state::ImportedFont;
pub use system::resolve_system_default_font;
