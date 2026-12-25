use std::sync::Arc;

use crate::source::{
    DictRuleInput, ReplaceRuleInput, Rule, RuleRepository, RuleSaveRequest, TxtTocRuleInput,
};
use crate::ReadingError;

pub struct SaveRule {
    rules: Arc<dyn RuleRepository>,
}

impl SaveRule {
    pub fn new(rules: Arc<dyn RuleRepository>) -> Self {
        Self { rules }
    }

    pub fn execute(&self, request: &RuleSaveRequest, now_ms: i64) -> Result<Rule, ReadingError> {
        match request {
            RuleSaveRequest::Replace(input) => {
                let normalized = normalize_replace(input)?;
                self.rules
                    .save_replace_rule(&normalized, now_ms)
                    .map(Rule::Replace)
            }
            RuleSaveRequest::Txt(input) => {
                let normalized = normalize_txt(input)?;
                self.rules
                    .save_txt_toc_rule(&normalized, now_ms)
                    .map(Rule::Txt)
            }
            RuleSaveRequest::Dict(input) => {
                let normalized = normalize_dict(input)?;
                self.rules
                    .save_dict_rule(&normalized, now_ms)
                    .map(Rule::Dict)
            }
        }
    }
}

fn normalize_replace(input: &ReplaceRuleInput) -> Result<ReplaceRuleInput, ReadingError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(ReadingError::InvalidInput("规则名称不能为空".into()));
    }
    if input.pattern.trim().is_empty() {
        return Err(ReadingError::InvalidInput(
            "替换净化的匹配模式不能为空".into(),
        ));
    }
    if !input.scope_title && !input.scope_content {
        return Err(ReadingError::InvalidInput(
            "替换净化至少需要作用于标题或正文".into(),
        ));
    }
    if input.timeout_ms <= 0 {
        return Err(ReadingError::InvalidInput("正则超时必须大于 0".into()));
    }
    Ok(ReplaceRuleInput {
        id: input.id.clone(),
        name: name.to_string(),
        group_name: input.group_name.trim().to_string(),
        pattern: input.pattern.clone(),
        replacement: input.replacement.clone(),
        is_regex: input.is_regex,
        scope_title: input.scope_title,
        scope_content: input.scope_content,
        scope: input.scope.trim().to_string(),
        exclude_scope: input.exclude_scope.trim().to_string(),
        timeout_ms: input.timeout_ms,
        is_enabled: input.is_enabled,
        sort_order: input.sort_order,
    })
}

fn normalize_txt(input: &TxtTocRuleInput) -> Result<TxtTocRuleInput, ReadingError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(ReadingError::InvalidInput("规则名称不能为空".into()));
    }
    if input.chapter_rule.trim().is_empty() && input.volume_rule.trim().is_empty() {
        return Err(ReadingError::InvalidInput(
            "TXT 目录规则至少需要填写章节规则或卷名规则".into(),
        ));
    }
    Ok(TxtTocRuleInput {
        id: input.id.clone(),
        name: name.to_string(),
        chapter_rule: input.chapter_rule.clone(),
        volume_rule: input.volume_rule.clone(),
        example: input.example.trim().to_string(),
        is_enabled: input.is_enabled,
        sort_order: input.sort_order,
    })
}

fn normalize_dict(input: &DictRuleInput) -> Result<DictRuleInput, ReadingError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(ReadingError::InvalidInput("规则名称不能为空".into()));
    }
    if input.url_rule.trim().is_empty() {
        return Err(ReadingError::InvalidInput("词典查词 URL 不能为空".into()));
    }
    Ok(DictRuleInput {
        id: input.id.clone(),
        name: name.to_string(),
        url_rule: input.url_rule.trim().to_string(),
        show_rule: input.show_rule.clone(),
        is_enabled: input.is_enabled,
        sort_order: input.sort_order,
    })
}
