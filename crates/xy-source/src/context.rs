//! 阶段上下文：为五个书源阶段注入 COMPAT v0.4 §10.7 规定的默认变量，并生成 JS bindings。

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{json, Value};
use xy_domain::{
    BookSource, CancelToken, JsEvaluator, JsRequest, SourcePhase, XyError, DEFAULT_JS_TIMEOUT,
};
use xy_rule::{state::ContentKind, Env};

/// 把内部 `BookSource` 还原为 Legado 风格 JSON（优先使用 raw_json，供 JS 侧读取全部字段）。
pub fn source_json(source: &BookSource) -> Value {
    if let Ok(v) = serde_json::from_str::<Value>(&source.raw_json) {
        if v.is_object() {
            return v;
        }
    }
    let mut o = serde_json::Map::new();
    o.insert("bookSourceUrl".into(), Value::String(source.url.clone()));
    o.insert("bookSourceName".into(), Value::String(source.name.clone()));
    if let Some(v) = &source.group_name {
        o.insert("bookSourceGroup".into(), Value::String(v.clone()));
    }
    o.insert("bookSourceType".into(), json!(source.source_type));
    o.insert("enabled".into(), Value::Bool(source.enabled));
    o.insert("enabledExplore".into(), Value::Bool(source.enabled_explore));
    o.insert("customOrder".into(), json!(source.sort_order));
    if !source.header_json.trim().is_empty() {
        match serde_json::from_str::<Value>(&source.header_json) {
            Ok(v) => {
                o.insert("header".into(), v);
            }
            Err(_) => {
                o.insert("header".into(), Value::String(source.header_json.clone()));
            }
        }
    }
    for (key, v) in [
        ("loginUrl", &source.login_url),
        ("loginUi", &source.login_ui),
        ("loginCheckJs", &source.login_check_js),
        ("coverDecodeJs", &source.cover_decode_js),
        ("bookUrlPattern", &source.book_url_pattern),
        ("searchUrl", &source.search_url),
        ("exploreUrl", &source.explore_url),
        ("comment", &source.comment),
    ] {
        if let Some(v) = v {
            o.insert(key.into(), Value::String(v.clone()));
        }
    }
    if !source.js_lib.trim().is_empty() {
        o.insert("jsLib".into(), Value::String(source.js_lib.clone()));
    }
    for (key, raw) in [
        ("ruleSearch", &source.rule_search_json),
        ("ruleExplore", &source.rule_explore_json),
        ("ruleBookInfo", &source.rule_book_info_json),
        ("ruleToc", &source.rule_toc_json),
        ("ruleContent", &source.rule_content_json),
    ] {
        if !raw.trim().is_empty() {
            match serde_json::from_str::<Value>(raw) {
                Ok(v) => {
                    o.insert(key.into(), v);
                }
                Err(_) => {
                    o.insert(key.into(), Value::String(raw.clone()));
                }
            }
        }
    }
    Value::Object(o)
}

/// 单阶段运行上下文（单线程持有；`Env` 为 `Rc<RefCell<..>>`，与规则/JS 宿主共享）。
pub struct StageContext {
    pub phase: SourcePhase,
    pub source: BookSource,
    pub env: Rc<RefCell<Env>>,
    pub cancel: CancelToken,
}

impl StageContext {
    fn base(source: &BookSource, phase: SourcePhase, cancel: CancelToken) -> Self {
        let sj = source_json(source);
        let mut env = Env::new(&sj);
        env.source_url = source.url.clone();
        env.source_name = source.name.clone();
        env.js_lib = source.js_lib.clone();
        env.base_url = source.url.clone();
        env.source_json = sj;
        env.cancel = Some(cancel.clone());
        Self {
            phase,
            source: source.clone(),
            env: Rc::new(RefCell::new(env)),
            cancel,
        }
    }

    fn ensure_not_cancelled(&self) -> Result<(), XyError> {
        if self.cancel.is_cancelled() {
            Err(XyError::Cancelled)
        } else {
            Ok(())
        }
    }

    /// 搜索阶段：`key`/`page`/`searchKey` 注入；`page <= 0` 归一到 1。
    pub fn for_search(source: &BookSource, key: &str, page: i64, cancel: CancelToken) -> Self {
        let ctx = Self::base(source, SourcePhase::Search, cancel);
        {
            let mut g = ctx.env.borrow_mut();
            g.page = normalize_page(page);
            g.search_key = key.to_string();
            g.vars.insert("key".into(), key.to_string());
        }
        ctx
    }

