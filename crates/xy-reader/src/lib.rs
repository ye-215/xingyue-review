//! 星阅阅读服务（XY-PLAN-004 T18）
//!
//! 把 `xy-local` 章节来源、`xy-text` 排版/分页、`xy-render` 光栅与 `xy-storage` 进度持久化
//! 串成阅读闭环：
//!
//! - [`ReadingService::open_chapter`]：加载章节 → 构建 [`ChapterDoc`] → 排版分页 → 定位起始页；
//! - [`ReadingService::render_page`] / [`ReadingService::stream_chapter`]：按页光栅并输出
//!   [`ReaderEvent`] 事件流（章节打开 → 页面光栅，页图复用 40MiB LRU 缓存）；
//! - [`ProgressManager`]：翻页/切章后 500ms 合并写库；退出、切章、切后台由调用方
//!   [`ReadingService::flush_progress`] / [`ReadingService::shutdown`] 立即 flush；
//! - [`ReaderViewModel`]：给 T19 UI 的纯数据 ViewModel（可序列化）及测试 fixture；
//! - [`LocalBookSource`]：本地 TXT 章节来源与 `books`/`chapters` 入库脚手架；无标题行时以
//!   「正文」单章兜底。
//!
//! 当前范围与限制（与 T15/T17 保持一致）：仅 TXT 本地来源与内存来源；单字体；图片块按
//! 占位框绘制；进度跨端同步（Phase 3）不在此实现，`updated_at` 使用 Unix 毫秒。

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use xy_domain::{Anchor, Book, BookOrigin, Chapter, PageFrame, Progress, XyError};
use xy_reader_local::{decode_text, open_local, LocalDocument, LocalError, LocalOpenOptions};
use xy_reader_render::{cache_key, PageCache, PageRenderer, RenderError, DEFAULT_PAGE_CACHE_BYTES};
use xy_reader_text::{
    Anchor as BlockAnchor, Block, ChapterDoc, LayoutEngine, LayoutError, LayoutResult, RichText,
};
use xy_storage::Storage;

pub use xy_reader_render::RenderTheme;
pub use xy_reader_text::LayoutOptions;

/// 进度写库合并窗口：500ms（XY-SPEC-001 §3）。
pub const PROGRESS_DEBOUNCE: Duration = Duration::from_millis(500);

/// 本地书在 `books` 表中的固定 `source_url` 前缀；`book_url`/`local_path` 存规范化路径。
pub const LOCAL_SOURCE_URL: &str = "local://local";

