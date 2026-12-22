//! 星阅规则引擎（XY-PLAN-004 T07）：从 S2 harness 迁入的 Legado 静态规则子集。
//! 不依赖 `xy-js`：JS 求值经 [`install_js_hook`] 注入（由 `xy-js` 在初始化时安装），
//! 未安装时遇到 JS 规则会返回明确错误而不是 panic。

pub mod html_dom;
pub mod jsonpath;
pub mod rule;
pub mod state;

pub use rule::{eval_field, eval_list, eval_string, render_templates, Item};
pub use state::{detect_kind, parse_header, value_to_string, ContentKind, Env};

/// 与 `xy-domain::DEFAULT_JS_TIMEOUT` 对齐的默认 JS 超时（毫秒）。
pub const DEFAULT_JS_TIMEOUT_MS: u64 = 3000;

pub mod js_hook {
    use super::*;
    use serde_json::Value;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::RwLock;

    pub type JsHookFn = fn(&Rc<RefCell<Env>>, &str, Value, u64) -> Result<Value, String>;

    static HOOK: RwLock<Option<JsHookFn>> = RwLock::new(None);

    /// 安装（或替换）进程级 JS 求值钩子。`xy-js` 在首次使用前调用。
    pub fn install_js_hook(f: JsHookFn) {
        if let Ok(mut g) = HOOK.write() {
            *g = Some(f);
        }
    }

    pub fn is_installed() -> bool {
        HOOK.read().map(|g| g.is_some()).unwrap_or(false)
    }

    pub(crate) fn eval_js(
        env: &Rc<RefCell<Env>>,
        code: &str,
        result: Value,
        timeout_ms: u64,
    ) -> Result<Value, String> {
        let f = HOOK
            .read()
            .ok()
            .and_then(|g| *g)
            .ok_or_else(|| "js evaluator not installed".to_string())?;
        f(env, code, result, timeout_ms)
    }
}
