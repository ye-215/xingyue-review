use std::sync::Arc;

use crate::subscription::{
    SubscriptionRepository, SubscriptionSourceDraft, SubscriptionSourceWriteOutcome,
};
use crate::ReadingError;

pub struct AddSubscriptionSource {
    subscriptions: Arc<dyn SubscriptionRepository>,
}

impl AddSubscriptionSource {
    pub fn new(subscriptions: Arc<dyn SubscriptionRepository>) -> Self {
        Self { subscriptions }
    }

    pub fn execute(
        &self,
        draft: &SubscriptionSourceDraft,
        now_ms: i64,
    ) -> Result<SubscriptionSourceWriteOutcome, ReadingError> {
        let source_url = draft.source_url.trim();
        if source_url.is_empty() {
            return Err(ReadingError::InvalidInput("订阅地址不能为空".into()));
        }
        let name = if draft.name.trim().is_empty() {
            source_url.to_string()
        } else {
            draft.name.trim().to_string()
        };
        let mut group_names = Vec::new();
        for group in &draft.group_names {
            let trimmed = group.trim();
            if !trimmed.is_empty() && !group_names.iter().any(|item| item == trimmed) {
                group_names.push(trimmed.to_string());
            }
        }
        let normalized = SubscriptionSourceDraft {
            source_url: source_url.to_string(),
            name,
            kind: draft.kind,
            group_names,
        };
        self.subscriptions.upsert_source(&normalized, now_ms)
    }
}
