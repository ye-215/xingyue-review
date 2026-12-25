use std::sync::Arc;

use crate::source::{RuleKind, RuleRepository};
use crate::ReadingError;

pub struct SetRuleEnabled {
    rules: Arc<dyn RuleRepository>,
}

impl SetRuleEnabled {
    pub fn new(rules: Arc<dyn RuleRepository>) -> Self {
        Self { rules }
    }

    pub fn execute(
        &self,
        kind: RuleKind,
        rule_id: &str,
        is_enabled: bool,
        now_ms: i64,
    ) -> Result<bool, ReadingError> {
        if rule_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("规则 ID 不能为空".into()));
        }
        self.rules
            .set_rule_enabled(kind, rule_id, is_enabled, now_ms)
    }
}
