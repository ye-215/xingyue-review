//! Host API：规则回调（`java.getString/getElements/setContent/...`）与日志。

use std::rc::Rc;

use serde_json::{json, Value};
use xy_reader_model::ports::RuleItem;

use super::args::{arg_opt, arg_str};
use super::dispatch_state::do_http;
use crate::job::{value_to_string, ContentKind, JobState};

fn eval_host_string(
    env: &Rc<std::cell::RefCell<JobState>>,
    rule: &str,
    mcontent: Option<&Value>,
    is_url: bool,
) -> Result<String, String> {
    let (content, kind, base) = if is_url {
        let url = match mcontent {
            Some(Value::String(s)) if !s.is_empty() => s.clone(),
            _ => return Err("get_string(isUrl): missing url".to_string()),
        };
        let r = do_http(env, "GET", &url, None, None, None)?;
        let k = ContentKind::detect(&r.text);
        (r.text, k, env.borrow().base_url.clone())
    } else {
        match mcontent {
            Some(Value::String(s)) if !s.trim().is_empty() => (
                s.clone(),
                ContentKind::detect(s),
                env.borrow().base_url.clone(),
            ),
            Some(v @ Value::Object(_)) | Some(v @ Value::Array(_)) => (
                v.to_string(),
                ContentKind::Json,
                env.borrow().base_url.clone(),
            ),
            _ => {
                let g = env.borrow();
                (g.content.clone(), g.content_kind, g.base_url.clone())
            }
        }
    };
    let req = env.borrow().rule_request(rule, content, kind, base);
    let bridge = env.borrow().rule.clone();
    let Some(bridge) = bridge else {
        return Err("rule_bridge_unavailable: no RuleBridge port".to_string());
    };
    bridge
        .eval_string(req)
        .map_err(|e| format!("rule_error: {}", e.message))
}

fn eval_host_list(
    env: &Rc<std::cell::RefCell<JobState>>,
    rule: &str,
) -> Result<Vec<RuleItem>, String> {
    let (req, bridge) = {
        let g = env.borrow();
        (
            g.rule_request(rule, g.content.clone(), g.content_kind, g.base_url.clone()),
            g.rule.clone(),
        )
    };
    let Some(bridge) = bridge else {
        return Err("rule_bridge_unavailable: no RuleBridge port".to_string());
    };
    bridge
        .eval_list(req)
        .map_err(|e| format!("rule_error: {}", e.message))
}

fn item_json(it: RuleItem) -> Value {
    match it {
        RuleItem::Html(h) => {
            let text = crate::html::outer_to_text(&h);
            json!({"text": text, "html": h, "outer": h, "attrs": {}})
        }
        RuleItem::Json(v) => {
            let text = value_to_string(&v);
            let html = v.to_string();
            json!({"text": text, "html": html, "outer": html, "attrs": {}})
        }
    }
}

pub fn dispatch(
    env: &Rc<std::cell::RefCell<JobState>>,
    name: &str,
    args: &[Value],
) -> Option<Result<Value, String>> {
    Some(match name {
        "get_string" => (|| {
            let rule = arg_str(args, 0);
            let mcontent = arg_opt(args, 1);
            let is_url = matches!(args.get(2), Some(Value::Bool(true)));
            Ok(Value::String(eval_host_string(
                env, &rule, mcontent, is_url,
            )?))
        })(),
        "get_string_list" => (|| {
            let rule = arg_str(args, 0);
            let items = eval_host_list(env, &rule)?;
            let out: Vec<Value> = items
                .into_iter()
                .map(|it| {
                    Value::String(match it {
                        RuleItem::Html(h) => crate::html::outer_to_text(&h),
                        RuleItem::Json(v) => value_to_string(&v),
                    })
                })
                .collect();
            Ok(Value::Array(out))
        })(),
        "get_elements" => (|| {
            let rule = arg_str(args, 0);
            let items = eval_host_list(env, &rule)?;
            Ok(Value::Array(items.into_iter().map(item_json).collect()))
        })(),
        "get_element" => (|| {
            let rule = arg_str(args, 0);
            let items = eval_host_list(env, &rule)?;
            Ok(items
                .into_iter()
                .next()
                .map(item_json)
                .unwrap_or(Value::Null))
        })(),
        "set_content" => (|| {
            let c = arg_str(args, 0);
            let kind = ContentKind::detect(&c);
            let base_arg = arg_str(args, 1);
            let mut g = env.borrow_mut();
            g.content = c.clone();
            g.content_kind = kind;
            if !base_arg.is_empty() {
                let base = g.base_url.clone();
                g.base_url = g.resolve_url(&base, &base_arg);
            }
            Ok(Value::String(c))
        })(),
        "refresh_toc_url" => {
            env.borrow_mut().refresh_toc = true;
            Ok(Value::Null)
        }
        "log" | "toast" | "long_toast" => {
            let msg = arg_str(args, 0);
            env.borrow_mut().logs.push(format!("{name}: {msg}"));
            Ok(Value::String(msg))
        }
        "to_url" => (|| {
            let u = arg_str(args, 0);
            let base = arg_str(args, 1);
            let base = if base.is_empty() {
                env.borrow().base_url.clone()
            } else {
                base
            };
            Ok(Value::String(crate::job::resolve_url(&base, &u)))
        })(),
        _ => return None,
    })
}
