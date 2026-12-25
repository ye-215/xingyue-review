use xy_reader_model::{
    DictRule, DictRuleInput, ReplaceRule, ReplaceRuleInput, Rule, RuleKind, TxtTocRule,
    TxtTocRuleInput,
};

use crate::DataError;

pub trait RuleStore: Send + Sync {
    fn list_rules(&self, kind: RuleKind) -> Result<Vec<Rule>, DataError>;
    fn save_replace_rule(
        &self,
        input: &ReplaceRuleInput,
        now_ms: i64,
    ) -> Result<ReplaceRule, DataError>;
    fn save_txt_toc_rule(
        &self,
        input: &TxtTocRuleInput,
        now_ms: i64,
    ) -> Result<TxtTocRule, DataError>;
    fn save_dict_rule(&self, input: &DictRuleInput, now_ms: i64) -> Result<DictRule, DataError>;
    fn delete_rule(&self, kind: RuleKind, rule_id: &str) -> Result<bool, DataError>;
    fn set_rule_enabled(
        &self,
        kind: RuleKind,
        rule_id: &str,
        is_enabled: bool,
        now_ms: i64,
    ) -> Result<bool, DataError>;
}
