use serde_json::Value;
use std::collections::HashMap;
use xy_domain::CancelToken;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ContentKind {
    Html,
    Json,
}

/// 运行期环境：由 JS 宿主与规则引擎共享（单线程 Rc<RefCell<..>>）。
pub struct Env {
    pub vars: HashMap<String, String>,
    pub cache: HashMap<String, String>,
    pub content: String,
    pub content_kind: ContentKind,
    pub base_url: String,
    pub search_key: String,
    pub page: i64,
    pub source_url: String,
    pub source_name: String,
    pub source_json: Value,
    pub book: Value,
    pub chapter: Value,
    pub headers: Vec<(String, String)>,
    pub logs: Vec<String>,
    pub missing: Vec<String>,
    pub refresh_toc: bool,
    pub webview_calls: Vec<String>,
    pub js_lib: String,
    /// 当前阶段取消令牌；JS 规则钩子据此中断死循环/长脚本（不跨线程共享 Env）。
    pub cancel: Option<CancelToken>,
}

impl Env {
    pub fn new(source: &Value) -> Self {
        let url = source
            .get("bookSourceUrl")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let name = source
            .get("bookSourceName")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let headers = parse_header(source.get("header"));
        Env {
            vars: HashMap::new(),
            cache: HashMap::new(),
            content: String::new(),
            content_kind: ContentKind::Html,
            base_url: url.clone(),
            search_key: String::new(),
            page: 1,
            source_url: url,
            source_name: name,
            source_json: source.clone(),
            book: Value::Null,
            chapter: Value::Null,
            headers,
            logs: Vec::new(),
            missing: Vec::new(),
            refresh_toc: false,
            webview_calls: Vec::new(),
            js_lib: String::new(),
            cancel: None,
        }
    }

    pub fn note_missing(&mut self, name: &str) {
        if !self.missing.iter().any(|x| x == name) {
            self.missing.push(name.to_string());
        }
    }
}

pub fn parse_header(v: Option<&Value>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    match v {
        Some(Value::String(s)) => {
            let s = s.trim();
            if s.is_empty() {
                return out;
            }
            if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(s) {
                for (k, v) in map {
                    if let Some(vs) = v.as_str() {
                        out.push((k, vs.to_string()));
                    }
                }
            } else if let Ok(Value::Object(map)) =
                serde_json::from_str::<Value>(&s.replace('\'', "\""))
            {
                for (k, v) in map {
                    if let Some(vs) = v.as_str() {
                        out.push((k, vs.to_string()));
                    }
                }
            }
        }
        Some(Value::Object(map)) => {
            for (k, v) in map {
                if let Some(vs) = v.as_str() {
                    out.push((k.clone(), vs.to_string()));
                }
            }
        }
        _ => {}
    }
    out
}

pub fn detect_kind(s: &str) -> ContentKind {
    let t = s.trim_start();
    if t.starts_with('{') || t.starts_with('[') {
        ContentKind::Json
    } else {
        ContentKind::Html
    }
}

/// 把 Go/JSON 值转成字符串（标量直出、对象/数组转 JSON）。
pub fn value_to_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}
