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
        validate_txt_toc_patterns(input)?;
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
        validate_replace_regex("正则表达式", &input.pattern)?;
    }
    for (label, expression) in [
        ("包含范围", input.scope.trim()),
        ("排除范围", input.exclude_scope.trim()),
    ] {
        if expression.is_empty() {
            continue;
        }
        validate_replace_regex(&format!("{label}正则"), expression)?;
    }
    Ok(())
}

/// 替换净化正则先走线性 `regex`，失败后回退到 `fancy_regex`（固定 lookbehind/回溯类）。
fn validate_replace_regex(label: &str, pattern: &str) -> Result<(), ReadingError> {
    if Regex::new(pattern).is_ok() {
        return Ok(());
    }
    if fancy_regex::RegexBuilder::new(pattern)
        .backtrack_limit(1_000_000)
        .build()
        .is_ok()
    {
        return Ok(());
    }
    let detail = Regex::new(pattern)
        .err()
        .map(|error| error.to_string())
        .unwrap_or_else(|| "语法或后行断言不受当前引擎支持".to_string());
    Err(ReadingError::InvalidInput(format!(
        "{label}无法编译: {detail}"
    )))
}

/// OBS-023：TXT 目录规则保存前静态校验章节/卷名正则，避免坏规则入库后静默回退。
fn validate_txt_toc_patterns(input: &TxtTocRuleInput) -> Result<(), ReadingError> {
    for (label, expression) in [
        ("章节规则", input.chapter_rule.trim()),
        ("卷名规则", input.volume_rule.trim()),
    ] {
        if expression.is_empty() {
            continue;
        }
        Regex::new(expression).map_err(|error| {
            // OBS-023：原始编译细节只进日志，UI 接收短中文安全提示。
            eprintln!("TXT {label}正则编译失败：{error}");
            ReadingError::InvalidInput(format!("TXT {label}正则无法编译，请检查括号与转义"))
        })?;
    }
    Ok(())
}
