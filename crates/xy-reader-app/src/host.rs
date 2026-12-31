//! App Host 组装层：把 Platform、Data、Core、Feature 串起来供 UI 消费。
//!
//! UI 只通过 Feature 访问业务用例；数据库连接、仓储组装与示例数据初始化都收口在本层。

//! 应用门面（XY-PLAN-014 M5-2）：壳层通过 `ReaderSliceHost` 驱动 Feature 状态机。
//!
//! 数据库连接、仓储与引擎适配器由壳层/平台组合根经 `ReaderAppParts` 注入；本层不依赖实现 crate。

use std::sync::Arc;

use crate::assemble::ReaderAppParts;
use crate::{
    AppearanceFeature, BookDetailFeature, BookImportFeature, BookRepository, BookSearchFeature,
    BookSourceFeature, BookSwitchFeature, BookSwitchState, BookmarkFeature, BookshelfFeature,
    Chapter, ChapterCacheExists, ChapterRepository, Clock, DataError, DictionaryFeature,
    ExploreFeature, HomeFeature, HostError, LocalDateProvider, MaintenanceFeature,
    NetworkSettingsFeature, ReaderFeature, ReaderSettingsFeature, ReadingError, RuleFeature,
    SettingsRepository, SubscriptionFeature,
};

/// 开发/测试夹具开关；默认关闭，生产启动不得自动写示例数据。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HostFixtureOptions {
    /// 开启后，Host 首次装配空库可写入一次「星阅示例源」；删除后不复活。
    pub seed_sample_source: bool,
}

/// 汇总重建端口：由组合根注入平台/存储实现，应用层只依赖该端口。
pub trait SummaryMaintenance: Send + Sync {
    fn rebuild_all_summaries(&self) -> Result<(), DataError>;
}

pub struct ReaderSliceHost {
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) local_date: Arc<dyn LocalDateProvider>,
    pub(crate) app_settings_repo: Arc<dyn SettingsRepository>,
    pub(crate) books: Arc<dyn BookRepository>,
    pub(crate) chapters: Arc<dyn ChapterRepository>,
    pub(crate) summary: Arc<dyn SummaryMaintenance>,
    pub(crate) cache_registry: Arc<dyn crate::CacheRepository>,
    pub(crate) bookshelf: BookshelfFeature,
    pub(crate) reader: ReaderFeature,
    pub(crate) home: HomeFeature,
    pub(crate) bookmarks: BookmarkFeature,
    pub(crate) book_switch: BookSwitchFeature,
    pub(crate) dictionary: DictionaryFeature,
    pub(crate) settings: ReaderSettingsFeature,
    pub(crate) appearance: AppearanceFeature,
    pub(crate) network: NetworkSettingsFeature,
    pub(crate) cache_settings: crate::CacheSettingsFeature,
    pub(crate) maintenance: MaintenanceFeature,
    pub(crate) chapter_cache_exists: ChapterCacheExists,
    pub(crate) cache_service: Arc<crate::cache::ChapterCacheService>,
    pub(crate) sources: BookSourceFeature,
    pub(crate) source_check: crate::SourceCheckFeature,
    pub(crate) rules: RuleFeature,
    pub(crate) search: BookSearchFeature,
    pub(crate) detail: BookDetailFeature,
    pub(crate) import: BookImportFeature,
    pub(crate) subscription: SubscriptionFeature,
    pub(crate) explore: ExploreFeature,
    pub(crate) fixture_options: HostFixtureOptions,
    pub(crate) app_version: String,
    #[cfg(feature = "test-support")]
    pub(crate) fail_summary_rebuild: std::sync::atomic::AtomicBool,
    #[cfg(feature = "test-support")]
    pub(crate) test_store: Option<Arc<xy_reader_store::SqliteReaderStore>>,
}

impl ReaderSliceHost {
    /// 由壳层/平台组合根注入全部端口后构造应用门面。
    pub fn from_parts(parts: ReaderAppParts) -> Self {
        crate::assemble::assemble(parts)
    }
    pub fn image_cache_registry(&self) -> Arc<dyn crate::CacheRepository> {
        self.cache_registry.clone()
    }

