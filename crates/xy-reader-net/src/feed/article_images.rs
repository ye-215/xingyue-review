//! 订阅文章正文转文本并提取内嵌图片引用（LINUX-005d Phase 2）：
//! 图片占位仍在最终文本中，额外输出图片 URL 与 Unicode 标量锚点；不向文本暴露图片地址。

use std::collections::HashMap;

use xy_reader_model::{ArticleContent, ArticleImageRef};

use super::article::{has_meaningful_content, strip_noise_blocks, tag_inner, MAX_TEXT_CHARS};
use super::html::{extract_attr, find_tag_end, image_placeholder_text, sanitize_image_alt};

const MAX_IMAGE_REFS: usize = 100;
const MAX_IMAGE_URL_LEN: usize = 2048;
const MAX_DATA_URL_LEN: usize = 2 * 1024 * 1024;
const MARKER_START: char = '\u{E000}';
const MARKER_END: char = '\u{E001}';

struct PendingImage {
    url: Option<String>,
    alt: String,
    decode_kind: String,
}

/// 从正文 HTML 提取带图片引用的 `ArticleContent`（锚点与最终文本同为字符偏移）。
pub(super) fn extract_article_content(html: &str, base_url: &str) -> ArticleContent {
    let cleaned = strip_noise_blocks(html);
    let candidate = tag_inner(&cleaned, "article")
        .filter(|inner| has_meaningful_content(inner))
        .or_else(|| tag_inner(&cleaned, "main").filter(|inner| has_meaningful_content(inner)))
        .or_else(|| tag_inner(&cleaned, "body").filter(|inner| has_meaningful_content(inner)))
        .unwrap_or(cleaned.as_str());
    html_to_article_content(candidate, base_url)
}

pub(super) fn html_to_article_content(html: &str, base_url: &str) -> ArticleContent {
    let (marked, pending) = mark_images(html, base_url);
    let normalized = super::html::html_to_text(&marked);
    let mut text = String::new();
    let mut images: Vec<ArticleImageRef> = Vec::new();
    let mut seen_urls: HashMap<String, String> = HashMap::new();
    let mut out_chars = 0usize;
    let mut parts = normalized.split(MARKER_START);
    if let Some(first) = parts.next() {
        push_counted(&mut text, &mut out_chars, first);
    }
    for piece in parts {
        if let Some((marker, rest)) = piece.split_once(MARKER_END) {
            if let Some(index) = marker
                .strip_prefix("XYIMG")
                .and_then(|value| value.parse::<usize>().ok())
            {
                if let Some(item) = pending.get(index) {
                    let placeholder = image_placeholder_text(&item.alt);
                    let placeholder_chars = placeholder.chars().count();
                    if let Some(url) = &item.url {
                        let id = if let Some(existing) = seen_urls.get(url) {
                            existing.clone()
                        } else {
                            let next = format!("article-image-{}", seen_urls.len());
                            seen_urls.insert(url.clone(), next.clone());
                            next
                        };
                        images.push(ArticleImageRef {
                            id,
                            url: url.clone(),
                            alt: item.alt.clone(),
                            char_offset: out_chars,
                            placeholder_chars,
                            decode_kind: item.decode_kind.clone(),
                        });
                    }
                    push_counted(&mut text, &mut out_chars, &placeholder);
                    push_counted(&mut text, &mut out_chars, rest);
                    continue;
                }
            }
        }
        push_counted(&mut text, &mut out_chars, &MARKER_START.to_string());
        push_counted(&mut text, &mut out_chars, piece);
    }
    finalize_content(text, images)
}

fn push_counted(out: &mut String, count: &mut usize, value: &str) {
    out.push_str(value);
    *count += value.chars().count();
}

