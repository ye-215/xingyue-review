//! 单 job 求值：`Context::full` + 安装 `__host`/全局变量 + 执行 prelude/脚本并 unwrap 结果。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use rquickjs::context::EvalOptions;
use rquickjs::{Context, Ctx, Function, Object, Runtime, Value as JsValue};
use serde_json::Value;
use xy_reader_model::ports::JsRequestClass;

use crate::host;
use crate::job::JobState;
use crate::prelude::PRELUDE;
use crate::worker::Ports;

fn js_error_to_string(ctx: &Ctx<'_>, e: rquickjs::Error) -> String {
    match e {
        rquickjs::Error::Exception => {
            let exc = ctx.catch();
            if let Some(ex) = exc.as_exception() {
                let msg = ex.message().unwrap_or_default();
                let stack = ex.stack().unwrap_or_default();
                if stack.is_empty() {
                    format!("js_exception: {msg}")
                } else {
                    format!("js_exception: {msg} | {stack}")
                }
            } else {
                format!("js_exception: {exc:?}")
            }
        }
        other => format!("js_error: {other}"),
    }
}

pub fn execute(
    rt: &Runtime,
    request: &xy_reader_model::ports::JsEvalRequest,
    ports: &Ports,
    deadline: Instant,
    timeout_ms: u64,
) -> Result<(Value, Vec<String>), String> {
    let dl = Rc::new(Cell::new(deadline));
    let cancel = request.cancel.clone();
    let dl_c = dl.clone();
    rt.set_interrupt_handler(Some(Box::new(move || {
        Instant::now() > dl_c.get() || cancel.as_ref().map(|c| c.is_cancelled()).unwrap_or(false)
    })));
    let ctx = Context::full(rt).map_err(|e| format!("context_new: {e}"))?;
    // P6-05：校验会话的 JS 内 HTTP 调用切换到 Check 专用端口（host gate 2），搜索/换源继续用 Search 端口。
    let http = match request.request_class {
        JsRequestClass::Check => ports.check_http.clone().or_else(|| ports.http.clone()),
        JsRequestClass::Search => ports.http.clone(),
    };
    let state = Rc::new(RefCell::new(JobState::new(
        request,
        deadline,
        timeout_ms,
        http,
        ports.cookies.clone(),
        ports.rule.clone(),
        ports.web_page.clone(),
    )));
    let script = request.script.clone();
    let result = request
        .bindings
        .get("result")
        .cloned()
        .unwrap_or(Value::Null);

    let value = ctx
        .with(|ctx| run_in_context(&ctx, &state, &script, &result))
        .map_err(|e| e)?;
    let logs = state.borrow().logs.clone();
    Ok((value, logs))
}

