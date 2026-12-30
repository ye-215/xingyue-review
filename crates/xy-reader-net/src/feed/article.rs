//! 真实订阅文章正文抓取（CHAIN-01）：feed 自带全文直接使用，否则抓取文章页做保守正文抽取。
//! 抓取失败或抽不出正文时只返回明确中文提示，不生成示例/假段落。

use std::sync::Arc;

use xy_reader_model::{
    ArticleContent, ArticleContentPort, ReadingError, SourceRequestContext, SubscriptionArticle,
    SubscriptionKind, SubscriptionSource,
};

use super::article_images::extract_article_content as extract_article_content_impl;
use super::html::html_to_text_with_image_placeholders;
use crate::{
    MemoryCookieStore, NetClient, NetConfig, NetError, NetHttpFetcher, NetRequest, RetryPolicy,
};

const TIMEOUT_MS: u64 = 20_000;
const MAX_ATTEMPTS: u8 = 2;
const MAX_BYTES: usize = 8 * 1024 * 1024;
pub(super) const MAX_TEXT_CHARS: usize = 200_000;
const ACCEPT: &str = "text/html, application/xhtml+xml, application/xml;q=0.9, */*;q=0.1";
const EXTRACT_FAILED: &str = "无法提取正文，请打开原文";

/// 直接面向界面的固定提示：不携带 URL、响应摘要或底层错误细节。
pub const ARTICLE_EXTRACT_FAILED_MESSAGE: &str = EXTRACT_FAILED;

pub struct RealArticleContent {
    http: NetHttpFetcher,
}

impl RealArticleContent {
    pub fn with_default_http() -> Result<Self, ReadingError> {
        let client = NetClient::new(
            NetConfig::source_compat(),
            Arc::new(MemoryCookieStore::new()),
        )
        .map_err(|error| extract_error(format!("初始化订阅正文客户端失败：{error}")))?;
        Self::from_client(client)
    }

    pub fn from_client(client: NetClient) -> Result<Self, ReadingError> {
        let http = NetHttpFetcher::new(client)
            .map_err(|error| extract_error(format!("初始化订阅正文网络适配器失败：{error}")))?;
        Ok(Self { http })
    }

    fn fetch_page_text(&self, link: &str) -> Result<String, ReadingError> {
        let url = link.trim();
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(extract_failed());
        }
        let mut request = NetRequest::get(url.to_string()).with_header("Accept", ACCEPT);
        request.timeout_ms = TIMEOUT_MS;
        request.max_bytes = MAX_BYTES;
        request.enabled_cookie_jar = false;
        request.options.retry = Some(RetryPolicy {
            max_attempts: MAX_ATTEMPTS,
            base_delay_ms: 350,
            max_delay_ms: 5_000,
        });
        let cancel = SourceRequestContext::default().cancel;
        let response = self.http.fetch_net(&request, &cancel).map_err(|error| {
            log_net_failure(&error, url);
            extract_failed()
        })?;
        if !(200..300).contains(&response.status) {
            return Err(extract_failed());
        }
        Ok(response.text)
    }

    fn load_content(
        &self,
        source: &SubscriptionSource,
        article: &SubscriptionArticle,
    ) -> Result<ArticleContent, ReadingError> {
        // feed 自带全文（content:encoded / Atom content）优先，不再触网。
        if let Some(content) = article
            .content
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            return Ok(ArticleContent::text_only(content.to_string()));
        }
        match article.content_type {
            SubscriptionKind::Article => {
                let html = self.fetch_page_text(&article.link)?;
                let content = extract_article_content_impl(&html, &article.link);
                if content.text.trim().is_empty() {
                    return Err(extract_failed());
                }
                Ok(content)
            }
            // 媒体类保持诚实占位，不伪造正文；说明文案只引用条目真实字段。
            SubscriptionKind::Audio => Ok(ArticleContent::text_only(format!(
                "音频条目：{}\n\n来源：{}\n媒体地址：{}\n\n音频播放暂为占位，未抓取音频文件。",
                article.title,
                source.name,
                article.media_url.as_deref().unwrap_or("无")
            ))),
            SubscriptionKind::Video => Ok(ArticleContent::text_only(format!(
                "视频条目：{}\n\n来源：{}\n封面：{}\n媒体地址：{}\n\n视频播放暂为占位，未抓取视频文件。",
                article.title,
                source.name,
                article.cover_url.as_deref().unwrap_or("无"),
                article.media_url.as_deref().unwrap_or("无")
            ))),
            SubscriptionKind::Comic => Ok(ArticleContent::text_only(format!(
                "漫画条目：{}\n\n来源：{}\n封面：{}\n图片地址：{}\n\n漫画查看暂为占位，未抓取图片。",
                article.title,
                source.name,
                article.cover_url.as_deref().unwrap_or("无"),
                article.media_url.as_deref().unwrap_or("无")
            ))),
            SubscriptionKind::Image => Ok(ArticleContent::text_only(format!(
                "图集条目：{}\n\n来源：{}\n图片地址：{}\n\n图集查看暂为占位，未抓取图片。",
                article.title,
                source.name,
                article.media_url.as_deref().unwrap_or("无")
            ))),
        }
    }
}

