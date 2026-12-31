//! 规则执行状态机（XY-SPEC-005 v0.2 §5）：字段串 → 规则值，列表/详情字段 → 条目集合。
//! JS 只经 `xy_reader_model::ports::JsEvaluator` 端口调用；无端口时报 `JsUnavailable` 而不 panic。

use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Instant;

use serde_json::{json, Map, Value};

use super::dom;
use super::json;
use super::regex::{CompiledRegex, RegexBudget};
use super::replace::{apply_replacements, expand_get_vars};
pub use super::template::ContentKind;
use super::template::{detect_kind, js_to_value_string, json_to_string};
use super::trace::TraceBuffer;
use super::xpath;
use crate::ir::ast::*;
use crate::ir::compile::{compile_rule, compile_rule_no_inline};
use crate::ir::template_compile::compile_template;
use xy_reader_model::failure::{RuleError, RuleErrorCause, RuleStage};
use xy_reader_model::ports::{JsEvalRequest, JsEvaluator, JsRequestClass};

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Html(String),
    Json(Value),
}

#[derive(Clone)]
pub struct RuleContext {
    pub stage: RuleStage,
    pub field: String,
    pub base_url: String,
    pub vars: HashMap<String, String>,
    pub js: Option<Arc<dyn JsEvaluator>>,
    pub search_key: String,
    pub page: u32,
    pub source: Value,
    pub source_url: String,
    pub source_name: String,
    pub headers: Value,
    pub book: Value,
    pub chapter: Value,
    pub js_lib: String,
    pub timeout_ms: u64,
    /// JS 内 HTTP 请求类别（P6-05）：默认 Search，校验任务由引擎设置为 Check。
    pub request_class: JsRequestClass,
    pub trace: Option<TraceBuffer>,
}

impl RuleContext {
    pub fn new(stage: RuleStage, field: impl Into<String>) -> Self {
        Self {
            stage,
            field: field.into(),
            base_url: String::new(),
            vars: HashMap::new(),
            js: None,
            search_key: String::new(),
            page: 1,
            source: Value::Null,
            source_url: String::new(),
            source_name: String::new(),
            headers: Value::Null,
            book: Value::Null,
            chapter: Value::Null,
            js_lib: String::new(),
            timeout_ms: 3000,
            request_class: JsRequestClass::Search,
            trace: None,
        }
    }
    pub fn with_base_url(mut self, base: impl Into<String>) -> Self {
        self.base_url = base.into();
        self
    }
    pub fn with_js(mut self, js: Arc<dyn JsEvaluator>) -> Self {
        self.js = Some(js);
        self
    }
    pub fn with_trace(mut self) -> Self {
        self.trace = Some(TraceBuffer::new(256));
        self
    }
}

struct ThreadWaker(Thread);
impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = Box::pin(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => thread::park(),
        }
    }
}

pub struct RuleExecutor {
    pub ctx: RuleContext,
    pub(crate) root_content: String,
    pub(crate) depth: u32,
}

impl RuleExecutor {
    pub fn new(ctx: RuleContext) -> Self {
        Self {
            ctx,
            root_content: String::new(),
            depth: 0,
        }
    }
    pub fn vars(&self) -> &HashMap<String, String> {
        &self.ctx.vars
    }
    pub(crate) fn err(
        &self,
        cause: RuleErrorCause,
        frag: &str,
        msg: impl Into<String>,
        snippet: &str,
    ) -> RuleError {
        RuleError::new(self.ctx.stage, &self.ctx.field, frag, cause, msg, snippet)
    }

    /// 与 `eval_string` 相同，同时返回本次求值后累积的 `@put` 变量。
    /// 用于详情 `init` 等需要在同一阶段多个字段间共享变量的规则（MD3 AnalyzeRule.vars 语义）。
    pub fn eval_string_with_vars(
        &mut self,
        rule: &CompiledRule,
        content: &str,
        kind: ContentKind,
    ) -> Result<(String, HashMap<String, String>), RuleError> {
        let value = self.eval_string(rule, content, kind)?;
        Ok((value, self.ctx.vars.clone()))
    }

    pub fn eval_string(
        &mut self,
        rule: &CompiledRule,
        content: &str,
        kind: ContentKind,
    ) -> Result<String, RuleError> {
        let top = self.depth == 0;
        if top {
            self.root_content = content.to_string();
        }
        self.depth += 1;
        let res = self.eval_pipeline(rule, content, kind);
        self.depth -= 1;
        res
    }

    fn eval_pipeline(
        &mut self,
        rule: &CompiledRule,
        content: &str,
        kind: ContentKind,
    ) -> Result<String, RuleError> {
        let stage = self.ctx.stage;
        let mut out = self.eval_expr(&rule.pipeline.main, content, kind, 0)?;
        // 字段取值语义：由编译器在 CompiledRule 上固化，避免求值器按字段名写特判。
        match &rule.value_mode {
            ValueMode::UrlTemplate { charset } => {
                out = self.render_url_residue(&out, content, kind, charset, 0)?;
            }
            ValueMode::SingleUrl => {
                // MD3 `getString(..., isUrl = true)` 在默认 DOM 模式下用 `getString0`；
                // 我们的 DOM 求值会把多个匹配用换行拼接，这里在替换前截取首个非空匹配。
                out = first_non_empty_line(&out);
            }
            ValueMode::Text => {}
        }
        out = apply_replacements(
            &rule.pipeline.replacements,
            &out,
            stage,
            &rule.field,
            &rule.source,
            content,
        )?;
        for put in &rule.pipeline.puts {
            if put.value.trim().is_empty() {
                continue;
            }
            let v = self.eval_put(&put.value, content, kind)?;
            self.ctx.vars.insert(put.key.clone(), v);
        }
        Ok(out)
    }

