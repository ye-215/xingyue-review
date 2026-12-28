//! 书源六页签规则字段规格与只读/可编辑投影（WIN-009）。
use crate::form_state::SourceRuleDraft;
use crate::RuleFieldItem;

pub(super) struct FieldSpec {
    key: &'static str,
    label: &'static str,
    multiline: bool,
    readonly: bool,
}

pub(super) const fn f(key: &'static str, label: &'static str) -> FieldSpec {
    FieldSpec {
        key,
        label,
        multiline: false,
        readonly: false,
    }
}
pub(super) const fn m(key: &'static str, label: &'static str) -> FieldSpec {
    FieldSpec {
        key,
        label,
        multiline: true,
        readonly: false,
    }
}
pub(super) const fn ro(key: &'static str, label: &'static str) -> FieldSpec {
    FieldSpec {
        key,
        label,
        multiline: false,
        readonly: true,
    }
}

pub(super) const BASIC_EXTRA: &[FieldSpec] = &[
    ro("login_url", "登录URL"),
    ro("login_ui", "登录UI"),
    ro("login_check_js", "登录检查JS"),
    ro("cover_decrypt", "封面解密"),
    f("book_url_pattern", "书籍URL正则"),
    m("header_json", "请求头"),
    m("variable_comment", "变量说明"),
    f("concurrent_rate", "并发率"),
    m("js_lib", "jsLib"),
];

pub(super) const SEARCH_FIELDS: &[FieldSpec] = &[
    f("bookList", "书籍列表规则"),
    f("author", "作者规则"),
    f("kind", "分类规则"),
    f("wordCount", "字数规则"),
    f("lastChapter", "最新章节规则"),
    f("coverUrl", "封面规则"),
    f("bookUrl", "详情页URL规则"),
];

pub(super) const EXPLORE_FIELDS: &[FieldSpec] = &[
    f("bookList", "书籍列表规则"),
    f("name", "书名规则"),
    f("author", "作者规则"),
    f("kind", "分类规则"),
    f("wordCount", "字数规则"),
    f("lastChapter", "最新章节规则"),
    f("intro", "简介规则"),
    f("coverUrl", "封面规则"),
    f("tocUrl", "目录URL规则"),
    f("canReName", "允许修改作者名"),
    f("downloadUrls", "下载URL规则"),
    f("relatedBooks", "关连书籍"),
];

pub(super) const DETAIL_FIELDS: &[FieldSpec] = &[
    f("init", "初始化规则"),
    f("name", "书名规则"),
    f("author", "作者规则"),
    f("canReName", "允许修改作者名"),
    f("kind", "分类规则"),
    f("wordCount", "字数规则"),
    f("lastChapter", "最新章节规则"),
    f("intro", "简介规则"),
    f("coverUrl", "封面规则"),
    f("tocUrl", "目录URL规则"),
    f("downloadUrls", "下载URL规则"),
];

pub(super) const TOC_FIELDS: &[FieldSpec] = &[
    m("preUpdateJs", "更新之前JS"),
    f("chapterList", "目录列表规则"),
    f("chapterName", "章节名称规则"),
    f("chapterUrl", "章节URL规则"),
    m("formatJs", "格式化规则"),
    f("isVolume", "Volume标识"),
    f("updateTime", "更新时间"),
    f("isVip", "VIP标识"),
    f("isPay", "购买标识"),
    f("nextTocUrl", "目录下一页规则"),
];

pub(super) const CONTENT_FIELDS: &[FieldSpec] = &[
    f("content", "正文规则"),
    f("subContent", "副文规则"),
    f("nextContentUrl", "正文下一页URL规则"),
    f("sourceRegex", "资源规则"),
    f("replaceRegex", "替换规则"),
    f("imageStyle", "图片样式"),
    f("imageDecode", "图片解密"),
    f("payAction", "购买操作"),
    m("callBackJs", "callBackJs"),
];

pub(super) fn item(
    key: &str,
    label: &str,
    value: String,
    multiline: bool,
    readonly: bool,
) -> RuleFieldItem {
    RuleFieldItem {
        key: key.into(),
        label: label.into(),
        value: value.into(),
        multiline,
        readonly,
    }
}

pub(super) fn json_value_text(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => String::new(),
        serde_json::Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// 追加某页签的规则 JSON 字段；空串为可编辑占位，非法 JSON 只读保留原文。
pub(super) fn push_rule_fields(
    out: &mut Vec<RuleFieldItem>,
    raw: &str,
    specs: &[FieldSpec],
    key_prefix: &str,
    page_label: &str,
    invalid_key: &str,
) {
    if raw.trim().is_empty() {
        for spec in specs {
            out.push(item(
                &format!("{key_prefix}{}", spec.key),
                spec.label,
                String::new(),
                spec.multiline,
                spec.readonly,
            ));
        }
        return;
    }
    match serde_json::from_str::<serde_json::Value>(raw) {
        Ok(serde_json::Value::Object(map)) => {
            for spec in specs {
                let value = map.get(spec.key).map(json_value_text).unwrap_or_default();
                let value = if spec.readonly && value.is_empty() {
                    "---".into()
                } else {
                    value
                };
                out.push(item(
                    &format!("{key_prefix}{}", spec.key),
                    spec.label,
                    value,
                    spec.multiline,
                    spec.readonly,
                ));
            }
        }
        _ => out.push(item(
            invalid_key,
            &format!("{page_label}规则 JSON（解析失败，只读保留）"),
            raw.to_string(),
            true,
            true,
        )),
    }
}

pub(super) fn active_fields(draft: &SourceRuleDraft, tab: i32) -> Vec<RuleFieldItem> {
    let mut out = Vec::new();
    match tab {
        0 => {
            for spec in BASIC_EXTRA {
                let value = match spec.key {
                    "book_url_pattern" => draft.book_url_pattern.clone(),
                    "header_json" => draft.header_json.clone(),
                    "variable_comment" => draft.variable_comment.clone(),
                    "concurrent_rate" => draft.concurrent_rate.clone(),
                    "js_lib" => draft.js_lib.clone(),
                    _ => {
                        if spec.readonly {
                            "---".into()
                        } else {
                            String::new()
                        }
                    }
                };
                out.push(item(
                    spec.key,
                    spec.label,
                    value,
                    spec.multiline,
                    spec.readonly,
                ));
            }
        }
        1 => {
            out.push(item(
                "search_url",
                "搜索地址（URL）",
                draft.search_url.clone(),
                false,
                false,
            ));
            push_rule_fields(
                &mut out,
                &draft.rule_search_json,
                SEARCH_FIELDS,
                "rule_search.",
                "搜索",
                "invalid_search_json",
            );
        }
        2 => {
            out.push(item(
                "explore_url",
                "发现地址规则",
                draft.explore_url.clone(),
                false,
                false,
            ));
            push_rule_fields(
                &mut out,
                &draft.rule_explore_json,
                EXPLORE_FIELDS,
                "rule_explore.",
                "发现",
                "invalid_explore_json",
            );
        }
        3 => push_rule_fields(
            &mut out,
            &draft.rule_book_info_json,
            DETAIL_FIELDS,
            "rule_book_info.",
            "详情",
            "invalid_detail_json",
        ),
        4 => push_rule_fields(
            &mut out,
            &draft.rule_toc_json,
            TOC_FIELDS,
            "rule_toc.",
            "目录",
            "invalid_toc_json",
        ),
        _ => push_rule_fields(
            &mut out,
            &draft.rule_content_json,
            CONTENT_FIELDS,
            "rule_content.",
            "正文",
            "invalid_content_json",
        ),
    }
    out
}
