use crate::subscription::{SubscriptionArticle, SubscriptionSource};
use crate::ReadingError;

pub trait ArticleContentPort: Send + Sync {
    fn load_article_content(
        &self,
        source: &SubscriptionSource,
        article: &SubscriptionArticle,
    ) -> Result<String, ReadingError>;
}