/// 阅读服务错误。
#[derive(Debug, Error)]
pub enum ReaderError {
    #[error("chapter {idx} out of range (chapter_count={count})")]
    ChapterOutOfRange { idx: usize, count: usize },
    #[error("page {page} out of range (page_count={count})")]
    PageOutOfRange { page: usize, count: usize },
    #[error("no chapter is open")]
    NoChapterOpen,
    #[error("book has no readable chapters")]
    EmptyBook,
    #[error("layout produced no pages")]
    EmptyLayout,
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    #[error("local book error: {0}")]
    Local(#[from] LocalError),
    #[error("layout error: {0}")]
    Layout(#[from] LayoutError),
    #[error("render error: {0}")]
    Render(#[from] RenderError),
    #[error("storage error: {0}")]
    Storage(#[from] XyError),
    #[error("online source error: {0}")]
    Online(String),
}

// ── 章节来源 ─────────────────────────────────────────────────────────────

/// 章节内容来源抽象：本地书、内存测试书或后续在线缓存适配器。
pub trait ChapterSource: Send {
    fn chapter_count(&self) -> usize;
    fn chapter_title(&self, chapter_idx: usize) -> Option<String>;
    fn chapter_text(&self, chapter_idx: usize) -> Result<String, ReaderError>;
}

/// 已打开的本地 TXT 章节来源（TXT 索引由 `xy-local` 提供；0 章时全文单章兜底）。
#[derive(Clone, Debug)]
pub struct LocalBookSource {
    path: PathBuf,
    document: LocalDocument,
    fallback_text: Option<String>,
}

impl LocalBookSource {
    /// 打开本地书；无标题行（0 章）的 TXT 读取全文作为「正文」单章兜底。
    pub fn open(path: impl AsRef<Path>, options: &LocalOpenOptions) -> Result<Self, ReaderError> {
        let path = path.as_ref().to_path_buf();
        let document = open_local(&path, options)?;
        let fallback_text = if document.chapters().is_empty() {
            let bytes = fs::read(&path)?;
            let (text, _) = decode_text(&bytes)?;
            Some(text)
        } else {
            None
        };
        Ok(Self {
            path,
            document,
            fallback_text,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn document(&self) -> &LocalDocument {
        &self.document
    }

    /// 书架显示名（文件名去扩展名；空则「未命名」）。
    pub fn title(&self) -> String {
        self.path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("未命名")
            .to_string()
    }

    /// 构造用于 `xy-storage::Storage::upsert_book` 的本地书行。
    pub fn to_book(&self, now: i64) -> Book {
        let canonical = fs::canonicalize(&self.path).unwrap_or_else(|_| self.path.clone());
        let local_path = canonical.to_string_lossy().into_owned();
        Book {
            id: None,
            source_url: LOCAL_SOURCE_URL.to_string(),
            book_url: local_path.clone(),
            name: self.title(),
            author: "未知作者".to_string(),
            kind: None,
            intro: None,
            cover_path: None,
            toc_url: None,
            latest_chapter_title: self.chapter_title(0),
            word_count: None,
            origin: BookOrigin::Local,
            local_path: Some(local_path),
            local_format: Some(self.document.format().as_str().to_string()),
            group_id: None,
            total_chapters: self.chapter_count() as i64,
            last_refresh: now,
        }
    }

    /// 构造用于 `Storage::replace_chapters` 的章节目录（含 0 章兜底的「正文」）。
    pub fn storage_chapters(&self, book_id: i64) -> Vec<Chapter> {
        (0..self.chapter_count())
            .map(|idx| Chapter {
                book_id,
                idx,
                title: self
                    .chapter_title(idx)
                    .unwrap_or_else(|| format!("第 {} 章", idx + 1)),
                url: format!("local:{idx}"),
                base_url: None,
                is_volume: false,
                is_vip: false,
                cached: false,
            })
            .collect()
    }

    /// 将本书及章节目录写入 SQLite（`books` + `chapters`），返回 `book_id`。
    pub fn register_in_storage(&self, storage: &Storage, now: i64) -> Result<i64, XyError> {
        let book_id = storage.upsert_book(&self.to_book(now))?;
        storage.replace_chapters(book_id, &self.storage_chapters(book_id))?;
        Ok(book_id)
    }
}

impl ChapterSource for LocalBookSource {
    fn chapter_count(&self) -> usize {
        if self.fallback_text.is_some() {
            1
        } else {
            self.document.chapters().len()
        }
    }

    fn chapter_title(&self, chapter_idx: usize) -> Option<String> {
        if self.fallback_text.is_some() {
            return (chapter_idx == 0).then(|| "正文".to_string());
        }
        self.document
            .chapters()
            .get(chapter_idx)
            .map(|c| c.title.clone())
    }

    fn chapter_text(&self, chapter_idx: usize) -> Result<String, ReaderError> {
        let count = self.chapter_count();
        if chapter_idx >= count {
            return Err(ReaderError::ChapterOutOfRange {
                idx: chapter_idx,
                count,
            });
        }
        if let Some(text) = &self.fallback_text {
            return Ok(text.clone());
        }
        Ok(self.document.chapter_text(chapter_idx)?)
    }
}

/// 内存章节（测试、示例与 ViewModel fixture 用）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryChapter {
    pub title: String,
    pub text: String,
}

impl MemoryChapter {
    pub fn new(title: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
        }
    }
}

/// 内存书章节来源。
#[derive(Clone, Debug, Default)]
pub struct MemoryBook {
    pub title: String,
    pub chapters: Vec<MemoryChapter>,
}

impl MemoryBook {
    pub fn new(title: impl Into<String>, chapters: Vec<MemoryChapter>) -> Self {
        Self {
            title: title.into(),
            chapters,
        }
    }

    /// 生成 `chapter_count` 章、每章约 `chars_per_chapter` 字符的长文测试书（用于 20 万字回归）。
    pub fn long(title: impl Into<String>, chapter_count: usize, chars_per_chapter: usize) -> Self {
        let unit = "星阅长文测试：翻页、切章与进度恢复。";
        let unit_chars = unit.chars().count().max(1);
        let repeat = chars_per_chapter.div_ceil(unit_chars);
        let body = unit.repeat(repeat.max(1));
        let chapters = (0..chapter_count)
            .map(|idx| {
                let mut text = String::with_capacity(body.len());
                let prefix = format!("第{}章 长文样本\n", idx + 1);
                text.push_str(&prefix);
                text.push_str(&body);
                MemoryChapter::new(format!("第 {} 章 长文样本", idx + 1), text)
            })
            .collect();
        Self::new(title, chapters)
    }
}

impl ChapterSource for MemoryBook {
    fn chapter_count(&self) -> usize {
        self.chapters.len()
    }

    fn chapter_title(&self, chapter_idx: usize) -> Option<String> {
        self.chapters.get(chapter_idx).map(|c| c.title.clone())
    }

    fn chapter_text(&self, chapter_idx: usize) -> Result<String, ReaderError> {
        self.chapters
            .get(chapter_idx)
            .map(|c| c.text.clone())
            .ok_or(ReaderError::ChapterOutOfRange {
                idx: chapter_idx,
                count: self.chapters.len(),
            })
    }
}

/// 规范化章节正文并构建排版文档：去 `\r`、逐行 trim、忽略空行；首个非空行与章节标题
/// 完全相同时跳过（标题由 UI 单独展示，保证 `char_offset` 只统计规范化正文）。
pub fn chapter_doc_from_text(title: &str, text: &str) -> ChapterDoc {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let title_trim = title.trim();
    let mut blocks = Vec::new();
    let mut first_non_empty_seen = false;
    for raw in normalized.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if !first_non_empty_seen {
            first_non_empty_seen = true;
            if !title_trim.is_empty() && line == title_trim {
                continue;
            }
        }
        blocks.push(Block::Paragraph(RichText::plain(line)));
    }
    ChapterDoc { blocks }
}

// ── 进度存储与节流 ───────────────────────────────────────────────────────

/// 进度持久化抽象（`xy-storage::Storage` 直接实现；测试可用内存实现）。
pub trait ProgressStore: Send {
    fn save_progress(&mut self, progress: &Progress) -> Result<(), XyError>;
    fn load_progress(&mut self, book_id: i64) -> Result<Option<Progress>, XyError>;
}

impl ProgressStore for Storage {
    fn save_progress(&mut self, progress: &Progress) -> Result<(), XyError> {
        Storage::save_progress(self, progress)
    }

    fn load_progress(&mut self, book_id: i64) -> Result<Option<Progress>, XyError> {
        Storage::get_progress(self, book_id)
    }
}

/// 内存进度存储（测试用，保存调用次数用于验证 500ms 合并）。
#[derive(Debug, Default)]
pub struct MemoryProgressStore {
    items: HashMap<i64, Progress>,
    save_calls: usize,
}

impl MemoryProgressStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// 实际调用 `save_progress` 的次数（包含被后写胜出规则忽略的旧时间戳写入）。
    pub fn save_calls(&self) -> usize {
        self.save_calls
    }

    pub fn get(&self, book_id: i64) -> Option<&Progress> {
        self.items.get(&book_id)
    }
}

impl ProgressStore for MemoryProgressStore {
    fn save_progress(&mut self, progress: &Progress) -> Result<(), XyError> {
        self.save_calls += 1;
        let keep_new = self
            .items
            .get(&progress.book_id)
            .map(|old| progress.updated_at >= old.updated_at)
            .unwrap_or(true);
        if keep_new {
            self.items.insert(progress.book_id, progress.clone());
        }
        Ok(())
    }

    fn load_progress(&mut self, book_id: i64) -> Result<Option<Progress>, XyError> {
        Ok(self.items.get(&book_id).cloned())
    }
}

/// 500ms 合并写库调度器：`record` 覆盖待写进度并重置到期时间；`take_due` 只在到期后
/// 取出最新一份；`flush` 立即取出（退出/切章/切后台）。时间源由调用方传入 `Instant`，
/// 便于确定性测试。
#[derive(Clone, Debug)]
pub struct ProgressManager {
    debounce: Duration,
    pending: Option<Progress>,
    due_at: Option<Instant>,
}

impl Default for ProgressManager {
    fn default() -> Self {
        Self::new(PROGRESS_DEBOUNCE)
    }
}

impl ProgressManager {
    pub fn new(debounce: Duration) -> Self {
        Self {
            debounce,
            pending: None,
            due_at: None,
        }
    }

    pub fn debounce(&self) -> Duration {
        self.debounce
    }

    pub fn has_pending(&self) -> bool {
        self.pending.is_some()
    }

    pub fn pending(&self) -> Option<&Progress> {
        self.pending.as_ref()
    }

    /// 记录最新进度；窗口内多次调用只保留最后一份，到期时间按本次记录重置为 `now + debounce`。
    pub fn record(&mut self, progress: Progress, now: Instant) {
        self.pending = Some(progress);
        self.due_at = Some(now + self.debounce);
    }

    /// 到期时取出待写进度；未到期返回 `None` 且保留 pending。
    pub fn take_due(&mut self, now: Instant) -> Option<Progress> {
        let due = self.due_at?;
        if now < due {
            return None;
        }
        self.due_at = None;
        self.pending.take()
    }

    /// 立即取出待写进度（退出/切章/切后台 flush）。
    pub fn flush(&mut self) -> Option<Progress> {
        self.due_at = None;
        self.pending.take()
    }
}

// ── 事件与 ViewModel ─────────────────────────────────────────────────────

/// 章节打开事件：包含分页结果与恢复后的起始位置。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChapterOpened {
    pub chapter_idx: usize,
    pub title: String,
    pub chapter_count: usize,
    pub page: usize,
    pub page_count: usize,
    pub char_count: usize,
    /// 章节级字符锚点（`char_offset` 为规范化正文 0-based Unicode 标量偏移）
    pub anchor: Anchor,
    /// 排版块锚点（`xy-text` 口径，便于诊断）
    pub block_anchor: BlockAnchor,
}

/// 单页光栅完成事件。
#[derive(Clone, Debug)]
pub struct PageRendered {
    pub chapter_idx: usize,
    pub page: usize,
    pub page_count: usize,
    /// 该页起始字符偏移（章节级）
    pub char_offset: usize,
    /// RGBA8 页图
    pub frame: PageFrame,
    /// 是否命中页面缓存
    pub cached: bool,
}

/// 阅读事件流：章节打开 → 页面光栅。
#[derive(Clone, Debug)]
pub enum ReaderEvent {
    ChapterOpened(ChapterOpened),
    PageRendered(PageRendered),
}

/// 给 T19 UI 的纯数据 ViewModel（可序列化，不携带像素缓冲）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReaderViewModel {
    pub book_id: i64,
    pub book_title: String,
    pub chapter_idx: usize,
    pub chapter_title: String,
    pub chapter_count: usize,
    /// 0-based 页码
    pub page: usize,
    pub page_count: usize,
    /// 当前章节级锚点（翻页后为页首偏移；按偏移恢复时保留传入偏移）
    pub anchor: Anchor,
    pub percent: f64,
    pub can_prev_page: bool,
    pub can_next_page: bool,
    pub can_prev_chapter: bool,
    pub can_next_chapter: bool,
    pub page_indicator: String,
    pub chapter_indicator: String,
}

impl ReaderViewModel {
    /// 测试用固定 fixture（覆盖非首页、非首章的翻页/切章按钮状态）。
    pub fn fixture() -> Self {
        Self {
            book_id: 1,
            book_title: "星阅示例书".to_string(),
            chapter_idx: 1,
            chapter_title: "第二章 初入星阅".to_string(),
            chapter_count: 3,
            page: 1,
            page_count: 4,
            anchor: Anchor::new(1, 600),
            percent: 0.45,
            can_prev_page: true,
            can_next_page: true,
            can_prev_chapter: true,
            can_next_chapter: true,
            page_indicator: "2 / 4".to_string(),
            chapter_indicator: "第 2 / 3 章".to_string(),
        }
    }
}

/// 便捷 fixture 函数（与 [`ReaderViewModel::fixture`] 等价）。
pub fn sample_view_model() -> ReaderViewModel {
    ReaderViewModel::fixture()
}

// ── 阅读服务 ─────────────────────────────────────────────────────────────

/// 阅读服务配置。
#[derive(Clone, Debug)]
pub struct ReaderConfig {
    pub book_id: i64,
    pub book_title: String,
    pub device_id: Option<String>,
    pub layout: LayoutOptions,
    pub theme: RenderTheme,
    pub cache_capacity_bytes: usize,
    pub progress_debounce: Duration,
}

impl ReaderConfig {
    pub fn new(book_id: i64, book_title: impl Into<String>) -> Self {
        Self {
            book_id,
            book_title: book_title.into(),
            device_id: None,
            layout: LayoutOptions::default(),
            theme: RenderTheme::paper(),
            cache_capacity_bytes: DEFAULT_PAGE_CACHE_BYTES,
            progress_debounce: PROGRESS_DEBOUNCE,
        }
    }

