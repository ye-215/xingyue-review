//! 订阅抓取双轨路由：`fixture://*` 订阅地址走无网络夹具，`http(s)://` 走真实 RSS/Atom 抓取。
//!
//! 不回退：真实订阅抓取失败时保留原错误，不自动改用夹具条目，避免示例文章混入用户订阅。

use std::sync::Arc;

use crate::{FeedArticleDraft, FeedFetchPort, FetchedFeed, ReadingError, SubscriptionSource};

pub(crate) struct CompositeFeedFetch {
    real: Arc<dyn FeedFetchPort>,
    fixture: Arc<dyn FeedFetchPort>,
}

impl CompositeFeedFetch {
    pub(crate) fn new(real: Arc<dyn FeedFetchPort>, fixture: Arc<dyn FeedFetchPort>) -> Self {
        Self { real, fixture }
    }
}

impl FeedFetchPort for CompositeFeedFetch {
    fn fetch_articles(
        &self,
        source: &SubscriptionSource,
    ) -> Result<Vec<FeedArticleDraft>, ReadingError> {
        self.fetch_feed(source).map(|feed| feed.articles)
    }

    fn fetch_feed(&self, source: &SubscriptionSource) -> Result<FetchedFeed, ReadingError> {
        if source.source_url.trim().starts_with("fixture://") {
            self.fixture.fetch_feed(source)
        } else {
            self.real.fetch_feed(source)
        }
    }
}
