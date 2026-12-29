use super::anchor_support::{merge_warnings, new_chapter_task};
pub use super::anchor_support::{ReaderChapterOutcome, ReaderChapterTask};
use super::state::{ReaderState, ReaderStatus};
#[path = "feature_spread.rs"]
mod feature_spread;
use crate::cache::ChapterCacheService;
use crate::{
    new_entity_id, safe_error_text as se, Book, Chapter, ChapterContent, ChapterLayout,
    ContentCacheRepository, LoadChapter, ReaderSettings, ReadingAnchor, ReadingError,
    ReadingSession, ReadingStart, RecordReadingSession, ResumeReading, SaveProgressCommand,
    SaveProgressOutcome, SaveReadingProgress,
};
use std::sync::Arc;
pub enum ReaderOpenAction {
    Completed(ReaderStatus),
    Load(ReaderChapterTask),
}
#[path = "cache_hook.rs"]
mod cache_hook;
#[derive(Debug, Clone)]
struct SessionStart {
    started_at: i64,
    book_id: String,
    book_key: String,
    book_name: String,
    book_author: String,
    chapter_index: Option<i64>,
    start_offset: i64,
}
/// 阅读状态机（VS-01）：
///
/// - 切章：先加载成功再提交，失败保留原章节与旧进度；
/// - 保存：失败只记录错误，不破坏已保存的旧进度。
pub struct ReaderFeature {
    resume: ResumeReading,
    pub(super) load_chapter: LoadChapter,
    save_progress: SaveReadingProgress,
    content_cache: Arc<dyn ContentCacheRepository>,
    device_id: String,
    pub(super) settings: ReaderSettings,
    status: ReaderStatus,
    pub(super) book: Option<Book>,
    pub(super) chapters: Vec<Chapter>,
    pub(super) chapter: Option<Chapter>,
    content: Option<ChapterContent>,
    layout: Option<ChapterLayout>,
    pub(super) offset: i64,
    page: usize,
    last_error: Option<String>,
    last_save: Option<SaveProgressOutcome>,
    last_save_error: Option<String>,
    filter_warning: Option<String>,
    session_recorder: Option<RecordReadingSession>,
    cache_service: Option<Arc<ChapterCacheService>>,
    session_start: Option<SessionStart>,
}

impl ReaderFeature {
    pub fn new(
        resume: ResumeReading,
        load_chapter: LoadChapter,
        save_progress: SaveReadingProgress,
        content_cache: Arc<dyn ContentCacheRepository>,
        device_id: impl Into<String>,
    ) -> Self {
        Self {
            resume,
            load_chapter,
            save_progress,
            content_cache,
            device_id: device_id.into(),
            settings: ReaderSettings::default(),
            status: ReaderStatus::Idle,
            book: None,
            chapters: Vec::new(),
            chapter: None,
            content: None,
            layout: None,
            offset: 0,
            page: 0,
            last_error: None,
            last_save: None,
            last_save_error: None,
            filter_warning: None,
            session_recorder: None,
            session_start: None,
            cache_service: None,
        }
    }

    /// 注入 P1 会话记录用例；未注入时阅读主链路不产生统计副作用。
    pub fn with_session_recorder(mut self, recorder: RecordReadingSession) -> Self {
        self.session_recorder = Some(recorder);
        self
    }

    /// 注入自动缓存调度服务；未注入时不触发后台预取。
    pub fn with_cache_scheduler(mut self, service: Arc<ChapterCacheService>) -> Self {
        self.cache_service = Some(service);
        self
    }

