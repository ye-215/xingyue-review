//! Host API 参数解析与编码辅助（旧 `xy-js/src/host.rs` 机械迁移）。

use encoding_rs::{Encoding, GB18030};
use serde_json::Value;

pub fn arg_str(args: &[Value], i: usize) -> String {
    match args.get(i) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(other) => other.to_string(),
    }
}

pub fn arg_i64(args: &[Value], i: usize) -> i64 {
    match args.get(i) {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

pub fn arg_opt(args: &[Value], i: usize) -> Option<&Value> {
    match args.get(i) {
        None | Some(Value::Null) => None,
        Some(v) => Some(v),
    }
}

pub fn jbytes_to_vec(v: &Value) -> Vec<u8> {
    match v {
        Value::Array(arr) => arr.iter().map(|x| x.as_i64().unwrap_or(0) as u8).collect(),
        Value::Object(map) => {
            if let Some(Value::Array(arr)) = map.get("__jbytes") {
                arr.iter().map(|x| x.as_i64().unwrap_or(0) as u8).collect()
            } else if let Some(Value::String(s)) = map.get("__jbytes") {
                s.as_bytes().to_vec()
            } else {
                Vec::new()
            }
        }
        Value::String(s) => s.as_bytes().to_vec(),
        _ => Vec::new(),
    }
}

pub fn arg_bytes(args: &[Value], i: usize) -> Vec<u8> {
    match args.get(i) {
        Some(Value::Array(arr)) => arr.iter().map(|v| v.as_i64().unwrap_or(0) as u8).collect(),
        Some(Value::String(s)) => s.as_bytes().to_vec(),
        _ => Vec::new(),
    }
}

pub fn encoding_for(label: &str) -> Option<&'static Encoding> {
    let l = label.trim().to_lowercase();
    if l.is_empty() {
        return None;
    }
    if l == "gbk" || l == "gb2312" || l == "gb18030" {
        return Some(GB18030);
    }
    Encoding::for_label(l.as_bytes())
}

pub fn decode_with(bytes: &[u8], charset: &str) -> String {
    match encoding_for(charset) {
        Some(enc) => {
            let (cow, _, _) = enc.decode(bytes);
            cow.into_owned()
        }
        None => String::from_utf8_lossy(bytes).into_owned(),
    }
}

pub fn bytes_of_str(s: &str, charset: &str) -> Vec<u8> {
    match encoding_for(charset) {
        Some(enc) if enc != encoding_rs::UTF_8 => {
            let (cow, _, _) = enc.encode(s);
            cow.into_owned()
        }
        _ => s.as_bytes().to_vec(),
    }
}

pub fn value_to_js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}
