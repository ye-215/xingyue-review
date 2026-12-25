use std::sync::Arc;

use crate::source::{RuleKind, RuleRepository};
use crate::ReadingError;

pub struct DeleteRule {
    rules: Arc<dyn RuleRepository>,
}

impl DeleteRule {
    pub fn new(rules: Arc<dyn RuleRepository>) -> Self {
        Self { rules }
    }

    pub fn execute(&self, kind: RuleKind, rule_id: &str) -> Result<bool, ReadingError> {
        if rule_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("规则 ID 不能为空".into()));
        }
        self.rules.delete_rule(kind, rule_id)
    }
}
