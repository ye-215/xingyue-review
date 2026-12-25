use serde::{Deserialize, Serialize};

/// 一条启用词典规则执行失败的结构化原因；仅用于无命中且存在失败时归并。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DictionaryRuleFailure {
    pub rule_id: String,
    pub rule_name: String,
    pub message: String,
}