impl ArticleContentPort for RealArticleContent {
    fn load_article_content(
        &self,
        source: &SubscriptionSource,
        article: &SubscriptionArticle,
    ) -> Result<String, ReadingError> {
        self.load_content(source, article)
            .map(|content| content.text)
    }

    fn load_article_content_with_images(
        &self,
        source: &SubscriptionSource,
        article: &SubscriptionArticle,
    ) -> Result<ArticleContent, ReadingError> {
        self.load_content(source, article)
    }
}

fn extract_failed() -> ReadingError {
    ReadingError::ContentUnavailable(EXTRACT_FAILED.to_string())
}

fn extract_error(message: String) -> ReadingError {
    ReadingError::ContentUnavailable(message)
}

fn log_net_failure(error: &NetError, url: &str) {
    // 仅记录错误类别与无 query 的地址，不记录响应体/凭证。
    let safe = url
        .split('?')
        .next()
        .unwrap_or(url)
        .chars()
        .take(160)
        .collect::<String>();
    eprintln!(
        "[xy-reader-net] subscription article fetch failed kind={} url={}",
        error.kind.name(),
        safe
    );
}

/// 保守正文抽取：去噪声块，优先 `<article>` → `<main>` → `<body>`，必要时回退整页清洗文本。
/// LINUX-005d（Phase 1）：`<img>` 不再被静默丢弃，按出现位置保留 `[图片]` / `[图片：alt]` 占位。
pub fn extract_article_text(html: &str) -> String {
    let cleaned = strip_noise_blocks(html);
    let candidate = tag_inner(&cleaned, "article")
        .filter(|inner| has_meaningful_content(inner))
        .or_else(|| tag_inner(&cleaned, "main").filter(|inner| has_meaningful_content(inner)))
        .or_else(|| tag_inner(&cleaned, "body").filter(|inner| has_meaningful_content(inner)))
        .unwrap_or(cleaned.as_str());
    let text = html_to_text_with_image_placeholders(candidate);
    truncate_chars(text.trim(), MAX_TEXT_CHARS)
}

/// LINUX-005d Phase 2：在保序图片占位基础上输出图片 URL 与字符锚点。
pub fn extract_article_content(html: &str, base_url: &str) -> ArticleContent {
    extract_article_content_impl(html, base_url)
}

pub(super) fn has_meaningful_content(html: &str) -> bool {
    !html_to_text_with_image_placeholders(html).trim().is_empty()
}

pub(super) fn truncate_chars(input: &str, max: usize) -> String {
    if input.chars().count() <= max {
        return input.to_string();
    }
    input.chars().take(max).collect()
}

const NOISE_TAGS: &[&str] = &[
    "script", "style", "nav", "header", "footer", "aside", "form", "noscript", "svg", "iframe",
    "template", "canvas", "dialog",
];
const BLOCK_TAGS: &[&str] = &[
    "p",
    "div",
    "section",
    "article",
    "main",
    "li",
    "ul",
    "ol",
    "tr",
    "table",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "blockquote",
    "pre",
    "br",
    "hr",
    "figure",
    "figcaption",
];
const RAW_TEXT_TAGS: &[&str] = &["script", "style"];

fn is_noise(name: &str) -> bool {
    NOISE_TAGS.contains(&name)
}

fn is_block(name: &str) -> bool {
    BLOCK_TAGS.contains(&name)
}

