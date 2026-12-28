use crate::{
    AddSubscriptionSource, LayoutSpec, ListSubscriptionArticles, ListSubscriptionSources,
    LoadSubscriptionArticle, ReadingError, RefreshSubscription, SaveArticleProgress,
    SaveArticleProgressCommand, SubscriptionKind, SubscriptionRefreshOutcome,
    SubscriptionSourceDraft, SubscriptionSourceWriteOutcome,
};

/// 后台订阅刷新任务：网络抓取与写库都在后台线程完成。
pub struct SubscriptionRefreshTask {
    refresh_subscription: RefreshSubscription,
    source_id: String,
    now_ms: i64,
}

impl SubscriptionRefreshTask {
    pub fn source_id(&self) -> &str {
        &self.source_id
    }

    pub fn run(self) -> Result<SubscriptionRefreshOutcome, ReadingError> {
        self.refresh_subscription
            .execute(&self.source_id, self.now_ms)
    }
}

use super::state::{SubscriptionArticlesState, SubscriptionReaderState, SubscriptionSourcesState};

pub struct SubscriptionFeature {
    list_sources: ListSubscriptionSources,
    add_source: AddSubscriptionSource,
    refresh_subscription: RefreshSubscription,
    list_articles: ListSubscriptionArticles,
    load_article: LoadSubscriptionArticle,
    save_progress: SaveArticleProgress,
    sources_state: SubscriptionSourcesState,
    articles_state: SubscriptionArticlesState,
    reader_state: SubscriptionReaderState,
    active_source_id: Option<String>,
}

impl SubscriptionFeature {
    pub fn new(
        list_sources: ListSubscriptionSources,
        add_source: AddSubscriptionSource,
        refresh_subscription: RefreshSubscription,
        list_articles: ListSubscriptionArticles,
        load_article: LoadSubscriptionArticle,
        save_progress: SaveArticleProgress,
    ) -> Self {
        Self {
            list_sources,
            add_source,
            refresh_subscription,
            list_articles,
            load_article,
            save_progress,
            sources_state: SubscriptionSourcesState::Idle,
            articles_state: SubscriptionArticlesState::Idle,
            reader_state: SubscriptionReaderState::Idle,
            active_source_id: None,
        }
    }

    pub fn sources_state(&self) -> &SubscriptionSourcesState {
        &self.sources_state
    }

    pub fn articles_state(&self) -> &SubscriptionArticlesState {
        &self.articles_state
    }

    pub fn reader_state(&self) -> &SubscriptionReaderState {
        &self.reader_state
    }

    pub fn active_source_id(&self) -> Option<&str> {
        self.active_source_id.as_deref()
    }

    pub fn load_sources(&mut self) -> &SubscriptionSourcesState {
        self.sources_state = SubscriptionSourcesState::Loading;
        match self.list_sources.execute() {
            Ok(sources) if sources.is_empty() => {
                self.sources_state = SubscriptionSourcesState::Empty
            }
            Ok(sources) => self.sources_state = SubscriptionSourcesState::Ready(sources),
            Err(error) => {
                self.sources_state = SubscriptionSourcesState::Error(crate::safe_error_text(
                    &error,
                    "加载订阅源失败，请稍后重试",
                ))
            }
        }
        &self.sources_state
    }

    pub fn add_source(
        &mut self,
        draft: &SubscriptionSourceDraft,
        now_ms: i64,
    ) -> Result<SubscriptionSourceWriteOutcome, String> {
        let outcome = self
            .add_source
            .execute(draft, now_ms)
            .map_err(|error| crate::safe_error_text(&error, "添加订阅源失败，请稍后重试"))?;
        // 重新加载失败会写入 sources_state=Error，由界面展示，不覆盖已成功的添加结果。
        self.load_sources();
        Ok(outcome)
    }

