mod backup;
mod layout;
mod reader_settings;
mod reading_session;
mod render_surface;

pub mod ports;

pub use backup::{BackupInfo, BackupManifest, BackupRestoreOutcome, BACKUP_FORMAT_VERSION};
pub use layout::{ChapterLayout, LayoutSpec, PageSpan};
pub use ports::{
    BackupPort, ChapterContentPort, ChapterLayoutPort, ChapterSourceAdapter, ChapterTextFilterPort,
    ContentCacheRepository, DecodedImage, DiagnosticSnapshot, DiagnosticsPort, FilteredChapterText,
    ImageAssetError, ImageAssetPort, ImageAssetRequest, ReaderSettingsRepository,
    ReadingSessionRepository,
};
pub use reader_settings::{
    normalize_font_family_id, PageTurnMode, ReaderSettings, ReaderViewMode, ReadingTheme,
    ScriptMode, DEFAULT_FIRST_LINE_INDENT_EM, DEFAULT_FONT_SIZE_PX, DEFAULT_HEADING_GAP_EM,
    DEFAULT_LETTER_SPACING_EM, DEFAULT_LINE_HEIGHT, DEFAULT_PARAGRAPH_SPACING_EM,
    FONT_FAMILY_DEFAULT, FONT_FAMILY_LXGW_WENKAI_GB, FONT_FAMILY_LXGW_WENKAI_GB_SCREEN,
    FONT_FAMILY_SERIF, FONT_FAMILY_SOURCE_HAN_SERIF_CN, FONT_FAMILY_SYSTEM_DEFAULT,
    LEGACY_FONT_FAMILY_DEFAULT, LEGACY_FONT_FAMILY_SERIF, MAX_FIRST_LINE_INDENT_EM,
    MAX_FONT_SIZE_PX, MAX_HEADING_GAP_EM, MAX_LETTER_SPACING_EM, MAX_LINE_HEIGHT,
    MAX_PARAGRAPH_SPACING_EM, MIN_FIRST_LINE_INDENT_EM, MIN_FONT_SIZE_PX, MIN_HEADING_GAP_EM,
    MIN_LETTER_SPACING_EM, MIN_LINE_HEIGHT, MIN_PARAGRAPH_SPACING_EM,
};
pub use reading_session::{
    DailyReadingTotals, ReadingBookTotal, ReadingHomeView, ReadingSession, ReadingStatsOverview,
    RecentReadingItem, HOME_RECENT_LIMIT,
};
pub use render_surface::{PageFrame, ReaderSurface};
