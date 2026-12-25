//! 星阅 JS 宿主（XY-PLAN-004 T08 / T09）：从 S2 harness 迁入的 QuickJS 沙箱与 Legado 宿主 API。
//! 安装规则引擎钩子后，`xy-rule` 中的 `@js:` / `<js>` 规则即可调用本 crate。

pub mod host;
pub mod js;
pub mod t2s_data;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use serde_json::Value;
use xy_domain::{CancelToken, JsEvaluator, JsRequest, JsResponse, XyError};
use xy_rule::Env;

pub use js::{
    eval_js, eval_js_with_cancel, eval_js_with_limits, DEFAULT_TIMEOUT_MS, MEMORY_LIMIT_BYTES,
};

/// 规则引擎钩子实现：桥接 `xy-rule` 的 `@js:` 调用到本 crate。
fn rule_js_hook(
    env: &Rc<RefCell<Env>>,
    script: &str,
    result: Value,
    timeout_ms: u64,
) -> Result<Value, String> {
    // js::eval_js 内部已按 env.js_lib 注入一次，这里不再重复拼接；取消令牌由 StageContext 注入 Env。
    let cancel = env.borrow().cancel.clone();
    js::eval_js_with_cancel(env, script, result, timeout_ms, cancel)
        .map_err(|e| format!("{}{}", xy_domain::JS_SCRIPT_ERROR_PREFIX, e))
}

/// 安装 `xy-rule` 的 JS 钩子（幂等）。
pub fn install_js_hook() {
    xy_rule::js_hook::install_js_hook(rule_js_hook);
}

/// 面向 `xy-domain::JsEvaluator` 的无状态实现：每次请求新建隔离 Env/QuickJS Runtime。
pub struct QuickJsEvaluator;

impl QuickJsEvaluator {
    pub fn new() -> Self {
        install_js_hook();
        Self
    }
}

impl Default for QuickJsEvaluator {
    fn default() -> Self {
        Self::new()
    }
}

impl JsEvaluator for QuickJsEvaluator {
    fn eval(&self, req: JsRequest) -> Result<JsResponse, XyError> {
        install_js_hook();
        if req.cancel.is_cancelled() {
            return Err(XyError::Cancelled);
        }
        let start = Instant::now();
        let source = req.bindings.get("source").cloned().unwrap_or(Value::Null);
        let mut env = Env::new(&source);
        let b = &req.bindings;
        if let Some(v) = b.get("base_url").and_then(|v| v.as_str()) {
            env.base_url = v.to_string();
        }
        if let Some(v) = b.get("search_key").and_then(|v| v.as_str()) {
            env.search_key = v.to_string();
        }
        if let Some(v) = b.get("page").and_then(|v| v.as_i64()) {
            env.page = v;
        }
        if let Some(v) = b.get("content").and_then(|v| v.as_str()) {
            env.content = v.to_string();
        }
        if let Some(v) = b.get("content_kind").and_then(|v| v.as_str()) {
            env.content_kind = if v.eq_ignore_ascii_case("json") {
                xy_rule::state::ContentKind::Json
            } else {
                xy_rule::state::ContentKind::Html
            };
        }
        if let Some(v) = b.get("js_lib").and_then(|v| v.as_str()) {
            env.js_lib = v.to_string();
        }
        if let Some(v) = b.get("book") {
            env.book = v.clone();
        }
        if let Some(v) = b.get("chapter") {
            env.chapter = v.clone();
        }
        if let Some(v) = b.get("variables").and_then(|v| v.as_object()) {
            for (k, v) in v {
                env.vars.insert(k.clone(), xy_rule::value_to_string(v));
            }
        }
        let env = Rc::new(RefCell::new(env));
        let timeout = if req.timeout_ms == 0 {
            DEFAULT_TIMEOUT_MS
        } else {
            req.timeout_ms
        };
        let memory = if req.memory_limit_bytes == 0 {
            js::MEMORY_LIMIT_BYTES as u64
        } else {
            req.memory_limit_bytes
        };
        match js::eval_js_with_limits(
            &env,
            &req.script,
            req.bindings.get("result").cloned().unwrap_or(Value::Null),
            timeout,
            memory as usize,
            Some(req.cancel.clone()),
        ) {
            Ok(value) => {
                let logs = env.borrow().logs.clone();
                Ok(JsResponse {
                    value,
                    logs,
                    elapsed_ms: start.elapsed().as_millis() as u64,
                })
            }
            Err(e) => {
                if req.cancel.is_cancelled() {
                    return Err(XyError::Cancelled);
                }
                let snippet = env.borrow().content.chars().take(2048).collect::<String>();
                Err(XyError::script(req.phase, e, "", &req.script, &snippet))
            }
        }
    }
}

/// 供 `xy-rule` 调用前的显式初始化别名（与 `xy-js::install_js_hook` 等价）。
pub fn init() {
    install_js_hook();
}

/// 检查取消令牌是否已触发（宿主 API 可在长循环中轮询）。
pub fn cancelled(tok: &CancelToken) -> bool {
    tok.is_cancelled()
}
