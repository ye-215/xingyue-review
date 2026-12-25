use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleKind {
    Replace,
    Txt,
    Dict,
}

impl RuleKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Replace => "replace",
            Self::Txt => "txt",
            Self::Dict => "dict",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Replace => "替换净化",
            Self::Txt => "TXT 目录规则",
            Self::Dict => "词典规则",
        }
    }
}

/// 替换净化规则：字段口径对齐 XY-SPEC-006 `replace_rules`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplaceRule {
    pub id: String,
    pub name: String,
    pub group_name: String,
    pub pattern: String,
    pub replacement: String,
    pub is_regex: bool,
    pub scope_title: bool,
    pub scope_content: bool,
    pub scope: String,
    pub exclude_scope: String,
    pub timeout_ms: i64,
    pub is_enabled: bool,
    pub sort_order: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

/// TXT 目录规则：字段口径对齐 XY-SPEC-006 `txt_toc_rules`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TxtTocRule {
    pub id: String,
    pub name: String,
    pub chapter_rule: String,
    pub volume_rule: String,
    pub example: String,
    pub is_enabled: bool,
    pub sort_order: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

/// 词典规则：字段口径对齐 XY-SPEC-006 `dict_rules`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DictRule {
    pub id: String,
    pub name: String,
    pub url_rule: String,
    pub show_rule: String,
    pub is_enabled: bool,
    pub sort_order: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rule {
    Replace(ReplaceRule),
    Txt(TxtTocRule),
    Dict(DictRule),
}

impl Rule {
    pub fn kind(&self) -> RuleKind {
        match self {
            Self::Replace(_) => RuleKind::Replace,
            Self::Txt(_) => RuleKind::Txt,
            Self::Dict(_) => RuleKind::Dict,
        }
    }

    pub fn id(&self) -> &str {
        match self {
            Self::Replace(rule) => &rule.id,
            Self::Txt(rule) => &rule.id,
            Self::Dict(rule) => &rule.id,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Replace(rule) => &rule.name,
            Self::Txt(rule) => &rule.name,
            Self::Dict(rule) => &rule.name,
        }
    }

    pub fn is_enabled(&self) -> bool {
        match self {
            Self::Replace(rule) => rule.is_enabled,
            Self::Txt(rule) => rule.is_enabled,
            Self::Dict(rule) => rule.is_enabled,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplaceRuleInput {
    pub id: Option<String>,
    pub name: String,
    pub group_name: String,
    pub pattern: String,
    pub replacement: String,
    pub is_regex: bool,
    pub scope_title: bool,
    pub scope_content: bool,
    pub scope: String,
    pub exclude_scope: String,
    pub timeout_ms: i64,
    pub is_enabled: bool,
    pub sort_order: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxtTocRuleInput {
    pub id: Option<String>,
    pub name: String,
    pub chapter_rule: String,
    pub volume_rule: String,
    pub example: String,
    pub is_enabled: bool,
    pub sort_order: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictRuleInput {
    pub id: Option<String>,
    pub name: String,
    pub url_rule: String,
    pub show_rule: String,
    pub is_enabled: bool,
    pub sort_order: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleSaveRequest {
    Replace(ReplaceRuleInput),
    Txt(TxtTocRuleInput),
    Dict(DictRuleInput),
}

/// 规则表单字段：排序序号解析（UI Binder 不再自行解析/吞错）。
pub fn parse_rule_sort_order(text: &str) -> Result<i64, String> {
    text.trim()
        .parse::<i64>()
        .map_err(|_| "排序必须是整数".to_string())
}

/// 规则表单字段：正则超时毫秒解析与正值校验。
pub fn parse_rule_timeout_ms(text: &str) -> Result<i64, String> {
    let value = text
        .trim()
        .parse::<i64>()
        .map_err(|_| "正则超时必须是整数".to_string())?;
    if value <= 0 {
        return Err("正则超时必须大于 0 毫秒".to_string());
    }
    Ok(value)
}

#[cfg(test)]
mod validation_tests {
    use super::*;

    #[test]
    fn parses_rule_form_numbers() {
        assert_eq!(parse_rule_sort_order(" 12 "), Ok(12));
        assert!(parse_rule_sort_order("x").is_err());
        assert_eq!(parse_rule_timeout_ms("3000"), Ok(3000));
        assert!(parse_rule_timeout_ms("0").is_err());
        assert!(parse_rule_timeout_ms("-1").is_err());
    }
}
