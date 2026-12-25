//! 列表求值（XY-SPEC-005 v0.2 §5.2）：HTML/JSON/正则/JS 列表归一为 `Item` 集合。

use serde_json::{Map, Value};

use super::dom;
use super::json;
use super::regex::{CompiledRegex, RegexBudget};
use super::replace::expand_get_vars;
use super::step::{Item, RuleExecutor};
use super::template::{json_to_string, ContentKind};
use super::xpath;
use crate::ir::ast::*;
use crate::ir::compile::compile_rule;
use xy_reader_model::failure::{RuleError, RuleErrorCause};

impl RuleExecutor {
    /// 列表求值：HTML 列表 / JSON 数组 / 正则 captures / JS 数组归一为 `Item` 集合。
    pub fn eval_list(
        &mut self,
        rule: &CompiledRule,
        content: &str,
        kind: ContentKind,
    ) -> Result<Vec<Item>, RuleError> {
        let top = self.depth == 0;
        if top {
            self.root_content = content.to_string();
        }
        self.depth += 1;
        let r = self.eval_list_expr(&rule.pipeline.main, content, kind);
        self.depth -= 1;
        match r {
            Ok(items) => Ok(items),
            Err(e) if e.cause == RuleErrorCause::Cancelled => Err(e),
            Err(e) => Err(e),
        }
    }

    #[allow(dead_code)]
    fn base_items(&self, content: &str, kind: ContentKind) -> Vec<Item> {
        if kind == ContentKind::Json {
            if let Ok(v) = serde_json::from_str::<Value>(content) {
                return match v {
                    Value::Array(a) => a.into_iter().map(Item::Json).collect(),
                    Value::Null => vec![],
                    other => vec![Item::Json(other)],
                };
            }
        }
        html_items(content)
    }