    pub fn with_device_id(mut self, device_id: impl Into<String>) -> Self {
        self.device_id = Some(device_id.into());
        self
    }

    pub fn with_layout(mut self, layout: LayoutOptions) -> Self {
        self.layout = layout;
        self
    }

    pub fn with_theme(mut self, theme: RenderTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn with_cache_capacity_bytes(mut self, bytes: usize) -> Self {
        self.cache_capacity_bytes = bytes;
        self
    }

    pub fn with_progress_debounce(mut self, debounce: Duration) -> Self {
        self.progress_debounce = debounce;
        self
    }
}

struct ChapterState {
    idx: usize,
    title: String,
    doc: ChapterDoc,
    layout: LayoutResult,
    current_page: usize,
    current_char_offset: usize,
}

/// 书内搜索结果（T29 书内搜索面板使用）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BookSearchHit {
    pub chapter_idx: usize,
    pub chapter_title: String,
    pub char_offset: usize,
    pub snippet: String,
}

/// 阅读/排版服务：章节打开 → 布局 → 分页 → 光栅事件流；进度 500ms 合并 + 立即 flush。
pub struct ReadingService {
    book_id: i64,
    book_title: String,
    device_id: Option<String>,
    source: Box<dyn ChapterSource>,
    engine: LayoutEngine,
    renderer: PageRenderer,
    options: LayoutOptions,
    theme: RenderTheme,
    cache: PageCache,
    state: Option<ChapterState>,
    progress: ProgressManager,
    store: Box<dyn ProgressStore>,
}

impl ReadingService {
    pub fn new(
        font_data: &[u8],
        source: Box<dyn ChapterSource>,
        config: ReaderConfig,
        store: Box<dyn ProgressStore>,
    ) -> Result<Self, ReaderError> {
        config.layout.validate()?;
        let engine = LayoutEngine::new(font_data)?;
        let renderer = PageRenderer::new(font_data)?;
        Ok(Self {
            book_id: config.book_id,
            book_title: config.book_title,
            device_id: config.device_id,
            source,
            engine,
            renderer,
            options: config.layout,
            theme: config.theme,
            cache: PageCache::new(config.cache_capacity_bytes),
            state: None,
            progress: ProgressManager::new(config.progress_debounce),
            store,
        })
    }

