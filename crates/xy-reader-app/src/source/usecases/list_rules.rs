use std::sync::Arc;

use crate::source::{Rule, RuleKind, RuleRepository};
use crate::ReadingError;

pub struct ListRules {
    rules: Arc<dyn RuleRepository>,
}

impl ListRules {
    pub fn new(rules: Arc<dyn RuleRepository>) -> Self {
        Self { rules }
    }

    pub fn execute(&self, kind: RuleKind) -> Result<Vec<Rule>, ReadingError> {
        self.rules.list_rules(kind)
    }
}
