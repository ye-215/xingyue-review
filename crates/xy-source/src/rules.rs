//! Legado 书源规则组（SearchRule/ExploreRule/BookInfoRule/TocRule/ContentRule）字段映射。
//! 规则组既可能是 JSON 对象也可能是 JSON 字符串，缺失/null 字段统一按空串处理。

use serde_json::Value;
use xy_domain::BookSource;

fn parse_group_value(v: &Value) -> Value {
    match v {
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                Value::Null
            } else {
                serde_json::from_str::<Value>(t).unwrap_or(Value::Null)
            }
        }
        other => other.clone(),
    }
}

fn source_raw_value(source: &BookSource) -> Value {
    serde_json::from_str::<Value>(&source.raw_json).unwrap_or(Value::Null)
}

fn group(source: &BookSource, struct_field: &str, raw_key: &str) -> Value {
    let direct = parse_group_value(&Value::String(struct_field.to_string()));
    if direct.is_object() {
        return direct;
    }
    let raw = source_raw_value(source);
    raw.get(raw_key)
        .map(parse_group_value)
        .unwrap_or(Value::Null)
}

fn s(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchRule {
    pub check_key_word: String,
    pub book_list: String,
    pub name: String,
    pub author: String,
    pub intro: String,
    pub kind: String,
    pub last_chapter: String,
    pub update_time: String,
    pub book_url: String,
    pub cover_url: String,
    pub word_count: String,
}

impl SearchRule {
    pub fn from_value(v: &Value) -> Self {
        Self {
            check_key_word: s(v, "checkKeyWord"),
            book_list: s(v, "bookList"),
            name: s(v, "name"),
            author: s(v, "author"),
            intro: s(v, "intro"),
            kind: s(v, "kind"),
            last_chapter: s(v, "lastChapter"),
            update_time: s(v, "updateTime"),
            book_url: s(v, "bookUrl"),
            cover_url: s(v, "coverUrl"),
            word_count: s(v, "wordCount"),
        }
    }

    pub fn for_search(source: &BookSource) -> Self {
        Self::from_value(&group(source, &source.rule_search_json, "ruleSearch"))
    }

    /// 发现规则：逐字段优先 `ruleExplore`，缺失时回退 `ruleSearch`（Legado 常见写法）。
    pub fn for_explore(source: &BookSource) -> Self {
        let ex = Self::from_value(&group(source, &source.rule_explore_json, "ruleExplore"));
        let sr = Self::for_search(source);
        if ex.book_list.is_empty() {
            return sr;
        }
        Self {
            check_key_word: ex.check_key_word,
            book_list: ex.book_list,
            name: first_nonempty(ex.name, sr.name),
            author: first_nonempty(ex.author, sr.author),
            intro: first_nonempty(ex.intro, sr.intro),
            kind: first_nonempty(ex.kind, sr.kind),
            last_chapter: first_nonempty(ex.last_chapter, sr.last_chapter),
            update_time: first_nonempty(ex.update_time, sr.update_time),
            book_url: first_nonempty(ex.book_url, sr.book_url),
            cover_url: first_nonempty(ex.cover_url, sr.cover_url),
            word_count: first_nonempty(ex.word_count, sr.word_count),
        }
    }
}

fn first_nonempty(a: String, b: String) -> String {
    if a.is_empty() {
        b
    } else {
        a
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BookInfoRule {
    pub init: String,
    pub name: String,
    pub author: String,
    pub intro: String,
    pub kind: String,
    pub last_chapter: String,
    pub update_time: String,
    pub cover_url: String,
    pub toc_url: String,
    pub word_count: String,
}

impl BookInfoRule {
    pub fn for_source(source: &BookSource) -> Self {
        let v = group(source, &source.rule_book_info_json, "ruleBookInfo");
        Self {
            init: s(&v, "init"),
            name: s(&v, "name"),
            author: s(&v, "author"),
            intro: s(&v, "intro"),
            kind: s(&v, "kind"),
            last_chapter: s(&v, "lastChapter"),
            update_time: s(&v, "updateTime"),
            cover_url: s(&v, "coverUrl"),
            toc_url: s(&v, "tocUrl"),
            word_count: s(&v, "wordCount"),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TocRule {
    pub pre_update_js: String,
    pub chapter_list: String,
    pub chapter_name: String,
    pub chapter_url: String,
    pub is_volume: String,
    pub is_vip: String,
    pub update_time: String,
    pub next_toc_url: String,
    pub format_js: String,
}

impl TocRule {
    pub fn for_source(source: &BookSource) -> Self {
        let v = group(source, &source.rule_toc_json, "ruleToc");
        Self {
            pre_update_js: s(&v, "preUpdateJs"),
            chapter_list: s(&v, "chapterList"),
            chapter_name: s(&v, "chapterName"),
            chapter_url: s(&v, "chapterUrl"),
            is_volume: s(&v, "isVolume"),
            is_vip: s(&v, "isVip"),
            update_time: s(&v, "updateTime"),
            next_toc_url: s(&v, "nextTocUrl"),
            format_js: s(&v, "formatJs"),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContentRule {
    pub content: String,
    pub title: String,
    pub next_content_url: String,
    pub replace_regex: String,
    pub source_regex: String,
}

impl ContentRule {
    pub fn for_source(source: &BookSource) -> Self {
        let v = group(source, &source.rule_content_json, "ruleContent");
        Self {
            content: s(&v, "content"),
            title: s(&v, "title"),
            next_content_url: s(&v, "nextContentUrl"),
            replace_regex: s(&v, "replaceRegex"),
            source_regex: s(&v, "sourceRegex"),
        }
    }
}
