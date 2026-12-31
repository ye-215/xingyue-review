//! URL options（Legado `url,{...}`）JS 对象字面量解析：裸键、单引号、尾逗号、注释。
//! 独立成文件避免 `template.rs` 超过 400 行门禁上限。

use serde_json::{Map, Number, Value};

/// Legado URL options 对象字面量解析器：兼容 `{webView:true, headers:{'User-Agent':'x'},}` 这类
/// JS 对象字面量（裸键、单引号、尾逗号、注释），代替严格 JSON 解析。
pub(crate) struct OptParser<'a> {
    s: &'a str,
    i: usize,
}

impl<'a> OptParser<'a> {
    fn new(s: &'a str) -> Self {
        Self { s, i: 0 }
    }
    fn rest(&self) -> &'a str {
        &self.s[self.i..]
    }
    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }
    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.i += ch.len_utf8();
        Some(ch)
    }
    fn skip_ws(&mut self) {
        loop {
            while matches!(self.peek(), Some(c) if c.is_whitespace()) {
                self.bump();
            }
            if self.rest().starts_with("//") {
                while let Some(c) = self.bump() {
                    if c == '\n' {
                        break;
                    }
                }
            } else if self.rest().starts_with("/*") {
                self.i += 2;
                if let Some(rel) = self.rest().find("*/") {
                    self.i += rel + 2;
                } else {
                    self.i = self.s.len();
                }
            } else {
                break;
            }
        }
    }
    fn string(&mut self) -> Result<String, String> {
        let quote = self.bump().ok_or("url_options_invalid: 缺少字符串")?;
        let mut out = String::new();
        loop {
            let ch = self.bump().ok_or("url_options_invalid: 字符串未闭合")?;
            if ch == quote {
                return Ok(out);
            }
            if ch != '\\' {
                out.push(ch);
                continue;
            }
            let esc = self.bump().ok_or("url_options_invalid: 转义未完成")?;
            match esc {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000c}'),
                'u' => {
                    let mut hex = String::new();
                    for _ in 0..4 {
                        hex.push(self.bump().ok_or("url_options_invalid: \\u 转义不完整")?);
                    }
                    let code = u32::from_str_radix(&hex, 16)
                        .map_err(|_| "url_options_invalid: \\u 转义非法".to_string())?;
                    out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                }
                other => out.push(other),
            }
        }
    }
    fn bare_key(&mut self) -> Result<String, String> {
        let start = self.i;
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || matches!(c, '_' | '-' | '$') {
                self.bump();
            } else {
                break;
            }
        }
        if self.i == start {
            return Err("url_options_invalid: 缺少对象键".to_string());
        }
        Ok(self.s[start..self.i].to_string())
    }
    fn value(&mut self) -> Result<Value, String> {
        self.skip_ws();
        match self.peek() {
            Some('{') => self.object(),
            Some('[') => self.array(),
            Some('\'') | Some('"') => Ok(Value::String(self.string()?)),
            Some(c) if c.is_ascii_digit() || c == '-' || c == '+' => self.number(),
            Some(_) => {
                let start = self.i;
                while let Some(c) = self.peek() {
                    if c.is_alphanumeric() || matches!(c, '_' | '-' | '.') {
                        self.bump();
                    } else {
                        break;
                    }
                }
                let tok = &self.s[start..self.i];
                match tok {
                    "true" => Ok(Value::Bool(true)),
                    "false" => Ok(Value::Bool(false)),
                    "null" | "undefined" => Ok(Value::Null),
                    _ if tok.is_empty() => Err("url_options_invalid: 缺少值".to_string()),
                    _ => Ok(Value::String(tok.to_string())),
                }
            }
            None => Err("url_options_invalid: 缺少值".to_string()),
        }
    }
    fn number(&mut self) -> Result<Value, String> {
        let start = self.i;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E') {
                self.bump();
            } else {
                break;
            }
        }
        let raw = &self.s[start..self.i];
        if let Ok(n) = raw.parse::<i64>() {
            return Ok(Value::Number(Number::from(n)));
        }
        raw.parse::<f64>()
            .ok()
            .and_then(Number::from_f64)
            .map(Value::Number)
            .ok_or_else(|| format!("url_options_invalid: 非法数字 {raw}"))
    }
    fn array(&mut self) -> Result<Value, String> {
        self.bump();
        let mut out = Vec::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(']') {
                self.bump();
                return Ok(Value::Array(out));
            }
            out.push(self.value()?);
            self.skip_ws();
            match self.bump() {
                Some(',') => continue,
                Some(']') => return Ok(Value::Array(out)),
                _ => return Err("url_options_invalid: 数组缺少 ',' 或 ']'".to_string()),
            }
        }
    }
    fn object(&mut self) -> Result<Value, String> {
        self.bump();
        let mut map = Map::new();
        loop {
            self.skip_ws();
            if self.peek() == Some('}') {
                self.bump();
                return Ok(Value::Object(map));
            }
            let key = match self.peek() {
                Some('\'') | Some('"') => self.string()?,
                _ => self.bare_key()?,
            };
            self.skip_ws();
            if self.bump() != Some(':') {
                return Err("url_options_invalid: 对象缺少 ':'".to_string());
            }
            let val = self.value()?;
            map.insert(key, val);
            self.skip_ws();
            match self.bump() {
                Some(',') => continue,
                Some('}') => return Ok(Value::Object(map)),
                _ => return Err("url_options_invalid: 对象缺少 ',' 或 '}'".to_string()),
            }
        }
    }
}

pub(crate) fn parse_options_literal(tail: &str) -> Result<Value, String> {
    let mut p = OptParser::new(tail);
    p.skip_ws();
    if p.peek() != Some('{') {
        return Err("url_options_invalid: options must be an object".to_string());
    }
    let val = p.object()?;
    p.skip_ws();
    if p.i != tail.len() {
        return Err("url_options_invalid: 对象后存在多余字符".to_string());
    }
    Ok(val)
}