fn mark_images(html: &str, base_url: &str) -> (String, Vec<PendingImage>) {
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len() + 32);
    let mut pending: Vec<PendingImage> = Vec::new();
    let mut cursor = 0usize;
    while let Some(rel) = lower[cursor..].find('<') {
        let lt = cursor + rel;
        out.push_str(&html[cursor..lt]);
        let Some(gt) = find_tag_end(&lower, lt) else {
            out.push_str(&html[lt..]);
            return (out, pending);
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
            let raw_alt = extract_attr(inner, "alt")
                .or_else(|| extract_attr(inner, "title"))
                .unwrap_or_default();
            let alt = sanitize_image_alt(Some(decode_entities(&raw_alt)));
            let src = ["data-src", "data-original", "data-lazy-src", "src"]
                .iter()
                .find_map(|key| {
                    extract_attr(inner, key)
                        .map(|value| value.trim().to_string())
                        .filter(|value| !value.is_empty())
                });
            let url = if pending.len() < MAX_IMAGE_REFS {
                src.and_then(|value| resolve_image_url(base_url, &value))
            } else {
                None
            };
            let decode_kind = if url
                .as_deref()
                .map(|value| value.to_ascii_lowercase().starts_with("data:image/"))
                .unwrap_or(false)
            {
                "base64".to_string()
            } else {
                String::new()
            };
            let index = pending.len();
            pending.push(PendingImage {
                url,
                alt,
                decode_kind,
            });
            out.push('\n');
            out.push(MARKER_START);
            out.push_str(&format!("XYIMG{index}"));
            out.push(MARKER_END);
            out.push('\n');
        } else {
            out.push_str(&html[lt..=gt]);
        }
        cursor = gt + 1;
    }
    out.push_str(&html[cursor..]);
    (out, pending)
}

fn finalize_content(raw: String, mut images: Vec<ArticleImageRef>) -> ArticleContent {
    let raw_chars = raw.chars().count();
    let trimmed_start = raw.trim_start();
    let leading = raw_chars - trimmed_start.chars().count();
    let text: String = raw.trim().chars().take(MAX_TEXT_CHARS).collect();
    let text_chars = text.chars().count();
    images.retain_mut(|image| {
        if image.char_offset < leading {
            return false;
        }
        image.char_offset -= leading;
        image.char_offset + image.placeholder_chars <= text_chars
    });
    ArticleContent { text, images }
}

/// 解析图片 URL：http(s) 绝对/协议相对/根相对/目录相对；`data:image/...;base64,` 显式放行。
fn resolve_image_url(base_url: &str, raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    let lower = raw.to_ascii_lowercase();
    if lower.starts_with("data:image/") {
        return [
            "data:image/png;base64,",
            "data:image/jpeg;base64,",
            "data:image/jpg;base64,",
            "data:image/webp;base64,",
        ]
        .iter()
        .any(|prefix| lower.starts_with(prefix))
        .then_some(raw.to_string())
        .filter(|url| url.len() <= MAX_DATA_URL_LEN);
    }
    if raw.len() > MAX_IMAGE_URL_LEN || raw.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    if lower.starts_with("javascript:") || lower.starts_with("file:") || lower.starts_with("data:")
    {
        return None;
    }
    let base = url::Url::parse(base_url.trim()).ok()?;
    let joined = base.join(raw).ok()?;
    let scheme = joined.scheme().to_ascii_lowercase();
    if !matches!(scheme.as_str(), "http" | "https")
        || joined.host_str().map(str::is_empty).unwrap_or(true)
    {
        return None;
    }
    let resolved = joined.to_string();
    (resolved.len() <= MAX_IMAGE_URL_LEN).then_some(resolved)
}

fn decode_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '&' {
            out.push(ch);
            continue;
        }
        let mut entity = String::new();
        for next in chars.by_ref() {
            if next == ';' || entity.len() > 10 {
                break;
            }
            entity.push(next);
        }
        let decoded = match entity.as_str() {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            value if value.starts_with("#x") || value.starts_with("#X") => {
                u32::from_str_radix(&value[2..], 16)
                    .ok()
                    .and_then(char::from_u32)
            }
            value if value.starts_with('#') => {
                value[1..].parse::<u32>().ok().and_then(char::from_u32)
            }
            _ => None,
        };
        if let Some(decoded) = decoded {
            out.push(decoded);
        } else {
            out.push('&');
            out.push_str(&entity);
            out.push(';');
        }
    }
    out
}
