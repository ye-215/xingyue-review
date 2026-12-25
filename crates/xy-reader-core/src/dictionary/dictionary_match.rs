/// 单条词典规则命中后的释义结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryMatch {
    pub rule_id: String,
    pub rule_name: String,
    pub title: String,
    pub definition: String,
    pub source: String,
}
