use std::sync::Arc;

use crate::subscription::{
    FeedArticleDraft, FeedFetchPort, SubscriptionRefreshOutcome, SubscriptionRepository,
};
use crate::ReadingError;

#[derive(Clone)]
pub struct RefreshSubscription {
    subscriptions: Arc<dyn SubscriptionRepository>,
    feed: Arc<dyn FeedFetchPort>,
}

impl RefreshSubscription {
    pub fn new(
        subscriptions: Arc<dyn SubscriptionRepository>,
        feed: Arc<dyn FeedFetchPort>,
    ) -> Self {
        Self {
            subscriptions,
            feed,
        }
    }

    pub fn execute(
        &self,
        source_id: &str,
        now_ms: i64,
    ) -> Result<SubscriptionRefreshOutcome, ReadingError> {
        let source = self
            .subscriptions
            .get_source(source_id)?
            .ok_or_else(|| ReadingError::SubscriptionSourceNotFound(source_id.to_string()))?;

        // 抓取在事务外完成；失败只写失败状态，保留上次有效条目与已读/进度。
        let drafts: Vec<FeedArticleDraft> = match self.feed.fetch_articles(&source) {
            Ok(drafts) => drafts,
            Err(error) => {
                if let Err(record_error) = self.subscriptions.record_refresh_failure(
                    source_id,
                    &crate::safe_error_text(&error, "刷新订阅失败，请稍后重试"),
                    now_ms,
                ) {
                    return Err(ReadingError::Storage(format!(
                        "{error}；记录刷新失败状态也失败：{record_error}"
                    )));
                }
                return Err(error);
            }
        };

        let mut seen = std::collections::HashSet::new();
        let unique: Vec<FeedArticleDraft> = drafts
            .into_iter()
            .filter(|draft| seen.insert(draft.article_key.clone()))
            .collect();
        self.subscriptions.apply_refresh(source_id, &unique, now_ms)
    }
}