    pub fn book_id(&self) -> i64 {
        self.book_id
    }

    pub fn book_title(&self) -> &str {
        &self.book_title
    }

    pub fn chapter_count(&self) -> usize {
        self.source.chapter_count()
    }

    pub fn cache_len(&self) -> usize {
        self.cache.len()
    }

    pub fn cache_used_bytes(&self) -> usize {
        self.cache.used_bytes()
    }

    pub fn cache_capacity_bytes(&self) -> usize {
        self.cache.capacity_bytes()
    }

    pub fn has_pending_progress(&self) -> bool {
        self.progress.has_pending()
    }

    /// 修改排版参数并即时重排当前章节，尽量保持当前阅读字符偏移不变。
    pub fn set_layout_options(
        &mut self,
        options: LayoutOptions,
    ) -> Result<Option<ChapterOpened>, ReaderError> {
        options.validate()?;
        let current = self.state.as_ref().map(|s| (s.idx, s.current_char_offset));
        self.options = options;
        match current {
            Some((idx, offset)) => self.open_chapter(idx, offset).map(Some),
            None => Ok(None),
        }
    }

    /// 书内搜索：按章节顺序扫描规范化正文，返回可点击的命中列表。
    pub fn search_book(
        &self,
        query: &str,
        max_chapters: usize,
        max_results: usize,
    ) -> Result<Vec<BookSearchHit>, ReaderError> {
        let q = query.trim();
        if q.is_empty() || max_results == 0 {
            return Ok(Vec::new());
        }
        let total = self.source.chapter_count();
        let limit = if max_chapters == 0 {
            total
        } else {
            total.min(max_chapters)
        };
        let mut out = Vec::new();
        for idx in 0..limit {
            if out.len() >= max_results {
                break;
            }
            let title = self
                .source
                .chapter_title(idx)
                .unwrap_or_else(|| format!("第 {} 章", idx + 1));
            let text = self.source.chapter_text(idx)?;
            let doc = chapter_doc_from_text(&title, &text);
            let plain = doc.plain_text();
            if let Some(byte_pos) = plain.find(q) {
                let char_offset = plain[..byte_pos].chars().count();
                let start = plain[..byte_pos]
                    .char_indices()
                    .rev()
                    .nth(24.min(plain[..byte_pos].chars().count().saturating_sub(1)))
                    .map(|(i, _)| i)
                    .unwrap_or(byte_pos);
                let end_byte = byte_pos + q.len();
                let end = plain[end_byte..]
                    .char_indices()
                    .nth(40)
                    .map(|(i, _)| end_byte + i)
                    .unwrap_or(plain.len());
                let mut snippet = plain[start..end].replace('\n', " ");
                if start > 0 {
                    snippet = format!("…{snippet}");
                }
                if end < plain.len() {
                    snippet.push('…');
                }
                out.push(BookSearchHit {
                    chapter_idx: idx,
                    chapter_title: title,
                    char_offset,
                    snippet,
                });
            }
        }
        Ok(out)
    }

