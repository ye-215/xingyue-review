use crate::source::{
    DictRule, DictRuleInput, ReplaceRule, ReplaceRuleInput, Rule, RuleKind, TxtTocRule,
    TxtTocRuleInput,
};
use crate::ReadingError;

pub trait RuleRepository: Send + Sync {
    fn list_rules(&self, kind: RuleKind) -> Result<Vec<Rule>, ReadingError>;
    fn save_replace_rule(
        &self,
        input: &ReplaceRuleInput,
        now_ms: i64,
    ) -> Result<ReplaceRule, ReadingError>;
    fn save_txt_toc_rule(
        &self,
        input: &TxtTocRuleInput,
        now_ms: i64,
    ) -> Result<TxtTocRule, ReadingError>;
    fn save_dict_rule(&self, input: &DictRuleInput, now_ms: i64) -> Result<DictRule, ReadingError>;
    fn delete_rule(&self, kind: RuleKind, rule_id: &str) -> Result<bool, ReadingError>;
    fn set_rule_enabled(
        &self,
        kind: RuleKind,
        rule_id: &str,
        is_enabled: bool,
        now_ms: i64,
    ) -> Result<bool, ReadingError>;
}