    /// 发现阶段：`page` 默认 1。
    pub fn for_explore(source: &BookSource, page: i64, cancel: CancelToken) -> Self {
        let ctx = Self::base(source, SourcePhase::Explore, cancel);
        ctx.env.borrow_mut().page = normalize_page(page);
        ctx
    }

    /// 详情阶段：`baseUrl`/`bookUrl` 注入。
    pub fn for_detail(source: &BookSource, book_url: &str, cancel: CancelToken) -> Self {
        let ctx = Self::base(source, SourcePhase::Detail, cancel);
        {
            let mut g = ctx.env.borrow_mut();
            g.base_url = book_url.to_string();
            g.book = json!({"bookUrl": book_url});
        }
        ctx
    }

    /// 目录阶段：`baseUrl`/`bookUrl`/`tocUrl` 注入（`tocUrl` 多行取首个非空行）。
    pub fn for_toc(
        source: &BookSource,
        book_url: &str,
        toc_url: &str,
        cancel: CancelToken,
    ) -> Self {
        let ctx = Self::base(source, SourcePhase::Toc, cancel);
        let toc = first_non_empty_line(toc_url);
        {
            let mut g = ctx.env.borrow_mut();
            g.base_url = book_url.to_string();
            g.book = json!({"bookUrl": book_url, "tocUrl": toc});
        }
        ctx
    }

    /// 正文阶段：`baseUrl`（章节页）、`title`、`chapterUrl`、`book`/`chapter` 注入。
    pub fn for_content(
        source: &BookSource,
        chapter_url: &str,
        title: &str,
        book: Value,
        chapter: Value,
        cancel: CancelToken,
    ) -> Self {
        let ctx = Self::base(source, SourcePhase::Content, cancel);
        {
            let mut g = ctx.env.borrow_mut();
            g.base_url = chapter_url.to_string();
            g.book = book;
            let mut ch = chapter;
            if let Value::Object(ref mut m) = ch {
                m.entry("title").or_insert_with(|| json!(title));
                m.entry("url").or_insert_with(|| json!(chapter_url));
            } else {
                ch = json!({"title": title, "url": chapter_url});
            }
            g.chapter = ch;
            g.vars.insert("title".into(), title.to_string());
            g.vars.insert("chapterUrl".into(), chapter_url.to_string());
        }
        ctx
    }

    /// 写入当前阶段响应正文及其类型（供后续规则求值与 `java.getString` 使用）。
    pub fn set_content(&self, content: &str, kind: Option<ContentKind>) {
        let mut g = self.env.borrow_mut();
        g.content_kind = kind.unwrap_or_else(|| xy_rule::detect_kind(content));
        g.content = content.to_string();
    }

    /// 构造 `JsEvaluator` 请求所需的 bindings（与 `QuickJsEvaluator` 读取的键一致）。
    pub fn bindings(&self) -> Value {
        let g = self.env.borrow();
        let mut vars = serde_json::Map::new();
        for (k, v) in &g.vars {
            vars.insert(k.clone(), Value::String(v.clone()));
        }
        json!({
            "source": g.source_json,
            "base_url": g.base_url,
            "search_key": g.search_key,
            "key": g.search_key,
            "page": g.page,
            "content": g.content,
            "js_lib": g.js_lib,
            "book": g.book,
            "chapter": g.chapter,
            "variables": Value::Object(vars),
        })
    }

    /// 通过 `JsEvaluator` 执行脚本（超时/内存上限使用 domain 默认值，取消令牌透传）。
    pub fn eval_script(&self, js: &dyn JsEvaluator, script: &str) -> Result<Value, XyError> {
        self.ensure_not_cancelled()?;
        let mut req = JsRequest::new(script, self.phase, self.bindings());
        req.timeout_ms = DEFAULT_JS_TIMEOUT.as_millis() as u64;
        req.cancel = self.cancel.clone();
        js.eval(req).map(|r| r.value)
    }

    /// 构造带完整诊断字段的规则错误（stage/field/rule/2KB 摘要）。
    pub fn rule_error(
        &self,
        field: &str,
        rule: &str,
        message: impl Into<String>,
        response_body: &str,
    ) -> XyError {
        XyError::rule(self.phase, field, rule, message, response_body)
    }
}

pub fn normalize_page(page: i64) -> i64 {
    if page <= 0 {
        1
    } else {
        page
    }
}

fn first_non_empty_line(s: &str) -> String {
    s.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .to_string()
}
