//! Host 正文三路路由（XY-PLAN-008 §5.3）：
//! 本地 txt → 本地适配器；http(s) 真实源 → 在线适配器；其余（`fixture://`、`sample` 等）→ 宿主注入的夹具源。

use std::sync::Arc;

use crate::{Book, Chapter, ChapterSourceAdapter, DataError, LOCAL_TXT_SOURCE_KEY};

use crate::composite_discovery::is_online_source_url;

pub struct HostChapterSourceRouter {
    local: Arc<dyn ChapterSourceAdapter>,
    fixture: Arc<dyn ChapterSourceAdapter>,
    online: Arc<dyn ChapterSourceAdapter>,
}

impl HostChapterSourceRouter {
    pub fn new(
        local: Arc<dyn ChapterSourceAdapter>,
        fixture: Arc<dyn ChapterSourceAdapter>,
        online: Arc<dyn ChapterSourceAdapter>,
    ) -> Self {
        Self {
            local,
            fixture,
            online,
        }
    }

    fn route(&self, source_key: &str) -> &Arc<dyn ChapterSourceAdapter> {
        if source_key == LOCAL_TXT_SOURCE_KEY {
            &self.local
        } else if is_online_source_url(source_key) {
            &self.online
        } else {
            &self.fixture
        }
    }
}

impl ChapterSourceAdapter for HostChapterSourceRouter {
    fn fetch_text(&self, book: &Book, chapter: &Chapter) -> Result<String, DataError> {
        self.route(&book.source_key).fetch_text(book, chapter)
    }

    fn fetch_content(
        &self,
        book: &Book,
        chapter: &Chapter,
    ) -> Result<crate::FetchedChapterContent, DataError> {
        self.route(&book.source_key).fetch_content(book, chapter)
    }
}