/// 去掉脚本/样式/导航/页眉页脚/表单等噪声块，保留原文其余标签给 `html_to_text` 处理。
pub(super) fn strip_noise_blocks(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len());
    let mut i = 0usize;
    let mut noise_stack: Vec<String> = Vec::new();
    while i < html.len() {
        let Some(rel) = lower[i..].find('<') else {
            if noise_stack.is_empty() {
                out.push_str(&html[i..]);
            }
            break;
        };
        let lt = i + rel;
        if noise_stack.is_empty() {
            out.push_str(&html[i..lt]);
        }
        if lower[lt..].starts_with("<!--") {
            if let Some(end) = lower[lt + 4..].find("-->") {
                i = lt + 4 + end + 3;
            } else {
                break;
            }
            continue;
        }
        let Some(gt_rel) = lower[lt..].find('>') else {
            if noise_stack.is_empty() {
                out.push_str(&html[lt..]);
            }
            break;
        };
        let gt = lt + gt_rel;
        let inner = lower[lt + 1..gt].trim();
        let closing = inner.starts_with('/');
        let self_closing = inner.ends_with('/');
        let name = inner
            .trim_start_matches('/')
            .split(|c: char| c.is_whitespace() || c == '/' || c == '>')
            .next()
            .unwrap_or("");
        if let Some(top) = noise_stack.last() {
            if closing && name == top {
                noise_stack.pop();
            } else if !closing && !self_closing && is_noise(name) {
                noise_stack.push(name.to_string());
            }
            i = gt + 1;
            continue;
        }
        if closing {
            if is_block(name) {
                out.push('\n');
            }
            i = gt + 1;
            continue;
        }
        if !self_closing && RAW_TEXT_TAGS.contains(&name) {
            // script/style 内部可能含 `<`，直接跳到对应闭合标签，避免误判为正文标签。
            let close = format!("</{name}");
            i = lower[gt + 1..]
                .find(&close)
                .map(|p| {
                    let close_start = gt + 1 + p;
                    lower[close_start..]
                        .find('>')
                        .map(|q| close_start + q + 1)
                        .unwrap_or(html.len())
                })
                .unwrap_or(html.len());
            out.push(' ');
            continue;
        }
        if !self_closing && is_noise(name) {
            noise_stack.push(name.to_string());
            i = gt + 1;
            continue;
        }
        if !closing && name.eq_ignore_ascii_case("img") {
            // 保留正文图片标签给后续占位转换；噪声块内的 img 已在上面被丢弃。
            out.push_str(&html[lt..=gt]);
        } else {
            out.push(if is_block(name) { '\n' } else { ' ' });
        }
        i = gt + 1;
    }
    out
}

fn is_tag_boundary(byte: u8) -> bool {
    matches!(byte, b'>' | b'/' | b' ' | b'\t' | b'\r' | b'\n')
}

/// 提取第一个指定标签的内部 HTML（支持同名嵌套）；找不到返回 None。
pub(super) fn tag_inner<'a>(html: &'a str, tag: &str) -> Option<&'a str> {
    let lower = html.to_ascii_lowercase();
    let open_prefix = format!("<{tag}");
    let close_prefix = format!("</{tag}");
    let open_pos = lower.match_indices(&open_prefix).find_map(|(pos, _)| {
        let next = lower.as_bytes().get(pos + open_prefix.len()).copied();
        if next.map(is_tag_boundary).unwrap_or(true) && !lower[pos..].starts_with("</") {
            Some(pos)
        } else {
            None
        }
    })?;
    let open_end = lower[open_pos..].find('>')? + open_pos + 1;
    let mut depth = 1usize;
    let mut pos = open_end;
    loop {
        let next_open = lower[pos..]
            .match_indices(&open_prefix)
            .find_map(|(rel, _)| {
                let abs = pos + rel;
                let next = lower.as_bytes().get(abs + open_prefix.len()).copied();
                if next.map(is_tag_boundary).unwrap_or(true) && !lower[abs..].starts_with("</") {
                    Some(abs)
                } else {
                    None
                }
            });
        let next_close = lower[pos..].find(&close_prefix).map(|rel| pos + rel);
        match (next_open, next_close) {
            (Some(o), Some(c)) if o < c => {
                let end = lower[o..].find('>')? + o + 1;
                let self_closing = lower[o..end]
                    .trim_end_matches('>')
                    .trim_end()
                    .ends_with('/');
                if !self_closing {
                    depth += 1;
                }
                pos = end;
            }
            (_, Some(c)) => {
                if depth == 1 {
                    return Some(&html[open_end..c]);
                }
                depth -= 1;
                let end = lower[c..].find('>')? + c + 1;
                pos = end;
            }
            _ => return None,
        }
    }
}