fn run_in_context(
    ctx: &Ctx<'_>,
    state: &Rc<RefCell<JobState>>,
    script: &str,
    result: &Value,
) -> Result<Value, String> {
    let map_js = |e: rquickjs::Error| js_error_to_string(ctx, e);
    let host_obj = Object::new(ctx.clone()).map_err(map_js)?;
    let state_for_host = state.clone();
    let f = Function::new(
        ctx.clone(),
        move |name: String, args_json: String| -> rquickjs::Result<String> {
            let args: Vec<Value> = serde_json::from_str(&args_json).unwrap_or_default();
            let resp = match host::call(&state_for_host, &name, &args) {
                Ok(v) => serde_json::json!({"ok": true, "value": v}),
                Err(e) => serde_json::json!({"ok": false, "error": e}),
            };
            Ok(resp.to_string())
        },
    )
    .map_err(map_js)?;
    host_obj.set("call", f).map_err(map_js)?;
    ctx.globals().set("__host", host_obj).map_err(map_js)?;

    let result_json = match result {
        Value::String(s) => serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into()),
        other => other.to_string(),
    };
    let rv = ctx.json_parse(result_json).map_err(map_js)?;
    ctx.globals().set("result", rv).map_err(map_js)?;

    {
        let g = state.borrow();
        ctx.globals()
            .set("baseUrl", g.base_url.clone())
            .map_err(map_js)?;
        ctx.globals()
            .set("src", g.content.clone())
            .map_err(map_js)?;
        ctx.globals()
            .set("key", g.search_key.clone())
            .map_err(map_js)?;
        ctx.globals()
            .set("searchKey", g.search_key.clone())
            .map_err(map_js)?;
        ctx.globals().set("page", g.page).map_err(map_js)?;
        ctx.globals()
            .set("__source_url", g.source_url.clone())
            .map_err(map_js)?;
        ctx.globals()
            .set("__source_name", g.source_name.clone())
            .map_err(map_js)?;
        let hv = ctx
            .json_parse(g.headers_json().to_string())
            .map_err(map_js)?;
        ctx.globals().set("headers", hv).map_err(map_js)?;
    }
    let bookv = ctx
        .json_parse(state.borrow().book.to_string())
        .map_err(map_js)?;
    ctx.globals().set("book", bookv).map_err(map_js)?;
    let chapterv = ctx
        .json_parse(state.borrow().chapter.to_string())
        .map_err(map_js)?;
    ctx.globals().set("chapter", chapterv).map_err(map_js)?;

    let mut opts = EvalOptions::default();
    opts.strict = false;
    ctx.eval_with_options::<(), _>(PRELUDE, opts)
        .map_err(map_js)?;
    let jslib = state.borrow().js_lib.clone();
    if !jslib.trim().is_empty() {
        let mut lo = EvalOptions::default();
        lo.strict = false;
        if let Err(e) = ctx.eval_with_options::<(), _>(jslib, lo) {
            let _ = ctx.catch();
            let _ = e;
        }
    }

    let mut opts = EvalOptions::default();
    opts.strict = false;
    let raw = match ctx.eval_with_options::<JsValue, _>(script.to_string(), opts) {
        Ok(v) => Ok(v),
        Err(e) => {
            let msg = js_error_to_string(ctx, e);
            if msg.contains("return not in function") || msg.contains("SyntaxError") {
                let wrapped = format!("(function(){{\n{script}\n}})()");
                let mut opts2 = EvalOptions::default();
                opts2.strict = false;
                match ctx.eval_with_options::<JsValue, _>(wrapped, opts2) {
                    Ok(v) => Ok(v),
                    Err(e2) => {
                        let m2 = js_error_to_string(ctx, e2);
                        let _ = ctx.catch();
                        Err(m2)
                    }
                }
            } else {
                let _ = ctx.catch();
                Err(msg)
            }
        }
    }?;
    let picked = pick_global_result(ctx, raw);
    let unwrapped = {
        let _ = ctx.globals().set("__rv", picked.clone());
        match ctx.eval::<JsValue, _>("__unwrap(__rv)") {
            Ok(x) => x,
            Err(_) => {
                let _ = ctx.catch();
                picked
            }
        }
    };
    let txt = ctx
        .json_stringify(unwrapped)
        .map_err(|e| format!("js_stringify: {e}"))?
        .and_then(|c| c.to_string().ok())
        .unwrap_or_else(|| "null".to_string());
    serde_json::from_str(&txt).map_err(|e| format!("js_result_parse: {e}"))
}

fn pick_global_result<'js>(ctx: &Ctx<'js>, v: JsValue<'js>) -> JsValue<'js> {
    let use_global = v.is_number() || v.is_undefined() || v.is_null();
    if !use_global {
        return v;
    }
    let eval = "(function(){ try { if (typeof result !== 'undefined' && Array.isArray(result)) return result; if (typeof sort !== 'undefined' && Array.isArray(sort)) return sort; } catch(e){} return null; })()";
    match ctx.eval::<JsValue, _>(eval) {
        Ok(g) if !g.is_null() && !g.is_undefined() => g,
        _ => {
            let _ = ctx.catch();
            v
        }
    }
}
