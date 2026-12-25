//! Legado `AnalyzeUrl` 子集：URL 模板（`{{key}}`/`{{page}}`/算术/JS）、`,{options}`、搜索词按 charset 编码。

use encoding_rs::{Encoding, GB18030, UTF_8};
use serde_json::{json, Value};
use xy_domain::{
    BookSource, CancelToken, JsEvaluator, JsRequest, SourcePhase, XyError, DEFAULT_JS_TIMEOUT,
};
use xy_rule::{parse_header, value_to_string};

/// URL 模板变量（由 `StageContext` 注入）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UrlVars {
    pub key: String,
    pub search_key: String,
    pub page: i64,
    pub base_url: String,
}

impl UrlVars {
    pub fn search(key: &str, page: i64) -> Self {
        let page = super::context::normalize_page(page);
        Self {
            key: key.to_string(),
            search_key: key.to_string(),
            page,
            base_url: String::new(),
        }
    }

    pub fn page(page: i64) -> Self {
        Self {
            key: String::new(),
            search_key: String::new(),
            page: super::context::normalize_page(page),
            base_url: String::new(),
        }
    }
}

/// `AnalyzeUrl` 结果：可直接喂给 `xy-net::HttpRequest`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalyzedUrl {
    pub url: String,
    pub method: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    pub charset: String,
    pub timeout_secs: Option<u64>,
    pub max_attempts: Option<u8>,
    pub raw_template: String,
    pub options: Value,
}

/// 拆出末尾 `,{...}` 选项；不是合法 JSON 对象则视为 URL 模板的一部分。
pub fn split_url_and_options(raw: &str) -> (String, Option<Value>) {
    let bytes = raw.as_bytes();
    for (idx, _) in raw.match_indices(',').rev() {
        let mut j = idx + 1;
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if j < bytes.len() && bytes[j] == b'{' {
            if let Ok(Value::Object(obj)) = serde_json::from_str::<Value>(&raw[idx + 1..]) {
                return (raw[..idx].trim().to_string(), Some(Value::Object(obj)));
            }
        }
    }
    (raw.trim().to_string(), None)
}

fn field_for_phase(phase: SourcePhase) -> &'static str {
    match phase {
        SourcePhase::Search => "searchUrl",
        SourcePhase::Explore => "exploreUrl",
        SourcePhase::Detail => "bookUrl",
        SourcePhase::Toc => "tocUrl",
        SourcePhase::Content => "chapterUrl",
    }
}

fn encoding_for_label(label: &str) -> &'static Encoding {
    let l = label.trim().to_ascii_lowercase();
    if matches!(l.as_str(), "gbk" | "gb2312" | "gb18030" | "x-gbk") {
        GB18030
    } else {
        Encoding::for_label(l.as_bytes()).unwrap_or(UTF_8)
    }
}

fn normalize_charset(label: Option<&str>) -> String {
    match label
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
    {
        Some(l) if matches!(l.as_str(), "gbk" | "gb2312" | "gb18030" | "x-gbk") => {
            "gbk".to_string()
        }
        Some(l) => Encoding::for_label(l.as_bytes())
            .map(|e| e.name().to_ascii_lowercase())
            .unwrap_or(l),
        None => "utf-8".to_string(),
    }
}

/// Java `URLEncoder` 风格百分号编码（空格为 `+`，非保留字节 `%XX` 大写）。
pub fn java_url_encode(input: &str, charset: &str) -> String {
    let enc = encoding_for_label(charset);
    let (bytes, _, _) = enc.encode(input);
    let mut out = String::new();
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for &b in bytes.iter() {
        let unreserved = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'*');
        if unreserved {
            out.push(b as char);
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
    }
    out
}

/// 源码 `header`（JSON 字符串或对象）解析为键值对。
fn source_headers(source: &BookSource) -> Vec<(String, String)> {
    if source.header_json.trim().is_empty() {
        return Vec::new();
    }
    match serde_json::from_str::<Value>(&source.header_json) {
        Ok(v) => parse_header(Some(&v)),
        Err(_) => parse_header(Some(&Value::String(source.header_json.clone()))),
    }
}

fn merge_headers(
    base: Vec<(String, String)>,
    extra: Vec<(String, String)>,
) -> Vec<(String, String)> {
    let mut out = base;
    for (k, v) in extra {
        out.retain(|(ek, _)| !ek.eq_ignore_ascii_case(&k));
        out.push((k, v));
    }
    out
}

