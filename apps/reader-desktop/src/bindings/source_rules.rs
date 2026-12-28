//! 书源管理右栏六页签规则表单（WIN-009）：字段规格、草稿读写、字段模型投影与回调。
//! 只通过 Binder 与 Feature/存储交互；未知 JSON 键保留，非法 JSON 页签只读保留原文。

use std::cell::RefCell;
use std::rc::Rc;

use slint::{ComponentHandle, ModelRc, VecModel};
use xy_reader_model::{BookSource, BookSourceRuleEdit};

use super::source_rule_fields::active_fields;
use crate::form_state::SourceRuleDraft;
use crate::{AppState, ReaderSliceWindow, SearchUi};

fn pretty_or_raw(raw: &Option<String>) -> String {
    let Some(raw) = raw.as_deref().filter(|s| !s.trim().is_empty()) else {
        return String::new();
    };
    serde_json::from_str::<serde_json::Value>(raw)
        .ok()
        .and_then(|value| serde_json::to_string_pretty(&value).ok())
        .unwrap_or_else(|| raw.to_string())
}

/// 从持久化书源构造规则草稿并写入 AppState；切换/重置/写后刷新共用。
pub(super) fn load_rule_draft(state: &Rc<RefCell<AppState>>, source: &BookSource) {
    let draft = SourceRuleDraft {
        book_url_pattern: source.book_url_pattern.clone(),
        header_json: pretty_or_raw(&source.header_json),
        variable_comment: source.variable_comment.clone(),
        concurrent_rate: source
            .concurrent_rate
            .map(|v| v.to_string())
            .unwrap_or_default(),
        js_lib: source.js_lib.clone(),
        search_url: source.search_url.clone(),
        explore_url: source.explore_url.clone(),
        rule_search_json: pretty_or_raw(&source.rule_search_json),
        rule_explore_json: pretty_or_raw(&source.rule_explore_json),
        rule_toc_json: pretty_or_raw(&source.rule_toc_json),
        rule_content_json: pretty_or_raw(&source.rule_content_json),
        rule_book_info_json: pretty_or_raw(&source.rule_book_info_json),
    };
    state.borrow_mut().source_rules = Some(draft);
}

pub(super) fn active_rule_draft(state: &Rc<RefCell<AppState>>) -> SourceRuleDraft {
    state.borrow().source_rules.clone().unwrap_or_default()
}

/// 重新投影当前页签字段模型到 SearchUi global。
pub(super) fn project_active_fields(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let draft = active_rule_draft(state);
    let tab = window
        .global::<SearchUi>()
        .get_source_rule_tab()
        .clamp(0, 5);
    let items = active_fields(&draft, tab);
    window
        .global::<SearchUi>()
        .set_source_rule_fields(ModelRc::new(VecModel::from(items)));
}

fn set_json_key(
    raw: &mut String,
    key: &str,
    value: &str,
    label: &str,
    bool_value: bool,
) -> Result<(), String> {
    let mut object = if raw.trim().is_empty() {
        serde_json::Map::new()
    } else {
        match serde_json::from_str::<serde_json::Value>(raw) {
            Ok(serde_json::Value::Object(map)) => map,
            _ => return Err(format!("{label} JSON 格式错误，当前页签已只读保留原文")),
        }
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        object.remove(key);
    } else if bool_value && matches!(trimmed.to_ascii_lowercase().as_str(), "true" | "false") {
        // Legado canReName 为布尔语义；输入 true/false 时按布尔写回，其余文本保留字符串原文。
        object.insert(
            key.to_string(),
            serde_json::Value::Bool(trimmed.eq_ignore_ascii_case("true")),
        );
    } else {
        object.insert(
            key.to_string(),
            serde_json::Value::String(value.to_string()),
        );
    }
    *raw = if object.is_empty() {
        String::new()
    } else {
        serde_json::Value::Object(object).to_string()
    };
    Ok(())
}