    /// 开始一次阅读会话（打开书籍后由宿主/UI 传入统一时钟）。
    pub fn begin_session(&mut self, now_ms: i64) {
        let Some(book) = self.book.as_ref() else {
            return;
        };
        let book_id = book.id.clone();
        if self
            .session_start
            .as_ref()
            .map(|start| start.book_id == book_id)
            .unwrap_or(false)
        {
            return;
        }
        if self.session_start.is_some() {
            if let Err(error) = self.finish_session(now_ms) {
                // 上一段会话记录失败不阻断打开新书/新章节，但必须把错误暴露给阅读状态。
                self.last_error = Some(se(&error, "结束阅读会话失败，请稍后重试"));
            }
        }
        let Some(book) = self.book.as_ref() else {
            return;
        };
        self.session_start = Some(SessionStart {
            started_at: now_ms,
            book_id: book.id.clone(),
            book_key: format!("{}::{}", book.source_key, book.book_url),
            book_name: book.name.clone(),
            book_author: book.author.clone(),
            chapter_index: self.chapter.as_ref().map(|chapter| chapter.chapter_index),
            start_offset: self.offset,
        });
    }

    /// 结束并记录一次阅读会话；失败不清空已保存进度，只返回错误供上层提示。
    pub fn finish_session(&mut self, now_ms: i64) -> Result<Option<ReadingSession>, ReadingError> {
        let Some(start) = self.session_start.take() else {
            return Ok(None);
        };
        let Some(recorder) = self.session_recorder.as_ref() else {
            return Ok(None);
        };
        let end_at = now_ms.max(start.started_at);
        let current_chapter = self.chapter.as_ref().map(|chapter| chapter.chapter_index);
        let word_count = if current_chapter == start.chapter_index {
            (self.offset - start.start_offset).max(0)
        } else {
            self.content
                .as_ref()
                .map(|content| content.text.chars().count() as i64)
                .unwrap_or(0)
        };
        let session = ReadingSession {
            id: new_entity_id(),
            device_id: self.device_id.clone(),
            book_id: Some(start.book_id),
            book_key: start.book_key,
            book_name: start.book_name,
            book_author: start.book_author,
            chapter_index: start.chapter_index,
            start_at: start.started_at,
            end_at,
            word_count,
            created_at: now_ms,
        };
        recorder.execute(&session)?;
        Ok(Some(session))
    }

    pub fn status(&self) -> &ReaderStatus {
        &self.status
    }

    pub fn settings(&self) -> &ReaderSettings {
        &self.settings
    }

    pub fn book(&self) -> Option<&Book> {
        self.book.as_ref()
    }

    pub fn chapters(&self) -> &[Chapter] {
        &self.chapters
    }

    pub fn chapter(&self) -> Option<&Chapter> {
        self.chapter.as_ref()
    }

    pub fn content(&self) -> Option<&ChapterContent> {
        self.content.as_ref()
    }

    pub fn offset(&self) -> i64 {
        self.offset
    }

    pub fn layout(&self) -> Option<&ChapterLayout> {
        self.layout.as_ref()
    }

    pub fn page(&self) -> usize {
        self.page
    }

