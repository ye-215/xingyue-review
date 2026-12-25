//! 正文清洗与替换（对齐旧 `xy-source/content.rs` 最小集）：去脚本/样式/注释/标签、
//! 块级换行、解实体、空白规范化、有效字数校验（≥50）。

use std::sync::OnceLock;

use regex::Regex;

pub const MIN_CONTENT_CHARS: usize = 50;

fn re_script() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?is)<\s*script\b[^>]*>.*?</\s*script\s*>|<\s*style\b[^>]*>.*?</\s*style\s*>|<\s*noscript\b[^>]*>.*?</\s*noscript\s*>").unwrap()
    })
}
fn re_comment() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?s)<!--.*?-->").unwrap())
}
fn re_br() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)<\s*br\s*/?\s*>").unwrap())
}
fn re_block() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?i)<\s*/?\s*(?:p|div|li|ul|ol|h[1-6]|tr|section|article|blockquote)\b[^>]*>")
            .unwrap()
    })
}
fn re_tag() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?s)<[^>]*>").unwrap())
}
fn re_ws() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"[ \t\u{3000}]+").unwrap())
}

pub fn decode_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0usize;
    while i < input.len() {
        if bytes[i] == b'&' {
            if let Some(rel) = input[i + 1..].find(';') {
                if rel <= 12 {
                    let semi = i + 1 + rel;
                    let ent = &input[i + 1..semi];
                    let decoded: Option<String> = match ent {
                        "nbsp" => Some(" ".into()),
                        "amp" => Some("&".into()),
                        "lt" => Some("<".into()),
                        "gt" => Some(">".into()),
                        "quot" => Some("\"".into()),
                        "apos" => Some("'".into()),
                        _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                            u32::from_str_radix(&ent[2..], 16)
                                .ok()
                                .and_then(char::from_u32)
                                .map(|c| c.to_string())
                        }
                        _ if ent.starts_with('#') => ent[1..]
                            .parse::<u32>()
                            .ok()
                            .and_then(char::from_u32)
                            .map(|c| c.to_string()),
                        _ => None,
                    };
                    if let Some(d) = decoded {
                        out.push_str(&d);
                        i = semi + 1;
                        continue;
                    }
                }
            }
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

pub fn normalize_paragraphs(text: &str) -> String {
    let mut lines = Vec::new();
    for line in text.split('\n') {
        let collapsed = re_ws().replace_all(line, " ");
        let t = collapsed.trim();
        if !t.is_empty() {
            lines.push(t.to_string());
        }
    }
    lines.join("\n")
}

pub fn html_to_text(html: &str) -> String {
    let no_blocks = re_script().replace_all(html, "");
    let no_comments = re_comment().replace_all(&no_blocks, "");
    let with_br = re_br().replace_all(&no_comments, "\n");
    let with_blocks = re_block().replace_all(&with_br, "\n");
    let no_tags = re_tag().replace_all(&with_blocks, "");
    let decoded = decode_entities(&no_tags);
    decoded.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn clean_content(html: &str) -> String {
    normalize_paragraphs(&html_to_text(html))
}

pub fn effective_char_count(text: &str) -> usize {
    text.chars().filter(|c| !c.is_whitespace()).count()
}

/// 书源 `ruleContent.replaceRegex` 兼容：`##pattern##replacement`（多段）；
/// 非法正则按字面量替换，不阻断正文。
pub fn apply_replace_regex(text: &str, raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return text.to_string();
    }
    let mut out = text.to_string();
    if !trimmed.starts_with("##") {
        return replace_one(&out, trimmed, None);
    }
    let mut parts = trimmed.split("##").collect::<Vec<_>>();
    if parts.first().map(|s| !s.is_empty()).unwrap_or(false) {
        // 不是以 ## 开头（上面已分支），防御性保留。
    }
    let mut i = 1usize;
    while i < parts.len() {
        let pat = parts[i];
        let rep = parts.get(i + 1).copied();
        if !pat.is_empty() {
            out = replace_one(&out, pat, rep);
        }
        i += 2;
    }
    parts.clear();
    out
}

fn replace_one(text: &str, pattern: &str, replacement: Option<&str>) -> String {
    match Regex::new(pattern) {
        Ok(re) => re.replace_all(text, replacement.unwrap_or("")).into_owned(),
        Err(_) => match replacement {
            Some(rep) => text.replace(pattern, rep),
            None => text.to_string(),
        },
    }
}
