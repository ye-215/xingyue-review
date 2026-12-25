//! JSONPath 子集（与旧 `xy-rule/jsonpath.rs` 语义一致）：
//! `$`、`.field`、`..field`、`.*`、`[*]`、`[0]`、`[-1]`、`[?(@.field == 'v'|数字|true)]`。

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum PathStep {
    Child(String),
    Descend(String),
    Wildcard,
    DescendWildcard,
    Index(i64),
    Filter {
        field: String,
        value: Value,
        negate: bool,
    },
}

/// 解析并校验 JSONPath（编译期诊断用）。
pub fn parse_path(path: &str) -> Result<Vec<PathStep>, String> {
    let p = path.trim();
    let chars: Vec<char> = p.chars().collect();
    let mut i = 0usize;
    if i < chars.len() && chars[i] == '$' {
        i += 1;
    }
    let mut steps = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c == '.' {
            if i + 1 < chars.len() && chars[i + 1] == '.' {
                i += 2;
                if i < chars.len() && chars[i] == '*' {
                    steps.push(PathStep::DescendWildcard);
                    i += 1;
                    continue;
                }
                let start = i;
                while i < chars.len() && chars[i] != '.' && chars[i] != '[' {
                    i += 1;
                }
                let name: String = chars[start..i].iter().collect();
                if name.is_empty() {
                    steps.push(PathStep::DescendWildcard);
                } else {
                    steps.push(PathStep::Descend(name));
                }
            } else {
                i += 1;
                if i < chars.len() && chars[i] == '[' {
                    continue;
                }
                if i < chars.len() && chars[i] == '*' {
                    steps.push(PathStep::Wildcard);
                    i += 1;
                    continue;
                }
                let start = i;
                while i < chars.len() && chars[i] != '.' && chars[i] != '[' {
                    i += 1;
                }
                let name: String = chars[start..i].iter().collect();
                if name.is_empty() {
                    return Err(format!("jsonpath_parse: empty field in {path}"));
                }
                steps.push(PathStep::Child(name));
            }
        } else if c == '[' {
            let mut j = i + 1;
            let mut depth = 1i32;
            let mut in_str: Option<char> = None;
            while j < chars.len() {
                let ch = chars[j];
                if let Some(q) = in_str {
                    if ch == q {
                        in_str = None;
                    }
                } else if ch == '\'' || ch == '"' {
                    in_str = Some(ch);
                } else if ch == '[' {
                    depth += 1;
                } else if ch == ']' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                j += 1;
            }
            if j >= chars.len() {
                return Err(format!("jsonpath_parse: unclosed [ in {path}"));
            }
            let inner: String = chars[i + 1..j].iter().collect();
            let inner_t = inner.trim();
            if inner_t == "*" {
                steps.push(PathStep::Wildcard);
            } else if inner_t.starts_with("?(") && inner_t.ends_with(')') {
                steps.push(parse_filter(&inner_t[2..inner_t.len() - 1], inner_t)?);
            } else if let Ok(idx) = inner_t.parse::<i64>() {
                steps.push(PathStep::Index(idx));
            } else if (inner_t.starts_with('\'') && inner_t.ends_with('\''))
                || (inner_t.starts_with('"') && inner_t.ends_with('"'))
            {
                steps.push(PathStep::Child(inner_t[1..inner_t.len() - 1].to_string()));
            } else if !inner_t.is_empty() {
                steps.push(PathStep::Child(inner_t.to_string()));
            }
            i = j + 1;
        } else if c.is_whitespace() {
            i += 1;
        } else {
            let start = i;
            while i < chars.len() && chars[i] != '.' && chars[i] != '[' {
                i += 1;
            }
            let name: String = chars[start..i].iter().collect();
            if name.is_empty() {
                return Err(format!("jsonpath_parse: bad char in {path}"));
            }
            steps.push(PathStep::Child(name));
        }
    }
    Ok(steps)
}

