//! E3 过渡：`xy-reader-model::ports::RuleBridge` 适配新 `xy-reader-rule`。
//! JS 宿主 `java.getString/getElements` 回调规则引擎；规则内嵌 `@js:` 通过 `JsPool` 弱引用回调。

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, Weak};

use xy_reader_model::ports::{
    JsEvalRequest, JsEvaluator, RuleBridge, RuleContentKind, RuleEvalRequest, RuleItem,
};
use xy_reader_model::RuleError;
use xy_reader_model::RuleErrorCause;
use xy_reader_rule::{compile_rule, ContentKind, Item, RuleContext, RuleExecutor};

use xy_reader_js::JsPool;

pub struct HostRuleBridge {
    js: OnceLock<Weak<JsPool>>,
}

impl Default for HostRuleBridge {
    fn default() -> Self {
        Self::new()
    }
}

impl HostRuleBridge {
    pub fn new() -> Self {
        Self {
            js: OnceLock::new(),
        }
    }

    /// 绑定 `JsPool` 弱引用（避免 pool↔bridge Arc 环）；未绑定或已释放时规则内 JS 报 `JsUnavailable`。
    pub fn set_js_pool(&self, weak: Weak<JsPool>) {
        let _ = self.js.set(weak);
    }

    fn context(&self, req: &RuleEvalRequest) -> RuleContext {
        let mut ctx = RuleContext::new(req.stage, req.field.clone());
        ctx.base_url = req.base_url.clone();
        ctx.vars = req
            .vars
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect::<HashMap<_, _>>();
        ctx.search_key = req.search_key.clone();
        ctx.page = req.page.max(0) as u32;
        ctx.source = req.source.clone();
        ctx.source_url = req.source_url.clone();
        ctx.source_name = req.source_name.clone();
        ctx.headers = req.headers.clone();
        ctx.book = req.book.clone();
        ctx.chapter = req.chapter.clone();
        ctx.js_lib = req.js_lib.clone();
        if let Some(weak) = self.js.get() {
            if let Some(pool) = weak.upgrade() {
                let js: Arc<dyn JsEvaluator> = pool;
                ctx.js = Some(js);
            }
        }
        ctx
    }

    fn compile(req: &RuleEvalRequest) -> Result<xy_reader_rule::CompiledRule, RuleError> {
        compile_rule(&req.rule, &req.field).map_err(|diags| {
            let msg = diags
                .iter()
                .map(|d| format!("{}: {}", d.code, d.message))
                .collect::<Vec<_>>()
                .join("; ");
            RuleError::new(
                req.stage,
                &req.field,
                &req.rule,
                RuleErrorCause::Rule,
                format!("rule_compile_error: {msg}"),
                &snippet(&req.content),
            )
        })
    }

    fn kind(kind: RuleContentKind) -> ContentKind {
        match kind {
            RuleContentKind::Html => ContentKind::Html,
            RuleContentKind::Json => ContentKind::Json,
        }
    }
}

fn snippet(content: &str) -> String {
    content.chars().take(2048).collect()
}

impl RuleBridge for HostRuleBridge {
    fn eval_string(&self, request: RuleEvalRequest) -> Result<String, RuleError> {
        let rule = Self::compile(&request)?;
        let ctx = self.context(&request);
        let mut exec = RuleExecutor::new(ctx);
        exec.eval_string(&rule, &request.content, Self::kind(request.kind))
    }

    fn eval_list(&self, request: RuleEvalRequest) -> Result<Vec<RuleItem>, RuleError> {
        let rule = Self::compile(&request)?;
        let ctx = self.context(&request);
        let mut exec = RuleExecutor::new(ctx);
        let items = exec.eval_list(&rule, &request.content, Self::kind(request.kind))?;
        Ok(items
            .into_iter()
            .map(|it| match it {
                Item::Html(h) => RuleItem::Html(h),
                Item::Json(v) => RuleItem::Json(v),
            })
            .collect())
    }
}

#[allow(dead_code)]
fn _js_request_marker(_: JsEvalRequest) {}
