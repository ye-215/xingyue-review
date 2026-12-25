use crate::html_dom;
use crate::jsonpath;
use crate::state::{ContentKind, Env};
use regex::Regex;
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub enum Item {
    Html(String),
    Json(Value),
}

impl Item {
    pub fn kind(&self) -> ContentKind {
        match self {
            Item::Html(_) => ContentKind::Html,
            Item::Json(_) => ContentKind::Json,
        }
    }
    pub fn content_string(&self) -> String {
        match self {
            Item::Html(h) => h.clone(),
            Item::Json(v) => match v {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            },
        }
    }
}

/// 顶层拆分（忽略 {{...}}、<js>...</js> 内部）。
fn split_top(rule: &str, sep: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = rule.chars().collect();
    let mut i = 0usize;
    let mut brace = 0i32;
    let mut in_js = false;
    let sepc: Vec<char> = sep.chars().collect();
    while i < chars.len() {
        // <js> ... </js>
        if !in_js && chars[i] == '<' && rule[byte_of(&chars, i)..].starts_with("<js>") {
            in_js = true;
            cur.push('<');
            i += 1;
            continue;
        }
        if in_js && chars[i] == '<' && rule[byte_of(&chars, i)..].starts_with("</js>") {
            in_js = false;
            for _ in 0..5 {
                if i < chars.len() {
                    cur.push(chars[i]);
                    i += 1;
                }
            }
            continue;
        }
        if !in_js && chars[i] == '{' && i + 1 < chars.len() && chars[i + 1] == '{' {
            brace += 1;
            cur.push('{');
            cur.push('{');
            i += 2;
            continue;
        }
        if !in_js && chars[i] == '}' && i + 1 < chars.len() && chars[i + 1] == '}' && brace > 0 {
            brace -= 1;
            cur.push('}');
            cur.push('}');
            i += 2;
            continue;
        }
        if brace == 0 && !in_js && i + sepc.len() <= chars.len() {
            if chars[i..i + sepc.len()] == sepc[..] {
                out.push(cur.clone());
                cur.clear();
                i += sepc.len();
                continue;
            }
        }
        cur.push(chars[i]);
        i += 1;
    }
    out.push(cur);
    out
}

fn byte_of(chars: &[char], idx: usize) -> usize {
    chars[..idx].iter().map(|c| c.len_utf8()).sum()
}

/// 拆分 `##regex##repl`（顶层）。
fn split_replacements(rule: &str) -> (String, Vec<(String, Option<String>)>) {
    let parts = split_top(rule, "##");
    if parts.len() <= 1 {
        return (rule.to_string(), Vec::new());
    }
    let base = parts[0].clone();
    let mut repls = Vec::new();
    let mut i = 1;
    while i < parts.len() {
        let pat = parts[i].clone();
        let rep = if i + 1 < parts.len() {
            Some(parts[i + 1].clone())
        } else {
            None
        };
        repls.push((pat, rep));
        i += 2;
    }
    (base, repls)
}

fn apply_replacements(s: &str, repls: &[(String, Option<String>)]) -> String {
    let mut out = s.to_string();
    for (pat, rep) in repls {
        if pat.is_empty() {
            continue;
        }
        match Regex::new(pat) {
            Ok(re) => {
                let r = rep.clone().unwrap_or_default();
                out = re.replace_all(&out, r.as_str()).to_string();
            }
            Err(_) => {
                // 非法正则：按字面量替换
                if let Some(r) = rep {
                    out = out.replace(pat, r);
                }
            }
        }
    }
    out
}

