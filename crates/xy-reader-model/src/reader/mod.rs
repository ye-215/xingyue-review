mod backup;
mod layout;
mod reader_settings;
mod reading_session;

pub mod ports;

pub use backup::{BackupInfo, BackupManifest, BackupRestoreOutcome, BACKUP_FORMAT_VERSION};
pub use layout::{ChapterLayout, LayoutSpec, PageSpan};
pub use ports::{
    BackupPort, ChapterContentPort, ChapterLayoutPort, ChapterSourceAdapter, ChapterTextFilterPort,
    ContentCacheRepository, DiagnosticSnapshot, DiagnosticsPort, FilteredChapterText,
    ReaderSettingsRepository, ReadingSessionRepository,
};
pub use reader_settings::{
    PageTurnMode, ReaderSettings, ReadingTheme, DEFAULT_FIRST_LINE_INDENT_EM, DEFAULT_FONT_SIZE_PX,
    DEFAULT_LINE_HEIGHT, DEFAULT_PARAGRAPH_SPACING_EM, FONT_FAMILY_DEFAULT, FONT_FAMILY_SERIF,
    MAX_FIRST_LINE_INDENT_EM, MAX_FONT_SIZE_PX, MAX_LINE_HEIGHT, MAX_PARAGRAPH_SPACING_EM,
    MIN_FIRST_LINE_INDENT_EM, MIN_FONT_SIZE_PX, MIN_LINE_HEIGHT, MIN_PARAGRAPH_SPACING_EM,
};
pub use reading_session::{
    DailyReadingTotals, ReadingBookTotal, ReadingHomeView, ReadingSession, ReadingStatsOverview,
    RecentReadingItem, HOME_RECENT_LIMIT,
};
