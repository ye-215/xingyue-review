//! 章节正文缓存的图片引用信封与规范化锚点重映射（CHAIN-05 Wave 1）。

use serde::{Deserialize, Serialize};
use xy_reader_model::{ChapterImageRef, FetchedChapterContent};

const HEADER: &str = "XYCH1\n";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredChapterContent {
    pub text: String,
    #[serde(default)]
    pub resources: Vec<ChapterImageRef>,
    #[serde(default)]
    pub resource_diagnostics: Vec<String>,
}

pub fn decode_cached_chapter(raw: &str) -> Option<StoredChapterContent> {
    if let Some(json) = raw.strip_prefix(HEADER) {
        serde_json::from_str(json).ok()
    } else {
        Some(StoredChapterContent {
            text: raw.to_string(),
            resources: Vec::new(),
            resource_diagnostics: Vec::new(),
        })
    }
}

pub fn encode_cached_chapter(
    text: &str,
    resources: &[ChapterImageRef],
    diagnostics: &[String],
) -> String {
    if resources.is_empty() && diagnostics.is_empty() {
        return text.to_string();
    }
    serde_json::to_string(&StoredChapterContent {
        text: text.to_string(),
        resources: resources.to_vec(),
        resource_diagnostics: diagnostics.to_vec(),
    })
    .map(|json| format!("{HEADER}{json}"))
    .unwrap_or_else(|_| text.to_string())
}

/// 与 `normalize_chapter_text` 同口径，同时把图片锚点映射到规范化后的字符偏移。
pub fn normalize_with_resources(
    title: &str,
    fetched: FetchedChapterContent,
) -> (String, Vec<ChapterImageRef>, Vec<String>) {
    let normalized = fetched.text.replace("\r\n", "\n").replace('\r', "\n");
    if fetched.images.is_empty() {
        let text = super::chapter_content::normalize_chapter_text(title, &normalized);
        return (text, Vec::new(), fetched.diagnostics);
    }
    let title = title.trim();
    let chars: Vec<char> = normalized.chars().collect();
    let mut mapping: Vec<usize> = Vec::new();
    let mut out = String::new();
    let mut cursor = 0usize;
    let mut first_non_empty_seen = false;
    while cursor <= chars.len() {
        let line_end = chars[cursor..]
            .iter()
            .position(|&c| c == '\n')
            .map(|pos| cursor + pos)
            .unwrap_or(chars.len());
        let mut start = cursor;
        let mut end = line_end;
        while start < end && chars[start].is_whitespace() {
            start += 1;
        }
        while end > start && chars[end - 1].is_whitespace() {
            end -= 1;
        }
        let line: String = chars[start..end].iter().collect();
        let skip_title = if !first_non_empty_seen && !line.is_empty() {
            first_non_empty_seen = true;
            !title.is_empty() && line == title
        } else {
            false
        };
        if !line.is_empty() && !skip_title {
            if !out.is_empty() {
                out.push('\n');
                mapping.push(line_end.min(chars.len().saturating_sub(1)));
            }
            for index in start..end {
                out.push(chars[index]);
                mapping.push(index);
            }
        }
        if line_end == chars.len() {
            break;
        }
        cursor = line_end + 1;
    }
    let text_len = out.chars().count();
    let resources = fetched
        .images
        .into_iter()
        .map(|mut image| {
            image.anchor_char = mapping
                .iter()
                .position(|&source| source >= image.anchor_char)
                .unwrap_or(text_len);
            image
        })
        .collect();
    (out, resources, fetched.diagnostics)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(anchor_char: usize) -> ChapterImageRef {
        ChapterImageRef {
            id: "img-1".into(),
            anchor_char,
            url: "https://example.com/a.png".into(),
            alt: String::new(),
            width_ratio: 1.0,
            height_over_width: 0.0,
            referer: String::new(),
            headers: Vec::new(),
            decode_kind: String::new(),
        }
    }

    #[test]
    fn cache_envelope_roundtrip_and_plain_fallback() {
        let raw = encode_cached_chapter("正文内容", &[image(2)], &["提示".into()]);
        let decoded = decode_cached_chapter(&raw).unwrap();
        assert_eq!(decoded.text, "正文内容");
        assert_eq!(decoded.resources.len(), 1);
        let plain = decode_cached_chapter("旧缓存正文").unwrap();
        assert_eq!(plain.text, "旧缓存正文");
        assert!(plain.resources.is_empty());
    }

    #[test]
    fn maps_anchor_after_title_removed() {
        let fetched = FetchedChapterContent {
            text: "第一章 标题\n第一段\n第二段".into(),
            images: vec![image("第一章 标题\n第一段".chars().count())],
            diagnostics: Vec::new(),
        };
        let (text, images, _) = normalize_with_resources("第一章 标题", fetched);
        assert_eq!(text, "第一段\n第二段");
        assert_eq!(images[0].anchor_char, "第一段".chars().count());
    }
}
