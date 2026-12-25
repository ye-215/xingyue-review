//! App Host 组装层：把 Platform、Data、Core、Feature 串起来供 UI 消费。
//!
//! UI 只通过 Feature 访问业务用例；数据库连接、仓储组装与示例数据初始化都收口在本层。

use std::path::Path;
use std::sync::Arc;

use xy_reader_core::{Clock, LocalDateProvider, SettingsRepository};
pub use xy_reader_data::{ChapterSourceAdapter, DataError};
use xy_reader_feature::{
    AppearanceFeature, BookDetailFeature, BookImportFeature, BookSearchFeature, BookSourceFeature,
    BookSwitchFeature, BookSwitchState, BookmarkFeature, BookshelfFeature, DictionaryFeature,
    ExploreFeature, HomeFeature, MaintenanceFeature, ReaderFeature, ReaderSettingsFeature,
    RuleFeature, SubscriptionFeature,
};
use xy_reader_platform::{EdgeInsets, LayoutOptions, SqliteReaderStore};

mod bootstrap;
mod chapter_router;
mod composite_discovery;
mod dictionary_router;
pub mod engine_adapters;
mod engine_backend;
mod error;
mod feed_router;
mod native_source;

pub use engine_backend::EngineBackend;
pub use error::HostError;

/// 开发/测试夹具开关；默认关闭，生产启动不得自动写示例数据。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HostFixtureOptions {
    /// 开启后，Host 首次装配空库可写入一次「星阅示例源」；删除后不复活。
    pub seed_sample_source: bool,
}

pub struct ReaderSliceHost {
    pub(crate) store: Arc<SqliteReaderStore>,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) local_date: Arc<dyn LocalDateProvider>,
    pub(crate) app_settings_repo: Arc<dyn SettingsRepository>,
    bookshelf: BookshelfFeature,
    reader: ReaderFeature,
    home: HomeFeature,
    bookmarks: BookmarkFeature,
    book_switch: BookSwitchFeature,
    dictionary: DictionaryFeature,
    settings: ReaderSettingsFeature,
    appearance: AppearanceFeature,
    maintenance: MaintenanceFeature,
    sources: BookSourceFeature,
    rules: RuleFeature,
    search: BookSearchFeature,
    detail: BookDetailFeature,
    import: BookImportFeature,
    subscription: SubscriptionFeature,
    explore: ExploreFeature,
    fixture_options: HostFixtureOptions,
    app_version: String,
    #[cfg(feature = "test-support")]
    pub(crate) fail_summary_rebuild: std::sync::atomic::AtomicBool,
}

impl ReaderSliceHost {
    pub fn open(
        db_path: impl AsRef<Path>,
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
    ) -> Result<Self, HostError> {
        bootstrap::assemble_from_path(
            db_path.as_ref(),
            cache_dir.as_ref(),
            source,
            device_id.into(),
            None,
        )
    }

    pub fn open_with_layout_options(
        db_path: impl AsRef<Path>,
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
        layout_options: LayoutOptions,
    ) -> Result<Self, HostError> {
        bootstrap::assemble_from_path(
            db_path.as_ref(),
            cache_dir.as_ref(),
            source,
            device_id.into(),
            Some(layout_options),
        )
    }

    /// 以数值视口尺寸打开 Host（平台 Shell 不接触排版类型，由 Host 构造 LayoutOptions）。
    pub fn open_with_viewport(
        db_path: impl AsRef<Path>,
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
        viewport_width: f32,
        viewport_height: f32,
    ) -> Result<Self, HostError> {
        let layout_options = LayoutOptions {
            viewport: (viewport_width.max(1.0), viewport_height.max(1.0)),
            margins: EdgeInsets {
                top: 16.0,
                right: 24.0,
                bottom: 16.0,
                left: 24.0,
            },
            font_size_px: 17.0,
            line_height: 1.6,
            ..LayoutOptions::default()
        };
        Self::open_with_layout_options(db_path, cache_dir, source, device_id, layout_options)
    }

    pub fn open_in_memory(
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
    ) -> Result<Self, HostError> {
        bootstrap::assemble_in_memory(cache_dir.as_ref(), source, device_id.into())
    }

    /// 以显式在线引擎后端打开文件 Host：默认 `Native`；传 `Legacy` 用于回退演练。
    pub fn open_with_engine_backend(
        db_path: impl AsRef<Path>,
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
        backend: EngineBackend,
    ) -> Result<Self, HostError> {
        bootstrap::assemble_from_path_with_backend(
            db_path.as_ref(),
            cache_dir.as_ref(),
            source,
            device_id.into(),
            None,
            HostFixtureOptions::default(),
            backend,
        )
    }

    /// 以显式在线引擎后端打开内存 Host（回退演练/对比测试用）。
    pub fn open_in_memory_with_engine_backend(
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
        backend: EngineBackend,
    ) -> Result<Self, HostError> {
        bootstrap::assemble_in_memory_with_backend(
            cache_dir.as_ref(),
            source,
            device_id.into(),
            backend,
        )
    }

