use crate::subscription::{
    FeedArticleDraft, SubscriptionArticle, SubscriptionRefreshOutcome, SubscriptionSource,
    SubscriptionSourceDraft, SubscriptionSourceWriteOutcome,
};
use crate::ReadingError;

pub trait SubscriptionRepository: Send + Sync {
    fn list_sources(&self) -> Result<Vec<SubscriptionSource>, ReadingError>;
    fn get_source(&self, source_id: &str) -> Result<Option<SubscriptionSource>, ReadingError>;
    fn find_source_by_url(
        &self,
        source_url: &str,
    ) -> Result<Option<SubscriptionSource>, ReadingError>;
    fn upsert_source(
        &self,
        draft: &SubscriptionSourceDraft,
        now_ms: i64,
    ) -> Result<SubscriptionSourceWriteOutcome, ReadingError>;
    fn list_articles(&self, source_id: &str) -> Result<Vec<SubscriptionArticle>, ReadingError>;
    fn get_article(&self, article_id: &str) -> Result<Option<SubscriptionArticle>, ReadingError>;
    fn apply_refresh(
        &self,
        source_id: &str,
        drafts: &[FeedArticleDraft],
        now_ms: i64,
    ) -> Result<SubscriptionRefreshOutcome, ReadingError>;
    /// 仅在来源名仍为空或仍是订阅地址默认值时回填 feed 标题，不覆盖用户手工命名。
    fn backfill_source_name_if_default(
        &self,
        source_id: &str,
        name: &str,
        now_ms: i64,
    ) -> Result<bool, ReadingError>;
    fn record_refresh_failure(
        &self,
        source_id: &str,
        error: &str,
        now_ms: i64,
    ) -> Result<(), ReadingError>;
    fn save_article_progress(
        &self,
        article_id: &str,
        progress: i64,
        is_read: bool,
        now_ms: i64,
    ) -> Result<(), ReadingError>;
}
