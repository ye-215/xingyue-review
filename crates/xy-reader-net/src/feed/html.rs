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

/// 正文转文本并保留 `<img>` 占位（供订阅文章正文抽取使用）。
pub(super) fn html_to_text_with_image_placeholders(html: &str) -> String {
    html_to_text(&replace_images_with_placeholders(html))
}

/// 将正文 HTML 中的 `<img>` 替换为可读占位文本，保留前后文顺序且不暴露图片地址。
fn replace_images_with_placeholders(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len() + 32);
    let mut cursor = 0usize;
    while let Some(rel) = lower[cursor..].find('<') {
        let lt = cursor + rel;
        out.push_str(&html[cursor..lt]);
        let Some(gt) = find_tag_end(&lower, lt) else {
            out.push_str(&html[lt..]);
            return out;
        };
        let inner = &html[lt + 1..gt];
        let trimmed = inner.trim_start();
        let closing = trimmed.starts_with('/');
        let name_part = trimmed.trim_start_matches('/').trim_start();
        let name_end = name_part
            .find(|c: char| c.is_whitespace() || c == '/')
            .unwrap_or(name_part.len());
        let name = &name_part[..name_end];
        if !closing && name.eq_ignore_ascii_case("img") {
            let alt = sanitize_image_alt(
                extract_attr(inner, "alt").or_else(|| extract_attr(inner, "title")),
            );
            out.push('\n');
            out.push_str(&image_placeholder_text(&alt));
            out.push('\n');
        } else {
            out.push_str(&html[lt..=gt]);
        }
        cursor = gt + 1;
    }
    out.push_str(&html[cursor..]);
    out
}

/// 规范化图片 alt/title：压空白、清理尖括号、限制 80 字符。
pub(super) fn sanitize_image_alt(raw: Option<String>) -> String {
    let alt = raw.unwrap_or_default();
    let alt: String = alt
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(['<', '>'], " ");
    alt.chars().take(80).collect()
}

/// 统一图片占位文本（不暴露图片地址）。
pub(super) fn image_placeholder_text(alt: &str) -> String {
    if alt.is_empty() {
        "[图片]".to_string()
    } else {
        format!("[图片：{alt}]")
    }
}

/// 查找标签结束 `>`，跳过引号内内容，避免 alt 含 `>` 时截断错误。
pub(super) fn find_tag_end(lower: &str, start: usize) -> Option<usize> {
    let bytes = lower.as_bytes();
    let mut quote = 0u8;
    let mut index = start + 1;
    while index < bytes.len() {
        let byte = bytes[index];
        if quote != 0 {
            if byte == quote {
                quote = 0;
            }
        } else if byte == b'"' || byte == b'\'' {
            quote = byte;
        } else if byte == b'>' {
            return Some(index);
        }
        index += 1;
    }
    None
}

/// 从标签属性中读取指定属性值（大小写不敏感，支持双引号/单引号/无引号）。
pub(super) fn extract_attr(tag: &str, wanted: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        while index < bytes.len() && (bytes[index].is_ascii_whitespace() || bytes[index] == b'/') {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let name_start = index;
        while index < bytes.len()
            && !bytes[index].is_ascii_whitespace()
            && bytes[index] != b'='
            && bytes[index] != b'/'
        {
            index += 1;
        }
        if name_start == index {
            index += 1;
            continue;
        }
        let name = &tag[name_start..index];
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() || bytes[index] != b'=' {
            continue;
        }
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let value = if bytes[index] == b'"' || bytes[index] == b'\'' {
            let quote = bytes[index];
            index += 1;
            let start = index;
            while index < bytes.len() && bytes[index] != quote {
                index += 1;
            }
            let raw = &tag[start..index];
            if index < bytes.len() {
                index += 1;
            }
            raw
        } else {
            let start = index;
            while index < bytes.len() && !bytes[index].is_ascii_whitespace() && bytes[index] != b'>'
            {
                index += 1;
            }
            &tag[start..index]
        };
        if name.eq_ignore_ascii_case(wanted) {
            return Some(value.to_string());
        }
    }
    None
}