    pub fn prepare_refresh_source(
        &mut self,
        source_id: &str,
        now_ms: i64,
    ) -> SubscriptionRefreshTask {
        SubscriptionRefreshTask {
            refresh_subscription: self.refresh_subscription.clone(),
            source_id: source_id.to_string(),
            now_ms,
        }
    }

    pub fn apply_refresh_source_result(
        &mut self,
        source_id: &str,
        result: Result<SubscriptionRefreshOutcome, ReadingError>,
    ) -> Result<SubscriptionRefreshOutcome, String> {
        let result =
            result.map_err(|error| crate::safe_error_text(&error, "刷新订阅失败，请稍后重试"));
        self.load_sources();
        if result.is_ok() && self.active_source_id.as_deref() == Some(source_id) {
            // 加载失败会写入 articles_state=Error，由界面展示。
            self.load_articles(source_id);
        }
        result
    }

    pub fn refresh_source(
        &mut self,
        source_id: &str,
        now_ms: i64,
    ) -> Result<SubscriptionRefreshOutcome, String> {
        let task = self.prepare_refresh_source(source_id, now_ms);
        let result = task.run();
        self.apply_refresh_source_result(source_id, result)
    }

    pub fn load_articles(&mut self, source_id: &str) -> &SubscriptionArticlesState {
        self.active_source_id = Some(source_id.to_string());
        self.articles_state = SubscriptionArticlesState::Loading;
        match self.list_articles.execute(source_id) {
            Ok(articles) if articles.is_empty() => {
                self.articles_state = SubscriptionArticlesState::Empty {
                    source_id: source_id.to_string(),
                }
            }
            Ok(articles) => {
                self.articles_state = SubscriptionArticlesState::Ready {
                    source_id: source_id.to_string(),
                    articles,
                }
            }
            Err(error) => {
                self.articles_state = SubscriptionArticlesState::Error(crate::safe_error_text(
                    &error,
                    "加载订阅文章失败，请稍后重试",
                ))
            }
        }
        &self.articles_state
    }

    pub fn open_article(
        &mut self,
        article_id: &str,
        spec: &LayoutSpec,
    ) -> &SubscriptionReaderState {
        self.reader_state = SubscriptionReaderState::Loading;
        match self.load_article.execute(article_id, None, spec) {
            Ok(view) if view.article.content_type == SubscriptionKind::Article => {
                self.reader_state = SubscriptionReaderState::ArticleReady(view);
            }
            Ok(view) => {
                self.reader_state = SubscriptionReaderState::MediaReady {
                    source_name: view.source_name,
                    progress: view.article.read_progress,
                    is_read: view.article.is_read,
                    content_text: view.content_text,
                    article: view.article,
                };
            }
            Err(error) => {
                self.reader_state = SubscriptionReaderState::Error(crate::safe_error_text(
                    &error,
                    "打开订阅内容失败，请稍后重试",
                ))
            }
        }
        &self.reader_state
    }

    pub fn next_article_page(&mut self, now_ms: i64) -> bool {
        let (article_id, next_page, next_offset, is_read) = match &self.reader_state {
            SubscriptionReaderState::ArticleReady(view) => {
                let page_count = view.layout.page_count();
                if view.page + 1 >= page_count {
                    return false;
                }
                let next_page = view.page + 1;
                let Some(span) = view.layout.page_span(next_page) else {
                    return false;
                };
                (
                    view.article.id.clone(),
                    next_page,
                    span.start_offset,
                    next_page + 1 == page_count,
                )
            }
            _ => return false,
        };
        if self
            .save_progress
            .execute(&SaveArticleProgressCommand {
                article_id,
                progress: next_offset,
                is_read,
                now_ms,
            })
            .is_err()
        {
            return false;
        }
        if let SubscriptionReaderState::ArticleReady(view) = &mut self.reader_state {
            let was_read = view.article.is_read;
            view.page = next_page;
            view.offset = next_offset;
            // 已读文章保存进度不回退（与 Store SQL MAX 语义保持一致，GAP-073）。
            view.article.read_progress = if was_read {
                view.article.read_progress.max(next_offset)
            } else {
                next_offset
            };
            view.article.is_read = was_read || is_read;
        }
        true
    }