    pub fn set_theme(&mut self, theme: RenderTheme) {
        self.theme = theme;
    }

    /// 打开章节：加载正文 → 构建文档 → 排版分页 → 按 `char_offset` 定位起始页。
    ///
    /// 切章前会立即 flush 上一章尚未写库的进度。
    pub fn open_chapter(
        &mut self,
        chapter_idx: usize,
        char_offset: usize,
    ) -> Result<ChapterOpened, ReaderError> {
        let chapter_count = self.source.chapter_count();
        if chapter_count == 0 {
            return Err(ReaderError::EmptyBook);
        }
        if chapter_idx >= chapter_count {
            return Err(ReaderError::ChapterOutOfRange {
                idx: chapter_idx,
                count: chapter_count,
            });
        }

        // 切章立即 flush 上一章进度。
        let _ = self.flush_progress()?;

        let title = self
            .source
            .chapter_title(chapter_idx)
            .unwrap_or_else(|| format!("第 {} 章", chapter_idx + 1));
        let text = self.source.chapter_text(chapter_idx)?;
        let doc = chapter_doc_from_text(&title, &text);
        let layout = self.engine.try_layout(&doc, &self.options)?;
        if layout.page_count() == 0 {
            return Err(ReaderError::EmptyLayout);
        }
        let char_count = doc.char_len();
        let requested = char_offset.min(char_count);
        let location = layout
            .locate_char_offset(&doc, requested)
            .ok_or(ReaderError::EmptyLayout)?;
        let page = location.page.min(layout.page_count() - 1);
        let anchor = Anchor::new(chapter_idx, location.chapter_char_offset);
        let block_anchor = location.anchor;

        self.state = Some(ChapterState {
            idx: chapter_idx,
            title: title.clone(),
            doc,
            layout,
            current_page: page,
            current_char_offset: location.chapter_char_offset,
        });
        self.record_current_position(Instant::now());

        Ok(ChapterOpened {
            chapter_idx,
            title,
            chapter_count,
            page,
            page_count: self
                .state
                .as_ref()
                .map(|s| s.layout.page_count())
                .unwrap_or(1),
            char_count,
            anchor,
            block_anchor,
        })
    }

