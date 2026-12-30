use crate::subscription::{ArticleContent, SubscriptionArticle, SubscriptionSource};
use crate::ReadingError;

pub trait ArticleContentPort: Send + Sync {
    fn load_article_content(
        &self,
        source: &SubscriptionSource,
        article: &SubscriptionArticle,
    ) -> Result<String, ReadingError>;

    /// 带内嵌图片元数据的正文加载；默认回退纯文本，保持既有实现与测试兼容。
    fn load_article_content_with_images(
        &self,
        source: &SubscriptionSource,
        article: &SubscriptionArticle,
    ) -> Result<ArticleContent, ReadingError> {
        self.load_article_content(source, article)
            .map(ArticleContent::text_only)
    }
}
