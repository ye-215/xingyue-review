/// 书源规则字段编辑载荷（WIN-009）：与基础编辑同事务保存，仅覆盖用户在六页签中可写的规则列。
/// 详情页 `rule_book_info_json` 等未开放编辑的列不由本结构承载，存储层保持原值。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookSourceRuleEdit {
    pub source_id: String,
    pub book_url_pattern: String,
    pub explore_url: String,
    pub search_url: String,
    pub rule_search_json: Option<String>,
    pub rule_explore_json: Option<String>,
    pub rule_toc_json: Option<String>,
    pub rule_content_json: Option<String>,
    pub header_json: Option<String>,
    pub variable_comment: String,
    pub concurrent_rate: Option<i64>,
    pub js_lib: String,
}

impl BookSourceRuleEdit {
    /// 以现有书源为底稿，保留未开放编辑的规则列与未知 JSON 键。
    pub fn from_source(source: &crate::BookSource) -> Self {
        Self {
            source_id: source.id.clone(),
            book_url_pattern: source.book_url_pattern.clone(),
            explore_url: source.explore_url.clone(),
            search_url: source.search_url.clone(),
            rule_search_json: source.rule_search_json.clone(),
            rule_explore_json: source.rule_explore_json.clone(),
            rule_toc_json: source.rule_toc_json.clone(),
            rule_content_json: source.rule_content_json.clone(),
            header_json: source.header_json.clone(),
            variable_comment: source.variable_comment.clone(),
            concurrent_rate: source.concurrent_rate,
            js_lib: source.js_lib.clone(),
        }
    }
}