    pub fn prev_article_page(&mut self, now_ms: i64) -> bool {
        let (article_id, prev_page, prev_offset, is_read) = match &self.reader_state {
            SubscriptionReaderState::ArticleReady(view) => {
                if view.page == 0 {
                    return false;
                }
                let prev_page = view.page - 1;
                let Some(span) = view.layout.page_span(prev_page) else {
                    return false;
                };
                (
                    view.article.id.clone(),
                    prev_page,
                    span.start_offset,
                    view.article.is_read,
                )
            }
            _ => return false,
        };
        if self
            .save_progress
            .execute(&SaveArticleProgressCommand {
                article_id,
                progress: prev_offset,
                is_read,
                now_ms,
            })
            .is_err()
        {
            return false;
        }
        if let SubscriptionReaderState::ArticleReady(view) = &mut self.reader_state {
            let was_read = view.article.is_read;
            view.page = prev_page;
            view.offset = prev_offset;
            view.article.read_progress = if was_read {
                view.article.read_progress.max(prev_offset)
            } else {
                prev_offset
            };
        }
        true
    }

    pub fn save_article_progress_now(&mut self, now_ms: i64) -> bool {
        let (article_id, progress, is_read) = match &self.reader_state {
            SubscriptionReaderState::ArticleReady(view) => {
                (view.article.id.clone(), view.offset, view.article.is_read)
            }
            _ => return false,
        };
        if self
            .save_progress
            .execute(&SaveArticleProgressCommand {
                article_id,
                progress,
                is_read,
                now_ms,
            })
            .is_err()
        {
            return false;
        }
        if let SubscriptionReaderState::ArticleReady(view) = &mut self.reader_state {
            if view.article.is_read {
                view.article.read_progress = view.article.read_progress.max(progress);
            } else {
                view.article.read_progress = progress;
            }
        }
        true
    }

    /// 显式把当前文章标记为已读：保留当前阅读偏移，成功后才更新状态（GAP-013）。
    pub fn mark_article_read_now(&mut self, now_ms: i64) -> bool {
        let (article_id, progress) = match &self.reader_state {
            SubscriptionReaderState::ArticleReady(view) => (view.article.id.clone(), view.offset),
            _ => return false,
        };
        if self
            .save_progress
            .execute(&SaveArticleProgressCommand {
                article_id,
                progress,
                is_read: true,
                now_ms,
            })
            .is_err()
        {
            return false;
        }
        if let SubscriptionReaderState::ArticleReady(view) = &mut self.reader_state {
            if view.article.is_read {
                view.article.read_progress = view.article.read_progress.max(progress);
            } else {
                view.article.read_progress = progress;
            }
            view.article.is_read = true;
        }
        true
    }

    pub fn save_media_progress(&mut self, progress: i64, is_read: bool, now_ms: i64) -> bool {
        let (article_id, normalized_progress, normalized_read) = match &self.reader_state {
            SubscriptionReaderState::MediaReady {
                article,
                is_read: current_read,
                ..
            } => {
                let (progress, is_read) =
                    super::media::normalize_media_progress(progress.max(0), *current_read, is_read);
                (article.id.clone(), progress, is_read)
            }
            _ => return false,
        };
        if self
            .save_progress
            .execute(&SaveArticleProgressCommand {
                article_id,
                progress: normalized_progress,
                is_read: normalized_read,
                now_ms,
            })
            .is_err()
        {
            return false;
        }
        if let SubscriptionReaderState::MediaReady {
            article,
            progress,
            is_read,
            ..
        } = &mut self.reader_state
        {
            article.read_progress = normalized_progress;
            article.is_read = normalized_read;
            *progress = normalized_progress;
            *is_read = normalized_read;
        }
        true
    }
}
