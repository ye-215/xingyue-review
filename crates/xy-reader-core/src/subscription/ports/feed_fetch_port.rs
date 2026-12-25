use crate::subscription::{FeedArticleDraft, SubscriptionSource};
use crate::ReadingError;

pub trait FeedFetchPort: Send + Sync {
    fn fetch_articles(
        &self,
        source: &SubscriptionSource,
    ) -> Result<Vec<FeedArticleDraft>, ReadingError>;
}