    /// 读取已保存进度并从该书上次位置恢复；无进度时从第 1 章开头开始。
    pub fn open_resumed(&mut self) -> Result<ChapterOpened, ReaderError> {
        let saved = self.load_saved_progress()?;
        let chapter_count = self.source.chapter_count();
        if chapter_count == 0 {
            return Err(ReaderError::EmptyBook);
        }
        let (chapter_idx, char_offset) = match saved {
            Some(p) => (
                p.anchor.chapter_idx.min(chapter_count - 1),
                p.anchor.char_offset,
            ),
            None => (0, 0),
        };
        self.open_chapter(chapter_idx, char_offset)
    }

    /// 从进度存储读取本书进度（不改变当前打开的章节）。
    pub fn load_saved_progress(&mut self) -> Result<Option<Progress>, ReaderError> {
        Ok(self.store.load_progress(self.book_id)?)
    }

    /// 光栅指定页；命中缓存时不重复渲染，返回页图与 `cached` 标记。
    pub fn render_page(&mut self, page: usize) -> Result<PageRendered, ReaderError> {
        let state = self.state.as_ref().ok_or(ReaderError::NoChapterOpen)?;
        let page_count = state.layout.page_count();
        if page >= page_count {
            return Err(ReaderError::PageOutOfRange {
                page,
                count: page_count,
            });
        }
        let scene = state
            .layout
            .scenes
            .get(page)
            .ok_or(ReaderError::EmptyLayout)?;
        let key = cache_key(scene, &self.theme);
        let theme = self.theme;
        let cached = self.cache.get(key).is_some();
        let frame = {
            let cache = &mut self.cache;
            let renderer = &mut self.renderer;
            cache
                .get_or_render(key, || renderer.render_scene(scene, &theme))?
                .into_frame()
        };
        Ok(PageRendered {
            chapter_idx: state.idx,
            page,
            page_count,
            char_offset: page_start_char_offset(state, page),
            frame,
            cached,
        })
    }

