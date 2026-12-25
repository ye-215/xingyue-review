//! 订阅 HTML 片段转文本（M5-3 自旧 `xy-net::feed` 迁移）。

/// 把 HTML 片段转为可读纯文本：去脚本/样式、保留段落换行、解码常见实体。
pub fn html_to_text(html: &str) -> String {
    let mut out = String::new();
    let mut chars = html.chars().peekable();
    let mut in_tag = false;
    let mut skip_tag: Option<String> = None;
    let mut tag = String::new();
    while let Some(ch) = chars.next() {
        if let Some(skip) = skip_tag.clone() {
            if ch == '<' {
                let mut name = String::new();
                for c in chars.by_ref() {
                    if c == '>' || c == ' ' || c == '\t' || c == '\n' {
                        break;
                    }
                    name.push(c);
                }
                let closing = name.starts_with('/');
                let clean = name.trim_start_matches('/').to_ascii_lowercase();
                if closing && clean == skip {
                    skip_tag = None;
                }
            }
            continue;
        }
        if ch == '<' {
            in_tag = true;
            tag.clear();
            continue;
        }
        if in_tag {
            if ch == '>' {
                in_tag = false;
                let clean = tag
                    .trim_start_matches('/')
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if clean == "script" || clean == "style" {
                    skip_tag = Some(clean);
                } else if [
                    "br",
                    "p",
                    "div",
                    "li",
                    "h1",
                    "h2",
                    "h3",
                    "h4",
                    "blockquote",
                    "tr",
                ]
                .contains(&clean.as_str())
                {
                    out.push('\n');
                }
            } else {
                tag.push(ch);
            }
            continue;
        }
        if ch == '&' {
            let mut ent = String::new();
            for c in chars.by_ref() {
                if c == ';' || ent.len() > 10 {
                    break;
                }
                ent.push(c);
            }
            let decoded = match ent.as_str() {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                s if s.starts_with("#x") || s.starts_with("#X") => u32::from_str_radix(&s[2..], 16)
                    .ok()
                    .and_then(char::from_u32),
                s if s.starts_with('#') => s[1..].parse::<u32>().ok().and_then(char::from_u32),
                _ => None,
            };
            if let Some(c) = decoded {
                out.push(c);
            } else {
                out.push('&');
                out.push_str(&ent);
                out.push(';');
            }
            continue;
        }
        out.push(ch);
    }
    let mut lines: Vec<String> = Vec::new();
    for line in out.lines() {
        let compact: String = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if !compact.is_empty() {
            lines.push(compact);
        }
    }
    lines.join("\n")
}