fn render_one_expr(env: &Rc<RefCell<Env>>, expr: &str, content: &str, kind: ContentKind) -> String {
    let e = expr.trim();
    if e.is_empty() {
        return String::new();
    }
    // {{$.path##regex##repl}}
    let (path_part, exp_repls) = split_replacements(e);
    let p = path_part.trim();
    if p.starts_with('$') {
        let val = if kind == ContentKind::Json {
            jsonpath::first_value(content, p)
                .ok()
                .flatten()
                .map(|v| jsonpath::json_val_to_string(&v))
                .unwrap_or_default()
        } else {
            // 非 JSON 内容时允许对 env 当前 JSON 求值
            let guard = env.borrow();
            jsonpath::first_value(&guard.content, p)
                .ok()
                .flatten()
                .map(|v| jsonpath::json_val_to_string(&v))
                .unwrap_or_default()
        };
        return apply_replacements(&val, &exp_repls);
    }
    if (p.starts_with('"') && p.ends_with('"') && p.len() >= 2)
        || (p.starts_with('\'') && p.ends_with('\'') && p.len() >= 2)
    {
        return p[1..p.len() - 1].to_string();
    }
    // {{@rule}} / {{@@rule}}：按规则在当前内容/当前项上求值
    if p.starts_with('@') && !p.starts_with("@js:") && !p.starts_with("@json:") {
        let sub = if let Some(rest) = p.strip_prefix("@@") {
            rest.to_string()
        } else {
            p.to_string()
        };
        let base_url = env.borrow().base_url.clone();
        let r = eval_string(env, sub.trim(), content, kind, &base_url).unwrap_or_default();
        return apply_replacements(&r, &exp_repls);
    }
    // 其余按 JS 表达式求值
    let result_val = if kind == ContentKind::Json {
        serde_json::from_str::<Value>(content.trim()).unwrap_or(Value::String(content.to_string()))
    } else {
        Value::String(content.to_string())
    };
    match crate::js_hook::eval_js(env, p, result_val, crate::DEFAULT_JS_TIMEOUT_MS) {
        Ok(v) => {
            let s = match &v {
                Value::String(s) => s.clone(),
                Value::Null => String::new(),
                other => jsonpath::json_val_to_string(other),
            };
            apply_replacements(&s, &exp_repls)
        }
        Err(_) => {
            env.borrow_mut().note_missing("js_template_expr");
            String::new()
        }
    }
}

