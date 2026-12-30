use std::sync::Arc;

use xy_reader_model::{
    FeedArticleDraft, ReadingError, SubscriptionArticle, SubscriptionRefreshOutcome,
    SubscriptionRepository, SubscriptionSource, SubscriptionSourceDraft,
    SubscriptionSourceWriteOutcome,
};

use crate::subscription::source::SubscriptionStore;
use crate::DataError;

fn map_err(error: DataError) -> ReadingError {
    error.into_reading_error()
}

pub struct DefaultSubscriptionRepository {
    store: Arc<dyn SubscriptionStore>,
}

impl DefaultSubscriptionRepository {
    pub fn new(store: Arc<dyn SubscriptionStore>) -> Self {
        Self { store }
    }
}

impl SubscriptionRepository for DefaultSubscriptionRepository {
    fn list_sources(&self) -> Result<Vec<SubscriptionSource>, ReadingError> {
        self.store.list_subscription_sources().map_err(map_err)
    }

    fn get_source(&self, source_id: &str) -> Result<Option<SubscriptionSource>, ReadingError> {
        self.store
            .get_subscription_source(source_id)
            .map_err(map_err)
    }

    fn find_source_by_url(
        &self,
        source_url: &str,
    ) -> Result<Option<SubscriptionSource>, ReadingError> {
        self.store
            .find_subscription_source_by_url(source_url)
            .map_err(map_err)
    }

    fn upsert_source(
        &self,
        draft: &SubscriptionSourceDraft,
        now_ms: i64,
    ) -> Result<SubscriptionSourceWriteOutcome, ReadingError> {
        self.store
            .upsert_subscription_source(draft, now_ms)
            .map_err(map_err)
    }

    fn list_articles(&self, source_id: &str) -> Result<Vec<SubscriptionArticle>, ReadingError> {
        self.store
            .list_subscription_articles(source_id)
            .map_err(map_err)
    }

    fn get_article(&self, article_id: &str) -> Result<Option<SubscriptionArticle>, ReadingError> {
        self.store
            .get_subscription_article(article_id)
            .map_err(map_err)
    }

    fn apply_refresh(
        &self,
        source_id: &str,
        drafts: &[FeedArticleDraft],
        now_ms: i64,
    ) -> Result<SubscriptionRefreshOutcome, ReadingError> {
        self.store
            .apply_subscription_refresh(source_id, drafts, now_ms)
            .map_err(map_err)
    }

    fn backfill_source_name_if_default(
        &self,
        source_id: &str,
        name: &str,
        now_ms: i64,
    ) -> Result<bool, ReadingError> {
        self.store
            .backfill_subscription_source_name_if_default(source_id, name, now_ms)
            .map_err(map_err)
    }

    fn record_refresh_failure(
        &self,
        source_id: &str,
        error: &str,
        now_ms: i64,
    ) -> Result<(), ReadingError> {
        self.store
            .record_subscription_refresh_failure(source_id, error, now_ms)
            .map_err(map_err)
    }

    fn save_article_progress(
        &self,
        article_id: &str,
        progress: i64,
        is_read: bool,
        now_ms: i64,
    ) -> Result<(), ReadingError> {
        self.store
            .save_subscription_article_progress(article_id, progress, is_read, now_ms)
            .map_err(map_err)
    }
}
