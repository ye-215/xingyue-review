use std::sync::Arc;

use crate::source::{BookSourceEdit, BookSourceRepository, BookSourceRuleEdit};
use crate::ReadingError;

pub struct UpdateBookSource {
    sources: Arc<dyn BookSourceRepository>,
}

impl UpdateBookSource {
    pub fn new(sources: Arc<dyn BookSourceRepository>) -> Self {
        Self { sources }
    }

    pub fn execute(&self, edit: &BookSourceEdit, now_ms: i64) -> Result<(), ReadingError> {
        if edit.name.trim().is_empty() {
            return Err(ReadingError::InvalidInput("书源名称不能为空".into()));
        }
        if edit.source_url.trim().is_empty() {
            return Err(ReadingError::InvalidInput("书源 URL 不能为空".into()));
        }
        self.sources.update_source(edit, now_ms)
    }

    /// WIN-009：基础字段与六页签规则字段一起校验后同事务保存。
    pub fn execute_with_rules(
        &self,
        edit: &BookSourceEdit,
        rules: &BookSourceRuleEdit,
        now_ms: i64,
    ) -> Result<(), ReadingError> {
        if edit.name.trim().is_empty() {
            return Err(ReadingError::InvalidInput("书源名称不能为空".into()));
        }
        if edit.source_url.trim().is_empty() {
            return Err(ReadingError::InvalidInput("书源 URL 不能为空".into()));
        }
        if rules.concurrent_rate.is_some_and(|rate| rate < 0) {
            return Err(ReadingError::InvalidInput("并发率需为非负整数".into()));
        }
        validate_json_object("请求头", rules.header_json.as_deref())?;
        if rules.source_id != edit.source_id {
            return Err(ReadingError::InvalidInput("书源标识不一致".into()));
        }
        self.sources.update_source_with_rules(edit, rules, now_ms)
    }
}

/// 空串视为清空；非空必须是 JSON 对象，未知键由上层原样保留。
fn validate_json_object(label: &str, raw: Option<&str>) -> Result<(), ReadingError> {
    let Some(text) = raw.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(());
    };
    let value: serde_json::Value = serde_json::from_str(text)
        .map_err(|_| ReadingError::InvalidInput(format!("{label}不是合法 JSON")))?;
    if !value.is_object() {
        return Err(ReadingError::InvalidInput(format!(
            "{label}必须是 JSON 对象"
        )));
    }
    Ok(())
}
