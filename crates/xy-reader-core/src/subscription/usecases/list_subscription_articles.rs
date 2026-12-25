use std::sync::Arc;

use crate::subscription::{SubscriptionArticle, SubscriptionRepository};
use crate::ReadingError;

pub struct ListSubscriptionArticles {
    subscriptions: Arc<dyn SubscriptionRepository>,
}

impl ListSubscriptionArticles {
    pub fn new(subscriptions: Arc<dyn SubscriptionRepository>) -> Self {
        Self { subscriptions }
    }

    pub fn execute(&self, source_id: &str) -> Result<Vec<SubscriptionArticle>, ReadingError> {
        self.subscriptions.list_articles(source_id)
    }
}