/// 渲染模板：`{{...}}` 与单花括号 `{$.path}`。
pub fn render_templates(
    env: &Rc<RefCell<Env>>,
    s: &str,
    content: &str,
    kind: ContentKind,
) -> String {
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '{' && i + 1 < chars.len() && chars[i + 1] == '{' {
            if let Some(end) = find_close(&chars, i + 2) {
                let expr: String = chars[i + 2..end].iter().collect();
                out.push_str(&render_one_expr(env, &expr, content, kind));
                i = end + 2;
                continue;
            }
        }
        // 单花括号 {$.xxx} 或 {$..xxx}
        if chars[i] == '{' && i + 1 < chars.len() && chars[i + 1] == '$' {
            if let Some(end) = chars[i + 1..].iter().position(|c| *c == '}') {
                let abs = i + 1 + end;
                let expr: String = chars[i + 1..abs].iter().collect();
                out.push_str(&render_one_expr(env, &expr, content, kind));
                i = abs + 1;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn find_close(chars: &[char], from: usize) -> Option<usize> {
    let mut j = from;
    while j + 1 < chars.len() {
        if chars[j] == '}' && chars[j + 1] == '}' {
            return Some(j);
        }
        j += 1;
    }
    None
}

fn replace_get_vars(env: &Rc<RefCell<Env>>, rule: &str) -> String {
    if !rule.contains("@get:{") {
        return rule.to_string();
    }
    let guard = env.borrow();
    let mut out = rule.to_string();
    for (k, v) in &guard.vars {
        out = out.replace(&format!("@get:{{{k}}}"), v);
    }
    out
}

/// 处理 `@put:{key:path}` 或一次写多个变量（`@put:{a:"…",b:"…"}`），
/// 返回 (去掉 put 的规则, 需要写入的 (key, path) 列表)。
fn strip_put(rule: &str) -> (String, Vec<(String, String)>) {
    let Some(pos) = rule.find("@put:{") else {
        return (rule.to_string(), Vec::new());
    };
    let after = &rule[pos + 6..];
    // 花括号配对（值里的选择器可能含 {n} 等占位，不能简单找首个 `}`）。
    let mut depth = 1i32;
    let mut end = None;
    for (i, ch) in after.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(i);
                    break;
                }
            }
            _ => {}
        }
    }
    let Some(end) = end else {
        return (rule.to_string(), Vec::new());
    };
    let inner = &after[..end];
    // 解析 Legado 风格对象字面量：`n:"selector", a:"selector"`（键可不加引号，值可含逗号/转义）。
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut segments: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut in_str: Option<char> = None;
    let mut escape = false;
    for ch in inner.chars() {
        if let Some(q) = in_str {
            cur.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == q {
                in_str = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                in_str = Some(ch);
                cur.push(ch);
            }
            ',' => {
                segments.push(std::mem::take(&mut cur));
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        segments.push(cur);
    }
    for seg in segments {
        let seg = seg.trim();
        if seg.is_empty() {
            continue;
        }
        let Some((k, v)) = seg.split_once(':') else {
            continue;
        };
        let key = k.trim().trim_matches('"').trim_matches('\'').to_string();
        let raw_val = v.trim();
        let val = if raw_val.starts_with('"') || raw_val.starts_with('\'') {
            let quote = raw_val.chars().next().unwrap();
            // 优先按 JSON 解析双引号字符串；单引号或非严格转义时手工剥引号。
            serde_json::from_str::<String>(raw_val)
                .ok()
                .unwrap_or_else(|| {
                    raw_val
                        .trim_matches(quote)
                        .replace("\\\"", "\"")
                        .replace("\\'", "'")
                })
        } else {
            raw_val.to_string()
        };
        if !key.is_empty() {
            pairs.push((key, val));
        }
    }
    let mut new_rule = String::new();
    new_rule.push_str(&rule[..pos]);
    new_rule.push_str(&after[end + 1..]);
    (new_rule, pairs)
}

fn apply_puts(env: &Rc<RefCell<Env>>, puts: &[(String, String)], content: &str, kind: ContentKind) {
    for (k, path) in puts {
        let pv = eval_put_path(env, path, content, kind);
        env.borrow_mut().vars.insert(k.clone(), pv);
    }
}

fn eval_put_path(env: &Rc<RefCell<Env>>, path: &str, content: &str, kind: ContentKind) -> String {
    let p = path.trim();
    if p.is_empty() {
        return String::new();
    }
    if kind == ContentKind::Json {
        let jp = if p.starts_with('$') {
            p.to_string()
        } else {
            format!("$.{}", p.trim_start_matches('.'))
        };
        let val = jsonpath::first_value(content, &jp)
            .ok()
            .flatten()
            .map(|v| jsonpath::json_val_to_string(&v))
            .unwrap_or_default();
        return val;
    }
    // HTML：先试 JSON，再试默认规则
    if let Ok(Some(v)) = jsonpath::first_value(content, &format!("$.{}", p)) {
        return jsonpath::json_val_to_string(&v);
    }
    let _ = env;
    html_dom::eval_html_string(content, p, "").unwrap_or_default()
}

#[allow(dead_code)]
fn has_js_prefix(rule: &str) -> bool {
    let t = rule.trim_start();
    t.starts_with("@js:") || t.starts_with("<js>")
}

fn js_to_value_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Array(_) | Value::Object(_) => v.to_string(),
        other => jsonpath::json_val_to_string(other),
    }
}

