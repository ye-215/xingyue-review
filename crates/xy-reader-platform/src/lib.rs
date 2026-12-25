//! Platform 层：实现 Data 层声明的数据源、文件与排版端口。
//!
//! 目录按技术能力划分：clock / blob / layout / database；
//! 数据库迁移脚本独立存放，mapper 与各域 Store 实现分文件维护。

mod backup;
mod blob;
mod clock;
mod database;
mod diagnostics;
mod layout;
mod local;
mod local_date;
pub mod source_bridge;
pub mod system_theme;

pub use backup::FileBackupArchive;
pub use blob::FileBlobStore;
pub use clock::SystemClock;
pub use database::SqliteReaderStore;
pub use diagnostics::DiagnosticService;
pub use layout::TextChapterLayout;
pub use local::{LocalTxtFileSource, LocalTxtParser};
pub use local_date::DefaultLocalDateProvider;
pub use system_theme::DesktopSystemThemeSource;
pub use xy_text::{EdgeInsets, LayoutOptions};
