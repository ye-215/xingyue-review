//! 值模型、模板渲染与 URL 辅助（XY-SPEC-005 §3/§4/§5）。

use std::collections::HashMap;

use serde_json::Value;

use super::json;
use super::replace::apply_replacements;
use crate::ir::ast::{MainExpr, ReplaceOp, TemplatePart};
use xy_reader_model::failure::{RuleError, RuleStage};

use super::url_options::parse_options_literal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentKind {
    Html,
    Json,
}

pub fn detect_kind(s: &str) -> ContentKind {
    let t = s.trim_start();
    if t.starts_with('{') || t.starts_with('[') {
        ContentKind::Json
    } else {
        ContentKind::Html
    }
}

pub fn json_to_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

/// Java `URLEncoder` 风格百分号编码，供 URL 模板 `{{key}}`/`{{searchKey}}` 使用。
/// 字符集默认 utf-8；GBK/GB2312 统一走 GB18030，与原 `xy-source::url` 行为一致。
pub fn java_url_encode(input: &str, charset: &str) -> String {
    use encoding_rs::{Encoding, GB18030};
    let label = charset.trim().to_ascii_lowercase();
    let enc = if matches!(label.as_str(), "gbk" | "gb2312" | "gb18030" | "x-gbk") {
        GB18030
    } else {
        Encoding::for_label(label.as_bytes()).unwrap_or(encoding_rs::UTF_8)
    };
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

pub fn js_to_value_string(v: &Value) -> String {
    json_to_string(v)
}

pub fn resolve_url(base: &str, href: &str) -> String {
    let h = href.trim();
    if h.starts_with("http://") || h.starts_with("https://") {
        return h.to_string();
    }
    if let Ok(b) = url::Url::parse(base) {
        if let Ok(j) = b.join(h) {
            return j.to_string();
        }
    }
    h.to_string()
}

/// URL 模板选项（Legado `url,{...}`）：`charset/method/headers/body/webView/js`。
/// 1.0 不实现 `webView` 交互（见 `XY-COMPAT-001 v0.5` C 档）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UrlOptions {
    pub charset: Option<String>,
    pub method: Option<String>,
    pub headers: Option<Value>,
    pub body: Option<String>,
    /// 已解析但 1.0 不生效；编译期给 `unsupported_url_option` 显式诊断。
    pub web_view: bool,
    pub js: Option<String>,
    /// E4 请求层映射字段（E2 先解析保留，执行策略在 E4 决定）。
    pub retry: Option<Value>,
    pub proxy: Option<String>,
    pub req_type: Option<String>,
}

fn parse_options_object(map: serde_json::Map<String, Value>) -> UrlOptions {
    let mut opts = UrlOptions::default();
    for (k, v) in map {
        match k.as_str() {
            "charset" => opts.charset = v.as_str().map(|s| s.to_string()),
            "method" => opts.method = v.as_str().map(|s| s.to_string()),
            "headers" => opts.headers = Some(v),
            "body" => opts.body = v.as_str().map(|s| s.to_string()),
            "webView" => opts.web_view = v.as_bool().unwrap_or(false),
            "js" => opts.js = v.as_str().map(|s| s.to_string()),
            "retry" => opts.retry = Some(v),
            "proxy" => opts.proxy = v.as_str().map(|s| s.to_string()),
            "type" => opts.req_type = v.as_str().map(|s| s.to_string()),
            _ => {}
        }
    }
    opts
}

pub fn split_url_options(rule: &str) -> (String, Option<UrlOptions>) {
    match parse_url_options(rule) {
        Ok((base, opts)) => (base, opts),
        Err(_) => (rule.trim().to_string(), None),
    }
}

