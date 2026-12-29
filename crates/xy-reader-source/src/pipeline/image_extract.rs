//! 正文 HTML 中的图片引用提取（CHAIN-05 Wave 1）：img/懒加载属性 → 绝对 URL → 清洗后字符锚点。

use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;
use xy_reader_model::ChapterImageRef;

use crate::clean::{clean_content, decode_entities};

pub const MAX_IMAGES_PER_CHAPTER: usize = 100;
pub const MAX_IMAGE_URL_LEN: usize = 2048;
const MAX_DATA_URL_LEN: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone, Default)]
pub struct CleanedWithImages {
    pub text: String,
    pub images: Vec<ChapterImageRef>,
    pub diagnostics: Vec<String>,
}

fn re_noise() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?is)<\s*script\b[^>]*>.*?</\s*script\s*>|<\s*style\b[^>]*>.*?</\s*style\s*>|<\s*noscript\b[^>]*>.*?</\s*noscript\s*>|<!--.*?-->").unwrap()
    })
}

fn re_img() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?is)<img\b([^>]*)>").unwrap())
}

fn re_attr() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r#"(?is)([a-zA-Z_:][\w:.-]*)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#).unwrap()
    })
}

fn fnv64(text: &str) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in text.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn attrs(raw: &str) -> Vec<(String, String)> {
    re_attr()
        .captures_iter(raw)
        .filter_map(|cap| {
            let name = cap.get(1)?.as_str().to_ascii_lowercase();
            let value = cap
                .get(2)
                .or_else(|| cap.get(3))
                .or_else(|| cap.get(4))?
                .as_str();
            Some((name, decode_entities(value).trim().to_string()))
        })
        .collect()
}

fn attr<'a>(items: &'a [(String, String)], key: &str) -> Option<&'a str> {
    items
        .iter()
        .find(|(name, value)| name == key && !value.is_empty())
        .map(|(_, value)| value.as_str())
}

fn is_base64_image(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    [
        "data:image/png;base64,",
        "data:image/jpeg;base64,",
        "data:image/jpg;base64,",
        "data:image/webp;base64,",
    ]
    .iter()
    .any(|prefix| lower.starts_with(prefix))
}

fn valid_http(url: &str) -> bool {
    if url.len() > MAX_IMAGE_URL_LEN || url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    let lower = url.to_ascii_lowercase();
    let rest = if lower.starts_with("https://") {
        &url[8..]
    } else if lower.starts_with("http://") {
        &url[7..]
    } else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty()
}

fn split_base(base: &str) -> Option<(&str, &str, &str)> {
    let no_frag = base.split('#').next().unwrap_or(base);
    let no_query = no_frag.split('?').next().unwrap_or(no_frag);
    let (scheme, rest) = no_query.split_once("://")?;
    let (authority, path) = match rest.find('/') {
        Some(pos) => (&rest[..pos], &rest[pos..]),
        None => (rest, "/"),
    };
    if authority.is_empty() || !matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https") {
        return None;
    }
    Some((scheme, authority, path))
}

fn normalize_path(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    format!("/{}", parts.join("/"))
}

/// 解析图片 URL：http(s) 绝对地址、协议相对、根相对、目录相对；`data:image/...;base64,` 显式放行。
pub fn resolve_image_url(base_url: &str, raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    if is_base64_image(raw) {
        return (raw.len() <= MAX_DATA_URL_LEN).then(|| raw.to_string());
    }
    if raw.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    if valid_http(raw) {
        return Some(raw.to_string());
    }
    let lower = raw.to_ascii_lowercase();
    if lower.starts_with("javascript:") || lower.starts_with("file:") || lower.starts_with("data:")
    {
        return None;
    }
    let (scheme, authority, base_path) = split_base(base_url)?;
    let joined = if let Some(rest) = raw.strip_prefix("//") {
        format!("{}://{}", scheme, rest)
    } else if raw.starts_with('/') {
        format!("{}://{}{}", scheme, authority, normalize_path(raw))
    } else {
        let dir = base_path.rsplit_once('/').map(|(d, _)| d).unwrap_or("/");
        format!(
            "{}://{}{}",
            scheme,
            authority,
            normalize_path(&format!("{dir}/{raw}"))
        )
    };
    valid_http(&joined).then_some(joined)
}

fn width_ratio(items: &[(String, String)]) -> f32 {
    let style = attr(items, "style").unwrap_or("");
    let candidate = style
        .split(';')
        .find_map(|part| {
            let (k, v) = part.split_once(':')?;
            k.trim()
                .eq_ignore_ascii_case("width")
                .then(|| v.trim().to_string())
        })
        .or_else(|| attr(items, "width").map(str::to_string));
    candidate
        .and_then(|v| v.strip_suffix('%')?.trim().parse::<f32>().ok())
        .map(|p| (p / 100.0).clamp(0.2, 1.0))
        .unwrap_or(1.0)
}

fn height_ratio(items: &[(String, String)]) -> f32 {
    let parse_px = |key: &str| {
        attr(items, key).and_then(|v| v.trim().trim_end_matches("px").parse::<f32>().ok())
    };
    match (parse_px("width"), parse_px("height")) {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 => (h / w).clamp(0.1, 10.0),
        _ => 0.0,
    }
}