    /// 带显式夹具选项打开内存 Host；仅供测试/开发验收，默认选项不写示例数据。
    pub fn open_in_memory_with_fixture_options(
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
        fixture_options: HostFixtureOptions,
    ) -> Result<Self, HostError> {
        bootstrap::assemble_in_memory_with_fixture_options(
            cache_dir.as_ref(),
            source,
            device_id.into(),
            fixture_options,
        )
    }

    /// 以显式时钟、本地日期端口与夹具选项打开内存 Host；仅供测试注入确定性时间。
    #[doc(hidden)]
    pub fn open_in_memory_with_time(
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
        clock: Arc<dyn Clock>,
        local_date: Arc<dyn LocalDateProvider>,
        fixture_options: HostFixtureOptions,
    ) -> Result<Self, HostError> {
        bootstrap::assemble_in_memory_with_time(
            cache_dir.as_ref(),
            source,
            device_id.into(),
            fixture_options,
            clock,
            local_date,
        )
    }

    /// 带显式夹具选项与视口打开文件 Host。
    pub fn open_with_viewport_and_fixture_options(
        db_path: impl AsRef<Path>,
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
        viewport_width: f32,
        viewport_height: f32,
        fixture_options: HostFixtureOptions,
    ) -> Result<Self, HostError> {
        let layout_options = LayoutOptions {
            viewport: (viewport_width.max(1.0), viewport_height.max(1.0)),
            margins: EdgeInsets {
                top: 16.0,
                right: 24.0,
                bottom: 16.0,
                left: 24.0,
            },
            font_size_px: 17.0,
            line_height: 1.6,
            ..LayoutOptions::default()
        };
        bootstrap::assemble_from_path_with_fixture_options(
            db_path.as_ref(),
            cache_dir.as_ref(),
            source,
            device_id.into(),
            Some(layout_options),
            fixture_options,
        )
    }

    /// 统一时间来源；UI 不自行读取系统时钟。
    pub fn now_ms(&self) -> i64 {
        self.clock.now_ms()
    }

    /// 仅集成测试通过 `test-support` feature 访问底层 Store 进行持久化断言。
    #[cfg(feature = "test-support")]
    #[doc(hidden)]
    pub fn store(&self) -> &Arc<SqliteReaderStore> {
        &self.store
    }

    pub fn bookshelf(&self) -> &BookshelfFeature {
        &self.bookshelf
    }

    pub fn bookshelf_mut(&mut self) -> &mut BookshelfFeature {
        &mut self.bookshelf
    }

    pub fn reader(&self) -> &ReaderFeature {
        &self.reader
    }

    pub fn reader_mut(&mut self) -> &mut ReaderFeature {
        &mut self.reader
    }

    pub fn bookmarks(&self) -> &BookmarkFeature {
        &self.bookmarks
    }

    pub fn bookmarks_mut(&mut self) -> &mut BookmarkFeature {
        &mut self.bookmarks
    }

    pub fn home(&self) -> &HomeFeature {
        &self.home
    }

    pub fn home_mut(&mut self) -> &mut HomeFeature {
        &mut self.home
    }

    /// 书架入口换源：先按 book_id 加载候选（保留该书的进度与书签由 SwitchBookSource 负责）。
    pub fn shelf_book_switch_candidates(&mut self, book_id: &str) -> BookSwitchState {
        self.book_switch_mut().load_candidates(book_id)
    }

    /// 书架入口确认换源：校验当前候选上下文属于 book_id 后再执行 SwitchBookSource。
    pub fn shelf_book_switch_to(
        &mut self,
        book_id: &str,
        detail_key: &str,
        now_ms: i64,
    ) -> Result<xy_reader_core::SwitchBookSourceResult, xy_reader_core::ReadingError> {
        if self.book_switch.book_id() != Some(book_id) {
            let snapshot = self.book_switch_mut().load_candidates(book_id);
            if let Some(error) = snapshot.error {
                return Err(xy_reader_core::ReadingError::InvalidInput(error));
            }
        }
        self.book_switch_mut().switch_to(detail_key, now_ms)
    }

    pub fn book_switch(&self) -> &BookSwitchFeature {
        &self.book_switch
    }

    pub fn book_switch_mut(&mut self) -> &mut BookSwitchFeature {
        &mut self.book_switch
    }

    pub fn dictionary(&self) -> &DictionaryFeature {
        &self.dictionary
    }

    pub fn dictionary_mut(&mut self) -> &mut DictionaryFeature {
        &mut self.dictionary
    }

    pub fn settings(&self) -> &ReaderSettingsFeature {
        &self.settings
    }

    pub fn settings_mut(&mut self) -> &mut ReaderSettingsFeature {
        &mut self.settings
    }

    pub fn appearance(&self) -> &AppearanceFeature {
        &self.appearance
    }

    pub fn appearance_mut(&mut self) -> &mut AppearanceFeature {
        &mut self.appearance
    }

