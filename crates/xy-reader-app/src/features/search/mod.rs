use crate::{
    safe_error_text, BookSearchResult, ReadingError, SearchBooks, SearchBooksResult,
    SearchProgressBatch, SearchProgressSnapshot, SourceCancel, SourceFailure, SourceRequestContext,
};

mod operations;
mod session;
pub use session::{SearchSession, SearchSessionTask};
#[cfg(test)]
mod session_tests;

/// 后台搜索任务：只持有 Core 用例与输入，不触碰 UI/Feature 状态。
pub struct SearchTask {
    search_books: SearchBooks,
    query: String,
}

impl SearchTask {
    pub fn run(self) -> Result<SearchBooksResult, ReadingError> {
        self.search_books.execute(&self.query)
    }

    pub fn run_streaming(
        self,
        cancel: SourceCancel,
        on_batch: &(dyn Fn(SearchProgressBatch) + Send + Sync),
    ) -> Result<SearchBooksResult, ReadingError> {
        let ctx = SourceRequestContext {
            cancel,
            timeout_ms: 0,
            pause: None,
        };
        self.search_books
            .execute_streaming(&self.query, &ctx, on_batch)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchState {
    Idle,
    Loading,
    /// 流式搜索已返回首批结果：UI 可边搜边展示，最终批后收敛为 Ready/Partial/Empty/Error。
    Streaming {
        items: Vec<BookSearchResult>,
        completed_sources: usize,
        total_sources: usize,
    },
    /// 软截止已到点：停止派发新源、在途继续，不补位。
    Draining {
        items: Vec<BookSearchResult>,
        snapshot: SearchProgressSnapshot,
    },
    /// 软截止暂停：队列与 deferred 保留在会话对象中，可继续或停止。
    Paused {
        items: Vec<BookSearchResult>,
        snapshot: SearchProgressSnapshot,
    },
    /// 用户停止或父作用域取消后的终态，不可继续。
    Stopped {
        items: Vec<BookSearchResult>,
        snapshot: SearchProgressSnapshot,
    },
    Ready(Vec<BookSearchResult>),
    /// 部分源失败：保留成功结果与结构化失败列表，UI 据此显示「部分源失败」并可重试。
    Partial {
        items: Vec<BookSearchResult>,
        failures: Vec<SourceFailure>,
    },
    Empty,
    Error(String),
}

pub struct BookSearchFeature {
    search_books: SearchBooks,
    state: SearchState,
    session: Option<SearchSession>,
}

impl BookSearchFeature {
    pub fn new(search_books: SearchBooks) -> Self {
        Self {
            search_books,
            state: SearchState::Idle,
            session: None,
        }
    }

    pub fn state(&self) -> &SearchState {
        &self.state
    }

    /// 进入加载态并取出可送到后台线程的搜索任务；结果由 `apply_search_result` 回填。
    pub fn prepare_search(&mut self, query: &str) -> SearchTask {
        if let Some(mut old) = self.session.take() {
            old.cancel_for_replace();
        }
        self.state = SearchState::Loading;
        SearchTask {
            search_books: self.search_books.clone(),
            query: query.to_string(),
        }
    }

    /// 流式搜索启动：与 `prepare_search` 相同进入 Loading；增量批次由 `apply_search_progress` 合并。
    pub fn prepare_search_streaming(&mut self, query: &str) -> SearchTask {
        self.prepare_search(query)
    }

    /// 合并一批流式结果（按 `detail_key` 去重）；末批由 `apply_search_result` 收敛最终状态。
    pub fn apply_search_progress(&mut self, batch: SearchProgressBatch) -> &SearchState {
        if batch.final_batch {
            return &self.state;
        }
        let mut items = match &self.state {
            SearchState::Streaming { items, .. } => items.clone(),
            _ => Vec::new(),
        };
        for item in batch.items {
            if !items
                .iter()
                .any(|existing| existing.detail_key == item.detail_key)
            {
                items.push(item);
            }
        }
        self.state = SearchState::Streaming {
            items,
            completed_sources: batch.completed_sources,
            total_sources: batch.total_sources,
        };
        &self.state
    }

    pub fn apply_search_result(
        &mut self,
        result: Result<SearchBooksResult, ReadingError>,
    ) -> &SearchState {
        match result {
            Ok(result) if result.items.is_empty() && !result.failures.is_empty() => {
                let summary = result
                    .failures
                    .iter()
                    .map(SourceFailure::user_message)
                    .collect::<Vec<_>>()
                    .join("；");
                self.state = SearchState::Error(format!("全部源失败：{summary}"));
            }
            Ok(result) if result.items.is_empty() => self.state = SearchState::Empty,
            Ok(result) if !result.failures.is_empty() => {
                self.state = SearchState::Partial {
                    items: result.items,
                    failures: result.failures,
                };
            }
            Ok(result) => self.state = SearchState::Ready(result.items),
            Err(error) => {
                self.state = SearchState::Error(format!(
                    "搜索失败：{}",
                    safe_error_text(&error, "请稍后重试")
                ))
            }
        }
        &self.state
    }

    pub fn search(&mut self, query: &str) -> &SearchState {
        let task = self.prepare_search(query);
        let result = task.run();
        self.apply_search_result(result)
    }

    pub fn reset(&mut self) {
        self.cancel_search_session();
        self.state = SearchState::Idle;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        BookDetail, BookDiscoveryPort, ChapterDraft, ReadingError, SearchBooksResult,
        SourceErrorKind, SourceFailure, SourceRequestContext,
    };
    use std::sync::Arc;

    struct StubDiscovery {
        outcome: Result<SearchBooksResult, ReadingError>,
    }

    impl BookDiscoveryPort for StubDiscovery {
        fn search_books(
            &self,
            _query: &str,
            _ctx: &SourceRequestContext,
        ) -> Result<SearchBooksResult, ReadingError> {
            self.outcome.clone()
        }

        fn load_book_detail(
            &self,
            detail_key: &str,
            _ctx: &SourceRequestContext,
        ) -> Result<BookDetail, ReadingError> {
            Err(ReadingError::BookNotFound(detail_key.to_string()))
        }

        fn fetch_chapters(
            &self,
            _source_key: &str,
            book_url: &str,
            _toc_url: Option<&str>,
            _ctx: &SourceRequestContext,
        ) -> Result<Vec<ChapterDraft>, ReadingError> {
            Err(ReadingError::ContentUnavailable(book_url.to_string()))
        }

        fn resolve_book_url(
            &self,
            url: &str,
            _ctx: &SourceRequestContext,
        ) -> Result<BookDetail, ReadingError> {
            Err(ReadingError::ContentUnavailable(url.to_string()))
        }
    }

    fn feature(outcome: Result<SearchBooksResult, ReadingError>) -> BookSearchFeature {
        let discovery: Arc<dyn BookDiscoveryPort> = Arc::new(StubDiscovery { outcome });
        BookSearchFeature::new(SearchBooks::new(discovery))
    }

    fn failure() -> SourceFailure {
        SourceFailure::new(
            SourceErrorKind::Timeout,
            "search",
            "https://example.test",
            "示例源",
            "请求超时",
        )
    }

    #[test]
    fn all_sources_failed_becomes_error_not_empty() {
        let mut feature = feature(Ok(SearchBooksResult {
            items: Vec::new(),
            failures: vec![failure()],
        }));
        assert!(matches!(
            feature.search("剑"),
            SearchState::Error(message)
                if message.contains("全部源失败")
                    && message.contains("示例源")
                    && message.contains("请求超时")
        ));
    }

    #[test]
    fn technical_and_chinese_errors_use_safe_action_messages() {
        let mut technical = feature(Err(ReadingError::Storage(
            "SQLITE_BUSY: database is locked".into(),
        )));
        match technical.search("剑") {
            SearchState::Error(message) => {
                assert_eq!(message, "搜索失败：请稍后重试");
                assert!(!message.contains("SQLITE"));
                assert!(!message.contains("storage error"));
            }
            other => panic!("expected Error, got {other:?}"),
        }
        let mut chinese = feature(Err(ReadingError::InvalidInput("关键词不能为空".into())));
        match chinese.search("剑") {
            SearchState::Error(message) => assert_eq!(message, "搜索失败：关键词不能为空"),
            other => panic!("expected Error, got {other:?}"),
        }
    }

    #[test]
    fn streaming_progress_dedupes_items_and_keeps_streaming_until_final() {
        let mut feature = feature(Ok(SearchBooksResult {
            items: Vec::new(),
            failures: Vec::new(),
        }));
        let _task = feature.prepare_search_streaming("剑");
        let item = |key: &str| crate::BookSearchResult {
            detail_key: key.into(),
            source_key: "https://example.test".into(),
            name: "剑录".into(),
            author: "作者".into(),
            source_name: "示例源".into(),
            book_type: "text".into(),
            cover_url: None,
            intro: None,
            latest_chapter_title: None,
        };
        feature.apply_search_progress(crate::SearchProgressBatch {
            items: vec![item("a"), item("b")],
            completed_sources: 1,
            total_sources: 3,
            final_batch: false,
        });
        match feature.state() {
            SearchState::Streaming {
                items,
                completed_sources,
                total_sources,
            } => {
                assert_eq!(items.len(), 2);
                assert_eq!((*completed_sources, *total_sources), (1, 3));
            }
            other => panic!("expected Streaming, got {other:?}"),
        }
        feature.apply_search_progress(crate::SearchProgressBatch {
            items: vec![item("b"), item("c")],
            completed_sources: 2,
            total_sources: 3,
            final_batch: false,
        });
        match feature.state() {
            SearchState::Streaming { items, .. } => {
                assert_eq!(items.len(), 3);
                assert_eq!(items[0].detail_key, "a");
                assert_eq!(items[2].detail_key, "c");
            }
            other => panic!("expected Streaming, got {other:?}"),
        }
        feature.apply_search_result(Ok(SearchBooksResult {
            items: vec![item("a"), item("b"), item("c")],
            failures: Vec::new(),
        }));
        assert!(matches!(feature.state(), SearchState::Ready(items) if items.len() == 3));
    }

    #[test]
    fn partial_failure_preserves_items_and_failures() {
        let mut feature = feature(Ok(SearchBooksResult {
            items: vec![crate::BookSearchResult {
                detail_key: "[1,\"https://example.test/book\"]".into(),
                source_key: "https://example.test".into(),
                name: "剑录".into(),
                author: "作者".into(),
                source_name: "示例源".into(),
                book_type: "text".into(),
                cover_url: None,
                intro: None,
                latest_chapter_title: None,
            }],
            failures: vec![failure()],
        }));
        match feature.search("剑") {
            SearchState::Partial { items, failures } => {
                assert_eq!(items.len(), 1);
                assert_eq!(failures.len(), 1);
                assert_eq!(failures[0].kind, SourceErrorKind::Timeout);
            }
            other => panic!("expected Partial, got {other:?}"),
        }
    }
}