/// 分析 URL（Search/Explore 阶段模板经变量替换；body/headers/method/charset options 一并解析）。
/// `field` 出错时按阶段写为 `searchUrl/exploreUrl/...`，并填满 stage/field/rule/response_snippet。
pub fn analyze_url(
    raw: &str,
    source: &BookSource,
    phase: SourcePhase,
    vars: &UrlVars,
    js: Option<&dyn JsEvaluator>,
    cancel: Option<&CancelToken>,
) -> Result<AnalyzedUrl, XyError> {
    analyze_url_inner(raw, source, phase, vars, js, cancel, 0)
}

/// `@js:` / `<js>…</js>` 形式的 URL 模板先求值为 URL 文本，再走常规模板/options 解析。
fn eval_js_url_template(
    raw: &str,
    source: &BookSource,
    phase: SourcePhase,
    vars: &UrlVars,
    js: Option<&dyn JsEvaluator>,
    cancel: Option<&CancelToken>,
) -> Result<Option<String>, XyError> {
    let trimmed = raw.trim();
    let script = if let Some(rest) = trimmed.strip_prefix("@js:") {
        rest.trim()
    } else if trimmed.starts_with("<js>") && trimmed.ends_with("</js>") {
        trimmed[4..trimmed.len() - 5].trim()
    } else {
        return Ok(None);
    };
    let field = field_for_phase(phase);
    let Some(js) = js else {
        return Err(XyError::rule(
            phase,
            field,
            raw,
            "URL 为 @js: 模板但未注入 JS 求值器",
            "",
        ));
    };
    if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
        return Err(XyError::Cancelled);
    }
    let bindings = json!({
        "source": super::context::source_json(source),
        "base_url": if vars.base_url.is_empty() { source.url.clone() } else { vars.base_url.clone() },
        "search_key": vars.key,
        "key": vars.key,
        "page": vars.page,
        "content": "",
        "js_lib": source.js_lib,
        "result": Value::Null,
    });
    let mut req = JsRequest::new(script, phase, bindings);
    req.timeout_ms = DEFAULT_JS_TIMEOUT.as_millis() as u64;
    if let Some(c) = cancel {
        req.cancel = c.clone();
    }
    let evaluated = js.eval(req)?;
    let text = match evaluated.value {
        Value::String(s) => s,
        Value::Null => String::new(),
        Value::Object(mut o) => {
            if let Some(Value::String(url)) = o.remove("url") {
                if o.is_empty() {
                    url
                } else {
                    format!("{},{}", url, Value::Object(o))
                }
            } else {
                Value::Object(o).to_string()
            }
        }
        other => value_to_string(&other),
    };
    if text.trim().is_empty() {
        return Err(XyError::rule(
            phase,
            field,
            raw,
            "URL 的 @js: 模板返回空值",
            "",
        ));
    }
    Ok(Some(text))
}

/// 把 `/path`、`s.php` 等相对 URL 按来源/页面地址补全；已带 scheme 或 `//host` 的保持不变。
fn resolve_relative_url(url: &str, base: &str) -> String {
    let u = url.trim();
    if u.starts_with("http://") || u.starts_with("https://") || u.contains("://") {
        return u.to_string();
    }
    let base = base.trim();
    if base.is_empty() {
        return u.to_string();
    }
    if u.starts_with("//") {
        if let Some(pos) = base.find("://") {
            return format!("{}:{}", &base[..pos], u);
        }
        return format!("https:{u}");
    }
    let (scheme, rest) = match base.find("://") {
        Some(pos) => (&base[..pos], &base[pos + 3..]),
        None => {
            // 无 scheme 的基址：仅做最简拼接。
            let root = base.trim_end_matches('/');
            return if u.starts_with('/') {
                format!("{root}{u}")
            } else {
                format!("{root}/{u}")
            };
        }
    };
    let (host, base_path) = match rest.find('/') {
        Some(pos) => (&rest[..pos], &rest[pos..]),
        None => (rest, "/"),
    };
    if u.starts_with('/') {
        return format!("{scheme}://{host}{u}");
    }
    let dir = match base_path.rfind('/') {
        Some(pos) => &base_path[..=pos],
        None => "/",
    };
    format!("{scheme}://{host}{dir}{u}")
}