fn parse_filter(expr: &str, whole: &str) -> Result<PathStep, String> {
    let op_pos = expr.find("==").or_else(|| expr.find("!="));
    let Some(pos) = op_pos else {
        return Err(format!("jsonpath_parse: unsupported filter {whole}"));
    };
    let negate = &expr[pos..pos + 2] == "!=";
    let left = expr[..pos].trim();
    let right = expr[pos + 2..].trim();
    let field = left
        .trim_start_matches('@')
        .trim_start_matches('.')
        .to_string();
    let value = if (right.starts_with('\'') && right.ends_with('\''))
        || (right.starts_with('"') && right.ends_with('"'))
    {
        Value::String(right[1..right.len() - 1].to_string())
    } else if right == "true" {
        Value::Bool(true)
    } else if right == "false" {
        Value::Bool(false)
    } else if let Ok(n) = right.parse::<i64>() {
        Value::Number(n.into())
    } else if let Ok(n) = right.parse::<f64>() {
        serde_json::Number::from_f64(n)
            .map(Value::Number)
            .unwrap_or(Value::Null)
    } else {
        Value::String(right.to_string())
    };
    Ok(PathStep::Filter {
        field,
        value,
        negate,
    })
}

fn collect_descend<'a>(v: &'a Value, name: &str, out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(map) => {
            for (k, val) in map {
                if k == name {
                    out.push(val);
                }
                collect_descend(val, name, out);
            }
        }
        Value::Array(arr) => {
            for val in arr {
                collect_descend(val, name, out);
            }
        }
        _ => {}
    }
}

fn collect_descend_all<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(map) => {
            for (_, val) in map {
                out.push(val);
                collect_descend_all(val, out);
            }
        }
        Value::Array(arr) => {
            for val in arr {
                out.push(val);
                collect_descend_all(val, out);
            }
        }
        _ => {}
    }
}

fn eq_value(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::String(x), Value::String(y)) => x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Number(x), Value::String(y)) | (Value::String(y), Value::Number(x)) => {
            y.trim().parse::<f64>().ok() == x.as_f64()
        }
        _ => false,
    }
}

pub fn eval<'a>(root: &'a Value, path: &str) -> Result<Vec<&'a Value>, String> {
    let steps = parse_path(path)?;
    let mut cur: Vec<&Value> = vec![root];
    for step in steps {
        let mut next: Vec<&Value> = Vec::new();
        match step {
            PathStep::Child(name) => {
                for v in &cur {
                    if let Value::Object(map) = v {
                        if let Some(x) = map.get(&name) {
                            next.push(x);
                        }
                    }
                }
            }
            PathStep::Descend(name) => {
                for v in &cur {
                    collect_descend(v, &name, &mut next);
                }
            }
            PathStep::Wildcard => {
                for v in &cur {
                    match v {
                        Value::Array(arr) => next.extend(arr.iter()),
                        Value::Object(map) => next.extend(map.values()),
                        _ => {}
                    }
                }
            }
            PathStep::DescendWildcard => {
                for v in &cur {
                    collect_descend_all(v, &mut next);
                }
            }
            PathStep::Index(idx) => {
                for v in &cur {
                    if let Value::Array(arr) = v {
                        let len = arr.len() as i64;
                        let real = if idx < 0 { len + idx } else { idx };
                        if real >= 0 && real < len {
                            next.push(&arr[real as usize]);
                        }
                    }
                }
            }
            PathStep::Filter {
                field,
                value,
                negate,
            } => {
                for v in &cur {
                    if let Value::Array(arr) = v {
                        for item in arr {
                            if let Value::Object(map) = item {
                                let got = map.get(&field);
                                let matched = got.map(|g| eq_value(g, &value)).unwrap_or(false);
                                if matched != negate && got.is_some() {
                                    next.push(item);
                                }
                            }
                        }
                    }
                }
            }
        }
        cur = next;
        if cur.is_empty() {
            break;
        }
    }
    Ok(cur)
}

pub fn eval_on_str(json_text: &str, path: &str) -> Result<Vec<String>, String> {
    let root: Value = serde_json::from_str(json_text.trim())
        .map_err(|e| format!("json_parse: {e} (path={path})"))?;
    let vals = eval(&root, path)?;
    Ok(vals.into_iter().map(json_val_to_string).collect())
}

pub fn first_value(json_text: &str, path: &str) -> Result<Option<Value>, String> {
    let root: Value = serde_json::from_str(json_text.trim())
        .map_err(|e| format!("json_parse: {e} (path={path})"))?;
    let vals = eval(&root, path)?;
    Ok(vals.into_iter().next().cloned())
}

pub fn json_val_to_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}