fn json_path_or_template(
    env: &Rc<RefCell<Env>>,
    base: &str,
    content: &str,
    kind: ContentKind,
) -> Result<String, String> {
    if kind == ContentKind::Json {
        let p = base.trim();
        if p.starts_with('$') {
            let vals = jsonpath::eval_on_str(content, p)?;
            // 多值（如 $..content）以换行拼接，与 Legado getString 行为一致
            return Ok(vals.join("\n"));
        }
        if p.starts_with("@json:") {
            let rest = p[6..].trim();
            if rest.starts_with('$') {
                let vals = jsonpath::eval_on_str(content, rest)?;
                return Ok(vals.join("\n"));
            }
            // @json: 模板
            let root: Value =
                serde_json::from_str(content.trim()).map_err(|e| format!("json_parse: {e}"))?;
            return Ok(render_template_on_value(env, rest, &root));
        }
        // 裸路径：name / data.chapterInfo.content
        let dotted = p
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-');
        if dotted && !p.is_empty() && !p.starts_with('-') {
            let vals = jsonpath::eval_on_str(content, &format!("$.{p}"))?;
            return Ok(vals.into_iter().next().unwrap_or_default());
        }
        return Err(format!("json_rule_unparsed: {p}"));
    }
    html_dom::eval_html_string(content, base, &env.borrow().base_url)
}

fn render_template_on_value(env: &Rc<RefCell<Env>>, tpl: &str, root: &Value) -> String {
    let content = root.to_string();
    render_templates(env, tpl, &content, ContentKind::Json)
}

/// 字符串规则求值。
pub fn eval_string(
    env: &Rc<RefCell<Env>>,
    rule: &str,
    content: &str,
    kind: ContentKind,
    base_url: &str,
) -> Result<String, String> {
    let trimmed = rule.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    // 整条规则就是 `@get:{key}` 时直接返回变量值，不再把它当作 CSS/正则二次求值。
    if let Some(rest) = trimmed.strip_prefix("@get:{") {
        if let Some(key) = rest.strip_suffix('}') {
            if !key.contains('}') {
                return Ok(env
                    .borrow()
                    .vars
                    .get(key.trim())
                    .cloned()
                    .unwrap_or_default());
            }
        }
    }
    let rule = replace_get_vars(env, rule);
    let (rule_no_put, puts) = strip_put(&rule);
    let (base, repls) = split_replacements(&rule_no_put);
    let base = base.trim().to_string();
    if base.is_empty() {
        apply_puts(env, &puts, content, kind);
        return Ok(String::new());
    }
    // 纯 JS 规则（@js:/js:/<js>）内部可能含 ||、&&，必须先整体求值，避免被当作规则运算符切开。
    let bt = base.trim_start();
    if bt.starts_with("@js:") || bt.starts_with("js:") || bt.starts_with("<js>") {
        let v = eval_string_inner(env, &base, content, kind, base_url)?;
        apply_puts(env, &puts, content, kind);
        return Ok(apply_replacements(&v, &repls));
    }
    // || ：取第一个非空
    let or_parts = split_top(&base, "||");
    if or_parts.len() > 1 {
        for p in or_parts {
            let v = eval_string_inner(env, p.trim(), content, kind, base_url)?;
            if !v.trim().is_empty() {
                apply_puts(env, &puts, content, kind);
                return Ok(apply_replacements(&v, &repls));
            }
        }
        return Ok(String::new());
    }
    // && ：拼接
    let and_parts = split_top(&base, "&&");
    if and_parts.len() > 1 {
        let mut parts = Vec::new();
        for p in and_parts {
            let v = eval_string_inner(env, p.trim(), content, kind, base_url)?;
            if !v.trim().is_empty() {
                parts.push(v.trim().to_string());
            }
        }
        let joined = parts.join(" ");
        apply_puts(env, &puts, content, kind);
        return Ok(apply_replacements(&joined, &repls));
    }
    let v = eval_string_inner(env, &base, content, kind, base_url)?;
    apply_puts(env, &puts, content, kind);
    Ok(apply_replacements(&v, &repls))
}

