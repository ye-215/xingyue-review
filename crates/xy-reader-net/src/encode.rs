//! 响应字符集识别与解码（与旧 `xy-net::decode_bytes` 对齐）：
//! 显式声明优先（响应头 charset > HTML meta > 请求 charset_hint）；否则合法 UTF-8；再否则 GB18030。

use encoding_rs::{Encoding, GB18030};

pub fn charset_from_content_type(ct: &str) -> Option<String> {
    let low = ct.to_ascii_lowercase();
    let idx = low.find("charset=")?;
    let rest = &ct[idx + 8..];
    let end = rest.find([';', ' ']).unwrap_or(rest.len());
    Some(
        rest[..end]
            .trim_matches(|c| c == '"' || c == '\'')
            .to_string(),
    )
    .filter(|s| !s.is_empty())
}

pub fn charset_from_meta(bytes: &[u8]) -> Option<String> {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]).to_lowercase();
    let idx = head.find("charset=")?;
    let rest = head[idx + 8..].trim_start_matches(['"', '\'']);
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .unwrap_or(rest.len());
    if end == 0 {
        None
    } else {
        Some(
            rest[..end]
                .trim_matches(|c| c == '"' || c == '\'')
                .to_string(),
        )
    }
}

fn encoding_for(label: &str) -> Option<&'static Encoding> {
    let l = label.trim().to_lowercase();
    if l.is_empty() {
        return None;
    }
    if l == "gbk" || l == "gb2312" || l == "gb18030" || l == "x-gbk" {
        return Some(GB18030);
    }
    Encoding::for_label(l.as_bytes())
}

/// 解码顺序：显式声明（header > meta > hint）优先；否则合法 UTF-8；再否则回退 GB18030。
pub fn decode_bytes(bytes: &[u8], declared: Option<&str>, hint: Option<&str>) -> (String, String) {
    let declared_label = declared
        .map(|s| s.to_string())
        .or_else(|| hint.map(|s| s.to_string()));
    if let Some(ref lab) = declared_label {
        if let Some(enc) = encoding_for(lab) {
            let (cow, _, _) = enc.decode(bytes);
            return (cow.into_owned(), enc.name().to_lowercase());
        }
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        return (s.to_string(), "utf-8".to_string());
    }
    let (cow, _, _) = GB18030.decode(bytes);
    (cow.into_owned(), "gb18030".to_string())
}
