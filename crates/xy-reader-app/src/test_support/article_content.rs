//! 测试组合根的订阅正文路由：fixture:// 走夹具，真实源走抓取，真实失败不回落假段落。

use std::sync::Arc;

use crate::{ArticleContentPort, CompositeArticleContent, HostError};
use xy_reader_net::feed::RealArticleContent;
use xy_reader_store::FixtureArticleContent;

pub(super) fn build() -> Result<Arc<dyn ArticleContentPort>, HostError> {
    let real_article = RealArticleContent::with_default_http()
        .map_err(|error| HostError::Source(error.user_message()))?;
    Ok(Arc::new(CompositeArticleContent::new(
        Arc::new(real_article),
        Arc::new(FixtureArticleContent::new()),
    )))
}
