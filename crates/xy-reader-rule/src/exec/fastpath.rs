//! 纯 CSS 快路径：预编译选择器线程本地缓存（有界），避免同一规则重复解析选择器。

use std::cell::RefCell;
use std::collections::HashMap;

use scraper::{ElementRef, Html, Selector};

use super::css::normalize_css_attr;

const CSS_CACHE_CAP: usize = 256;

thread_local! {
    static CSS_CACHE: RefCell<HashMap<String, Selector>> = RefCell::new(HashMap::new());
}

/// 校验 CSS 选择器（编译期诊断用）。
pub fn validate_css(css: &str) -> Result<(), String> {
    Selector::parse(&normalize_css_attr(css))
        .map(|_| ())
        .map_err(|e| format!("css_parse: {css}: {e:?}"))
}

/// 取预编译选择器（缓存满时整体清空，简单有界）。
pub fn cached_selector(css: &str) -> Result<Selector, String> {
    let normalized = normalize_css_attr(css);
    if let Some(sel) = CSS_CACHE.with(|c| c.borrow().get(&normalized).cloned()) {
        return Ok(sel);
    }
    let sel = Selector::parse(&normalized).map_err(|e| format!("css_parse: {css}: {e:?}"))?;
    CSS_CACHE.with(|c| {
        let mut map = c.borrow_mut();
        if map.len() >= CSS_CACHE_CAP {
            map.clear();
        }
        map.insert(normalized.clone(), sel.clone());
    });
    Ok(sel)
}

/// 纯 CSS 快路径查询。
pub fn select<'a>(doc: &'a Html, css: &str) -> Result<Vec<ElementRef<'a>>, String> {
    let sel = cached_selector(css)?;
    Ok(doc.select(&sel).collect())
}
