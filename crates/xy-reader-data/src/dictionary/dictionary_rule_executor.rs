use xy_reader_model::{DictRule, DictionaryMatch};

/// Data 内部窄端口：只负责执行单条词典规则，不接触规则仓储或 Core 用例。
pub trait DictionaryRuleExecutor: Send + Sync {
    /// `Ok(Some(_))` 表示命中；`Ok(None)` 表示规则正常执行但未命中；
    /// `Err(message)` 表示规则执行失败（由仓储收集为 `RuleFailed`）。
    fn execute(&self, rule: &DictRule, query: &str) -> Result<Option<DictionaryMatch>, String>;
}

/// 夹具执行器：只识别 `fixture://dict` 与固定示例词，不联网、不伪造其他规则释义。
pub struct FixtureDictionaryExecutor;

impl FixtureDictionaryExecutor {
    pub const URL_RULE: &'static str = "fixture://dict";
    pub const UNWIRED_MESSAGE: &'static str = "词典规则执行器尚未接入网络/规则引擎";

    fn fixture_entry(query: &str) -> Option<(String, String)> {
        match query {
            "星阅" => Some((
                "星阅".to_string(),
                "星阅：本切片内置示例词条，用于验证词典查词命中、规则名与来源展示。".to_string(),
            )),
            "剑" | "剑意" => Some((
                "剑意".to_string(),
                "剑意：剑修以心御剑所凝之意；示例词条，仅用于 VS-21 夹具验证。".to_string(),
            )),
            _ => None,
        }
    }
}

impl DictionaryRuleExecutor for FixtureDictionaryExecutor {
    fn execute(&self, rule: &DictRule, query: &str) -> Result<Option<DictionaryMatch>, String> {
        if rule.url_rule.trim() != Self::URL_RULE {
            return Err(Self::UNWIRED_MESSAGE.to_string());
        }
        let Some((title, definition)) = Self::fixture_entry(query) else {
            return Ok(None);
        };
        Ok(Some(DictionaryMatch {
            rule_id: rule.id.clone(),
            rule_name: rule.name.clone(),
            title,
            definition,
            source: Self::URL_RULE.to_string(),
        }))
    }
}