    /// 章节打开 → 布局 → 分页 → 光栅事件流：先发 `ChapterOpened`，再从恢复页起逐页发
    /// `PageRendered`。`max_pages = None` 渲染到章末；`Some(n)` 最多渲染 n 页。
    pub fn stream_chapter(
        &mut self,
        chapter_idx: usize,
        char_offset: usize,
        max_pages: Option<usize>,
        sink: &mut dyn FnMut(ReaderEvent),
    ) -> Result<ChapterOpened, ReaderError> {
        let opened = self.open_chapter(chapter_idx, char_offset)?;
        sink(ReaderEvent::ChapterOpened(opened.clone()));
        let remaining = opened.page_count.saturating_sub(opened.page);
        let to_render = max_pages.map(|n| n.min(remaining)).unwrap_or(remaining);
        for page in opened.page..opened.page + to_render {
            let rendered = self.render_page(page)?;
            sink(ReaderEvent::PageRendered(rendered));
        }
        Ok(opened)
    }

    /// 跳到指定页（0-based），更新当前锚点并按 500ms 窗口记录进度；返回最新 ViewModel。
    pub fn go_to_page(&mut self, page: usize) -> Result<ReaderViewModel, ReaderError> {
        let page_count = {
            let state = self.state.as_ref().ok_or(ReaderError::NoChapterOpen)?;
            state.layout.page_count()
        };
        if page >= page_count {
            return Err(ReaderError::PageOutOfRange {
                page,
                count: page_count,
            });
        }
        {
            let state = self.state.as_mut().ok_or(ReaderError::NoChapterOpen)?;
            state.current_page = page;
            state.current_char_offset = page_start_char_offset(state, page);
        }
        self.record_current_position(Instant::now());
        self.view_model().ok_or(ReaderError::NoChapterOpen)
    }

    /// 下一页；已在末页时返回 `None`（不跨章，由调用方决定是否 `open_chapter(idx+1, 0)`）。
    pub fn next_page(&mut self) -> Result<Option<ReaderViewModel>, ReaderError> {
        let (page, page_count) = {
            let state = self.state.as_ref().ok_or(ReaderError::NoChapterOpen)?;
            (state.current_page, state.layout.page_count())
        };
        if page + 1 >= page_count {
            return Ok(None);
        }
        self.go_to_page(page + 1).map(Some)
    }

    /// 上一页；已在首页时返回 `None`。
    pub fn prev_page(&mut self) -> Result<Option<ReaderViewModel>, ReaderError> {
        let page = {
            let state = self.state.as_ref().ok_or(ReaderError::NoChapterOpen)?;
            state.current_page
        };
        if page == 0 {
            return Ok(None);
        }
        self.go_to_page(page - 1).map(Some)
    }

