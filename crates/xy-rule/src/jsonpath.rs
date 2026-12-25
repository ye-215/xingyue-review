use serde_json::Value;

/// 迷你 JSONPath 子集（Legado 书源常用的那些写法）：
/// `$`、`.field`、`..field`、`.*`、`[*]`、`[0]`、`[-1]`、`[?(@.field == 'v'|数字|true)]`。
#[derive(Debug, Clone)]
enum Step {
    Child(String),
    Descend(String),
    Wildcard,
    DescendWildcard,
    Index(i64),
    Filter { field: String, value: Value },
}

fn parse_path(path: &str) -> Result<Vec<Step>, String> {
    let p = path.trim();
    let bytes: Vec<char> = p.chars().collect();
    let mut i = 0;
    if i < bytes.len() && bytes[i] == '$' {
        i += 1;
    }
    let mut steps = Vec::new();
    while i < bytes.len() {
        let c = bytes[i];
        if c == '.' {
            if i + 1 < bytes.len() && bytes[i + 1] == '.' {
                i += 2;
                if i < bytes.len() && bytes[i] == '*' {
                    steps.push(Step::DescendWildcard);
                    i += 1;
                    continue;
                }
                let start = i;
                while i < bytes.len() && bytes[i] != '.' && bytes[i] != '[' {
                    i += 1;
                }
                let name: String = bytes[start..i].iter().collect();
                if name.is_empty() {
                    steps.push(Step::DescendWildcard);
                } else {
                    steps.push(Step::Descend(name));
                }
            } else {
                i += 1;
                // 兼容 `$.[*]` / `$.['k']` 写法：点是可选的
                if i < bytes.len() && bytes[i] == '[' {
                    continue;
                }
                if i < bytes.len() && bytes[i] == '*' {
                    steps.push(Step::Wildcard);
                    i += 1;
                    continue;
                }
                let start = i;
                while i < bytes.len() && bytes[i] != '.' && bytes[i] != '[' {
                    i += 1;
                }
                let name: String = bytes[start..i].iter().collect();
                if name.is_empty() {
                    return Err(format!("jsonpath_parse: empty field in {path}"));
                }
                steps.push(Step::Child(name));
            }
        } else if c == '[' {
            // find matching ]
            let mut j = i + 1;
            let mut depth = 1;
            let mut in_str: Option<char> = None;
            while j < bytes.len() {
                let ch = bytes[j];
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
            if j >= bytes.len() {
                return Err(format!("jsonpath_parse: unclosed [ in {path}"));
            }
            let inner: String = bytes[i + 1..j].iter().collect();
            let inner_t = inner.trim().to_string();
            if inner_t == "*" {
                steps.push(Step::Wildcard);
            } else if inner_t.starts_with("?(") && inner_t.ends_with(')') {
                let expr = &inner_t[2..inner_t.len() - 1];
                // @.field == value  |  @.field=='value'
                let op_pos = expr.find("==").or_else(|| expr.find("!="));
                match op_pos {
                    Some(pos) => {
                        let op = if &expr[pos..pos + 2] == "!=" {
                            "!="
                        } else {
                            "=="
                        };
                        let left = expr[..pos].trim();
                        let right = expr[pos + 2..].trim();
                        let field = left
                            .trim_start_matches('@')
                            .trim_start_matches('.')
                            .to_string();
                        let val_t = right.trim();
                        let value = if (val_t.starts_with('\'') && val_t.ends_with('\''))
                            || (val_t.starts_with('"') && val_t.ends_with('"'))
                        {
                            Value::String(val_t[1..val_t.len() - 1].to_string())
                        } else if val_t == "true" {
                            Value::Bool(true)
                        } else if val_t == "false" {
                            Value::Bool(false)
                        } else if let Ok(n) = val_t.parse::<i64>() {
                            Value::Number(n.into())
                        } else if let Ok(n) = val_t.parse::<f64>() {
                            serde_json::Number::from_f64(n)
                                .map(Value::Number)
                                .unwrap_or(Value::Null)
                        } else {
                            Value::String(val_t.to_string())
                        };
                        if op == "!=" {
                            // 用特殊 field 前缀表示不等（简化：转为 FilterNot）
                            steps.push(Step::Filter {
                                field: format!("!{field}"),
                                value,
                            });
                        } else {
                            steps.push(Step::Filter { field, value });
                        }
                    }
                    None => return Err(format!("jsonpath_parse: unsupported filter {inner_t}")),
                }
            } else if let Ok(idx) = inner_t.parse::<i64>() {
                steps.push(Step::Index(idx));
            } else if (inner_t.starts_with('\'') && inner_t.ends_with('\''))
                || (inner_t.starts_with('"') && inner_t.ends_with('"'))
            {
                steps.push(Step::Child(inner_t[1..inner_t.len() - 1].to_string()));
            } else if !inner_t.is_empty() {
                steps.push(Step::Child(inner_t));
            }
            i = j + 1;
        } else if c.is_whitespace() {
            i += 1;
        } else {
            // 裸字段名（如 "name"）：当作 $.name
            let start = i;
            while i < bytes.len() && bytes[i] != '.' && bytes[i] != '[' {
                i += 1;
            }
            let name: String = bytes[start..i].iter().collect();
            if name.is_empty() {
                return Err(format!("jsonpath_parse: bad char in {path}"));
            }
            steps.push(Step::Child(name));
        }
    }
    Ok(steps)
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
            Step::Child(name) => {
                for v in &cur {
                    if let Value::Object(map) = v {
                        if let Some(x) = map.get(&name) {
                            next.push(x);
                        }
                    }
                }
            }
            Step::Descend(name) => {
                for v in &cur {
                    collect_descend(v, &name, &mut next);
                }
            }
            Step::Wildcard => {
                for v in &cur {
                    match v {
                        Value::Array(arr) => next.extend(arr.iter()),
                        Value::Object(map) => next.extend(map.values()),
                        _ => {}
                    }
                }
            }
            Step::DescendWildcard => {
                for v in &cur {
                    collect_descend_all(v, &mut next);
                }
            }
            Step::Index(idx) => {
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
            Step::Filter { field, value } => {
                let negate = field.starts_with('!');
                let fname = field.trim_start_matches('!');
                for v in &cur {
                    if let Value::Array(arr) = v {
                        for item in arr {
                            if let Value::Object(map) = item {
                                let got = map.get(fname);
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

/// 在 JSON 字符串上求值，返回字符串列表。
pub fn eval_on_str(json_text: &str, path: &str) -> Result<Vec<String>, String> {
    let root: Value = serde_json::from_str(json_text.trim())
        .map_err(|e| format!("json_parse: {e} (path={path})"))?;
    let vals = eval(&root, path)?;
    Ok(vals
        .into_iter()
        .map(|v| match v {
            Value::Null => String::new(),
            Value::String(s) => s.clone(),
            other => other.to_string(),
        })
        .collect())
}

/// 取第一个结果（标量或对象转 JSON 字符串）。
pub fn first_value(json_text: &str, path: &str) -> Result<Option<Value>, String> {
    let root: Value = serde_json::from_str(json_text.trim())
        .map_err(|e| format!("json_parse: {e} (path={path})"))?;
    let vals = eval(&root, path)?;
    Ok(vals.into_iter().next().cloned())
}

/// 把 JSON 值转字符串：标量直出，对象/数组用紧凑 JSON。
pub fn json_val_to_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}