/// URL options 解析：尾部 `,{...}` 接受 JS 对象字面量；不合法时返回 `url_options_invalid`。
pub fn parse_url_options(rule: &str) -> Result<(String, Option<UrlOptions>), String> {
    let trimmed = rule.trim();
    // `,{` 紧跟在 `<` 后属于 `<,...>` 分页简写，不是 URL options 分隔符。
    let mut search_end = trimmed.len();
    let pos = loop {
        let Some(found) = trimmed[..search_end].rfind(",{") else {
            return Ok((trimmed.to_string(), None));
        };
        if found > 0 && trimmed.as_bytes()[found - 1] == b'<' {
            search_end = found;
            continue;
        }
        break found;
    };
    if !trimmed.ends_with('}') {
        return Ok((trimmed.to_string(), None));
    }
    let tail = &trimmed[pos + 1..];
    let value = match parse_options_literal(tail) {
        Ok(v) => v,
        Err(_)
            if trimmed.starts_with("@js:")
                || trimmed.starts_with("<js>")
                || trimmed.starts_with("{{") =>
        {
            // JS/模板脚本体内也可能出现 `,{...}` 对象字面量；解析失败时按整段脚本规则处理，不误报 options。
            return Ok((trimmed.to_string(), None));
        }
        Err(e) => return Err(e),
    };
    let Value::Object(map) = value else {
        return Err("url_options_invalid: options must be a JSON object".to_string());
    };
    Ok((
        trimmed[..pos].trim().to_string(),
        Some(parse_options_object(map)),
    ))
}

/// URL 模板中的 `{{key}}` 变量替换（`searchUrl`/`exploreUrl` 的 stage 默认变量）。
pub fn render_url_vars(template: &str, vars: &HashMap<String, String>) -> String {
    let mut out = template.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("{{{{{k}}}}}"), v);
    }
    out
}

/// 模板渲染回调：子规则求值与 JS 表达式求值由执行器提供，模板模块自身不依赖步进状态。
pub fn render_template_parts<F, J>(
    parts: &[TemplatePart],
    content: &str,
    kind: ContentKind,
    root_content: &str,
    stage: RuleStage,
    field: &str,
    fragment: &str,
    snippet: &str,
    mut eval_rule: F,
    mut eval_js: J,
) -> Result<String, RuleError>
where
    F: FnMut(&MainExpr, &str, ContentKind) -> Result<String, RuleError>,
    J: FnMut(&str, &str, ContentKind) -> Result<Value, RuleError>,
{
    let mut out = String::new();
    for part in parts {
        match part {
            TemplatePart::Literal(s) => out.push_str(s),
            TemplatePart::JsonPath { path, replacements } => {
                let src = if kind == ContentKind::Json {
                    content
                } else {
                    root_content
                };
                let val = json::first_value(src, path)
                    .ok()
                    .flatten()
                    .map(|v| json_to_string(&v))
                    .unwrap_or_default();
                out.push_str(&apply_replacements(
                    replacements,
                    &val,
                    stage,
                    field,
                    fragment,
                    snippet,
                )?);
            }
            TemplatePart::RuleRef {
                plan, replacements, ..
            } => {
                let v = eval_rule(plan, content, kind)?;
                out.push_str(&apply_replacements(
                    replacements,
                    &v,
                    stage,
                    field,
                    fragment,
                    snippet,
                )?);
            }
            TemplatePart::JsExpr {
                script,
                replacements,
            } => {
                let val = eval_js(script, content, kind)?;
                let s = js_to_value_string(&val);
                out.push_str(&apply_replacements(
                    replacements,
                    &s,
                    stage,
                    field,
                    fragment,
                    snippet,
                )?);
            }
            TemplatePart::UrlVar { name, charset } => {
                // 该函数不含执行器上下文变量；正常路径由 step_expr::render_parts 处理。
                // 保留分支以避免模板 AST 扩展后出现遗漏的静默兜底。
                let value = match name.as_str() {
                    "page" => "1",
                    "key" | "searchKey" => "",
                    _ => "",
                };
                out.push_str(&if matches!(name.as_str(), "key" | "searchKey") {
                    java_url_encode(value, charset)
                } else {
                    value.to_string()
                });
            }
        }
    }
    Ok(out)
}

/// 模板表达式中的替换片段（`##re##`）在编译期已编译为 `ReplaceOp`。
pub fn apply_expr_replacements(
    replacements: &[ReplaceOp],
    s: &str,
    stage: RuleStage,
    field: &str,
    fragment: &str,
    snippet: &str,
) -> Result<String, RuleError> {
    apply_replacements(replacements, s, stage, field, fragment, snippet)
}