/// 目录/正文 JS 在空响应、非 JSON 输入上抛 JSON 解析类异常时降级为空结果，由上层给出阶段级诊断。
fn js_input_degradable(content: &str, code: &str, err: &str) -> bool {
    // 仅降级 JS 运行期的输入解析类异常；未安装求值器、超时、取消、语法错误仍向上抛出。
    let err = err
        .strip_prefix(xy_domain::JS_SCRIPT_ERROR_PREFIX)
        .unwrap_or(err);
    let input_parse_error = err.starts_with("js_exception:")
        && (err.contains("Unexpected end of JSON input") || err.contains("Unexpected token"));
    if !input_parse_error && !err.contains("Unexpected end of JSON input") {
        return false;
    }
    let t = content.trim();
    if t.is_empty() {
        return true;
    }
    code.contains("JSON.parse") && !(t.starts_with('{') || t.starts_with('['))
}

fn eval_string_inner(
    env: &Rc<RefCell<Env>>,
    base: &str,
    content: &str,
    kind: ContentKind,
    base_url: &str,
) -> Result<String, String> {
    let base = base.trim();
    if base.is_empty() {
        return Ok(String::new());
    }
    // 1) 纯 JS：@js:... / js:... / <js>...</js>
    if let Some(code) = base
        .strip_prefix("@js:")
        .or_else(|| base.strip_prefix("js:"))
    {
        let result_val = if kind == ContentKind::Json {
            serde_json::from_str::<Value>(content.trim())
                .unwrap_or(Value::String(content.to_string()))
        } else {
            Value::String(content.to_string())
        };
        let v = match crate::js_hook::eval_js(env, code, result_val, crate::DEFAULT_JS_TIMEOUT_MS) {
            Ok(v) => v,
            Err(e) if js_input_degradable(content, code, &e) => return Ok(String::new()),
            Err(e) => return Err(e),
        };
        let s = js_to_value_string(&v);
        return Ok(render_templates(env, &s, content, kind));
    }
    if base.starts_with("<js>") {
        if let Some(end) = base.find("</js>") {
            let code = &base[4..end];
            let tail = base[end + 5..].trim();
            let result_val = if kind == ContentKind::Json {
                serde_json::from_str::<Value>(content.trim())
                    .unwrap_or(Value::String(content.to_string()))
            } else {
                Value::String(content.to_string())
            };
            let v = match crate::js_hook::eval_js(
                env,
                code,
                result_val,
                crate::DEFAULT_JS_TIMEOUT_MS,
            ) {
                Ok(v) => v,
                Err(e) if js_input_degradable(content, code, &e) => return Ok(String::new()),
                Err(e) => return Err(e),
            };
            let s = js_to_value_string(&v);
            if tail.is_empty() {
                return Ok(render_templates(env, &s, content, kind));
            }
            // tail 继续作用于 JS 输出
            return eval_string(env, tail, &s, crate::state::detect_kind(&s), base_url);
        }
    }
    // 2) 规则中间夹 <js>：selector<js>code</js>
    if let Some(js_pos) = base.find("<js>") {
        if let Some(end_rel) = base[js_pos..].find("</js>") {
            let selector = base[..js_pos].trim();
            let code = &base[js_pos + 4..js_pos + end_rel];
            let tail = base[js_pos + end_rel + 5..].trim();
            let selected = if selector.is_empty() {
                content.to_string()
            } else {
                eval_plain_rule(env, selector, content, kind, base_url)?
            };
            // JS 内 result 为刚选出的字符串
            let v = match crate::js_hook::eval_js(
                env,
                code,
                Value::String(selected.clone()),
                crate::DEFAULT_JS_TIMEOUT_MS,
            ) {
                Ok(v) => v,
                Err(e) if js_input_degradable(&selected, code, &e) => return Ok(String::new()),
                Err(e) => return Err(e),
            };
            let s = js_to_value_string(&v);
            if tail.is_empty() {
                return Ok(render_templates(env, &s, content, kind));
            }
            return eval_string(env, tail, &s, crate::state::detect_kind(&s), base_url);
        }
    }
    // 2b) 规则尾部 @js:：selector@js:code
    if let Some(pos) = base.find("@js:") {
        if pos > 0 {
            let selector = base[..pos].trim();
            let code = &base[pos + 4..];
            let selected = if selector.contains("{{") || selector.contains("{$") {
                render_templates(env, selector, content, kind)
            } else {
                eval_plain_rule(env, selector, content, kind, base_url)?
            };
            let v = match crate::js_hook::eval_js(
                env,
                code,
                Value::String(selected.clone()),
                crate::DEFAULT_JS_TIMEOUT_MS,
            ) {
                Ok(v) => v,
                Err(e) if js_input_degradable(&selected, code, &e) => return Ok(String::new()),
                Err(e) => return Err(e),
            };
            let s = js_to_value_string(&v);
            return Ok(render_templates(env, &s, content, kind));
        }
    }
    // 3) 模板
    if base.contains("{{") || base.contains("{$") {
        let rendered = render_templates(env, base, content, kind);
        return Ok(rendered);
    }
    eval_plain_rule(env, base, content, kind, base_url)
}

