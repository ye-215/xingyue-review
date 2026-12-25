//! 模板渲染与表达式求值（`RuleExecutor` 的渲染/求值分支）。

use super::*;
use crate::exec::template::java_url_encode;
use crate::ir::template_compile::{compile_template_in, tag_url_template_parts, TemplateContext};

impl RuleExecutor {
    /// `@js:` URL 返回值的收尾：脚本返回的 URL 里可能还带 `{{key}}` 等占位符，
    /// 按 URL 上下文重新编译一次，保证 key 使用目标站点字符集编码而不是原始 UTF-8。
    pub(crate) fn render_url_residue(
        &mut self,
        tpl: &str,
        content: &str,
        kind: ContentKind,
        charset: &str,
        dep: u32,
    ) -> Result<String, RuleError> {
        if !tpl.contains("{{") && !tpl.contains("{$") {
            return Ok(tpl.to_string());
        }
        let field = self.ctx.field.clone();
        let parts = match compile_template_in(tpl, &field, tpl, TemplateContext::Url) {
            Ok(parts) => tag_url_template_parts(parts, charset),
            Err(_) => return Ok(tpl.to_string()),
        };
        self.render_parts(&parts, content, kind, dep, true)
    }

    pub(crate) fn render_tpl(
        &mut self,
        tpl: &str,
        content: &str,
        kind: ContentKind,
        dep: u32,
    ) -> Result<String, RuleError> {
        if !tpl.contains("{{") && !tpl.contains("{$") {
            return Ok(tpl.to_string());
        }
        let parts = match compile_template(tpl, &self.ctx.field.clone(), tpl) {
            Ok(p) => p,
            Err(_) => return Ok(tpl.to_string()),
        };
        self.render_parts(&parts, content, kind, dep, true)
    }

    pub(crate) fn render_parts(
        &mut self,
        parts: &[TemplatePart],
        content: &str,
        kind: ContentKind,
        dep: u32,
        fallback_root: bool,
    ) -> Result<String, RuleError> {
        let need_root = fallback_root
            && parts
                .iter()
                .any(|p| matches!(p, TemplatePart::JsonPath { .. }));
        let root = if need_root {
            self.root_content.clone()
        } else {
            String::new()
        };
        let mut out = String::new();
        let stage = self.ctx.stage;
        for part in parts {
            match part {
                TemplatePart::Literal(s) => out.push_str(s),
                TemplatePart::JsonPath { path, replacements } => {
                    let src = if kind == ContentKind::Json {
                        content
                    } else {
                        root.as_str()
                    };
                    let val = json::first_value(src, path)
                        .ok()
                        .flatten()
                        .map(|v| json_to_string(&v))
                        .unwrap_or_default();
                    out.push_str(&apply_replacements(
                        replacements,
                        &val,
                        stage,
                        &self.ctx.field,
                        path,
                        content,
                    )?);
                }
                TemplatePart::RuleRef {
                    plan, replacements, ..
                } => {
                    // 与旧引擎一致：模板内子规则求值失败按空串处理，不向整条字段传播。
                    let v = self
                        .eval_expr(plan, content, kind, dep + 1)
                        .unwrap_or_default();
                    out.push_str(&apply_replacements(
                        replacements,
                        &v,
                        stage,
                        &self.ctx.field,
                        "",
                        content,
                    )?);
                }
                TemplatePart::JsExpr {
                    script,
                    replacements,
                } => {
                    if self.ctx.js.is_none() {
                        continue;
                    }
                    let input = self.template_input(content, kind);
                    let val = match self.eval_js(script, input, content, kind) {
                        Ok(v) => v,
                        Err(_) => Value::Null,
                    };
                    let s = js_to_value_string(&val);
                    out.push_str(&apply_replacements(
                        replacements,
                        &s,
                        stage,
                        &self.ctx.field,
                        script,
                        content,
                    )?);
                }
                TemplatePart::UrlVar { name, charset } => {
                    // 优先取 StageEnv 传入的 vars；直接构造 RuleContext 的调用（单测/嵌入）回退到上下文字段。
                    let raw = match name.as_str() {
                        "page" => self
                            .ctx
                            .vars
                            .get("page")
                            .cloned()
                            .unwrap_or_else(|| self.ctx.page.max(1).to_string()),
                        "key" | "searchKey" => self
                            .ctx
                            .vars
                            .get(name)
                            .cloned()
                            .unwrap_or_else(|| self.ctx.search_key.clone()),
                        _ => self.ctx.vars.get(name).cloned().unwrap_or_default(),
                    };
                    // key/searchKey：非 UTF-8 站点按目标字符集百分号编码（如 GBK）；
                    // UTF-8 保持原文交给 HTTP 客户端编码，维持新引擎既有 URL 断言与行为。
                    // page 保持数字原文。
                    let cs = charset.trim().to_ascii_lowercase();
                    let utf8 = cs.is_empty() || cs == "utf-8" || cs == "utf8";
                    if matches!(name.as_str(), "key" | "searchKey") && !utf8 {
                        out.push_str(&java_url_encode(&raw, charset));
                    } else {
                        out.push_str(&raw);
                    }
                }
            }
        }
        Ok(out)
    }

