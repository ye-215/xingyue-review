use std::sync::Arc;

use regex::Regex;
use xy_reader_model::{
    DictRule, DictRuleInput, ReadingError, ReplaceRule, ReplaceRuleInput, Rule, RuleKind,
    RuleRepository, TxtTocRule, TxtTocRuleInput,
};

use crate::source::source::RuleStore;
use crate::DataError;

fn map_err(error: DataError) -> ReadingError {
    error.into_reading_error()
}

/// 规则仓储：三张规则表共享一个端口，具体 SQL 留在 Platform 的 RuleStore 实现。
pub struct DefaultRuleRepository {
    store: Arc<dyn RuleStore>,
}

impl DefaultRuleRepository {
    pub fn new(store: Arc<dyn RuleStore>) -> Self {
        Self { store }
    }
}

impl RuleRepository for DefaultRuleRepository {
    fn list_rules(&self, kind: RuleKind) -> Result<Vec<Rule>, ReadingError> {
        self.store.list_rules(kind).map_err(map_err)
    }

    fn save_replace_rule(
        &self,
        input: &ReplaceRuleInput,
        now_ms: i64,
    ) -> Result<ReplaceRule, ReadingError> {
        validate_replace_patterns(input)?;
        self.store.save_replace_rule(input, now_ms).map_err(map_err)
    }

    fn save_txt_toc_rule(
        &self,
        input: &TxtTocRuleInput,
        now_ms: i64,
    ) -> Result<TxtTocRule, ReadingError> {
        self.store.save_txt_toc_rule(input, now_ms).map_err(map_err)
    }

    fn save_dict_rule(&self, input: &DictRuleInput, now_ms: i64) -> Result<DictRule, ReadingError> {
        self.store.save_dict_rule(input, now_ms).map_err(map_err)
    }

    fn delete_rule(&self, kind: RuleKind, rule_id: &str) -> Result<bool, ReadingError> {
        self.store.delete_rule(kind, rule_id).map_err(map_err)
    }

    fn set_rule_enabled(
        &self,
        kind: RuleKind,
        rule_id: &str,
        is_enabled: bool,
        now_ms: i64,
    ) -> Result<bool, ReadingError> {
        self.store
            .set_rule_enabled(kind, rule_id, is_enabled, now_ms)
            .map_err(map_err)
    }
}

fn validate_replace_patterns(input: &ReplaceRuleInput) -> Result<(), ReadingError> {
    if input.is_regex {
        Regex::new(&input.pattern)
            .map_err(|error| ReadingError::InvalidInput(format!("正则表达式无法编译: {error}")))?;
    }
    for (label, expression) in [
        ("包含范围", input.scope.trim()),
        ("排除范围", input.exclude_scope.trim()),
    ] {
        if expression.is_empty() {
            continue;
        }
        Regex::new(expression)
            .map_err(|error| ReadingError::InvalidInput(format!("{label}正则无法编译: {error}")))?;
    }
    Ok(())
}