fn apply_field_edit(draft: &mut SourceRuleDraft, key: &str, value: &str) -> Result<(), String> {
    match key {
        "book_url_pattern" => draft.book_url_pattern = value.to_string(),
        "header_json" => draft.header_json = value.to_string(),
        "variable_comment" => draft.variable_comment = value.to_string(),
        "concurrent_rate" => draft.concurrent_rate = value.to_string(),
        "js_lib" => draft.js_lib = value.to_string(),
        "search_url" => draft.search_url = value.to_string(),
        "explore_url" => draft.explore_url = value.to_string(),
        _ => {
            if let Some(key) = key.strip_prefix("rule_search.") {
                return set_json_key(&mut draft.rule_search_json, key, value, "搜索规则", false);
            }
            if let Some(key) = key.strip_prefix("rule_explore.") {
                return set_json_key(&mut draft.rule_explore_json, key, value, "发现规则", false);
            }
            if let Some(key) = key.strip_prefix("rule_book_info.") {
                return set_json_key(
                    &mut draft.rule_book_info_json,
                    key,
                    value,
                    "详情规则",
                    key == "canReName",
                );
            }
            if let Some(key) = key.strip_prefix("rule_toc.") {
                return set_json_key(&mut draft.rule_toc_json, key, value, "目录规则", false);
            }
            if let Some(key) = key.strip_prefix("rule_content.") {
                return set_json_key(&mut draft.rule_content_json, key, value, "正文规则", false);
            }
        }
    }
    Ok(())
}

fn normalize_json_object(raw: &str, label: &str) -> Result<Option<String>, String> {
    if raw.trim().is_empty() {
        return Ok(None);
    }
    let value: serde_json::Value =
        serde_json::from_str(raw).map_err(|_| format!("{label}不是合法 JSON"))?;
    let serde_json::Value::Object(map) = value else {
        return Err(format!("{label}必须是 JSON 对象"));
    };
    if map.is_empty() {
        Ok(None)
    } else {
        Ok(Some(serde_json::Value::Object(map).to_string()))
    }
}

/// 规则列：非法 JSON 或非对象原文视为只读保留，不覆盖；仅合法对象整理为紧凑 JSON。
fn normalize_rule_json(raw: &str) -> Option<String> {
    if raw.trim().is_empty() {
        return None;
    }
    match serde_json::from_str::<serde_json::Value>(raw) {
        Ok(serde_json::Value::Object(map)) if map.is_empty() => None,
        Ok(serde_json::Value::Object(map)) => Some(serde_json::Value::Object(map).to_string()),
        _ => Some(raw.to_string()),
    }
}

/// 将当前规则草稿校验并整理为持久化载荷（保存失败时草稿保留）。
pub(super) fn build_rule_edit(
    state: &Rc<RefCell<AppState>>,
    source_id: &str,
) -> Result<BookSourceRuleEdit, String> {
    rules_from_draft(&active_rule_draft(state), source_id)
}

fn rules_from_draft(
    draft: &SourceRuleDraft,
    source_id: &str,
) -> Result<BookSourceRuleEdit, String> {
    let concurrent_rate = match draft.concurrent_rate.trim() {
        "" => None,
        text => {
            let rate = text
                .parse::<i64>()
                .map_err(|_| "并发率需为非负整数".to_string())?;
            if rate < 0 {
                return Err("并发率需为非负整数".into());
            }
            Some(rate)
        }
    };
    Ok(BookSourceRuleEdit {
        source_id: source_id.to_string(),
        book_url_pattern: draft.book_url_pattern.trim().to_string(),
        explore_url: draft.explore_url.trim().to_string(),
        search_url: draft.search_url.trim().to_string(),
        rule_search_json: normalize_rule_json(&draft.rule_search_json),
        rule_explore_json: normalize_rule_json(&draft.rule_explore_json),
        rule_book_info_json: normalize_rule_json(&draft.rule_book_info_json),
        rule_toc_json: normalize_rule_json(&draft.rule_toc_json),
        rule_content_json: normalize_rule_json(&draft.rule_content_json),
        header_json: normalize_json_object(&draft.header_json, "请求头")?,
        variable_comment: draft.variable_comment.trim().to_string(),
        concurrent_rate,
        js_lib: draft.js_lib.clone(),
    })
}

pub(super) fn install_source_rule_bindings(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let ui = window.global::<SearchUi>();
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_set_source_rule_tab(move |tab| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let tab = tab.clamp(0, 5);
            window.global::<SearchUi>().set_source_rule_tab(tab);
            project_active_fields(&state, &window);
        });
    }
    let ui = window.global::<SearchUi>();
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_source_rule_field_edited(move |key, value| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let error = {
                let mut borrowed = state.borrow_mut();
                match borrowed.source_rules.as_mut() {
                    Some(draft) => apply_field_edit(draft, key.as_str(), value.as_str()).err(),
                    None => None,
                }
            };
            if let Some(message) = error {
                window.global::<SearchUi>().set_source_error(message.into());
            }
        });
    }
}

#[cfg(test)]
#[path = "source_rules_tests.rs"]
mod tests;
