use crate::*;
use xy_reader_app::BookSourceUiItem;
use xy_reader_model::{BookSource, SourceCheckResult, SourceCheckStatus};

const SOURCE_CHECK_OFF: i32 = 0;
const SOURCE_CHECK_OK: i32 = 1;
const SOURCE_CHECK_PARTIAL: i32 = 2;

fn non_empty_text(value: &str) -> bool {
    !value.trim().is_empty()
}

fn non_empty_rule(value: &Option<String>) -> bool {
    value.as_deref().is_some_and(|text| !text.trim().is_empty())
}

/// 五项规则校验状态仅基于已保存书源字段重算，不发起网络请求：
/// 0 = 停用/缺失（—），1 = 完整（✓），2 = 发现开启但缺入口（部分）。
fn source_check_tones(source: &BookSource) -> [i32; 5] {
    if !source.is_enabled {
        return [SOURCE_CHECK_OFF; 5];
    }
    let search = if non_empty_text(&source.search_url) || non_empty_rule(&source.rule_search_json) {
        SOURCE_CHECK_OK
    } else {
        SOURCE_CHECK_OFF
    };
    let detail = if non_empty_rule(&source.rule_book_info_json) {
        SOURCE_CHECK_OK
    } else {
        SOURCE_CHECK_OFF
    };
    let toc = if non_empty_rule(&source.rule_toc_json) {
        SOURCE_CHECK_OK
    } else {
        SOURCE_CHECK_OFF
    };
    let content = if non_empty_rule(&source.rule_content_json) {
        SOURCE_CHECK_OK
    } else {
        SOURCE_CHECK_OFF
    };
    let explore = if !source.is_explore_enabled {
        SOURCE_CHECK_OFF
    } else if non_empty_text(&source.explore_url) || non_empty_rule(&source.rule_explore_json) {
        SOURCE_CHECK_OK
    } else {
        SOURCE_CHECK_PARTIAL
    };
    [search, detail, toc, content, explore]
}

pub(crate) fn empty_source_item() -> SourceItem {
    SourceItem {
        index: -1,
        title: "".into(),
        subtitle: "".into(),
        state: "".into(),
        enabled: false,
        group: "".into(),
        url: "".into(),
        comment: "".into(),
        search_tone: SOURCE_CHECK_OFF,
        detail_tone: SOURCE_CHECK_OFF,
        toc_tone: SOURCE_CHECK_OFF,
        content_tone: SOURCE_CHECK_OFF,
        explore_tone: SOURCE_CHECK_OFF,
    }
}

fn source_state_text(enabled: bool, check: Option<&SourceCheckResult>) -> String {
    let base = if enabled { "已启用" } else { "已停用" };
    match check {
        Some(result) if result.status == SourceCheckStatus::Passed => format!("{base} · 校验通过"),
        Some(result) if result.status == SourceCheckStatus::Failed => match result.failed_stage {
            Some(stage) => format!("{base} · 校验失败（{}）", stage.as_str()),
            None => format!("{base} · 校验失败"),
        },
        Some(_) => format!("{base} · 已取消校验"),
        None => base.to_string(),
    }
}

pub(crate) fn project_source_item(
    raw: &xy_reader_model::BookSourceListItem,
    ui: &BookSourceUiItem,
    check: Option<&SourceCheckResult>,
) -> SourceItem {
    let tones = source_check_tones(&raw.source);
    let group_label = if ui.group_text.is_empty() {
        "未分组"
    } else {
        ui.group_text.as_str()
    };
    SourceItem {
        index: ui.index,
        title: ui.name.clone().into(),
        subtitle: format!("{} · {}", group_label, ui.source_type_label).into(),
        state: source_state_text(ui.is_enabled, check).into(),
        enabled: ui.is_enabled,
        group: ui.group_text.clone().into(),
        url: raw.source.source_url.clone().into(),
        comment: raw.source.comment.clone().into(),
        search_tone: tones[0],
        detail_tone: tones[1],
        toc_tone: tones[2],
        content_tone: tones[3],
        explore_tone: tones[4],
    }
}

pub(crate) fn source_matches(
    raw: &xy_reader_model::BookSourceListItem,
    ui: &BookSourceUiItem,
    filter: i32,
    query: &str,
) -> bool {
    let status_ok = match filter {
        1 => ui.is_enabled,
        2 => !ui.is_enabled,
        _ => true,
    };
    if !status_ok {
        return false;
    }
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return true;
    }
    ui.name.to_lowercase().contains(&query)
        || raw.source.source_url.to_lowercase().contains(&query)
        || ui.group_text.to_lowercase().contains(&query)
        || raw
            .group_names
            .iter()
            .any(|group| group.to_lowercase().contains(&query))
}
