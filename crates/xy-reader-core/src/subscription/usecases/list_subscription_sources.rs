use std::sync::Arc;

use crate::subscription::{SubscriptionRepository, SubscriptionSource};
use crate::ReadingError;

pub struct ListSubscriptionSources {
    subscriptions: Arc<dyn SubscriptionRepository>,
}

impl ListSubscriptionSources {
    pub fn new(subscriptions: Arc<dyn SubscriptionRepository>) -> Self {
        Self { subscriptions }
    }

    pub fn execute(&self) -> Result<Vec<SubscriptionSource>, ReadingError> {
        self.subscriptions.list_sources()
    }
}
