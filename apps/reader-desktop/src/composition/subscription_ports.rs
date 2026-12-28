//! 生产组合根的订阅抓取端口：真实 feed/正文抓取 + fixture 路由，真实失败不回落假段落。

use std::sync::Arc;

use xy_reader_app::{ArticleContentPort, CompositeArticleContent, FeedFetchPort, HostError};
use xy_reader_net::feed::{RealArticleContent, RealFeedFetch};
use xy_reader_net::{MemoryCookieStore, NetClient, NetConfig, ProxyHandle};
use xy_reader_platform::BrowserAssistControl;
use xy_reader_store::{FixtureArticleContent, FixtureFeedFetch};

pub(super) fn build(
    proxy: &ProxyHandle,
    browser_assist: &BrowserAssistControl,
) -> Result<
    (
        Arc<dyn FeedFetchPort>,
        Arc<dyn FeedFetchPort>,
        Arc<dyn ArticleContentPort>,
    ),
    HostError,
> {
    // XY-PLAN-023 Wave 4：订阅 feed/正文与全局代理共享同一 ProxyHandle。
    let feed_client = NetClient::new_with_proxy(
        NetConfig::source_compat(),
        Arc::new(MemoryCookieStore::new()),
        proxy.clone(),
    )
    .map_err(|error| HostError::Source(error.to_string()))?
    .with_challenge_solver(browser_assist.solver());
    let real_feed = Arc::new(
        RealFeedFetch::from_client(feed_client)
            .map_err(|error| HostError::Source(error.user_message()))?,
    );
    let fixture_feed: Arc<dyn FeedFetchPort> = Arc::new(FixtureFeedFetch::new());
    let article_client = NetClient::new_with_proxy(
        NetConfig::source_compat(),
        Arc::new(MemoryCookieStore::new()),
        proxy.clone(),
    )
    .map_err(|error| HostError::Source(error.to_string()))?
    .with_challenge_solver(browser_assist.solver());
    let real_article = RealArticleContent::from_client(article_client)
        .map_err(|error| HostError::Source(error.to_string()))?;
    let article_content: Arc<dyn ArticleContentPort> = Arc::new(CompositeArticleContent::new(
        Arc::new(real_article),
        Arc::new(FixtureArticleContent::new()),
    ));
    Ok((real_feed, fixture_feed, article_content))
}