#[allow(clippy::too_many_arguments)]
fn analyze_url_inner(
    raw: &str,
    source: &BookSource,
    phase: SourcePhase,
    vars: &UrlVars,
    js: Option<&dyn JsEvaluator>,
    cancel: Option<&CancelToken>,
    depth: u8,
) -> Result<AnalyzedUrl, XyError> {
    let field = field_for_phase(phase);
    if depth > 2 {
        return Err(XyError::rule(
            phase,
            field,
            raw,
            "URL 模板嵌套 @js: 层数过深",
            "",
        ));
    }
    if let Some(evaluated) = eval_js_url_template(raw, source, phase, vars, js, cancel)? {
        return analyze_url_inner(&evaluated, source, phase, vars, js, cancel, depth + 1);
    }
    let (template, options) = split_url_and_options(raw);
    if template.is_empty() {
        return Err(XyError::rule(phase, field, raw, "URL 模板为空", ""));
    }
    if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
        return Err(XyError::Cancelled);
    }
    let charset = normalize_charset(
        options
            .as_ref()
            .and_then(|o| o.get("charset"))
            .and_then(|v| v.as_str()),
    );
    let rendered_url = render_template(&template, raw, source, phase, vars, &charset, js, cancel)?;
    if rendered_url.trim().is_empty() {
        return Err(XyError::rule(phase, field, raw, "URL 渲染结果为空", ""));
    }
    let base_for_relative = match phase {
        SourcePhase::Search | SourcePhase::Explore => source.url.as_str(),
        _ if !vars.base_url.trim().is_empty() => vars.base_url.as_str(),
        _ => source.url.as_str(),
    };
    let rendered_url = resolve_relative_url(&rendered_url, base_for_relative);

    let body_str = options
        .as_ref()
        .and_then(|o| o.get("body"))
        .map(|v| match v {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        });
    let body = match body_str {
        Some(ref b) => {
            let rendered = render_template(b, raw, source, phase, vars, &charset, js, cancel)?;
            let enc = encoding_for_label(&charset);
            let (bytes, _, _) = enc.encode(&rendered);
            Some(bytes.into_owned())
        }
        None => None,
    };

    let method = options
        .as_ref()
        .and_then(|o| o.get("method"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_ascii_uppercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if body.is_some() {
                "POST".to_string()
            } else {
                "GET".to_string()
            }
        });

    let extra_headers = options
        .as_ref()
        .and_then(|o| o.get("headers"))
        .map(|v| parse_header(Some(v)))
        .unwrap_or_default();
    let headers = merge_headers(source_headers(source), extra_headers);

    let timeout_secs = options
        .as_ref()
        .and_then(|o| o.get("timeout"))
        .and_then(|v| v.as_u64())
        .filter(|n| *n > 0);
    let max_attempts = options
        .as_ref()
        .and_then(|o| o.get("retry"))
        .and_then(|v| v.as_u64())
        .map(|n| n.clamp(1, 5) as u8);

    Ok(AnalyzedUrl {
        url: rendered_url,
        method,
        headers,
        body,
        charset,
        timeout_secs,
        max_attempts,
        raw_template: raw.to_string(),
        options: options.unwrap_or(Value::Null),
    })
}

/// 搜索阶段便捷入口：读取 `source.search_url`，缺省/为空返回可解释 Rule 错误。
pub fn analyze_search_url(
    source: &BookSource,
    key: &str,
    page: i64,
    js: Option<&dyn JsEvaluator>,
    cancel: Option<&CancelToken>,
) -> Result<AnalyzedUrl, XyError> {
    let raw = source.search_url.as_deref().map(str::trim).unwrap_or("");
    if raw.is_empty() {
        return Err(XyError::rule(
            SourcePhase::Search,
            "searchUrl",
            "",
            "书源未配置 searchUrl",
            "",
        ));
    }
    let vars = UrlVars::search(key, page);
    analyze_url(raw, source, SourcePhase::Search, &vars, js, cancel)
}

/// 发现阶段便捷入口：读取 `source.explore_url` 的某个 URL 模板（page 默认 1）。
pub fn analyze_explore_url(
    source: &BookSource,
    raw_or_line: Option<&str>,
    page: i64,
    js: Option<&dyn JsEvaluator>,
    cancel: Option<&CancelToken>,
) -> Result<AnalyzedUrl, XyError> {
    let raw = raw_or_line
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| source.explore_url.as_deref().map(str::trim))
        .unwrap_or("");
    if raw.is_empty() {
        return Err(XyError::rule(
            SourcePhase::Explore,
            "exploreUrl",
            "",
            "书源未配置 exploreUrl",
            "",
        ));
    }
    let vars = UrlVars::page(page);
    analyze_url(raw, source, SourcePhase::Explore, &vars, js, cancel)
}

