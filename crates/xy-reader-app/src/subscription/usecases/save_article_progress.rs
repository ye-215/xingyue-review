use std::sync::Arc;

use crate::subscription::{SaveArticleProgressCommand, SubscriptionRepository};
use crate::ReadingError;

pub struct SaveArticleProgress {
    subscriptions: Arc<dyn SubscriptionRepository>,
}

impl SaveArticleProgress {
    pub fn new(subscriptions: Arc<dyn SubscriptionRepository>) -> Self {
        Self { subscriptions }
    }

    pub fn execute(&self, command: &SaveArticleProgressCommand) -> Result<(), ReadingError> {
        if command.article_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("article_id 不能为空".into()));
        }
        if command.progress < 0 {
            return Err(ReadingError::InvalidInput("阅读进度不能为负".into()));
        }
        self.subscriptions.save_article_progress(
            &command.article_id,
            command.progress,
            command.is_read,
            command.now_ms,
        )
    }
}