fn eval_plain_rule(
    env: &Rc<RefCell<Env>>,
    base: &str,
    content: &str,
    kind: ContentKind,
    base_url: &str,
) -> Result<String, String> {
    let b = base.trim();
    // Legado 根规则前缀 `@@`：当前上下文中即整份内容。
    if let Some(rest) = b.strip_prefix("@@") {
        return eval_plain_rule(env, rest.trim(), content, kind, base_url);
    }
    if b.starts_with("@json:") {
        let rest = b[6..].trim();
        if rest.starts_with('$') {
            let vals = jsonpath::eval_on_str(content, rest)?;
            return Ok(vals.into_iter().next().unwrap_or_default());
        }
        let root: Value =
            serde_json::from_str(content.trim()).map_err(|e| format!("json_parse: {e}"))?;
        return Ok(render_template_on_value(env, rest, &root));
    }
    if kind == ContentKind::Json || b.starts_with('$') {
        return json_path_or_template(env, b, content, kind);
    }
    html_dom::eval_html_string(content, b, base_url)
}

/// 列表规则求值（bookList / chapterList）。
pub fn eval_list(
    env: &Rc<RefCell<Env>>,
    rule: &str,
    content: &str,
    kind: ContentKind,
    base_url: &str,
) -> Result<Vec<Item>, String> {
    let rule = replace_get_vars(env, rule);
    let rule = rule.trim();
    if rule.is_empty() {
        return Err("empty_list_rule".to_string());
    }
    // 正则列表规则：以 ':' 开头（非 ://），每个匹配项转为捕获组对象
    if rule.starts_with(':') && !rule.starts_with("://") {
        let pat = &rule[1..];
        let re = Regex::new(pat).map_err(|e| format!("regex_parse: {e} ({pat})"))?;
        let mut out = Vec::new();
        for caps in re.captures_iter(content) {
            let mut m = serde_json::Map::new();
            for (i, g) in caps.iter().enumerate() {
                let key = if i == 0 {
                    "$0".to_string()
                } else {
                    format!("${i}")
                };
                m.insert(
                    key,
                    Value::String(g.map(|x| x.as_str().to_string()).unwrap_or_default()),
                );
            }
            out.push(Item::Json(Value::Object(m)));
        }
        return Ok(out);
    }
    // 列表中段 <js>：selector<js>code</js>
    if let Some(js_pos) = rule.find("<js>") {
        if let Some(end_rel) = rule[js_pos..].find("</js>") {
            let selector = rule[..js_pos].trim();
            let code = &rule[js_pos + 4..js_pos + end_rel];
            let tail = rule[js_pos + end_rel + 5..].trim();
            let items = if selector.is_empty() {
                Vec::new()
            } else {
                eval_list(env, selector, content, kind, base_url)?
            };
            let arr: Vec<Value> = items
                .iter()
                .map(|it| match it {
                    Item::Html(h) => Value::String(h.clone()),
                    Item::Json(v) => v.clone(),
                })
                .collect();
            let v = match crate::js_hook::eval_js(
                env,
                code,
                Value::Array(arr),
                crate::DEFAULT_JS_TIMEOUT_MS,
            ) {
                Ok(v) => v,
                Err(e) if js_input_degradable(content, code, &e) => return Ok(Vec::new()),
                Err(e) => return Err(e),
            };
            let out = js_value_to_items(env, v, content, base_url)?;
            if tail.is_empty() {
                return Ok(out);
            }
            // 尾部继续按字符串规则处理
            let s0 = out
                .iter()
                .map(|i| i.content_string())
                .collect::<Vec<_>>()
                .join("\n");
            return eval_list(env, tail, &s0, ContentKind::Html, base_url);
        }
    }
    // JS 前缀
    if let Some(code) = rule
        .strip_prefix("@js:")
        .or_else(|| rule.strip_prefix("js:"))
    {
        let result_val = Value::String(content.to_string());
        let v = match crate::js_hook::eval_js(env, code, result_val, crate::DEFAULT_JS_TIMEOUT_MS) {
            Ok(v) => v,
            Err(e) if js_input_degradable(content, code, &e) => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        return js_value_to_items(env, v, content, base_url);
    }
    if rule.starts_with("<js>") {
        if let Some(end) = rule.find("</js>") {
            let code = &rule[4..end];
            let tail = rule[end + 5..].trim();
            let v = match crate::js_hook::eval_js(
                env,
                code,
                Value::String(content.to_string()),
                crate::DEFAULT_JS_TIMEOUT_MS,
            ) {
                Ok(v) => v,
                Err(e) if js_input_degradable(content, code, &e) => return Ok(Vec::new()),
                Err(e) => return Err(e),
            };
            if tail.is_empty() {
                return js_value_to_items(env, v, content, base_url);
            }
            // tail 作用于 JS 输出
            let s = js_to_value_string(&v);
            let (_, _repls) = split_replacements(tail);
            let (tail_base, _) = split_replacements(tail);
            let tail_base = tail_base.trim();
            if tail_base.starts_with("@json:") || tail_base.starts_with('$') {
                return eval_list(env, tail_base, &s, ContentKind::Json, base_url);
            }
            if let Ok(items) = eval_list(env, tail_base, &s, ContentKind::Html, base_url) {
                if !items.is_empty() {
                    return Ok(items);
                }
            }
            return js_value_to_items(env, v, content, base_url);
        }
    }
    // 列表中段/尾部 @js:：selector@js:code
    if let Some(pos) = rule.find("@js:") {
        if pos > 0 {
            let selector = rule[..pos].trim();
            let code = &rule[pos + 4..];
            let items = eval_list(env, selector, content, kind, base_url)?;
            let arr: Vec<Value> = items
                .iter()
                .map(|it| match it {
                    Item::Html(h) => Value::String(h.clone()),
                    Item::Json(v) => v.clone(),
                })
                .collect();
            let v = match crate::js_hook::eval_js(
                env,
                code,
                Value::Array(arr),
                crate::DEFAULT_JS_TIMEOUT_MS,
            ) {
                Ok(v) => v,
                Err(e) if js_input_degradable(content, code, &e) => return Ok(Vec::new()),
                Err(e) => return Err(e),
            };
            return js_value_to_items(env, v, content, base_url);
        }
    }
    // && 组合：按顺序拼接多个规则的结果
    let and_parts = split_top(rule, "&&");
    if and_parts.len() > 1 {
        let mut out = Vec::new();
        for p in &and_parts {
            if let Ok(mut items) = eval_list(env, p.trim(), content, kind, base_url) {
                out.append(&mut items);
            }
        }
        if !out.is_empty() {
            return Ok(out);
        }
    }
    // || 分支
    let or_parts = split_top(rule, "||");
    if or_parts.len() > 1 {
        for p in &or_parts {
            let items = eval_list(env, p.trim(), content, kind, base_url)?;
            if !items.is_empty() {
                return Ok(items);
            }
        }
        return Ok(Vec::new());
    }
    // JSON 模式
    let stripped = rule.strip_prefix("@json:").unwrap_or(rule).trim();
    if kind == ContentKind::Json || rule.starts_with("@json:") || rule.starts_with('$') {
        let p = if stripped.starts_with('$') {
            stripped.to_string()
        } else {
            format!("$.{}", stripped.trim_start_matches('.'))
        };
        let root: Value = serde_json::from_str(content.trim())
            .map_err(|e| format!("json_parse: {e} (rule={p})"))?;
        let vals = jsonpath::eval(&root, &p)?;
        let mut items = Vec::new();
        for v in vals {
            match v {
                Value::Array(arr) => {
                    for x in arr {
                        items.push(Item::Json(x.clone()));
                    }
                }
                other => items.push(Item::Json(other.clone())),
            }
        }
        return Ok(items);
    }
    // HTML 模式
    let outers = html_dom::eval_html_list(content, rule, base_url)?;
    Ok(outers.into_iter().map(Item::Html).collect())
}

fn js_value_to_items(
    env: &Rc<RefCell<Env>>,
    v: Value,
    _content: &str,
    base_url: &str,
) -> Result<Vec<Item>, String> {
    match v {
        Value::Array(arr) => Ok(arr.into_iter().map(Item::Json).collect()),
        Value::String(s) => {
            let t = s.trim();
            if t.starts_with('[') || t.starts_with('{') {
                if let Ok(parsed) = serde_json::from_str::<Value>(t) {
                    match parsed {
                        Value::Array(arr) => {
                            return Ok(arr.into_iter().map(Item::Json).collect());
                        }
                        other => return Ok(vec![Item::Json(other)]),
                    }
                }
            }
            if t.starts_with('<') {
                return Ok(vec![Item::Html(s)]);
            }
            let _ = (env, base_url);
            Ok(vec![Item::Html(s)])
        }
        Value::Object(_) => Ok(vec![Item::Json(v)]),
        Value::Null => Ok(vec![]),
        other => Ok(vec![Item::Json(other)]),
    }
}

/// 在单个列表项上求字段值。
pub fn eval_field(
    env: &Rc<RefCell<Env>>,
    rule: &str,
    item: &Item,
    base_url: &str,
) -> Result<String, String> {
    if rule.trim().is_empty() {
        return Ok(String::new());
    }
    match item {
        Item::Html(h) => eval_string(env, rule, h, ContentKind::Html, base_url),
        Item::Json(v) => {
            // 正则捕获项：支持 `$1`、`$1.html` 等引用
            if let Value::Object(map) = v {
                if map.keys().any(|k| k.starts_with('$')) {
                    let r = rule.trim();
                    if r.starts_with('$') || r.contains('$') {
                        let mut out = r.to_string();
                        for n in (0..10).rev() {
                            if let Some(Value::String(val)) = map.get(&format!("${n}")) {
                                out = out.replace(&format!("${n}"), val);
                            }
                        }
                        return Ok(out);
                    }
                }
            }
            // 当前项作为 env.content，供 java.getString('$...') 等使用
            let old_content = std::mem::replace(&mut env.borrow_mut().content, {
                match v {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                }
            });
            let old_kind = env.borrow().content_kind;
            let old_base = std::mem::replace(&mut env.borrow_mut().base_url, base_url.to_string());
            env.borrow_mut().content_kind = ContentKind::Json;
            let content_str = match v {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            let res = eval_string(env, rule, &content_str, ContentKind::Json, base_url);
            {
                let mut e = env.borrow_mut();
                e.content = old_content;
                e.content_kind = old_kind;
                e.base_url = old_base;
            }
            res
        }
    }
}
