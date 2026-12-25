//! 书源链路执行器（T11 Search/Explore、T12 Detail/Toc、T13 Content、T14 替换净化）：网络 → 解码 → 规则求值 → DTO 输出。

use std::collections::HashSet;
use std::sync::Arc;

use serde_json::{json, Map, Value};
use xy_domain::{
    Book, BookOrigin, BookSource, CancelToken, Chapter, JsEvaluator, JsRequest, ReplaceRule,
    ReplaceScope, SearchItem, SourcePhase, XyError,
};
use xy_net::{HttpClient, HttpRequest, HttpResponse};
use xy_rule::{eval_field, eval_list, eval_string, value_to_string, Item};

use crate::cache::{content_cache_key, ContentCache};
use crate::content::{
    clean_content, ensure_min_content, html_to_text, normalize_paragraphs, MIN_CONTENT_CHARS,
};
use crate::context::StageContext;
use crate::fetcher::HttpFetcher;
use crate::replace::{apply_legacy_replace_regex, apply_replace_rules};
use crate::rules::{BookInfoRule, ContentRule, SearchRule, TocRule};
use crate::url::{
    analyze_explore_url, analyze_search_url, analyze_url, split_url_and_options, AnalyzedUrl,
    UrlVars,
};

/// 单次列表解析最多返回条目，防止异常书源拖垮内存。
pub const SEARCH_RESULT_LIMIT: usize = 100;
/// 目录分页最大页数保护。
pub const TOC_MAX_PAGES: usize = 5;
/// 正文下一页最大页数保护（`ruleContent.nextContentUrl`）。
pub const CONTENT_MAX_PAGES: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchVia {
    Search,
    Explore,
    ExploreFallback,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SearchOutcome {
    pub items: Vec<SearchItem>,
    pub via: SearchVia,
    pub used_key: Option<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DetailOutcome {
    pub book: Book,
    pub toc_url: String,
    pub cover_url: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TocOutcome {
    pub toc_url: String,
    pub chapters: Vec<Chapter>,
    /// 与 `chapters` 一一对应的 `chapterUrl` 内联 options（供正文阶段透传）。
    pub chapter_options: Vec<Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ContentOutcome {
    /// 优先取 `ruleContent.title`，缺失/为空时回退调用方传入的章节标题。
    pub title: String,
    /// 已清洗并拼接的正文（正文分页以 `\n` 连接）。
    pub content: String,
    pub from_cache: bool,
    /// 实际抓取的正文页数；缓存命中时为 0。
    pub pages: usize,
}

#[derive(Clone)]
pub struct SourceEngine {
    fetcher: Arc<dyn HttpFetcher>,
    js: Option<Arc<dyn JsEvaluator>>,
    cache: Option<Arc<dyn ContentCache>>,
    replace_rules: Vec<ReplaceRule>,
}

impl SourceEngine {
    pub fn new(http: HttpClient, js: Option<Arc<dyn JsEvaluator>>) -> Self {
        Self::with_fetcher(Arc::new(http), js)
    }

    /// 书源兼容模式客户端（忽略书源站点的自签/过期证书）+ 可选 JS 求值器。
    pub fn permissive(js: Option<Arc<dyn JsEvaluator>>) -> Result<Self, XyError> {
        Ok(Self::with_fetcher(Arc::new(HttpClient::permissive()?), js))
    }

    /// 注入自定义 HTTP 取回实现（离线回放/测试使用）；生产路径使用 [`SourceEngine::new`] / [`SourceEngine::permissive`]。
    pub fn with_fetcher(fetcher: Arc<dyn HttpFetcher>, js: Option<Arc<dyn JsEvaluator>>) -> Self {
        Self {
            fetcher,
            js,
            cache: None,
            replace_rules: Vec::new(),
        }
    }

    /// 挂接正文缓存；命中时直接返回缓存正文且不发网络请求。
    pub fn with_cache(mut self, cache: Arc<dyn ContentCache>) -> Self {
        self.cache = Some(cache);
        self
    }

    /// 配置全局替换净化规则（标题/正文/全部，正则或字面量）；正文阶段按顺序应用。
    pub fn with_replace_rules(mut self, rules: Vec<ReplaceRule>) -> Self {
        self.replace_rules = rules;
        self
    }

    fn js_ref(&self) -> Option<&dyn JsEvaluator> {
        self.js.as_deref()
    }

    fn fetch_analyzed(
        &self,
        a: &AnalyzedUrl,
        cancel: &CancelToken,
    ) -> Result<HttpResponse, XyError> {
        if cancel.is_cancelled() {
            return Err(XyError::Cancelled);
        }
        let mut req = HttpRequest::get(&a.url);
        req.method = a.method.clone();
        req.headers = a.headers.clone();
        req.body = a.body.clone();
        req.charset_hint = Some(a.charset.clone());
        if let Some(t) = a.timeout_secs {
            req.timeout_secs = t;
        }
        if let Some(n) = a.max_attempts {
            req.max_attempts = n;
        }
        req.cancel = Some(cancel.clone());
        let resp = self.fetcher.fetch(&req)?;
        if cancel.is_cancelled() {
            return Err(XyError::Cancelled);
        }
        if resp.status >= 400 {
            return Err(XyError::Network {
                status: Some(resp.status),
                url: resp.final_url.clone(),
                message: format!("http_status_{}", resp.status),
                retryable: false,
            });
        }
        Ok(resp)
    }

    fn fetch_get(
        &self,
        url: &str,
        headers: &[(String, String)],
        cancel: &CancelToken,
    ) -> Result<HttpResponse, XyError> {
        if cancel.is_cancelled() {
            return Err(XyError::Cancelled);
        }
        let mut req = HttpRequest::get(url);
        req.headers = headers.to_vec();
        req.cancel = Some(cancel.clone());
        // 单个直接请求默认 20s，继承 HttpClient 默认重试次数
        let resp = self.fetcher.fetch(&req)?;
        if cancel.is_cancelled() {
            return Err(XyError::Cancelled);
        }
        if resp.status >= 400 {
            return Err(XyError::Network {
                status: Some(resp.status),
                url: resp.final_url.clone(),
                message: format!("http_status_{}", resp.status),
                retryable: false,
            });
        }
        Ok(resp)
    }

    fn error_snippet(&self, resp: &HttpResponse) -> String {
        xy_domain::truncate_snippet(&resp.text)
    }

    fn prepare_env(
        &self,
        ctx: &StageContext,
        resp: &HttpResponse,
        headers: Option<&[(String, String)]>,
    ) {
        ctx.set_content(&resp.text, None);
        let mut g = ctx.env.borrow_mut();
        g.base_url = resp.final_url.clone();
        if let Some(h) = headers {
            g.headers = h.to_vec();
        }
    }

    // ---------- T11：搜索 / 发现 ----------

    /// 搜索单关键词单页。
    pub fn search(
        &self,
        source: &BookSource,
        key: &str,
        page: i64,
        cancel: CancelToken,
    ) -> Result<SearchOutcome, XyError> {
        let analyzed = analyze_search_url(source, key, page, self.js_ref(), Some(&cancel))?;
        let ctx = StageContext::for_search(source, key, page, cancel);
        let resp = self.fetch_analyzed(&analyzed, &ctx.cancel)?;
        self.prepare_env(&ctx, &resp, Some(&analyzed.headers));
        let rules = SearchRule::for_search(source);
        let mut out = self.parse_list(&ctx, &rules, &resp)?;
        out.via = SearchVia::Search;
        out.used_key = Some(key.to_string());
        Ok(out)
    }

    /// 仅按「首词 + 备用词」顺序重试搜索，不回退发现页；网络错误/限流（403/429/404）不换词。
    pub fn search_keys(
        &self,
        source: &BookSource,
        key: &str,
        fallback_keys: &[String],
        page: i64,
        cancel: CancelToken,
    ) -> Result<SearchOutcome, XyError> {
        let mut keys = Vec::new();
        for k in std::iter::once(key.to_string()).chain(fallback_keys.iter().cloned()) {
            let t = k.trim().to_string();
            if !t.is_empty() && !keys.contains(&t) {
                keys.push(t);
            }
        }
        if keys.is_empty() {
            return Err(XyError::rule(
                SourcePhase::Search,
                "key",
                "",
                "搜索词为空",
                "",
            ));
        }
        let mut last_err: Option<XyError> = None;
        for k in &keys {
            if cancel.is_cancelled() {
                return Err(XyError::Cancelled);
            }
            match self.search(source, k, page, cancel.clone()) {
                Ok(mut out) if !out.items.is_empty() => {
                    out.used_key = Some(k.clone());
                    return Ok(out);
                }
                Ok(_) => {
                    last_err = Some(XyError::rule(
                        SourcePhase::Search,
                        "bookList",
                        "",
                        "搜索未命中",
                        "",
                    ));
                }
                Err(XyError::Cancelled) => return Err(XyError::Cancelled),
                Err(e) => {
                    // 网络错误/站点限流（403/429/404）不换词重试，避免加剧封禁
                    let network = matches!(e, XyError::Network { .. });
                    last_err = Some(e);
                    if network {
                        break;
                    }
                }
            }
        }
        Err(last_err
            .unwrap_or_else(|| XyError::rule(SourcePhase::Search, "searchUrl", "", "搜索失败", "")))
    }

    /// 搜索（含关键词回退；全部失败且配置了 exploreUrl 时按发现页首条回退，`via=ExploreFallback`）。
    pub fn search_with_fallback(
        &self,
        source: &BookSource,
        key: &str,
        fallback_keys: &[String],
        page: i64,
        cancel: CancelToken,
    ) -> Result<SearchOutcome, XyError> {
        let key_err = match self.search_keys(source, key, fallback_keys, page, cancel.clone()) {
            Ok(out) => return Ok(out),
            Err(XyError::Cancelled) => return Err(XyError::Cancelled),
            Err(e) => e,
        };
        let has_explore = source
            .explore_url
            .as_deref()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false);
        if has_explore {
            match self.explore(source, page, 0, cancel) {
                Ok(mut out) if !out.items.is_empty() => {
                    out.via = SearchVia::ExploreFallback;
                    out.used_key = None;
                    return Ok(out);
                }
                Err(XyError::Cancelled) => return Err(XyError::Cancelled),
                _ => {}
            }
        }
        Err(key_err)
    }

    /// 发现页：解析 `exploreUrl` 第 `entry_index` 个分类（page 默认 1）。
    pub fn explore(
        &self,
        source: &BookSource,
        page: i64,
        entry_index: usize,
        cancel: CancelToken,
    ) -> Result<SearchOutcome, XyError> {
        let raw = source.explore_url.as_deref().unwrap_or("");
        let entries = self.resolve_explore_entries(source, raw, page, &cancel)?;
        if entries.is_empty() {
            return Err(XyError::rule(
                SourcePhase::Explore,
                "exploreUrl",
                raw,
                "exploreUrl 为空或无法解析",
                "",
            ));
        }
        let entry = entries.get(entry_index).ok_or_else(|| {
            XyError::rule(
                SourcePhase::Explore,
                "exploreUrl",
                raw,
                format!("发现分类索引越界: {entry_index}"),
                "",
            )
        })?;
        let analyzed =
            analyze_explore_url(source, Some(&entry.url), page, self.js_ref(), Some(&cancel))?;
        let ctx = StageContext::for_explore(source, page, cancel);
        let resp = self.fetch_analyzed(&analyzed, &ctx.cancel)?;
        self.prepare_env(&ctx, &resp, Some(&analyzed.headers));
        let rules = SearchRule::for_explore(source);
        let mut out = self.parse_list(&ctx, &rules, &resp)?;
        out.via = SearchVia::Explore;
        out.used_key = None;
        Ok(out)
    }

    /// 解析发现入口：静态 JSON/逐行写法直接解析；`@js:` / `<js>` 脚本由 JS 求值器执行后解析。
    /// 兼容 Legado 脚本返回 JSON 字符串、JS 数组、以及单引号/裸键 JS 字面量数组。
    fn resolve_explore_entries(
        &self,
        source: &BookSource,
        raw: &str,
        page: i64,
        cancel: &CancelToken,
    ) -> Result<Vec<crate::ExploreEntry>, XyError> {
        let trimmed = raw.trim();
        let script = if let Some(rest) = trimmed.strip_prefix("@js:") {
            rest.trim()
        } else if trimmed.starts_with("<js>") && trimmed.ends_with("</js>") {
            trimmed[4..trimmed.len() - 5].trim()
        } else {
            return Ok(crate::parse_explore_entries(raw));
        };
        let Some(js) = self.js_ref() else {
            return Err(XyError::rule(
                SourcePhase::Explore,
                "exploreUrl",
                raw,
                "exploreUrl 为 JS 脚本但未注入 JS 求值器",
                "",
            ));
        };
        let bindings = json!({
            "source": crate::context::source_json(source),
            "base_url": source.url,
            "search_key": "",
            "key": "",
            "page": page,
            "content": "",
            "js_lib": source.js_lib,
            "result": Value::Null,
        });
        let mut req = JsRequest::new(script, SourcePhase::Explore, bindings);
        req.cancel = cancel.clone();
        let evaluated = js.eval(req)?;
        let text = match evaluated.value {
            Value::String(s) => s,
            Value::Null => String::new(),
            Value::Array(_) | Value::Object(_) => evaluated.value.to_string(),
            other => value_to_string(&other),
        };
        if text.trim().is_empty() {
            return Err(XyError::rule(
                SourcePhase::Explore,
                "exploreUrl",
                raw,
                "exploreUrl 的 JS 脚本返回空值",
                "",
            ));
        }
        if text.trim_start().starts_with('[') {
            if serde_json::from_str::<Value>(text.trim()).is_ok() {
                return Ok(crate::parse_explore_entries(&text));
            }
            // JS 字面量数组（单引号/裸键/尾逗号）：让同一 JS 引擎序列化成标准 JSON。
            let bindings2 = json!({
                "source": crate::context::source_json(source),
                "base_url": source.url,
                "page": page,
                "content": "",
                "js_lib": source.js_lib,
                "result": Value::Null,
            });
            let canon_script = format!("JSON.stringify(({}))", text.trim());
            let mut req2 = JsRequest::new(canon_script.as_str(), SourcePhase::Explore, bindings2);
            req2.cancel = cancel.clone();
            if let Ok(v2) = js.eval(req2) {
                if let Value::String(canon) = v2.value {
                    return Ok(crate::parse_explore_entries(&canon));
                }
            }
        }
        Ok(crate::parse_explore_entries(&text))
    }

    fn parse_list(
        &self,
        ctx: &StageContext,
        rules: &SearchRule,
        resp: &HttpResponse,
    ) -> Result<SearchOutcome, XyError> {
        let field_rule = rules.book_list.clone();
        if field_rule.trim().is_empty() {
            return Err(XyError::rule(
                ctx.phase,
                "bookList",
                "",
                "ruleSearch/ruleExplore 未配置 bookList",
                &self.error_snippet(resp),
            ));
        }
        let base = resp.final_url.clone();
        let (content, kind) = {
            let g = ctx.env.borrow();
            (g.content.clone(), g.content_kind)
        };
        let items = eval_list(&ctx.env, &field_rule, &content, kind, &base).map_err(|e| {
            XyError::rule(
                ctx.phase,
                "bookList",
                &field_rule,
                e,
                &self.error_snippet(resp),
            )
        })?;

        let mut out = Vec::new();
        let mut warnings = Vec::new();
        let mut seen = HashSet::new();
        let mut first_field_err: Option<XyError> = None;
        for it in items.iter().take(SEARCH_RESULT_LIMIT) {
            let mut eval = |rule: &str, field: &str| -> String {
                if rule.trim().is_empty() {
                    return String::new();
                }
                match eval_field(&ctx.env, rule, it, &base) {
                    Ok(v) => v,
                    Err(e) => {
                        if first_field_err.is_none() {
                            first_field_err = Some(XyError::rule(
                                ctx.phase,
                                field,
                                rule,
                                &e,
                                &self.error_snippet(resp),
                            ));
                        }
                        warnings.push(format!("{field}: {e}"));
                        String::new()
                    }
                }
            };
            let name = eval(&rules.name, "name").trim().to_string();
            let author = eval(&rules.author, "author").trim().to_string();
            let raw_url = eval(&rules.book_url, "bookUrl");
            let kind_text = eval(&rules.kind, "kind").trim().to_string();
            let last = eval(&rules.last_chapter, "lastChapter").trim().to_string();
            let intro = eval(&rules.intro, "intro").trim().to_string();
            let (url_base, _opts) = split_url_and_options(&raw_url);
            if name.is_empty() || url_base.trim().is_empty() {
                continue;
            }
            let book_url = xy_net::resolve_url(&base, url_base.trim());
            if !seen.insert(book_url.clone()) {
                continue;
            }
            out.push(SearchItem {
                source_key: ctx.source.url.clone(),
                name,
                author,
                book_url,
                kind: if kind_text.is_empty() {
                    None
                } else {
                    Some(kind_text)
                },
                latest_chapter_title: if last.is_empty() { None } else { Some(last) },
                intro: if intro.is_empty() { None } else { Some(intro) },
            });
        }
        if out.is_empty() {
            if let Some(e) = first_field_err {
                return Err(e);
            }
            return Err(XyError::rule(
                ctx.phase,
                "bookList",
                &field_rule,
                format!("未解析到有效书籍（原始条目 {}）", items.len()),
                &self.error_snippet(resp),
            ));
        }
        Ok(SearchOutcome {
            items: out,
            via: SearchVia::Search,
            used_key: None,
            warnings,
        })
    }

    // ---------- T12：详情 / 目录 ----------

    pub fn detail(
        &self,
        source: &BookSource,
        book_url: &str,
        cancel: CancelToken,
    ) -> Result<DetailOutcome, XyError> {
        let level_url = xy_net::resolve_url(&source.url, book_url);
        let ctx = StageContext::for_detail(source, &level_url, cancel);
        let headers = ctx.env.borrow().headers.clone();
        let resp = self.fetch_get(&level_url, &headers, &ctx.cancel)?;
        self.prepare_env(&ctx, &resp, None);

        let rules = BookInfoRule::for_source(source);
        let (mut content, mut kind, mut base) = {
            let g = ctx.env.borrow();
            (g.content.clone(), g.content_kind, g.base_url.clone())
        };
        let init_ok = if !rules.init.trim().is_empty() {
            let v = eval_string(&ctx.env, &rules.init, &content, kind, &base).map_err(|e| {
                XyError::rule(
                    SourcePhase::Detail,
                    "init",
                    &rules.init,
                    e,
                    &self.error_snippet(&resp),
                )
            })?;
            if !v.trim().is_empty() {
                ctx.set_content(&v, None);
                let g = ctx.env.borrow();
                content = g.content.clone();
                kind = g.content_kind;
                base = g.base_url.clone();
                true
            } else {
                false
            }
        } else {
            false
        };

        let eval = |rule: &str, field: &str| -> Result<String, XyError> {
            if rule.trim().is_empty() {
                return Ok(String::new());
            }
            eval_string(&ctx.env, rule, &content, kind, &base).map_err(|e| {
                XyError::rule(
                    SourcePhase::Detail,
                    field,
                    rule,
                    e,
                    &self.error_snippet(&resp),
                )
            })
        };
        let name = eval(&rules.name, "name")?.trim().to_string();
        let author = eval(&rules.author, "author")?.trim().to_string();
        let kind_text = eval(&rules.kind, "kind")?.trim().to_string();
        let intro = eval(&rules.intro, "intro")?.trim().to_string();
        let last = eval(&rules.last_chapter, "lastChapter")?.trim().to_string();
        let cover = eval(&rules.cover_url, "coverUrl")?.trim().to_string();
        let toc_raw = eval(&rules.toc_url, "tocUrl")?;
        let word_count_raw = eval(&rules.word_count, "wordCount")?;

        let (toc_base, _) = split_url_and_options(&toc_raw);
        let toc_line = toc_base
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("");
        let toc_url = if toc_line.is_empty() {
            resp.final_url.clone()
        } else {
            xy_net::resolve_url(&resp.final_url, toc_line)
        };
        let word_count = parse_word_count(&word_count_raw);

        let book = Book {
            id: None,
            source_url: source.url.clone(),
            book_url: level_url,
            name,
            author,
            kind: if kind_text.is_empty() {
                None
            } else {
                Some(kind_text)
            },
            intro: if intro.is_empty() { None } else { Some(intro) },
            cover_path: None,
            toc_url: Some(toc_url.clone()),
            latest_chapter_title: if last.is_empty() { None } else { Some(last) },
            word_count,
            origin: BookOrigin::Online,
            local_path: None,
            local_format: None,
            group_id: None,
            total_chapters: 0,
            last_refresh: 0,
        };
        let _ = init_ok;
        Ok(DetailOutcome {
            book,
            toc_url,
            cover_url: if cover.is_empty() {
                None
            } else {
                Some(xy_net::resolve_url(&resp.final_url, &cover))
            },
        })
    }

    /// 目录解析：`toc_url` 缺省时回退 `book_url`；支持 `nextTocUrl` 最多 [`TOC_MAX_PAGES`] 页。
    pub fn toc(
        &self,
        source: &BookSource,
        book_url: &str,
        toc_url: Option<&str>,
        cancel: CancelToken,
    ) -> Result<TocOutcome, XyError> {
        let raw_target = toc_url.unwrap_or(book_url);
        let initial = xy_net::resolve_url(&source.url, raw_target);
        let ctx = StageContext::for_toc(source, book_url, &initial, cancel);
        let headers = ctx.env.borrow().headers.clone();
        let rules = TocRule::for_source(source);
        if rules.chapter_list.trim().is_empty() {
            return Err(XyError::rule(
                SourcePhase::Toc,
                "chapterList",
                "",
                "ruleToc 未配置 chapterList",
                "",
            ));
        }

        let mut chapters: Vec<Chapter> = Vec::new();
        let mut chapter_options: Vec<Value> = Vec::new();
        let mut seen_pages: HashSet<String> = HashSet::new();
        let mut current = initial.clone();
        let mut last_resp: Option<HttpResponse> = None;
        let mut pages = 0usize;

        while pages < TOC_MAX_PAGES && seen_pages.insert(current.clone()) {
            if ctx.cancel.is_cancelled() {
                return Err(XyError::Cancelled);
            }
            let resp = self.fetch_get(&current, &headers, &ctx.cancel)?;
            ctx.set_content(&resp.text, None);
            ctx.env.borrow_mut().base_url = resp.final_url.clone();
            let page_base = resp.final_url.clone();
            let (content, kind) = {
                let g = ctx.env.borrow();
                (g.content.clone(), g.content_kind)
            };
            let items = eval_list(&ctx.env, &rules.chapter_list, &content, kind, &page_base)
                .map_err(|e| {
                    XyError::rule(
                        SourcePhase::Toc,
                        "chapterList",
                        &rules.chapter_list,
                        e,
                        &self.error_snippet(&resp),
                    )
                })?;

            for it in items {
                let title = if rules.chapter_name.trim().is_empty() {
                    match &it {
                        Item::Html(h) => clean_content(h),
                        Item::Json(v) => xy_rule::value_to_string(v).trim().to_string(),
                    }
                } else {
                    eval_field(&ctx.env, &rules.chapter_name, &it, &page_base)
                        .map_err(|e| {
                            XyError::rule(
                                SourcePhase::Toc,
                                "chapterName",
                                &rules.chapter_name,
                                e,
                                &self.error_snippet(&resp),
                            )
                        })?
                        .trim()
                        .to_string()
                };
                let raw_url = if rules.chapter_url.trim().is_empty() {
                    match &it {
                        Item::Html(_) => {
                            eval_field(&ctx.env, "tag.a@href", &it, &page_base).unwrap_or_default()
                        }
                        Item::Json(v) => v
                            .get("url")
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string(),
                    }
                } else {
                    eval_field(&ctx.env, &rules.chapter_url, &it, &page_base).map_err(|e| {
                        XyError::rule(
                            SourcePhase::Toc,
                            "chapterUrl",
                            &rules.chapter_url,
                            e,
                            &self.error_snippet(&resp),
                        )
                    })?
                };
                let (url_base, opts) = split_url_and_options(&raw_url);
                let url_base = url_base.trim();
                if url_base.is_empty() {
                    continue;
                }
                let url = xy_net::resolve_url(&page_base, url_base);
                let is_volume =
                    truthy_rule(&ctx, &rules.is_volume, &it, &page_base, "isVolume", &resp)?;
                let is_vip = truthy_rule(&ctx, &rules.is_vip, &it, &page_base, "isVip", &resp)?;
                let idx = chapters.len();
                chapters.push(Chapter {
                    book_id: 0,
                    idx,
                    title,
                    url,
                    base_url: Some(page_base.clone()),
                    is_volume,
                    is_vip,
                    cached: false,
                });
                chapter_options.push(opts.unwrap_or(Value::Null));
            }

            pages += 1;
            last_resp = Some(resp);
            let page_html = ctx.env.borrow().content.clone();
            let page_kind = ctx.env.borrow().content_kind;
            let page_final = ctx.env.borrow().base_url.clone();
            if rules.next_toc_url.trim().is_empty() {
                break;
            }
            let next_raw = eval_string(
                &ctx.env,
                &rules.next_toc_url,
                &page_html,
                page_kind,
                &page_final,
            )
            .map_err(|e| {
                let snippet = last_resp
                    .as_ref()
                    .map(|r| self.error_snippet(r))
                    .unwrap_or_default();
                XyError::rule(
                    SourcePhase::Toc,
                    "nextTocUrl",
                    &rules.next_toc_url,
                    e,
                    &snippet,
                )
            })?;
            let (next_base, _) = split_url_and_options(&next_raw);
            let next_line = next_base
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or("");
            if next_line.is_empty() {
                break;
            }
            let next_url = xy_net::resolve_url(&page_final, next_line);
            if seen_pages.contains(&next_url) || next_url == current {
                break;
            }
            current = next_url;
        }

        if chapters.is_empty() {
            let snippet = last_resp
                .as_ref()
                .map(|r| self.error_snippet(r))
                .unwrap_or_default();
            return Err(XyError::rule(
                SourcePhase::Toc,
                "chapterList",
                &rules.chapter_list,
                format!("目录为空（已解析 {pages} 页）"),
                &snippet,
            ));
        }
        Ok(TocOutcome {
            toc_url: initial,
            chapters,
            chapter_options,
        })
    }

    // ---------- T13：正文 / 正文缓存 ----------

    /// 正文抓取（T13）：支持 `ruleContent.title/content/nextContentUrl`、章节 options 透传、
    /// 多页正文拼接（上限 [`CONTENT_MAX_PAGES`]）、清洗与 50 字阈值校验，并接入可选正文缓存。
    ///
    /// 缓存命中时直接返回已清洗正文（`from_cache=true`、`pages=0`），不发起网络请求。
    pub fn content(
        &self,
        source: &BookSource,
        book_url: &str,
        chapter_url: &str,
        chapter_title: &str,
        chapter_options: Option<&Value>,
        cancel: CancelToken,
    ) -> Result<ContentOutcome, XyError> {
        if cancel.is_cancelled() {
            return Err(XyError::Cancelled);
        }
        let book_url = xy_net::resolve_url(&source.url, book_url.trim());
        let (raw_base, embedded_opts) = split_url_and_options(chapter_url);
        if raw_base.trim().is_empty() {
            return Err(XyError::rule(
                SourcePhase::Content,
                "chapterUrl",
                "",
                "章节 URL 为空",
                "",
            ));
        }
        let initial_abs = xy_net::resolve_url(&source.url, raw_base.trim());
        let merged_opts = merge_options(embedded_opts, chapter_options);
        let initial_analyzed = analyze_content_url(
            &initial_abs,
            merged_opts.as_ref(),
            source,
            &UrlVars {
                key: String::new(),
                search_key: String::new(),
                page: 1,
                base_url: initial_abs.clone(),
            },
            self.js_ref(),
            &cancel,
        )?;
        let cache_key = content_cache_key(&book_url, &initial_analyzed.url);
        if let Some(cache) = &self.cache {
            // 缓存读写属尽力而为：存储层异常不应阻断在线正文获取。
            if let Ok(Some(cached)) = cache.get(&cache_key) {
                let title = apply_replace_rules(
                    chapter_title.trim(),
                    &self.replace_rules,
                    ReplaceScope::Title,
                )?;
                return Ok(ContentOutcome {
                    title,
                    content: cached,
                    from_cache: true,
                    pages: 0,
                });
            }
        }

        let rules = ContentRule::for_source(source);
        if rules.content.trim().is_empty() {
            return Err(XyError::rule(
                SourcePhase::Content,
                "content",
                "",
                "ruleContent 未配置 content",
                "",
            ));
        }

        let book_json = json!({"bookUrl": book_url, "book_url": book_url});
        let chapter_json = json!({"title": chapter_title, "url": initial_abs.clone(), "chapterUrl": initial_abs.clone()});
        let ctx = StageContext::for_content(
            source,
            &initial_abs,
            chapter_title,
            book_json,
            chapter_json,
            cancel,
        );
        let mut current_resp = self.fetch_analyzed(&initial_analyzed, &ctx.cancel)?;
        self.prepare_env(&ctx, &current_resp, Some(&initial_analyzed.headers));
        let mut prev_headers = initial_analyzed.headers.clone();
        let mut prev_charset = initial_analyzed.charset.clone();

        let mut title = chapter_title.trim().to_string();
        let mut pages_content: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        seen.insert(current_resp.final_url.clone());
        seen.insert(ctx.env.borrow().base_url.clone());
        let mut pages = 0usize;

        loop {
            if ctx.cancel.is_cancelled() {
                return Err(XyError::Cancelled);
            }
            pages += 1;
            let (html, kind, base) = {
                let g = ctx.env.borrow();
                (g.content.clone(), g.content_kind, g.base_url.clone())
            };

            if pages == 1 && !rules.title.trim().is_empty() {
                let t = eval_string(&ctx.env, &rules.title, &html, kind, &base)
                    .map_err(|e| {
                        XyError::rule(
                            SourcePhase::Content,
                            "title",
                            &rules.title,
                            e,
                            &self.error_snippet(&current_resp),
                        )
                    })?
                    .trim()
                    .to_string();
                if !t.is_empty() {
                    title = t;
                }
            }

            let extracted =
                eval_string(&ctx.env, &rules.content, &html, kind, &base).map_err(|e| {
                    XyError::rule(
                        SourcePhase::Content,
                        "content",
                        &rules.content,
                        e,
                        &self.error_snippet(&current_resp),
                    )
                })?;
            let extracted = self.apply_source_replace_regex(
                &rules.replace_regex,
                &extracted,
                &ctx,
                &current_resp,
            )?;
            let cleaned = normalize_paragraphs(&extracted);
            if !cleaned.is_empty() {
                pages_content.push(cleaned);
            }

            if pages >= CONTENT_MAX_PAGES || rules.next_content_url.trim().is_empty() {
                break;
            }
            let next_raw = eval_string(&ctx.env, &rules.next_content_url, &html, kind, &base)
                .map_err(|e| {
                    XyError::rule(
                        SourcePhase::Content,
                        "nextContentUrl",
                        &rules.next_content_url,
                        e,
                        &self.error_snippet(&current_resp),
                    )
                })?;
            let (next_base, _) = split_url_and_options(&next_raw);
            let next_line = next_base
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or("");
            if next_line.is_empty() {
                break;
            }
            let next_url = xy_net::resolve_url(&base, next_line);
            if !seen.insert(next_url.clone()) {
                break;
            }
            let (_, next_opts) = split_url_and_options(&next_raw);
            let next_has_charset = next_opts.as_ref().and_then(|v| v.get("charset")).is_some();
            let mut next_analyzed = analyze_content_url(
                &next_url,
                next_opts.as_ref(),
                source,
                &UrlVars {
                    key: String::new(),
                    search_key: String::new(),
                    page: pages as i64,
                    base_url: base.clone(),
                },
                self.js_ref(),
                &ctx.cancel,
            )?;
            let mut merged_headers = prev_headers.clone();
            for (k, v) in next_analyzed.headers.drain(..) {
                merged_headers.retain(|(ek, _)| !ek.eq_ignore_ascii_case(&k));
                merged_headers.push((k, v));
            }
            next_analyzed.headers = merged_headers;
            if !next_has_charset {
                next_analyzed.charset = prev_charset.clone();
            }
            let resp = self.fetch_analyzed(&next_analyzed, &ctx.cancel)?;
            self.prepare_env(&ctx, &resp, Some(&next_analyzed.headers));
            seen.insert(resp.final_url.clone());
            seen.insert(ctx.env.borrow().base_url.clone());
            prev_headers = next_analyzed.headers.clone();
            prev_charset = next_analyzed.charset.clone();
            current_resp = resp;
        }

        let content = pages_content.join("\n");
        let content = apply_replace_rules(&content, &self.replace_rules, ReplaceScope::Content)?;
        let title = apply_replace_rules(&title, &self.replace_rules, ReplaceScope::Title)?;
        ensure_min_content(&content, &current_resp.text, MIN_CONTENT_CHARS)?;
        if let Some(cache) = &self.cache {
            let _ = cache.put(&cache_key, &content);
        }
        Ok(ContentOutcome {
            title,
            content,
            from_cache: false,
            pages,
        })
    }

    /// 应用书源 `ruleContent.replaceRegex` 并完成 HTML 规范化：
    /// `##` 规则作用于已解码实体的规范化文本（保留原始空白/换行），JS 规则以原始提取内容为 `result`。
    fn apply_source_replace_regex(
        &self,
        raw_rule: &str,
        extracted_html: &str,
        ctx: &StageContext,
        resp: &HttpResponse,
    ) -> Result<String, XyError> {
        let raw = raw_rule.trim();
        if raw.is_empty() {
            return Ok(html_to_text(extracted_html));
        }
        if let Some(script) = raw.strip_prefix("@js:") {
            let out = self.eval_replace_js(script, extracted_html, ctx, resp, raw)?;
            return Ok(html_to_text(&out));
        }
        if raw.starts_with("<js>") {
            if let Some(end) = raw.rfind("</js>") {
                if end > 4 {
                    let code = &raw[4..end];
                    let out = self.eval_replace_js(code, extracted_html, ctx, resp, raw)?;
                    let tail = raw[end + 5..].trim();
                    let plain = html_to_text(&out);
                    if tail.starts_with("##") {
                        return Ok(apply_legacy_replace_regex(&plain, tail));
                    }
                    return Ok(plain);
                }
            }
        }
        let plain = html_to_text(extracted_html);
        Ok(apply_legacy_replace_regex(&plain, raw))
    }

    fn eval_replace_js(
        &self,
        script: &str,
        text: &str,
        ctx: &StageContext,
        resp: &HttpResponse,
        raw_rule: &str,
    ) -> Result<String, XyError> {
        let Some(js) = self.js_ref() else {
            return Err(ctx.rule_error(
                "replaceRegex",
                raw_rule,
                "replaceRegex 含 JS 但未注入 JS 求值器",
                &resp.text,
            ));
        };
        let mut bindings = ctx.bindings();
        if let Some(map) = bindings.as_object_mut() {
            map.insert("result".into(), Value::String(text.to_string()));
        }
        let mut req = JsRequest::new(script, SourcePhase::Content, bindings);
        req.cancel = ctx.cancel.clone();
        let evaluated = js.eval(req)?;
        Ok(value_to_string(&evaluated.value))
    }
}

fn merge_options(embedded: Option<Value>, explicit: Option<&Value>) -> Option<Value> {
    let mut base: Map<String, Value> = match embedded {
        Some(Value::Object(m)) => m,
        _ => Map::new(),
    };
    if let Some(Value::Object(extra)) = explicit {
        for (k, v) in extra {
            base.insert(k.clone(), v.clone());
        }
    }
    if base.is_empty() {
        None
    } else {
        Some(Value::Object(base))
    }
}

fn analyze_content_url(
    url: &str,
    options: Option<&Value>,
    source: &BookSource,
    vars: &UrlVars,
    js: Option<&dyn JsEvaluator>,
    cancel: &CancelToken,
) -> Result<AnalyzedUrl, XyError> {
    let raw = match options {
        Some(v) if v.is_object() => {
            format!("{},{}", url, serde_json::to_string(v).unwrap_or_default())
        }
        _ => url.to_string(),
    };
    analyze_url(&raw, source, SourcePhase::Content, vars, js, Some(cancel))
}

fn truthy_rule(
    ctx: &StageContext,
    rule: &str,
    item: &Item,
    base: &str,
    field: &str,
    resp: &HttpResponse,
) -> Result<bool, XyError> {
    if rule.trim().is_empty() {
        return Ok(false);
    }
    let v = eval_field(&ctx.env, rule, item, base).map_err(|e| {
        XyError::rule(
            SourcePhase::Toc,
            field,
            rule,
            e,
            &xy_domain::truncate_snippet(&resp.text),
        )
    })?;
    let t = v.trim().to_ascii_lowercase();
    Ok(!t.is_empty() && !matches!(t.as_str(), "false" | "0" | "0.0" | "null" | "no"))
}

/// 提取字数（容忍千分位、`万` 单位与文本混合）。
pub fn parse_word_count(raw: &str) -> Option<i64> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let mut num = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() || c == '.' {
            num.push(c);
        } else if !num.is_empty() {
            break;
        }
    }
    let v: f64 = num.parse().ok()?;
    if v < 0.0 || !v.is_finite() {
        return None;
    }
    if s.contains('万') {
        Some((v * 10_000.0).round() as i64)
    } else {
        Some(v.round() as i64)
    }
}
