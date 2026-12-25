//! 真实词典规则执行器（P4）：把旧 `xy-net` HTTP 与 `xy-rule` 显示规则求值接入 Data 内部窄端口。
//!
//! 规则语义：
//! - `url_rule`：`http(s)://` 查词 URL 模板，至少包含一个 `{q}` / `{{q}}` / `{{key}}` 占位符；
//!   查询词按 UTF-8 做 URL 编码后替换（沿用旧 `xy_source::java_url_encode`）。
//! - `show_rule`：沿用旧 `xy-rule::eval_string` 的 Legado 规则子集（CSS/JSONPath/正则/`@js:` 等）；
//!   为空时取响应正文纯文本（JSON 原样返回，HTML 经实体解码与去标签）。
//! - 任何失败都转成面向用户的短句（不含规则文本、请求 URL 与响应摘要），由仓储收集为 `RuleFailed`。

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::json;
use xy_net::{HttpClient, HttpRequest, HttpResponse};
use xy_reader_data::DictionaryRuleExecutor;
use xy_reader_model::{DictRule, DictionaryMatch, ReadingError, SourceErrorKind, SourceFailure};

use super::errors::{map_xy_error, sanitize_request_url};

const STAGE: &str = "dictionary";
const DEFAULT_TIMEOUT_SECS: u64 = 15;
const MAX_ATTEMPTS: u8 = 2;
const MAX_BYTES: usize = 4 * 1024 * 1024;

/// 真实词典执行器：每次查词独立请求，不缓存、不伪造释义；`fixture://dict` 由 Host 路由器交夹具。
pub struct RealDictionaryExecutor {
    http: HttpClient,
}

impl RealDictionaryExecutor {
    pub fn with_default_http() -> Result<Self, ReadingError> {
        let http = HttpClient::new().map_err(|error| ReadingError::SourceFailed {
            failure: SourceFailure::new(
                SourceErrorKind::Platform,
                STAGE,
                "dictionary",
                "词典",
                format!("初始化 HTTP 客户端失败：{error}"),
            ),
        })?;
        Ok(Self::with_http(http))
    }

    pub(crate) fn with_http(http: HttpClient) -> Self {
        Self { http }
    }

    fn build_url(rule: &DictRule, query: &str) -> Result<String, String> {
        let template = rule.url_rule.trim();
        if template.is_empty() {
            return Err("词典查词 URL 不能为空".to_string());
        }
        if !(template.starts_with("http://") || template.starts_with("https://")) {
            return Err("词典规则仅支持 http(s) 查词地址".to_string());
        }
        let encoded = xy_source::java_url_encode(query.trim(), "utf-8");
        let mut url = template.to_string();
        let mut replaced = false;
        for token in ["{{key}}", "{{q}}", "{q}"] {
            if url.contains(token) {
                url = url.replace(token, &encoded);
                replaced = true;
            }
        }
        if !replaced {
            return Err("词典查词 URL 缺少查询占位符（{q} 或 {{key}}）".to_string());
        }
        Ok(url)
    }

    fn extract_definition(show_rule: &str, response: &HttpResponse) -> Result<String, String> {
        let show = show_rule.trim();
        let body = response.text.as_str();
        if body.trim().is_empty() {
            return Err("词典响应内容为空".to_string());
        }
        if show.is_empty() {
            let text = if xy_rule::detect_kind(body) == xy_rule::ContentKind::Json {
                body.trim().to_string()
            } else {
                xy_source::html_to_text(body).trim().to_string()
            };
            return Ok(text);
        }

        xy_js::install_js_hook();
        let source_json = json!({
            "bookSourceUrl": response.final_url,
            "bookSourceName": "词典",
        });
        let env = Rc::new(RefCell::new(xy_rule::Env::new(&source_json)));
        {
            let mut borrowed = env.borrow_mut();
            borrowed.base_url = response.final_url.clone();
            borrowed.source_url = response.final_url.clone();
            borrowed.source_name = "词典".to_string();
            borrowed.content = body.to_string();
            borrowed.content_kind = xy_rule::detect_kind(body);
        }
        let kind = xy_rule::detect_kind(body);
        xy_rule::eval_string(&env, show, body, kind, &response.final_url)
            .map(|value| value.trim().to_string())
            .map_err(|error| {
                if error.contains("xy-js-script")
                    || error.contains("js_exception")
                    || error.contains("TypeError")
                    || error.contains("ReferenceError")
                {
                    "词典显示规则脚本执行失败".to_string()
                } else {
                    "词典显示规则执行失败".to_string()
                }
            })
    }
}

impl DictionaryRuleExecutor for RealDictionaryExecutor {
    fn execute(&self, rule: &DictRule, query: &str) -> Result<Option<DictionaryMatch>, String> {
        let url = Self::build_url(rule, query)?;
        let mut request = HttpRequest::get(url.clone())
            .timeout_secs(DEFAULT_TIMEOUT_SECS)
            .max_attempts(MAX_ATTEMPTS);
        request.max_bytes = MAX_BYTES;
        let response = self.http.fetch(&request).map_err(|error| {
            let failure = map_xy_error(&error, &url, &rule.name, STAGE, false);
            dictionary_failure_message(&failure)
        })?;
        if !response.is_success() {
            let failure = http_failure(&url, &rule.name, response.status);
            return Err(dictionary_failure_message(&failure));
        }
        let definition = Self::extract_definition(&rule.show_rule, &response)?;
        if definition.is_empty() {
            return Ok(None);
        }
        Ok(Some(DictionaryMatch {
            rule_id: rule.id.clone(),
            rule_name: rule.name.clone(),
            title: query.trim().to_string(),
            definition,
            source: response.final_url,
        }))
    }
}

/// 把结构化失败压成单条词典规则可读原因；不输出请求、规则文本或响应摘要。
fn dictionary_failure_message(failure: &SourceFailure) -> String {
    match failure.kind {
        SourceErrorKind::Network => "网络连接失败",
        SourceErrorKind::Timeout => "请求超时",
        SourceErrorKind::Parse => "页面解析失败",
        SourceErrorKind::Rule => "词典显示规则未匹配",
        SourceErrorKind::Script => "词典显示规则脚本执行失败",
        SourceErrorKind::Cancelled => "请求已取消",
        SourceErrorKind::Unsupported => "词典规则暂不支持该类型",
        SourceErrorKind::Platform => "词典执行平台异常",
        SourceErrorKind::Challenge => "词典请求需要站点验证",
        SourceErrorKind::RateLimited => "词典请求过于频繁，请稍后再试",
    }
    .to_string()
}

fn http_failure(url: &str, rule_name: &str, status: u16) -> SourceFailure {
    let timeout = matches!(status, 408 | 504);
    let kind = if timeout {
        SourceErrorKind::Timeout
    } else {
        SourceErrorKind::Network
    };
    SourceFailure::new(kind, STAGE, url, rule_name, format!("HTTP {status}"))
        .with_request(sanitize_request_url(url))
        .with_retryable(timeout || status >= 500 || status == 429)
        .with_timed_out(timeout)
}