    pub fn page_count(&self) -> usize {
        self.layout
            .as_ref()
            .map(ChapterLayout::page_count)
            .unwrap_or(0)
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn last_save(&self) -> Option<SaveProgressOutcome> {
        self.last_save
    }

    pub fn last_save_error(&self) -> Option<&str> {
        self.last_save_error.as_deref()
    }

    /// 生成只读 UI 快照：当前页文本由排版页范围与正文字符偏移切片得到。
    pub fn snapshot(&self) -> ReaderState {
        let page_text =
            super::paging::page_text(self.content.as_ref(), self.layout.as_ref(), self.page);
        let chapter_index = self.current_chapter_index();
        let page_count = self.page_count();
        ReaderState {
            status: self.status.clone(),
            book_title: self.book.as_ref().map(|book| book.name.clone()),
            chapter_title: self.chapter.as_ref().map(|chapter| chapter.title.clone()),
            chapter_index,
            page: self.page,
            page_count,
            page_text,
            offset: self.offset,
            can_previous_page: self.page > 0,
            can_next_page: page_count > 0 && self.page + 1 < page_count,
            can_previous_chapter: chapter_index
                .and_then(|index| {
                    super::reapply::readable_index(&self.chapters, index.saturating_sub(1), false)
                })
                .is_some(),
            can_next_chapter: chapter_index
                .and_then(|index| super::reapply::readable_index(&self.chapters, index + 1, true))
                .is_some(),
            last_save: self.last_save,
            error: self
                .last_save_error
                .clone()
                .or_else(|| self.last_error.clone()),
            filter_warning: self.filter_warning.clone(),
        }
    }

    /// 清章节正文缓存；不触碰书架、目录与进度，也不丢失当前内存正文。
    pub fn clear_chapter_cache(&mut self) -> Result<(), ReadingError> {
        self.content_cache.clear_chapter_cache()
    }

    pub(super) fn make_chapter_task(
        &self,
        book: Book,
        chapter: Chapter,
        requested_offset: i64,
    ) -> ReaderChapterTask {
        self.make_chapter_task_with_anchor(book, chapter, requested_offset, None)
    }

    pub(super) fn make_chapter_task_with_anchor(
        &self,
        book: Book,
        chapter: Chapter,
        requested_offset: i64,
        anchor_excerpt: Option<String>,
    ) -> ReaderChapterTask {
        new_chapter_task(self, book, chapter, requested_offset, anchor_excerpt)
    }

    fn reflow_loaded(
        &self,
        chapter: &Chapter,
        content: &ChapterContent,
        requested_offset: i64,
    ) -> Result<crate::LoadChapterResult, ReadingError> {
        let spec = self.settings.layout_spec();
        self.load_chapter
            .reflow(chapter, content, requested_offset, &spec)
    }

    /// 目标章节定位：先按章节序号字段匹配，再按目录下标兜底（与书签跳转一致）。
    pub(super) fn select_chapter_index(chapters: &[Chapter], chapter_index: i64) -> Option<usize> {
        super::reapply::select_chapter_index(chapters, chapter_index)
    }

    /// 平台视口变化后重排当前章节：保持字符偏移不变，失败保留旧布局并暴露错误。
    /// 只对内存中已加载正文重排，不触发网络补拉；无正文时仅记录视口待重试。
    pub fn apply_viewport(&mut self, width: f32, height: f32) -> bool {
        if let Err(error) = self.load_chapter.update_viewport(width, height) {
            self.last_error = Some(se(&error, "更新阅读视口失败，请稍后重试"));
            return false;
        }
        let Some(chapter) = self.chapter.clone() else {
            return true;
        };
        let Some(content) = self.content.clone() else {
            return true;
        };
        let requested = self.offset;
        match self.reflow_loaded(&chapter, &content, requested) {
            Ok(loaded) => {
                self.chapter = Some(loaded.chapter);
                self.content = Some(loaded.content);
                self.offset = loaded.offset;
                self.page = loaded.page;
                self.layout = Some(loaded.layout);
                self.last_error = None;
                true
            }
            Err(error) => {
                self.last_error = Some(se(&error, "更新阅读视口失败，请稍后重试"));
                false
            }
        }
    }

    /// 应用 E1 阅读设置并重排当前章节：保持字符偏移不变，排版失败则回滚旧设置。
    /// 只对内存中已加载正文重排，不触发网络补拉；无正文时仅保存设置待后续重试。
    pub fn apply_settings(&mut self, settings: ReaderSettings) -> bool {
        let previous = std::mem::replace(&mut self.settings, settings.sanitized());
        let Some(chapter) = self.chapter.clone() else {
            return true;
        };
        let Some(content) = self.content.clone() else {
            return true;
        };
        let requested = self.offset;
        match self.reflow_loaded(&chapter, &content, requested) {
            Ok(loaded) => {
                self.chapter = Some(loaded.chapter);
                self.content = Some(loaded.content);
                self.offset = loaded.offset;
                self.page = loaded.page;
                self.layout = Some(loaded.layout);
                self.last_error = None;
                true
            }
            Err(error) => {
                self.settings = previous;
                self.last_error = Some(se(&error, "应用阅读设置失败，请稍后重试"));
                false
            }
        }
    }

    /// 打开书籍并恢复续读位置（同步兼容入口：prepare + run + finish）。
    pub fn open(&mut self, book_id: &str) -> ReaderStatus {
        match self.begin_open(book_id) {
            ReaderOpenAction::Completed(status) => status,
            ReaderOpenAction::Load(task) => {
                let outcome = task.run();
                self.finish_open(outcome)
            }
        }
    }

    /// 进入 Loading 并返回后台章节任务；恢复续读（ResumeReading）仍为本地读库。
    pub fn begin_open(&mut self, book_id: &str) -> ReaderOpenAction {
        self.begin_open_inner(book_id, None)
    }

    /// 打开书籍并直接定位指定章节/偏移（书签/目录），避免无意义的“先读续读章再切章”。
    pub fn begin_open_at(
        &mut self,
        book_id: &str,
        chapter_index: i64,
        chapter_offset: i64,
    ) -> ReaderOpenAction {
        self.begin_open_inner(book_id, Some((chapter_index, chapter_offset, None)))
    }

    pub(super) fn begin_open_inner(
        &mut self,
        book_id: &str,
        target: Option<(i64, i64, Option<String>)>,
    ) -> ReaderOpenAction {
        self.status = ReaderStatus::Loading;
        self.last_error = None;
        self.last_save = None;
        self.last_save_error = None;
        self.filter_warning = None;

        let start = match self.resume.execute(book_id) {
            Ok(start) => start,
            Err(error) => {
                self.book = None;
                self.chapters.clear();
                self.chapter = None;
                self.content = None;
                self.layout = None;
                self.offset = 0;
                self.page = 0;
                self.last_error = Some(se(&error, "打开书籍失败，请稍后重试"));
                self.status = ReaderStatus::Error;
                return ReaderOpenAction::Completed(self.status.clone());
            }
        };

        match start {
            ReadingStart::EmptyBook { book } => {
                self.book = Some(book);
                self.chapters.clear();
                self.chapter = None;
                self.content = None;
                self.layout = None;
                self.offset = 0;
                self.page = 0;
                self.status = ReaderStatus::Empty;
                ReaderOpenAction::Completed(self.status.clone())
            }
            ReadingStart::Ready {
                book,
                chapters,
                chapter,
                anchor,
            } => {
                let excerpt = target.as_ref().and_then(|(_, _, excerpt)| excerpt.clone());
                let (target_chapter, requested_offset) = super::reapply::resolve_open_chapter(
                    &chapters,
                    target.map(|(chapter_index, offset, _)| (chapter_index, offset)),
                    &chapter,
                    anchor.chapter_offset.max(0),
                );
                self.book = Some(book.clone());
                self.chapters = chapters;
                self.chapter = Some(target_chapter.clone());
                self.content = None;
                self.layout = None;
                self.offset = requested_offset;
                self.page = 0;
                let task = self.make_chapter_task_with_anchor(
                    book,
                    target_chapter,
                    requested_offset,
                    excerpt,
                );
                ReaderOpenAction::Load(task)
            }
        }
    }

    /// 提交后台打开结果：成功进入 Ready；失败进入 Error 并保留目标章节供重试。
    pub fn finish_open(&mut self, outcome: ReaderChapterOutcome) -> ReaderStatus {
        match outcome.result {
            Ok(loaded) => {
                let warning =
                    merge_warnings(loaded.anchor_warning.clone(), loaded.filter_warning.clone());
                self.chapter = Some(loaded.chapter);
                self.content = Some(loaded.content);
                self.offset = loaded.offset;
                self.page = loaded.page;
                self.layout = Some(loaded.layout);
                self.filter_warning = warning;
                self.last_error = None;
                self.status = ReaderStatus::Ready;
                self.trigger_auto_cache();
            }
            Err(error) => {
                self.chapter = Some(outcome.chapter);
                self.content = None;
                self.layout = None;
                self.offset = outcome.requested_offset.max(0);
                self.page = 0;
                self.filter_warning = None;
                self.last_error = Some(se(&error, "打开章节失败，请稍后重试"));
                self.status = ReaderStatus::Error;
            }
        }
        self.status.clone()
    }

    /// 打开书籍并跳转到指定章节/字符偏移；用于外部书签/目录入口（同步兼容）。
    pub fn open_at(
        &mut self,
        book_id: &str,
        chapter_index: i64,
        chapter_offset: i64,
    ) -> ReaderStatus {
        match self.begin_open_at(book_id, chapter_index, chapter_offset) {
            ReaderOpenAction::Completed(status) => status,
            ReaderOpenAction::Load(task) => {
                let outcome = task.run();
                self.finish_open(outcome)
            }
        }
    }

    /// 已在阅读页内的同书目录/书签跳转：保留当前页面直到目标章加载成功，失败不改当前章。
    pub fn begin_jump_in_book(
        &mut self,
        chapter_index: i64,
        chapter_offset: i64,
    ) -> Option<ReaderChapterTask> {
        self.begin_jump_in_book_with_excerpt(chapter_index, chapter_offset, None)
    }

    /// 只重新拉取当前章节正文（例如失败重试），不改变章节或进度语义。
    /// 始终用目录原始章节作为过滤输入，避免标题净化结果导致作用域漂移（GAP-030）。
    pub fn begin_retry_current(&mut self) -> Option<ReaderChapterTask> {
        let chapter = self.current_catalog_chapter()?;
        let book = self.book.clone()?;
        Some(self.make_chapter_task_force(book, chapter, self.offset))
    }

    pub fn retry_current(&mut self) -> bool {
        match self.begin_retry_current() {
            Some(task) => {
                let outcome = task.run();
                self.finish_chapter_load(outcome)
            }
            None => false,
        }
    }

    /// 提交章节切换/书签跳转/重试结果：成功替换当前章节；失败保留旧正文与进度。
    pub fn finish_chapter_load(&mut self, outcome: ReaderChapterOutcome) -> bool {
        match outcome.result {
            Ok(loaded) => {
                let warning =
                    merge_warnings(loaded.anchor_warning.clone(), loaded.filter_warning.clone());
                self.chapter = Some(loaded.chapter);
                self.content = Some(loaded.content);
                self.offset = loaded.offset;
                self.page = loaded.page;
                self.layout = Some(loaded.layout);
                self.filter_warning = warning;
                self.last_error = None;
                self.status = ReaderStatus::Ready;
                self.trigger_auto_cache();
                true
            }
            Err(error) => {
                self.last_error = Some(se(&error, "加载章节失败，请稍后重试"));
                false
            }
        }
    }

    /// 更新章内字符偏移（页面/滚动定位的运行时结果），并 clamp 到正文长度。
    pub fn set_offset(&mut self, offset: i64) {
        let max = self
            .content
            .as_ref()
            .map(ChapterContent::char_len)
            .unwrap_or(0) as i64;
        self.offset = offset.clamp(0, max);
        self.page = self
            .layout
            .as_ref()
            .map(|layout| layout.page_for_offset(self.offset))
            .unwrap_or(0);
        self.trigger_auto_cache();
    }

    /// 翻到下一页；页码只存在于运行时，持久化仍只保存字符偏移。
    pub fn next_page(&mut self) -> bool {
        let Some(layout) = self.layout.as_ref() else {
            return false;
        };
        let next = self.page + 1;
        let Some(span) = layout.page_span(next) else {
            return false;
        };
        self.page = next;
        self.offset = span.start_offset;
        self.trigger_auto_cache();
        true
    }

    pub fn previous_page(&mut self) -> bool {
        if self.page == 0 {
            return false;
        }
        let Some(layout) = self.layout.as_ref() else {
            return false;
        };
        let previous = self.page - 1;
        let Some(span) = layout.page_span(previous) else {
            return false;
        };
        self.page = previous;
        self.offset = span.start_offset;
        self.trigger_auto_cache();
        true
    }

    pub fn begin_switch_chapter_index(&mut self, index: usize) -> Option<ReaderChapterTask> {
        let index = super::reapply::readable_index(&self.chapters, index, true)?;
        let target = self.chapters.get(index)?.clone();
        let book = self.book.clone()?;
        Some(self.make_chapter_task(book, target, 0))
    }

    pub fn current_chapter_index(&self) -> Option<usize> {
        let current = self.chapter.as_ref()?;
        self.chapters
            .iter()
            .position(|chapter| chapter.id == current.id)
    }

    pub fn begin_next_chapter(&mut self) -> Option<ReaderChapterTask> {
        let index = self.current_chapter_index()?;
        let next = super::reapply::readable_index(&self.chapters, index + 1, true)?;
        self.begin_switch_chapter_index(next)
    }

    pub fn begin_previous_chapter(&mut self) -> Option<ReaderChapterTask> {
        let index = self.current_chapter_index()?;
        let prev = super::reapply::readable_index(&self.chapters, index.saturating_sub(1), false)?;
        (prev < index)
            .then(|| self.begin_switch_chapter_index(prev))
            .flatten()
    }

    pub fn next_chapter(&mut self) -> bool {
        match self.begin_next_chapter() {
            Some(task) => {
                let outcome = task.run();
                self.finish_chapter_load(outcome)
            }
            None => false,
        }
    }

    pub fn previous_chapter(&mut self) -> bool {
        match self.begin_previous_chapter() {
            Some(task) => {
                let outcome = task.run();
                self.finish_chapter_load(outcome)
            }
            None => false,
        }
    }

    /// 保存当前续读进度。失败时返回错误并保留旧保存结果；由宿主决定是否重试。
    pub fn save_progress(&mut self, now_ms: i64) -> Result<SaveProgressOutcome, ReadingError> {
        let book = self
            .book
            .as_ref()
            .ok_or_else(|| ReadingError::BookNotFound("<none>".into()))?
            .clone();
        let chapter = self
            .chapter
            .as_ref()
            .ok_or_else(|| ReadingError::EmptyBook(book.id.clone()))?
            .clone();

        if self.content.is_none() {
            return Err(ReadingError::ContentUnavailable(
                "chapter content is not loaded".into(),
            ));
        }

        let anchor = ReadingAnchor::from_chapter(&chapter, self.offset);
        let command = SaveProgressCommand {
            book_id: book.id,
            anchor,
            chapter_title: chapter.title,
            device_id: self.device_id.clone(),
            now_ms,
        };

        match self.save_progress.execute(command) {
            Ok(outcome) => {
                self.last_save = Some(outcome);
                self.last_save_error = None;
                Ok(outcome)
            }
            Err(error) => {
                self.last_save_error = Some(se(&error, "保存阅读进度失败，请稍后重试"));
                Err(error)
            }
        }
    }
    /// 宿主进入后台/退出时调用；保存进度并结束当前阅读会话。
    /// 进度保存与会话记录都执行，任一失败都返回错误（进度失败优先返回）。
    pub fn on_app_background(&mut self, now_ms: i64) -> Result<SaveProgressOutcome, ReadingError> {
        let outcome = self.save_progress(now_ms);
        let session_result = self.finish_session(now_ms);
        match (outcome, session_result) {
            (Ok(outcome), Ok(_)) => Ok(outcome),
            (Ok(_), Err(error)) => {
                self.last_error = Some(se(&error, "结束阅读会话失败，请稍后重试"));
                Err(error)
            }
            (Err(error), Err(session_error)) => {
                eprintln!("结束阅读会话同时失败：{session_error}");
                Err(error)
            }
            (Err(error), Ok(_)) => Err(error),
        }
    }
}
