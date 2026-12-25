//! 正文清洗最小集（COMPAT v0.4 §10.7 正文阶段）：去脚本/样式/注释/标签、块级换行、解实体、空白规范化。

use std::sync::OnceLock;

use regex::Regex;
use xy_domain::{truncate_snippet, SourcePhase, XyError};

/// 有效正文阈值（COMPAT §10.7：有效正文 ≥50 字）。
pub const MIN_CONTENT_CHARS: usize = 50;

fn re_script() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?is)<\s*script\b[^>]*>.*?</\s*script\s*>|<\s*style\b[^>]*>.*?</\s*style\s*>|<\s*noscript\b[^>]*>.*?</\s*noscript\s*>").unwrap())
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
fn re_inline_ws() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"[ \t\u{3000}]+").unwrap())
}

/// 单遍 HTML 实体解码：`&nbsp;/&amp;/&lt;/&gt;/&quot;/&apos;/&#十进制;/&#x十六进制;`。
pub fn decode_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0usize;
    while i < input.len() {
        if bytes[i] == b'&' {
            if let Some(semi_rel) = input[i + 1..].find(';') {
                if semi_rel <= 12 {
                    let semi = i + 1 + semi_rel;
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

/// HTML 规范化：去脚本/样式/注释/标签、块级换行、实体解码；保留原始空白/换行供 `replaceRegex` 匹配。
pub fn html_to_text(html: &str) -> String {
    let no_blocks = re_script().replace_all(html, "");
    let no_comments = re_comment().replace_all(&no_blocks, "");
    let with_br = re_br().replace_all(&no_comments, "\n");
    let with_blocks = re_block().replace_all(&with_br, "\n");
    let no_tags = re_tag().replace_all(&with_blocks, "");
    let decoded = decode_entities(&no_tags);
    decoded.replace("\r\n", "\n").replace('\r', "\n")
}

/// 段落清理：行内空白折叠、去空行、首尾去空白，返回 `\n` 分隔的规范化正文。
pub fn normalize_paragraphs(text: &str) -> String {
    let mut lines = Vec::new();
    for line in text.split('\n') {
        let collapsed = re_inline_ws().replace_all(line, " ");
        let t = collapsed.trim().trim_matches('\u{3000}').trim();
        if !t.is_empty() {
            lines.push(t.to_string());
        }
    }
    lines.join("\n")
}

/// 正文清洗：不依赖 DOM，保留段落换行；返回规范化文本（`\n` 分隔、无空行、首尾去空白）。
pub fn clean_content(html: &str) -> String {
    normalize_paragraphs(&html_to_text(html))
}

/// 有效字数：去除所有空白后的 Unicode 标量数量。
pub fn effective_char_count(text: &str) -> usize {
    text.chars().filter(|c| !c.is_whitespace()).count()
}

/// 校验清洗后的正文长度；不足阈值时返回带 stage/field/rule/2KB 摘要的 Rule 错误。
pub fn ensure_min_content(clean: &str, raw_html: &str, min_chars: usize) -> Result<(), XyError> {
    let n = effective_char_count(clean);
    if n < min_chars {
        return Err(XyError::Rule {
            stage: SourcePhase::Content,
            field: "content".into(),
            rule: "clean_content".into(),
            message: format!("有效正文过短: {n} < {min_chars}"),
            response_snippet: truncate_snippet(raw_html),
        });
    }
    Ok(())
}
