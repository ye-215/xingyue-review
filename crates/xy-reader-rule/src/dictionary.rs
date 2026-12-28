//! 真实词典规则执行器（M5-3）：从原 `platform::source_bridge::dict` 迁到新规则引擎。
//!
//! HTTP 与 JS 均通过 `xy-reader-model` 端口注入（由壳层/测试装配提供 `NetHttpFetcher` 与
//! `JsPool`），本模块不依赖旧 `xy-*`；查询词 UTF-8 表单编码与显示规则语义保持旧实现口径。

use std::sync::Arc;
use std::sync::OnceLock;

use regex::Regex;
use serde_json::json;
use xy_reader_model::ports::{HttpFetcher, JsEvaluator, JsHttpRequest};
use xy_reader_model::{
    DictRule, DictionaryMatch, DictionaryRuleExecutor, HttpFailure, HttpFailureKind,
    RuleErrorCause, RuleStage, SourceCancel,
};

use crate::exec::template::detect_kind;
use crate::{compile_rule, ContentKind, RuleContext, RuleExecutor};

const DEFAULT_TIMEOUT_MS: u64 = 15_000;

pub struct RealDictionaryExecutor {
    http: Arc<dyn HttpFetcher>,
    js: Option<Arc<dyn JsEvaluator>>,
    dict_name: String,
}

impl RealDictionaryExecutor {
    pub fn new(http: Arc<dyn HttpFetcher>, js: Option<Arc<dyn JsEvaluator>>) -> Self {
        Self {
            http,
            js,
            dict_name: "词典".to_string(),
        }
    }

    fn build_url(rule: &DictRule, query: &str) -> Result<String, String> {
        let template = rule.url_rule.trim();
        if template.is_empty() {
            return Err("词典查词 URL 不能为空".to_string());
        }
        if !(template.starts_with("http://") || template.starts_with("https://")) {
            return Err("词典规则仅支持 http(s) 查词地址".to_string());
        }
        let encoded = java_url_encode(query.trim());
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

    fn extract_definition(
        &self,
        show_rule: &str,
        body: &str,
        final_url: &str,
    ) -> Result<String, String> {
        if body.trim().is_empty() {
            return Err("词典响应内容为空".to_string());
        }
        let show = show_rule.trim();
        if show.is_empty() {
            let text = if detect_kind(body) == ContentKind::Json {
                body.trim().to_string()
            } else {
                html_to_text(body).trim().to_string()
            };
            return Ok(text);
        }
        let rule = compile_rule(show, "dictionary").map_err(|_| "词典显示规则执行失败")?;
        let mut ctx = RuleContext::new(RuleStage::Detail, "dictionary");
        ctx.base_url = final_url.to_string();
        ctx.source = json!({
            "bookSourceUrl": final_url,
            "bookSourceName": self.dict_name,
        });
        ctx.source_url = final_url.to_string();
        ctx.source_name = self.dict_name.clone();
        ctx.js = self.js.clone();
        let mut exec = RuleExecutor::new(ctx);
        exec.eval_string(&rule, body, detect_kind(body))
            .map(|value| value.trim().to_string())
            .map_err(|error| map_rule_error(&error))
    }
}

impl DictionaryRuleExecutor for RealDictionaryExecutor {
    fn execute(&self, rule: &DictRule, query: &str) -> Result<Option<DictionaryMatch>, String> {
        self.execute_with_cancel(rule, query, &SourceCancel::new())
    }

    fn execute_with_cancel(
        &self,
        rule: &DictRule,
        query: &str,
        cancel: &SourceCancel,
    ) -> Result<Option<DictionaryMatch>, String> {
        if cancel.is_cancelled() {
            return Err("请求已取消".to_string());
        }
        let url = Self::build_url(rule, query)?;
        let request = JsHttpRequest {
            method: "GET".to_string(),
            url: url.clone(),
            headers: Vec::new(),
            body: None,
            timeout_ms: DEFAULT_TIMEOUT_MS,
            charset_hint: None,
            enabled_cookie_jar: true,
        };
        let response = self
            .http
            .fetch(&request, cancel)
            .map_err(|error| failure_message(&error))?;
        if cancel.is_cancelled() {
            return Err("请求已取消".to_string());
        }
        if !(200..300).contains(&response.status) {
            return Err(http_failure_message(response.status));
        }
        let definition =
            self.extract_definition(&rule.show_rule, &response.text, &response.final_url)?;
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

fn map_rule_error(error: &xy_reader_model::RuleError) -> String {
    let script = matches!(
        error.cause,
        RuleErrorCause::Script
            | RuleErrorCause::Timeout
            | RuleErrorCause::Cancelled
            | RuleErrorCause::JsUnavailable
            | RuleErrorCause::BudgetExceeded
    );
    if script {
        "词典显示规则脚本执行失败".to_string()
    } else {
        "词典显示规则执行失败".to_string()
    }
}

fn failure_message(failure: &HttpFailure) -> String {
    match failure.kind {
        HttpFailureKind::Network => "网络连接失败",
        HttpFailureKind::Timeout => "请求超时",
        HttpFailureKind::Cancelled => "请求已取消",
        HttpFailureKind::Challenge => "词典请求需要站点验证",
        HttpFailureKind::RateLimited => "词典请求过于频繁，请稍后再试",
        HttpFailureKind::Unsupported => "词典规则暂不支持该类型",
    }
    .to_string()
}

fn http_failure_message(status: u16) -> String {
    if matches!(status, 408 | 504) {
        "请求超时".to_string()
    } else {
        "网络连接失败".to_string()
    }
}

fn java_url_encode(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::new();
    for b in input.as_bytes() {
        let unreserved = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'*');
        if unreserved {
            out.push(*b as char);
        } else if *b == b' ' {
            out.push('+');
        } else {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
    }
    out
}

fn re_script() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?is)<\s*script\b[^>]*>.*?</\s*script\s*>|<\s*style\b[^>]*>.*?</\s*style\s*>|<\s*noscript\b[^>]*>.*?</\s*noscript\s*>").unwrap())
}
fn re_comment() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?s)<!--.*?-->").unwrap())
}
fn re_br() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)<\s*br\s*/?\s*>").unwrap())
}
fn re_block() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?i)<\s*/?\s*(?:p|div|li|ul|ol|h[1-6]|tr|section|article|blockquote)\b[^>]*>")
            .unwrap()
    })
}
fn re_tag() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?s)<[^>]*>").unwrap())
}

