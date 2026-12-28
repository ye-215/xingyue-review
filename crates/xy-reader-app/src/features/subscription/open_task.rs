/// 订阅文章打开后台任务：网络抓正文与排版在工作线程执行，结果回 UI 线程应用。
pub struct SubscriptionOpenTask {
    load: crate::LoadSubscriptionArticle,
    article_id: String,
    spec: crate::LayoutSpec,
}

impl SubscriptionOpenTask {
    pub(crate) fn new(
        load: crate::LoadSubscriptionArticle,
        article_id: String,
        spec: crate::LayoutSpec,
    ) -> Self {
        Self {
            load,
            article_id,
            spec,
        }
    }

    pub fn article_id(&self) -> &str {
        &self.article_id
    }

    pub fn run(self) -> Result<crate::ArticleReadingView, crate::ReadingError> {
        self.load.execute(&self.article_id, None, &self.spec)
    }
}

pub(crate) fn reader_state_from_result(
    result: Result<crate::ArticleReadingView, crate::ReadingError>,
) -> crate::SubscriptionReaderState {
    use crate::{SubscriptionKind, SubscriptionReaderState};
    match result {
        Ok(view) if view.article.content_type == SubscriptionKind::Article => {
            SubscriptionReaderState::ArticleReady(view)
        }
        Ok(view) => SubscriptionReaderState::MediaReady {
            source_name: view.source_name,
            progress: view.article.read_progress,
            is_read: view.article.is_read,
            content_text: view.content_text,
            article: view.article,
        },
        Err(error) => SubscriptionReaderState::Error(crate::safe_error_text(
            &error,
            "打开订阅内容失败，请稍后重试",
        )),
    }
}
