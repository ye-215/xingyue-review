use std::sync::Arc;

use crate::reader::{ChapterLayout, ChapterLayoutPort, LayoutSpec};
use crate::subscription::{
    ArticleContentPort, ArticleImageRef, SubscriptionArticle, SubscriptionRepository,
};
use crate::ReadingError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleReadingView {
    pub article: SubscriptionArticle,
    pub source_name: String,
    pub content_text: String,
    pub content_images: Vec<ArticleImageRef>,
    pub offset: i64,
    pub layout: ChapterLayout,
    pub page: usize,
}

#[derive(Clone)]
pub struct LoadSubscriptionArticle {
    subscriptions: Arc<dyn SubscriptionRepository>,
    content: Arc<dyn ArticleContentPort>,
    layout: Arc<dyn ChapterLayoutPort>,
}

impl LoadSubscriptionArticle {
    pub fn new(
        subscriptions: Arc<dyn SubscriptionRepository>,
        content: Arc<dyn ArticleContentPort>,
        layout: Arc<dyn ChapterLayoutPort>,
    ) -> Self {
        Self {
            subscriptions,
            content,
            layout,
        }
    }

    pub fn execute(
        &self,
        article_id: &str,
        requested_progress: Option<i64>,
        spec: &LayoutSpec,
    ) -> Result<ArticleReadingView, ReadingError> {
        let article = self
            .subscriptions
            .get_article(article_id)?
            .ok_or_else(|| ReadingError::SubscriptionArticleNotFound(article_id.to_string()))?;
        let source = self
            .subscriptions
            .get_source(&article.source_id)?
            .ok_or_else(|| ReadingError::SubscriptionSourceNotFound(article.source_id.clone()))?;
        let content = self
            .content
            .load_article_content_with_images(&source, &article)?;
        let content_text = content.text;
        let content_images = content.images;
        let char_count = content_text.chars().count() as i64;
        let requested = requested_progress.unwrap_or(article.read_progress);
        let offset = requested.clamp(0, char_count);
        let layout = self
            .layout
            .layout_chapter(&article.title, &content_text, offset, spec)?;
        let page = layout.page_for_offset(offset);
        Ok(ArticleReadingView {
            article,
            source_name: source.name,
            content_text,
            content_images,
            offset,
            layout,
            page,
        })
    }
}