    fn eval_put(
        &mut self,
        value: &str,
        content: &str,
        kind: ContentKind,
    ) -> Result<String, RuleError> {
        let v = value.trim();
        if let Some(p) = v.strip_prefix('@') {
            if !v.starts_with("@js:") && !v.starts_with("@json:") {
                return self.eval_rule_str(v, content, kind, 0);
            }
            let _ = p;
        }
        if let Some(_path) = v.strip_prefix('$') {
            return Ok(json::first_value(content, v)
                .ok()
                .flatten()
                .map(|x| json_to_string(&x))
                .unwrap_or_default());
        }
        if kind == ContentKind::Json {
            let p = if v.trim_start().starts_with('$') {
                v.trim().to_string()
            } else {
                format!("$.{}", v.trim_start_matches('.'))
            };
            return Ok(json::first_value(content, &p)
                .ok()
                .flatten()
                .map(|x| json_to_string(&x))
                .unwrap_or_default());
        }
        let old_base = std::mem::take(&mut self.ctx.base_url);
        let r = self.eval_rule_str(v, content, kind, 0);
        self.ctx.base_url = old_base;
        r.map_err(|mut e| {
            if e.message.is_empty() {
                e.message = "put eval failed".into();
            }
            e
        })
    }

    pub(crate) fn eval_rule_str(
        &mut self,
        src: &str,
        content: &str,
        kind: ContentKind,
        dep: u32,
    ) -> Result<String, RuleError> {
        if dep > 4 {
            return Err(self.err(RuleErrorCause::Rule, src, "inline depth exceeded", content));
        }
        match compile_rule(src, &self.ctx.field.clone()) {
            Ok(r) => self.eval_pipeline(&r, content, kind),
            Err(ds) => {
                let msg = ds
                    .first()
                    .map(|d| format!("{}: {}", d.code, d.message))
                    .unwrap_or_default();
                Err(self.err(RuleErrorCause::Rule, src, msg, content))
            }
        }
    }

    pub(crate) fn eval_js(
        &mut self,
        script: &str,
        result: Value,
        content: &str,
        kind: ContentKind,
    ) -> Result<Value, RuleError> {
        let Some(js) = self.ctx.js.clone() else {
            return Err(self.err(
                RuleErrorCause::JsUnavailable,
                script,
                "no JsEvaluator port configured",
                content,
            ));
        };
        let vars: Map<String, Value> = self
            .ctx
            .vars
            .iter()
            .map(|(k, v)| (k.clone(), Value::String(v.clone())))
            .collect();
        let bindings = json!({
            "content": self.root_content,
            "content_kind": if kind == ContentKind::Json { "json" } else { "html" },
            "result": result,
            "variables": Value::Object(vars),
            "base_url": self.ctx.base_url,
            "source": self.ctx.source,
            "source_url": self.ctx.source_url,
            "source_name": self.ctx.source_name,
            "js_lib": self.ctx.js_lib,
            "search_key": self.ctx.search_key,
            "page": self.ctx.page,
            "book": self.ctx.book,
            "chapter": self.ctx.chapter,
            "stage": self.ctx.stage.as_str(),
            "field": self.ctx.field,
        });
        let mut req = JsEvalRequest::new(script, self.ctx.stage, bindings);
        req.field = self.ctx.field.clone();
        req.timeout_ms = self.ctx.timeout_ms;
        req.request_class = self.ctx.request_class;
        match block_on(js.eval(req)) {
            Ok(resp) => Ok(resp.value),
            Err(mut e) => {
                if e.cause == RuleErrorCause::Rule {
                    e.cause = RuleErrorCause::Script;
                }
                Err(e)
            }
        }
    }

    pub(crate) fn js_degradable(&self, script: &str, content: &str, err: &RuleError) -> bool {
        let m = err.message.as_str();
        let parse_msg = (m.starts_with("js_exception:") || m.contains("js_exception:"))
            && (m.contains("Unexpected end of JSON input") || m.contains("Unexpected token"));
        if !parse_msg {
            return false;
        }
        let empty = content.trim().is_empty();
        let starts_json =
            content.trim_start().starts_with('{') || content.trim_start().starts_with('[');
        empty || (script.contains("JSON.parse") && !starts_json)
    }

    pub(crate) fn eval_js_string(
        &mut self,
        script: &str,
        content: &str,
        result: Value,
        degrade: bool,
        kind: ContentKind,
    ) -> Result<String, RuleError> {
        match self.eval_js(script, result, content, kind) {
            Ok(v) => Ok(js_to_value_string(&v)),
            Err(e) => {
                if degrade && self.js_degradable(script, content, &e) {
                    Ok(String::new())
                } else {
                    Err(e)
                }
            }
        }
    }
}

mod step_expr;

fn first_non_empty_line(raw: &str) -> String {
    raw.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
        .to_string()
}