    pub fn record_image_cache(
        &self,
        cache_key: &str,
        relative_path: &str,
        byte_size: u64,
    ) -> Result<(), ReadingError> {
        self.cache_registry.record_image_cache(
            cache_key,
            relative_path,
            byte_size,
            self.clock.now_ms(),
        )
    }

    /// 统一时间来源；UI 不自行读取系统时钟。
    pub fn now_ms(&self) -> i64 {
        self.clock.now_ms()
    }

    /// 仅集成测试通过 `test-support` feature 访问底层 Store 进行持久化断言。
    #[cfg(feature = "test-support")]
    #[doc(hidden)]
    pub fn store(&self) -> &Arc<xy_reader_store::SqliteReaderStore> {
        self.test_store
            .as_ref()
            .expect("test-support ReaderSliceHost 必须由 test_support bootstrap 构造")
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
    ) -> Result<crate::SwitchBookSourceResult, crate::ReadingError> {
        if self.book_switch.book_id() != Some(book_id) {
            let snapshot = self.book_switch_mut().load_candidates(book_id);
            if let Some(error) = snapshot.error {
                return Err(crate::ReadingError::InvalidInput(error));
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

    pub fn network_settings(&self) -> &NetworkSettingsFeature {
        &self.network
    }

    pub fn network_settings_mut(&mut self) -> &mut NetworkSettingsFeature {
        &mut self.network
    }

    pub fn maintenance(&self) -> &MaintenanceFeature {
        &self.maintenance
    }

    pub fn maintenance_mut(&mut self) -> &mut MaintenanceFeature {
        &mut self.maintenance
    }

    /// 校验当前章节缓存是否仍存在（GAP-068）；只读，不影响阅读进度或缓存内容。
    pub fn chapter_cached(&self, book_id: &str, chapter_id: &str) -> Result<bool, ReadingError> {
        self.chapter_cache_exists.execute(book_id, chapter_id)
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
    pub fn replace_home_discovery(&mut self, discovery: Arc<dyn crate::BookDiscoveryPort>) {
        self.home.replace_search(crate::SearchBooks::new(discovery));
    }

    /// 平台窗口尺寸变化后同步阅读排版视口；重排保持当前字符偏移。
    pub fn update_reader_viewport(&mut self, width: f32, height: f32) -> bool {
        self.reader.apply_viewport(width, height)
    }

    /// 设置保存成功后调用：把最新配置送入阅读状态机并按当前字符偏移重排。
    ///
    /// 重排成功才推进设置状态机的已应用快照；重排失败时把设置 `current` 与仓储
    /// 一起回滚到最后一次成功应用的配置，保证内存、数据库与 Reader 排版一致。
    pub fn sync_reader_settings(&mut self) -> bool {
        let candidate = self.settings.current().clone();
        if self.reader.apply_settings(candidate) {
            self.settings.mark_applied();
            return true;
        }
        if let Err(error) = self.settings.rollback_after_failed_apply() {
            // 回滚保存失败已在 SettingsFeature.last_error 保留明确原因，这里补充日志便于诊断。
            eprintln!("回滚阅读设置持久化失败：{error}");
        }
        false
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
        self.summary.rebuild_all_summaries()?;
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

    /// 本地示例书：仅在书架为空时写入，供桌面壳首次启动可直接验收阅读链路。
    pub fn ensure_sample_book(&mut self) -> Result<(), HostError> {
        if !self.books.list_bookshelf()?.is_empty() {
            return Ok(());
        }
        let now = self.clock.now_ms();
        let mut book = crate::Book::new(
            "星阅示例书",
            "星阅",
            "sample",
            "本地示例",
            "sample://xingyue",
            "sample://xingyue/toc",
            now,
        );
        let titles = ["第一章 初见星阅", "第二章 翻页与续读", "第三章 回到书架"];
        let chapters: Vec<Chapter> = titles
            .iter()
            .enumerate()
            .map(|(index, title)| {
                Chapter::new(
                    book.id.clone(),
                    index as i64,
                    format!("sample://ch/{index}"),
                    *title,
                )
            })
            .collect();
        book.total_chapter_count = chapters.len() as i64;
        book.latest_chapter_title = chapters.last().map(|chapter| chapter.title.clone());
        self.books.upsert_book(&book)?;
        self.chapters.replace_chapters(&book.id, &chapters)?;
        Ok(())
    }
}