/// 将正文 HTML 转为清洗文本并提取图片锚点；锚点与最终文本同为 Unicode 标量偏移。
pub fn clean_with_images(html: &str, base_url: &str) -> CleanedWithImages {
    let without_noise = re_noise().replace_all(html, "");
    let mut pending: Vec<(String, String, f32, f32)> = Vec::new();
    let mut diagnostics = Vec::new();
    let mut seen = HashSet::new();
    let marked = re_img().replace_all(&without_noise, |caps: &regex::Captures| {
        let items = attrs(caps.get(1).map(|m| m.as_str()).unwrap_or(""));
        let src = ["data-src", "data-original", "data-lazy-src", "src"]
            .iter()
            .find_map(|key| attr(&items, key));
        let Some(src) = src else {
            diagnostics.push("图片缺少 src 属性，已跳过".into());
            return String::new();
        };
        let Some(url) = resolve_image_url(base_url, src) else {
            diagnostics.push("图片 URL 非法或不受支持，已跳过".into());
            return String::new();
        };
        if pending.len() >= MAX_IMAGES_PER_CHAPTER {
            if diagnostics.len() < 8 {
                diagnostics.push("章节图片超过 100 张，超出部分已忽略".into());
            }
            return String::new();
        }
        if !seen.insert(url.clone()) {
            return String::new();
        }
        let idx = pending.len();
        pending.push((
            url,
            attr(&items, "alt").unwrap_or("").to_string(),
            width_ratio(&items),
            height_ratio(&items),
        ));
        format!("\u{E000}XYIMG{idx}\u{E001}")
    });
    let cleaned = clean_content(&marked);
    let mut out = String::new();
    let mut anchors = vec![0usize; pending.len()];
    for line in cleaned.split('\n') {
        let mut stripped = String::new();
        let mut markers = Vec::new();
        let mut rest = line;
        while let Some(pos) = rest.find('\u{E000}') {
            let before = &rest[..pos];
            stripped.push_str(before);
            let after = &rest[pos + '\u{E000}'.len_utf8()..];
            if let Some(end) = after.find('\u{E001}') {
                let token = &after[..end];
                if let Some(idx) = token
                    .strip_prefix("XYIMG")
                    .and_then(|v| v.parse::<usize>().ok())
                {
                    if idx < pending.len() {
                        markers.push(idx);
                    }
                }
                rest = &after[end + '\u{E001}'.len_utf8()..];
            } else {
                stripped.push('\u{E000}');
                rest = after;
            }
        }
        stripped.push_str(rest);
        let line = stripped.trim();
        if line.is_empty() && !markers.is_empty() {
            let anchor = if out.is_empty() {
                0
            } else {
                out.chars().count() + 1
            };
            for idx in markers {
                anchors[idx] = anchor;
            }
            continue;
        }
        if line.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        let start = out.chars().count();
        // 同一行多个 marker 的锚点：按行首偏移记录（固定口径：行内图片插入到该行文本之后）。
        let line_anchor = start + line.chars().count();
        for idx in markers {
            anchors[idx] = line_anchor;
        }
        out.push_str(line);
    }
    let mut images = Vec::with_capacity(pending.len());
    let text_len = out.chars().count();
    for (idx, (url, alt, wr, hr)) in pending.into_iter().enumerate() {
        let decode_kind = if is_base64_image(&url) {
            "base64".to_string()
        } else {
            String::new()
        };
        images.push(ChapterImageRef {
            id: format!("img-{:016x}", fnv64(&url)),
            anchor_char: anchors[idx].min(text_len),
            url,
            alt,
            width_ratio: wr,
            height_over_width: hr,
            referer: base_url.to_string(),
            headers: Vec::new(),
            decode_kind,
        });
    }
    CleanedWithImages {
        text: out,
        images,
        diagnostics,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_lazy_relative_dedup_and_anchors() {
        let html = r#"<p>第一段</p><p><img src="a.png" width="50%"></p><p>第二段<img data-src="/img/b.jpg" width="200" height="100"></p><p><img src="a.png"></p>"#;
        let cleaned = clean_with_images(html, "https://example.com/book/1.html");
        assert_eq!(cleaned.text, "第一段\n第二段");
        assert_eq!(cleaned.images.len(), 2);
        assert_eq!(cleaned.images[0].url, "https://example.com/book/a.png");
        assert_eq!(cleaned.images[0].anchor_char, "第一段".chars().count() + 1);
        assert!((cleaned.images[0].width_ratio - 0.5).abs() < 1e-6);
        assert_eq!(cleaned.images[1].url, "https://example.com/img/b.jpg");
        assert_eq!(
            cleaned.images[1].anchor_char,
            "第一段\n第二段".chars().count()
        );
        assert!((cleaned.images[1].height_over_width - 0.5).abs() < 1e-6);
    }

    #[test]
    fn rejects_bad_urls_and_supports_base64() {
        let html = r#"<script>var x='<img src="https://bad.example/x.png">'</script><img src="javascript:alert(1)"><img src="data:image/png;base64,AAAA">"#;
        let cleaned = clean_with_images(html, "https://example.com/");
        assert_eq!(cleaned.images.len(), 1);
        assert_eq!(cleaned.images[0].decode_kind, "base64");
        assert_eq!(cleaned.images[0].anchor_char, 0);
        assert!(!cleaned.diagnostics.is_empty());
    }
}