    pub(crate) fn template_input(&self, content: &str, kind: ContentKind) -> Value {
        if kind == ContentKind::Json {
            serde_json::from_str(content).unwrap_or_else(|_| Value::String(content.to_string()))
        } else {
            Value::String(content.to_string())
        }
    }

    pub(crate) fn eval_expr(
        &mut self,
        expr: &MainExpr,
        content: &str,
        kind: ContentKind,
        dep: u32,
    ) -> Result<String, RuleError> {
        match expr {
            MainExpr::Empty => Ok(String::new()),
            MainExpr::Get { key } => Ok(self.ctx.vars.get(key).cloned().unwrap_or_default()),
            MainExpr::InlineGet { raw } => {
                if dep > 4 {
                    return Err(self.err(
                        RuleErrorCause::Rule,
                        raw,
                        "inline @get depth exceeded",
                        content,
                    ));
                }
                let expanded = expand_get_vars(raw, &self.ctx.vars);
                match compile_rule_no_inline(&expanded, &self.ctx.field.clone()) {
                    Ok(r) => self.eval_pipeline(&r, content, kind),
                    Err(ds) => Err(self.err(
                        RuleErrorCause::Rule,
                        raw,
                        ds.first()
                            .map(|d| format!("{}: {}", d.code, d.message))
                            .unwrap_or_default(),
                        content,
                    )),
                }
            }
            MainExpr::Alt(v) => {
                for e in v {
                    let s = self.eval_expr(e, content, kind, dep)?;
                    if !s.is_empty() {
                        return Ok(s);
                    }
                }
                Ok(String::new())
            }
            MainExpr::Concat(v) => {
                let mut parts = Vec::with_capacity(v.len());
                for e in v {
                    let s = self.eval_expr(e, content, kind, dep)?;
                    let t = s.trim();
                    if !t.is_empty() {
                        parts.push(t.to_string());
                    }
                }
                Ok(parts.join(" "))
            }
            MainExpr::Interleave(v) => {
                let mut branches: Vec<Vec<String>> = Vec::with_capacity(v.len());
                for e in v {
                    let s = self.eval_expr(e, content, kind, dep)?;
                    let lines = if s.is_empty() {
                        Vec::new()
                    } else {
                        s.split('\n').map(str::to_string).collect()
                    };
                    branches.push(lines);
                }
                let max = branches.iter().map(Vec::len).max().unwrap_or(0);
                let mut out = Vec::new();
                for i in 0..max {
                    for lines in &branches {
                        if let Some(line) = lines.get(i) {
                            out.push(line.clone());
                        }
                    }
                }
                Ok(out.join("\n"))
            }
            MainExpr::Plain(p) => self.eval_plain(p, content, kind),
            MainExpr::Template {
                parts,
                json_context,
            } => {
                if *json_context && serde_json::from_str::<Value>(content.trim()).is_err() {
                    return Err(self.err(
                        RuleErrorCause::Rule,
                        "@json:",
                        "json_parse: invalid JSON input",
                        content,
                    ));
                }
                let k = if *json_context {
                    ContentKind::Json
                } else {
                    kind
                };
                self.render_parts(parts, content, k, dep, true)
            }
            MainExpr::Js {
                script, template, ..
            } => {
                let input = self.template_input(content, kind);
                let s = self.eval_js_string(script, content, input, true, kind)?;
                // URL 字段的 `@js:` 置 template=false：返回值可能包含 `{{key}}`，
                // 留给 eval_pipeline 按 URL 上下文与目标字符集做收尾渲染，避免这里按普通字段原样展开。
                if *template {
                    self.render_tpl(&s, content, kind, dep + 1)
                } else {
                    Ok(s)
                }
            }
            MainExpr::JsWithTail { script, tail, .. } => {
                let input = self.template_input(content, kind);
                let s = self.eval_js_string(script, content, input, true, kind)?;
                self.eval_expr(tail, &s, detect_kind(&s), dep + 1)
            }
            MainExpr::SelectorJs {
                selector,
                script,
                tail,
                template,
                ..
            } => {
                let selected = self.eval_expr(selector, content, kind, dep + 1)?;
                let s =
                    self.eval_js_string(script, content, Value::String(selected), false, kind)?;
                if let Some(t) = tail {
                    self.eval_expr(t, &s, detect_kind(&s), dep + 1)
                } else if *template {
                    self.render_tpl(&s, content, kind, dep + 1)
                } else {
                    Ok(s)
                }
            }
        }
    }