    pub fn maintenance(&self) -> &MaintenanceFeature {
        &self.maintenance
    }

    pub fn maintenance_mut(&mut self) -> &mut MaintenanceFeature {
        &mut self.maintenance
    }

    /// 应用版本：由最终应用注入（未注入时退回 Host crate 版本），用于备份 manifest 与诊断报告。
    pub fn with_app_version(mut self, app_version: impl Into<String>) -> Self {
        let version = app_version.into();
        if !version.trim().is_empty() {
            self.app_version = version;
        }
        self
    }

    pub fn app_version(&self) -> &str {
        &self.app_version
    }

    /// 测试注入汇总重建失败，用于锁定偏移标记失败保留与下次重试。
    #[cfg(feature = "test-support")]
    #[doc(hidden)]
    pub fn set_summary_rebuild_failure(&self, fail: bool) {
        self.fail_summary_rebuild
            .store(fail, std::sync::atomic::Ordering::SeqCst);
    }

    /// 测试注入推荐发现端口（用于锁定刷新失败保旧、同名源按 source_key 独立筛选）。
    #[cfg(feature = "test-support")]
    #[doc(hidden)]
    pub fn replace_home_discovery(
        &mut self,
        discovery: Arc<dyn xy_reader_core::BookDiscoveryPort>,
    ) {
        self.home
            .replace_search(xy_reader_core::SearchBooks::new(discovery));
    }

    /// 平台窗口尺寸变化后同步阅读排版视口；重排保持当前字符偏移。
    pub fn update_reader_viewport(&mut self, width: f32, height: f32) -> bool {
        self.reader.apply_viewport(width, height)
    }

    /// 设置保存成功后调用：把最新配置送入阅读状态机并按当前字符偏移重排。
    pub fn sync_reader_settings(&mut self) -> bool {
        self.reader.apply_settings(self.settings.current().clone())
    }

    /// 备份恢复后重新加载持久化设置；返回是否已成功应用到阅读状态机。
    pub fn refresh_after_restore(&mut self) -> bool {
        // 恢复备份可能带回旧的本地日期偏移标记：先按当前 provider 校验/重算汇总。
        let summary_ok = match self.ensure_local_date_summaries() {
            Ok(_) => true,
            Err(error) => {
                eprintln!("恢复备份后按本地日期重算阅读汇总失败：{error}");
                false
            }
        };
        let appearance_ok = self.appearance.load().is_ok();
        if self.settings.load().is_err() {
            return false;
        }
        self.sync_reader_settings() && appearance_ok && summary_ok
    }

    /// 按当前本地时区偏移校验 `reading_daily_stats` 归属：标记缺失或不一致时全量重算所有设备，
    /// 成功后写入当前偏移；失败保留旧标记并在下次调用重试。返回是否执行了重算。
    pub fn ensure_local_date_summaries(&self) -> Result<bool, HostError> {
        let current_offset = self.local_date.current_offset_minutes();
        let stored = self
            .app_settings_repo
            .load_stats_local_date_offset_min()
            .ok()
            .flatten();
        if stored == Some(current_offset) {
            return Ok(false);
        }
        #[cfg(feature = "test-support")]
        if self
            .fail_summary_rebuild
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Err(HostError::Settings("simulated rebuild failure".into()));
        }
        self.store.rebuild_all_summaries()?;
        self.app_settings_repo
            .save_stats_local_date_offset_min(current_offset)
            .map_err(|error| HostError::Settings(error.to_string()))?;
        Ok(true)
    }

    pub fn sources(&self) -> &BookSourceFeature {
        &self.sources
    }

    pub fn sources_mut(&mut self) -> &mut BookSourceFeature {
        &mut self.sources
    }

    pub fn rules(&self) -> &RuleFeature {
        &self.rules
    }

    pub fn rules_mut(&mut self) -> &mut RuleFeature {
        &mut self.rules
    }

    pub fn search(&self) -> &BookSearchFeature {
        &self.search
    }

    pub fn search_mut(&mut self) -> &mut BookSearchFeature {
        &mut self.search
    }

    pub fn detail(&self) -> &BookDetailFeature {
        &self.detail
    }

    pub fn detail_mut(&mut self) -> &mut BookDetailFeature {
        &mut self.detail
    }

    pub fn import(&self) -> &BookImportFeature {
        &self.import
    }

    pub fn import_mut(&mut self) -> &mut BookImportFeature {
        &mut self.import
    }

    pub fn subscription(&self) -> &SubscriptionFeature {
        &self.subscription
    }

    pub fn subscription_mut(&mut self) -> &mut SubscriptionFeature {
        &mut self.subscription
    }

    pub fn explore(&self) -> &ExploreFeature {
        &self.explore
    }

    pub fn explore_mut(&mut self) -> &mut ExploreFeature {
        &mut self.explore
    }

    pub fn fixture_options(&self) -> HostFixtureOptions {
        self.fixture_options
    }
}