    fn eval_list_expr(
        &mut self,
        expr: &MainExpr,
        content: &str,
        kind: ContentKind,
    ) -> Result<Vec<Item>, RuleError> {
        match expr {
            MainExpr::Empty => Err(self.err(RuleErrorCause::Rule, "", "empty_list_rule", content)),
            MainExpr::Alt(v) => {
                for e in v {
                    let items = self.eval_list_expr(e, content, kind)?;
                    if !items.is_empty() {
                        return Ok(items);
                    }
                }
                Ok(vec![])
            }
            MainExpr::Concat(v) => {
                let mut out = Vec::new();
                for e in v {
                    if let Ok(mut items) = self.eval_list_expr(e, content, kind) {
                        out.append(&mut items);
                    }
                }
                if !out.is_empty() {
                    return Ok(out);
                }
                // 旧引擎 `&&` 全部落空后会继续用整条规则走 JSON/HTML 分支；HTML 下即 css 解析错误。
                if kind == ContentKind::Html {
                    return Err(self.err(
                        RuleErrorCause::Rule,
                        "",
                        "css_parse: unexpected `&&` in selector",
                        content,
                    ));
                }
                Ok(out)
            }
            MainExpr::Interleave(v) => {
                let mut branches = Vec::with_capacity(v.len());
                for e in v {
                    branches.push(self.eval_list_expr(e, content, kind)?);
                }
                let max = branches.iter().map(Vec::len).max().unwrap_or(0);
                let mut out = Vec::new();
                for i in 0..max {
                    for b in &branches {
                        if let Some(item) = b.get(i) {
                            out.push(item.clone());
                        }
                    }
                }
                Ok(out)
            }
            MainExpr::Js {
                script,
                kind: script_kind,
                ..
            } => {
                // 旧列表引擎先命中 `find("<js>")` 分支：纯 `<js>` 的输入为空数组；
                // `@js:`/`js:` 前缀才传 String(content)。
                let input = if *script_kind == ScriptKind::TagJs {
                    Value::Array(vec![])
                } else {
                    Value::String(content.to_string())
                };
                let val = match self.eval_js_string(script, content, input, true, kind) {
                    Ok(v) => v,
                    Err(e) if self.js_degradable(script, content, &e) => return Ok(vec![]),
                    Err(e) => return Err(e),
                };
                let parsed: Value = serde_json::from_str(&val).unwrap_or(Value::String(val));
                Ok(js_value_to_items(&parsed))
            }
            MainExpr::JsWithTail {
                script,
                kind: script_kind,
                tail,
                ..
            } => {
                let input = if *script_kind == ScriptKind::TagJs {
                    Value::Array(vec![])
                } else {
                    Value::String(content.to_string())
                };
                let val = match self.eval_js(script, input, content, kind) {
                    Ok(v) => v,
                    Err(e) if self.js_degradable(script, content, &e) => return Ok(vec![]),
                    Err(e) => return Err(e),
                };
                let out = js_value_to_items(&val);
                let joined = items_to_html(&out);
                self.eval_list_expr(tail, &joined, ContentKind::Html)
            }
            MainExpr::SelectorJs {
                selector,
                script,
                tail,
                ..
            } => {
                let items = self.eval_list_expr(selector, content, kind)?;
                let input = items_to_value(&items);
                let val = match self.eval_js(script, input, content, kind) {
                    Ok(v) => v,
                    Err(e) if self.js_degradable(script, content, &e) => return Ok(vec![]),
                    Err(e) => return Err(e),
                };
                let out = js_value_to_items(&val);
                if let Some(t) = tail {
                    let joined = items_to_html(&out);
                    self.eval_list_expr(t, &joined, ContentKind::Html)
                } else {
                    Ok(out)
                }
            }
            MainExpr::Plain(p) => self.eval_plain_list(p, content, kind),
            MainExpr::Template { parts, .. } => {
                let s = self.render_parts(parts, content, kind, 0, true)?;
                Ok(vec![Item::Html(s)])
            }
            MainExpr::Get { key } => Ok(match self.ctx.vars.get(key) {
                Some(v) if !v.is_empty() => vec![Item::Html(v.clone())],
                _ => vec![],
            }),
            MainExpr::InlineGet { raw } => {
                let expanded = expand_get_vars(raw, &self.ctx.vars);
                match compile_rule(&expanded, &self.ctx.field.clone()) {
                    Ok(r) => self.eval_list_expr(&r.pipeline.main, content, kind),
                    Err(ds) => Err(self.err(
                        RuleErrorCause::Rule,
                        raw,
                        ds.first().map(|d| d.message.clone()).unwrap_or_default(),
                        content,
                    )),
                }
            }
        }
    }

    fn eval_plain_list(
        &mut self,
        p: &PlainExpr,
        content: &str,
        kind: ContentKind,
    ) -> Result<Vec<Item>, RuleError> {
        match p {
            PlainExpr::Dom { raw, steps } => {
                if kind == ContentKind::Json {
                    // 旧列表 JSON 模式：任意非 `$` 规则统一加 `$.` 前缀再求值。
                    let p = if raw.trim().starts_with('$') {
                        raw.trim().to_string()
                    } else {
                        format!("$.{}", raw.trim())
                    };
                    let parsed: Value = serde_json::from_str(content.trim()).map_err(|e| {
                        self.err(
                            RuleErrorCause::Rule,
                            &p,
                            format!("json_parse: {e} (rule={p})"),
                            content,
                        )
                    })?;
                    let vals = json::eval(&parsed, &p)
                        .map_err(|e| self.err(RuleErrorCause::Rule, &p, e, content))?;
                    let mut out = Vec::new();
                    for v in vals {
                        match v {
                            Value::Array(a) => out.extend(a.iter().cloned().map(Item::Json)),
                            other => out.push(Item::Json(other.clone())),
                        }
                    }
                    return Ok(out);
                }
                dom::run_dom_steps(content, steps, &self.ctx.base_url, true)
                    .map(|v| v.into_iter().map(Item::Html).collect())
                    .map_err(|e| self.err(RuleErrorCause::Rule, "", e, content))
            }
            PlainExpr::XPath { expr } => xpath::run(content, expr, true)
                .map(|v| v.into_iter().map(Item::Html).collect())
                .map_err(|e| self.err(RuleErrorCause::Rule, expr, e, content)),
            PlainExpr::JsonPath { path, .. } => {
                let parsed: Value = serde_json::from_str(content.trim()).map_err(|e| {
                    self.err(
                        RuleErrorCause::Rule,
                        path,
                        format!("json_parse: {e}"),
                        content,
                    )
                })?;
                let vals = json::eval(&parsed, path)
                    .map_err(|e| self.err(RuleErrorCause::Rule, path, e, content))?;
                let mut out = Vec::new();
                for v in vals {
                    match v {
                        Value::Array(a) => out.extend(a.iter().cloned().map(Item::Json)),
                        other => out.push(Item::Json(other.clone())),
                    }
                }
                Ok(out)
            }
            PlainExpr::RegexList { pattern } => {
                let re = CompiledRegex::compile(pattern, &RegexBudget::default())
                    .map_err(|e| self.err(RuleErrorCause::Rule, pattern, e, content))?;
                let caps = re
                    .captures_iter(content)
                    .map_err(|e| self.err(RuleErrorCause::Rule, pattern, e.to_string(), content))?;
                Ok(caps
                    .into_iter()
                    .map(|c| {
                        let mut m = Map::new();
                        for (i, g) in c.iter().enumerate() {
                            m.insert(
                                format!("${i}"),
                                Value::String(g.clone().unwrap_or_default()),
                            );
                        }
                        Item::Json(Value::Object(m))
                    })
                    .collect())
            }
            PlainExpr::JsonTemplate { parts } => {
                let s = self.render_parts(parts, content, ContentKind::Json, 0, false)?;
                Ok(vec![Item::Html(s)])
            }
        }
    }