    pub(crate) fn eval_plain(
        &mut self,
        p: &PlainExpr,
        content: &str,
        kind: ContentKind,
    ) -> Result<String, RuleError> {
        let start = Instant::now();
        let res: Result<String, RuleError> = match p {
            PlainExpr::Dom { raw, steps } => {
                if kind == ContentKind::Json {
                    let path = raw.trim().to_string();
                    let dotted = !path.is_empty()
                        && !path.starts_with('-')
                        && path
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-');
                    if !dotted {
                        return Err(self.err(
                            RuleErrorCause::Rule,
                            &path,
                            format!("json_rule_unparsed: {path}"),
                            content,
                        ));
                    }
                    let full = format!("$.{}", path.trim_start_matches('.'));
                    let vals = json::eval_on_str(content, &full)
                        .map_err(|e| self.err(RuleErrorCause::Rule, &full, e, content))?;
                    Ok(vals.into_iter().next().unwrap_or_default())
                } else {
                    dom::run_dom_steps(content, steps, &self.ctx.base_url, false)
                        .map(|v| v.join("\n"))
                        .map_err(|e| self.err(RuleErrorCause::Rule, "", e, content))
                }
            }
            PlainExpr::XPath { expr } => {
                if kind == ContentKind::Json {
                    return Err(self.err(
                        RuleErrorCause::Rule,
                        expr,
                        format!("json_rule_unparsed: {expr}"),
                        content,
                    ));
                }
                xpath::run(content, expr, false)
                    .map(|v| v.join("\n"))
                    .map_err(|e| self.err(RuleErrorCause::Rule, expr, e, content))
            }
            PlainExpr::JsonPath {
                path,
                join_all,
                first_only,
                at_json,
            } => {
                if kind == ContentKind::Html && !at_json {
                    return Err(self.err(
                        RuleErrorCause::Rule,
                        path,
                        format!("css_parse: {path}: UnexpectedSelectorParseError(EmptySelector)"),
                        content,
                    ));
                }
                let vals = json::eval_on_str(content, path)
                    .map_err(|e| self.err(RuleErrorCause::Rule, path, e, content))?;
                if *join_all && !*first_only && kind == ContentKind::Json {
                    Ok(vals.join("\n"))
                } else {
                    Ok(vals.into_iter().next().unwrap_or_default())
                }
            }
            PlainExpr::JsonTemplate { parts } => {
                self.render_parts(parts, content, ContentKind::Json, 0, false)
            }
            PlainExpr::RegexList { pattern } => {
                if kind == ContentKind::Html {
                    return Err(self.err(
                        RuleErrorCause::Rule,
                        pattern,
                        format!("css_parse: :{pattern}"),
                        content,
                    ));
                }
                let re = CompiledRegex::compile(pattern, &RegexBudget::default())
                    .map_err(|e| self.err(RuleErrorCause::Rule, pattern, e, content))?;
                let caps = re
                    .captures_iter(content)
                    .map_err(|e| self.err(RuleErrorCause::Rule, pattern, e.to_string(), content))?;
                Ok(caps
                    .into_iter()
                    .filter_map(|mut c| if c.is_empty() { None } else { c.remove(0) })
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
        };
        if let Some(t) = &mut self.ctx.trace {
            let out = res.as_ref().map(|s| s.as_str()).unwrap_or("");
            let elapsed = start.elapsed().as_micros() as u64;
            t.record("plain", content, out, elapsed);
        }
        res
    }
}
