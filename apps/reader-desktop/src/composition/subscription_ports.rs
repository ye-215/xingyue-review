//! 生产组合根的订阅抓取端口：真实 feed/正文抓取 + fixture 路由，真实失败不回落假段落。

use std::sync::Arc;

use xy_reader_app::{ArticleContentPort, CompositeArticleContent, FeedFetchPort, HostError};
use xy_reader_net::feed::{RealArticleContent, RealFeedFetch};
use xy_reader_store::{FixtureArticleContent, FixtureFeedFetch};

pub(super) fn build() -> Result<
    (
        Arc<dyn FeedFetchPort>,
        Arc<dyn FeedFetchPort>,
        Arc<dyn ArticleContentPort>,
    ),
    HostError,
> {
    let real_feed = Arc::new(
        RealFeedFetch::with_default_http()
            .map_err(|error| HostError::Source(error.user_message()))?,
    );
    let fixture_feed: Arc<dyn FeedFetchPort> = Arc::new(FixtureFeedFetch::new());
    let real_article = RealArticleContent::with_default_http()
        .map_err(|error| HostError::Source(error.user_message()))?;
    let article_content: Arc<dyn ArticleContentPort> = Arc::new(CompositeArticleContent::new(
        Arc::new(real_article),
        Arc::new(FixtureArticleContent::new()),
    ));
    Ok((real_feed, fixture_feed, article_content))
}
