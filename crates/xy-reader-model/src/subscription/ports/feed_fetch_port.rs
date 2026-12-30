use crate::subscription::{FeedArticleDraft, SubscriptionSource};
use crate::ReadingError;

/// 一次订阅抓取的结果：feed 通道标题（RSS/Atom）、可选元信息 + 文章草稿。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FetchedFeed {
    pub title: String,
    pub articles: Vec<FeedArticleDraft>,
}

pub trait FeedFetchPort: Send + Sync {
    fn fetch_articles(
        &self,
        source: &SubscriptionSource,
    ) -> Result<Vec<FeedArticleDraft>, ReadingError>;

    /// 带 feed 标题的抓取入口；默认适配只返回文章的实现（无标题时不影响旧行为）。
    fn fetch_feed(&self, source: &SubscriptionSource) -> Result<FetchedFeed, ReadingError> {
        Ok(FetchedFeed {
            title: String::new(),
            articles: self.fetch_articles(source)?,
        })
    }
}