    /// 列表条目字段求值：HTML 条目按其 HTML 求值，JSON 条目按 `$0..$9` 占位符或临时切内容求值。
    pub fn eval_field(&mut self, rule: &CompiledRule, item: &Item) -> Result<String, RuleError> {
        match item {
            Item::Html(html) => self.eval_string(rule, html, ContentKind::Html),
            Item::Json(v) => {
                let has_placeholder = v
                    .as_object()
                    .map(|m| m.keys().any(|k| k.starts_with('$')))
                    .unwrap_or(false);
                if has_placeholder && rule.source.contains('$') {
                    let mut s = rule.source.clone();
                    if let Some(obj) = v.as_object() {
                        for i in (0..=9).rev() {
                            let key = format!("${i}");
                            if let Some(val) = obj.get(&key) {
                                s = s.replace(&key, &json_to_string(val));
                            }
                        }
                    }
                    return Ok(s);
                }
                let s = v.to_string();
                self.eval_string(rule, &s, ContentKind::Json)
            }
        }
    }
}

pub(crate) fn html_items(content: &str) -> Vec<Item> {
    use scraper::Html;
    let doc = Html::parse_document(content);
    doc.root_element()
        .children()
        .filter_map(|n| scraper::ElementRef::wrap(n))
        .map(|el| Item::Html(el.html()))
        .collect()
}

fn items_to_value(items: &[Item]) -> Value {
    Value::Array(
        items
            .iter()
            .map(|i| match i {
                Item::Html(h) => Value::String(h.clone()),
                Item::Json(v) => v.clone(),
            })
            .collect(),
    )
}

fn items_to_html(items: &[Item]) -> String {
    items
        .iter()
        .map(|i| match i {
            Item::Html(h) => h.clone(),
            Item::Json(v) => v.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn js_value_to_items(v: &Value) -> Vec<Item> {
    match v {
        Value::Array(a) => a.iter().cloned().map(Item::Json).collect(),
        Value::Object(_) => vec![Item::Json(v.clone())],
        Value::Null => vec![],
        Value::String(s) => {
            let t = s.trim();
            if t.starts_with('[') || t.starts_with('{') {
                if let Ok(parsed) = serde_json::from_str::<Value>(t) {
                    return match parsed {
                        Value::Array(a) => a.into_iter().map(Item::Json).collect(),
                        other => vec![Item::Json(other)],
                    };
                }
            }
            vec![Item::Html(s.clone())]
        }
        other => vec![Item::Json(other.clone())],
    }
}
