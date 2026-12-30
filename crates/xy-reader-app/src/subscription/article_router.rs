//! 订阅正文路由（CHAIN-01）：`fixture://` 源走夹具，真实 http(s) 源走真实抓取；真实失败不回落夹具。

use std::sync::Arc;

use crate::subscription::{ArticleContent, ArticleContentPort};
use crate::{ReadingError, SubscriptionArticle, SubscriptionSource};

pub struct CompositeArticleContent {
    real: Arc<dyn ArticleContentPort>,
    fixture: Arc<dyn ArticleContentPort>,
}

impl CompositeArticleContent {
    pub fn new(real: Arc<dyn ArticleContentPort>, fixture: Arc<dyn ArticleContentPort>) -> Self {
        Self { real, fixture }
    }
}

impl ArticleContentPort for CompositeArticleContent {
    fn load_article_content(
        &self,
        source: &SubscriptionSource,
        article: &SubscriptionArticle,
    ) -> Result<String, ReadingError> {
        let trimmed = source.source_url.trim();
        if trimmed.starts_with("fixture://") {
            self.fixture.load_article_content(source, article)
        } else {
            self.real.load_article_content(source, article)
        }
    }

    fn load_article_content_with_images(
        &self,
        source: &SubscriptionSource,
        article: &SubscriptionArticle,
    ) -> Result<ArticleContent, ReadingError> {
        let trimmed = source.source_url.trim();
        if trimmed.starts_with("fixture://") {
            self.fixture
                .load_article_content_with_images(source, article)
        } else {
            self.real.load_article_content_with_images(source, article)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use xy_reader_model::{
        ArticleContentPort, SubscriptionArticle, SubscriptionKind, SubscriptionSource,
    };

    struct CountingPort {
        calls: AtomicUsize,
        result: Result<&'static str, &'static str>,
    }

    impl ArticleContentPort for CountingPort {
        fn load_article_content(
            &self,
            _source: &SubscriptionSource,
            _article: &SubscriptionArticle,
        ) -> Result<String, ReadingError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            match self.result {
                Ok(text) => Ok(text.to_string()),
                Err(message) => Err(ReadingError::ContentUnavailable(message.to_string())),
            }
        }
    }

    fn source(url: &str) -> SubscriptionSource {
        SubscriptionSource {
            id: "s".into(),
            source_url: url.into(),
            name: "n".into(),
            icon_url: None,
            group_names: vec![],
            kind: SubscriptionKind::Article,
            is_enabled: true,
            last_update_at: 0,
            last_update_status: None,
            last_update_error: None,
            created_at: 0,
            updated_at: 0,
        }
    }

    fn article() -> SubscriptionArticle {
        SubscriptionArticle {
            id: "a".into(),
            source_id: "s".into(),
            article_key: "k".into(),
            link: "http://example.test/a".into(),
            sort_key: "0000".into(),
            title: "t".into(),
            summary: "sum".into(),
            content: None,
            content_key: None,
            content_type: SubscriptionKind::Article,
            cover_url: None,
            media_url: None,
            pub_date: None,
            published_at: None,
            fetched_at: 0,
            updated_at: 0,
            group_name: None,
            is_read: false,
            read_progress: 0,
        }
    }

    #[test]
    fn fixture_source_uses_fixture_and_real_failure_never_falls_back() {
        let fixture = Arc::new(CountingPort {
            calls: AtomicUsize::new(0),
            result: Ok("fixture"),
        });
        let real = Arc::new(CountingPort {
            calls: AtomicUsize::new(0),
            result: Err("无法提取正文，请打开原文"),
        });
        let router = CompositeArticleContent::new(real.clone(), fixture.clone());
        assert_eq!(
            router
                .load_article_content(&source("fixture://demo"), &article())
                .unwrap(),
            "fixture"
        );
        assert_eq!(fixture.calls.load(Ordering::SeqCst), 1);
        assert_eq!(real.calls.load(Ordering::SeqCst), 0);

        let err = router
            .load_article_content(&source("https://example.test/feed.xml"), &article())
            .unwrap_err();
        assert!(
            matches!(err, ReadingError::ContentUnavailable(ref m) if m == "无法提取正文，请打开原文")
        );
        assert_eq!(real.calls.load(Ordering::SeqCst), 1);
        assert_eq!(fixture.calls.load(Ordering::SeqCst), 1);
    }
}
