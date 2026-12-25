use super::DictionaryMatch;

/// 一次查词的归并结果：`matched=None` 且 `attempted_rules>0` 是正常未命中态；
/// `attempted_rules=0` 表示当前没有启用的词典规则。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryLookupResult {
    pub query: String,
    pub matched: Option<DictionaryMatch>,
    pub attempted_rules: u32,
}
