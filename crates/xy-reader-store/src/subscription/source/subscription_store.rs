use xy_reader_model::{
    FeedArticleDraft, SubscriptionArticle, SubscriptionRefreshOutcome, SubscriptionSource,
    SubscriptionSourceDraft, SubscriptionSourceWriteOutcome,
};

use crate::DataError;

pub trait SubscriptionStore: Send + Sync {
    fn list_subscription_sources(&self) -> Result<Vec<SubscriptionSource>, DataError>;
    fn get_subscription_source(
        &self,
        source_id: &str,
    ) -> Result<Option<SubscriptionSource>, DataError>;
    fn find_subscription_source_by_url(
        &self,
        source_url: &str,
    ) -> Result<Option<SubscriptionSource>, DataError>;
    fn upsert_subscription_source(
        &self,
        draft: &SubscriptionSourceDraft,
        now_ms: i64,
    ) -> Result<SubscriptionSourceWriteOutcome, DataError>;
    fn list_subscription_articles(
        &self,
        source_id: &str,
    ) -> Result<Vec<SubscriptionArticle>, DataError>;
    fn get_subscription_article(
        &self,
        article_id: &str,
    ) -> Result<Option<SubscriptionArticle>, DataError>;
    fn apply_subscription_refresh(
        &self,
        source_id: &str,
        drafts: &[FeedArticleDraft],
        now_ms: i64,
    ) -> Result<SubscriptionRefreshOutcome, DataError>;
    fn backfill_subscription_source_name_if_default(
        &self,
        source_id: &str,
        name: &str,
        now_ms: i64,
    ) -> Result<bool, DataError>;
    fn record_subscription_refresh_failure(
        &self,
        source_id: &str,
        error: &str,
        now_ms: i64,
    ) -> Result<(), DataError>;
    fn save_subscription_article_progress(
        &self,
        article_id: &str,
        progress: i64,
        is_read: bool,
        now_ms: i64,
    ) -> Result<(), DataError>;
}