    /// 当前 ViewModel（纯数据，可序列化）。
    pub fn view_model(&self) -> Option<ReaderViewModel> {
        let state = self.state.as_ref()?;
        let chapter_count = self.source.chapter_count();
        let percent = self.percent_for(state);
        Some(ReaderViewModel {
            book_id: self.book_id,
            book_title: self.book_title.clone(),
            chapter_idx: state.idx,
            chapter_title: state.title.clone(),
            chapter_count,
            page: state.current_page,
            page_count: state.layout.page_count(),
            anchor: Anchor::new(state.idx, state.current_char_offset),
            percent,
            can_prev_page: state.current_page > 0,
            can_next_page: state.current_page + 1 < state.layout.page_count(),
            can_prev_chapter: state.idx > 0,
            can_next_chapter: state.idx + 1 < chapter_count,
            page_indicator: format!("{} / {}", state.current_page + 1, state.layout.page_count()),
            chapter_indicator: format!("第 {} / {} 章", state.idx + 1, chapter_count.max(1)),
        })
    }

    /// 检查 500ms 合并窗口是否到期（系统时钟）；到期则写库并返回写入的进度。
    pub fn tick_progress(&mut self) -> Result<Option<Progress>, ReaderError> {
        self.tick_progress_at(Instant::now())
    }

    /// 同 [`Self::tick_progress`]，使用注入的 `now` 便于确定性测试。
    pub fn tick_progress_at(&mut self, now: Instant) -> Result<Option<Progress>, ReaderError> {
        if let Some(progress) = self.progress.take_due(now) {
            self.store.save_progress(&progress)?;
            Ok(Some(progress))
        } else {
            Ok(None)
        }
    }

    /// 立即写库（退出、切后台、切章 flush）；无待写进度时返回 `None`。
    pub fn flush_progress(&mut self) -> Result<Option<Progress>, ReaderError> {
        if let Some(progress) = self.progress.flush() {
            self.store.save_progress(&progress)?;
            Ok(Some(progress))
        } else {
            Ok(None)
        }
    }

    /// 退出阅读：立即 flush 待写进度并释放服务。
    pub fn shutdown(mut self) -> Result<Option<Progress>, ReaderError> {
        self.flush_progress()
    }

    fn percent_for(&self, state: &ChapterState) -> f64 {
        let chapter_count = self.source.chapter_count().max(1) as f64;
        let chapter_len = state.doc.char_len();
        let chapter_fraction = if chapter_len == 0 {
            0.0
        } else {
            // 进度按“已读完当前页”计算：当前页末尾 = 下一页起点；末页 = 章末。
            // 这样最后一页显示 100%，而不是停在页首偏移（约 86%）。
            let page_end = state
                .layout
                .pages
                .get(state.current_page + 1)
                .and_then(|p| state.doc.char_offset_for_anchor(p.first))
                .unwrap_or(chapter_len);
            (page_end.min(chapter_len) as f64 / chapter_len as f64).clamp(0.0, 1.0)
        };
        ((state.idx as f64 + chapter_fraction) / chapter_count).clamp(0.0, 1.0)
    }

    fn record_current_position(&mut self, now: Instant) {
        let Some(state) = self.state.as_ref() else {
            return;
        };
        let progress = Progress {
            book_id: self.book_id,
            anchor: Anchor::new(state.idx, state.current_char_offset),
            chapter_title: Some(state.title.clone()),
            percent: self.percent_for(state),
            updated_at: now_unix_ms(),
            device_id: self.device_id.clone(),
        };
        self.progress.record(progress, now);
    }
}

impl Drop for ReadingService {
    /// 兜底：若调用方忘记显式 `shutdown`/`flush_progress`，退出作用域时尽力写回待写进度
    ///（写库错误无法在 Drop 中上报，正常退出路径应使用 [`ReadingService::shutdown`]）。
    fn drop(&mut self) {
        let _ = self.flush_progress();
    }
}

fn page_start_char_offset(state: &ChapterState, page: usize) -> usize {
    state
        .layout
        .pages
        .get(page)
        .and_then(|p| state.doc.char_offset_for_anchor(p.first))
        .unwrap_or(0)
}

fn now_unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