fn decode_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0usize;
    while i < input.len() {
        if bytes[i] == b'&' {
            if let Some(semi_rel) = input[i + 1..].find(';') {
                if semi_rel <= 12 {
                    let semi = i + 1 + semi_rel;
                    let ent = &input[i + 1..semi];
                    let decoded = match ent {
                        "nbsp" => Some(" ".to_string()),
                        "amp" => Some("&".into()),
                        "lt" => Some("<".into()),
                        "gt" => Some(">".into()),
                        "quot" => Some("\"".into()),
                        "apos" => Some("'".into()),
                        _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                            u32::from_str_radix(&ent[2..], 16)
                                .ok()
                                .and_then(char::from_u32)
                                .map(|c| c.to_string())
                        }
                        _ if ent.starts_with('#') => ent[1..]
                            .parse::<u32>()
                            .ok()
                            .and_then(char::from_u32)
                            .map(|c| c.to_string()),
                        _ => None,
                    };
                    if let Some(d) = decoded {
                        out.push_str(&d);
                        i = semi + 1;
                        continue;
                    }
                }
            }
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn html_to_text(html: &str) -> String {
    let no_blocks = re_script().replace_all(html, "");
    let no_comments = re_comment().replace_all(&no_blocks, "");
    let with_br = re_br().replace_all(&no_comments, "\n");
    let with_blocks = re_block().replace_all(&with_br, "\n");
    let no_tags = re_tag().replace_all(&with_blocks, "");
    decode_entities(&no_tags)
        .replace("\r\n", "\n")
        .replace('\r', "\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use xy_reader_model::ports::{HttpFailure, JsHttpResponse};

    struct StubHttp {
        status: u16,
        body: String,
    }

    impl HttpFetcher for StubHttp {
        fn fetch(
            &self,
            request: &JsHttpRequest,
            _cancel: &SourceCancel,
        ) -> Result<JsHttpResponse, HttpFailure> {
            Ok(JsHttpResponse {
                status: self.status,
                final_url: request.url.clone(),
                text: self.body.clone(),
                headers: Vec::new(),
                content_type: "text/html".to_string(),
            })
        }
    }

    fn rule(id: &str, url: &str, show: &str) -> DictRule {
        DictRule {
            id: id.to_string(),
            name: "测试词典".to_string(),
            url_rule: url.to_string(),
            show_rule: show.to_string(),
            is_enabled: true,
            sort_order: 0,
        }
    }

    #[test]
    fn url_template_encodes_query_and_requires_placeholder() {
        let http = Arc::new(StubHttp {
            status: 200,
            body: "<b>道心</b>".into(),
        });
        let exec = RealDictionaryExecutor::new(http.clone(), None);
        let r = rule("d1", "https://dict.test/s?q={{key}}", "tag.b@text");
        let out = exec.execute(&r, "道 心").unwrap().unwrap();
        assert_eq!(out.definition, "道心");
        assert!(out.source.contains("q=%E9%81%93+%E5%BF%83"));
        let no_placeholder = rule("d2", "https://dict.test/s", "");
        assert_eq!(
            exec.execute(&no_placeholder, "x").unwrap_err(),
            "词典查词 URL 缺少查询占位符（{q} 或 {{key}}）"
        );
    }

    #[test]
    fn empty_show_rule_returns_html_text_or_json_and_errors_are_safe() {
        let html_http = Arc::new(StubHttp {
            status: 200,
            body: "<html><body><script>x</script><p>甲&amp;乙</p></body></html>".into(),
        });
        let exec = RealDictionaryExecutor::new(html_http, None);
        let r = rule("d1", "https://dict.test/?q={q}", "");
        assert_eq!(exec.execute(&r, "词").unwrap().unwrap().definition, "甲&乙");

        let json_http = Arc::new(StubHttp {
            status: 200,
            body: r#"{"def":"释义"}"#.into(),
        });
        let exec = RealDictionaryExecutor::new(json_http, None);
        assert_eq!(
            exec.execute(&r, "词").unwrap().unwrap().definition,
            r#"{"def":"释义"}"#
        );

        let fail_http = Arc::new(StubHttp {
            status: 500,
            body: "SECRET".into(),
        });
        let exec = RealDictionaryExecutor::new(fail_http, None);
        assert_eq!(exec.execute(&r, "词").unwrap_err(), "网络连接失败");
    }
}