#[allow(clippy::too_many_arguments)]
fn render_template(
    tpl: &str,
    raw_for_error: &str,
    source: &BookSource,
    phase: SourcePhase,
    vars: &UrlVars,
    charset: &str,
    js: Option<&dyn JsEvaluator>,
    cancel: Option<&CancelToken>,
) -> Result<String, XyError> {
    let field = field_for_phase(phase);
    let mut out = String::new();
    let mut rest = tpl;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let expr = after[..end].trim();
        let val = match eval_template_expr(
            expr,
            raw_for_error,
            source,
            phase,
            vars,
            charset,
            js,
            cancel,
        ) {
            Ok(v) => v,
            Err(msg) if msg == "cancelled" => return Err(XyError::Cancelled),
            Err(msg) => return Err(XyError::rule(phase, field, raw_for_error, msg, "")),
        };
        out.push_str(&val);
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn eval_template_expr(
    expr: &str,
    raw: &str,
    source: &BookSource,
    phase: SourcePhase,
    vars: &UrlVars,
    charset: &str,
    js: Option<&dyn JsEvaluator>,
    cancel: Option<&CancelToken>,
) -> Result<String, String> {
    if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
        return Err("cancelled".into());
    }
    match expr {
        "key" | "searchKey" => return Ok(java_url_encode(&vars.key, charset)),
        "page" => return Ok(vars.page.to_string()),
        "" => return Ok(String::new()),
        _ => {}
    }
    if let Some(n) = eval_arith(expr, vars.page) {
        return Ok(n.to_string());
    }
    let Some(js) = js else {
        return Err(format!("URL 模板表达式需要 JS 求值: {{{{{expr}}}}}"));
    };
    let source_v = super::context::source_json(source);
    let bindings = json!({
        "source": source_v,
        "base_url": vars.base_url,
        "search_key": vars.search_key,
        "key": vars.key,
        "page": vars.page,
        "content": "",
        "result": Value::Null,
    });
    let mut req = JsRequest::new(expr, phase, bindings);
    req.timeout_ms = DEFAULT_JS_TIMEOUT.as_millis() as u64;
    if let Some(c) = cancel {
        req.cancel = c.clone();
    }
    match js.eval(req) {
        Ok(r) => Ok(value_to_string(&r.value)),
        Err(XyError::Cancelled) => Err("cancelled".into()),
        Err(e) => Err(format!("URL 模板表达式求值失败（{raw}）: {e}")),
    }
}

/// 安全的整数算术模板求值器：支持 `page`、数字、`+ - * / %` 与括号；不支持任意 JS。
pub fn eval_arith(expr: &str, page: i64) -> Option<i64> {
    struct P<'a> {
        s: &'a [u8],
        i: usize,
        page: i64,
    }
    impl<'a> P<'a> {
        fn ws(&mut self) {
            while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
                self.i += 1;
            }
        }
        fn peek(&mut self) -> Option<u8> {
            self.ws();
            self.s.get(self.i).copied()
        }
        fn expr(&mut self) -> Option<i64> {
            let mut v = self.term()?;
            loop {
                match self.peek() {
                    Some(b'+') => {
                        self.i += 1;
                        v = v.checked_add(self.term()?)?;
                    }
                    Some(b'-') => {
                        self.i += 1;
                        v = v.checked_sub(self.term()?)?;
                    }
                    _ => return Some(v),
                }
            }
        }
        fn term(&mut self) -> Option<i64> {
            let mut v = self.unary()?;
            loop {
                match self.peek() {
                    Some(b'*') => {
                        self.i += 1;
                        v = v.checked_mul(self.unary()?)?;
                    }
                    Some(b'/') => {
                        self.i += 1;
                        let d = self.unary()?;
                        if d == 0 {
                            return None;
                        }
                        v = v.checked_div(d)?;
                    }
                    Some(b'%') => {
                        self.i += 1;
                        let d = self.unary()?;
                        if d == 0 {
                            return None;
                        }
                        v = v.checked_rem(d)?;
                    }
                    _ => return Some(v),
                }
            }
        }
        fn unary(&mut self) -> Option<i64> {
            match self.peek()? {
                b'-' => {
                    self.i += 1;
                    Some(self.unary()?.checked_neg()?)
                }
                b'+' => {
                    self.i += 1;
                    self.unary()
                }
                _ => self.primary(),
            }
        }
        fn primary(&mut self) -> Option<i64> {
            let c = self.peek()?;
            if c == b'(' {
                self.i += 1;
                let v = self.expr()?;
                if self.peek()? != b')' {
                    return None;
                }
                self.i += 1;
                return Some(v);
            }
            if c.is_ascii_digit() {
                let st = self.i;
                while self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
                    self.i += 1;
                }
                return std::str::from_utf8(&self.s[st..self.i])
                    .ok()?
                    .parse::<i64>()
                    .ok();
            }
            if self.s[self.i..].starts_with(b"page") {
                let end = self.i + 4;
                if end == self.s.len()
                    || !(self.s[end].is_ascii_alphanumeric() || self.s[end] == b'_')
                {
                    self.i = end;
                    return Some(self.page);
                }
            }
            None
        }
    }
    let mut p = P {
        s: expr.as_bytes(),
        i: 0,
        page,
    };
    let v = p.expr()?;
    p.ws();
    if p.i == p.s.len() {
        Some(v)
    } else {
        None
    }
}
