//! 布局缓存键（XY-PLAN-015 Phase 3）。
//!
//! 键组成：排版引擎版本 + 文本 SHA-256 + 视口/边距/全部排版参数 +
//! 实际字体与回退链指纹 + 繁简模式/转换开关/OpenCC 版本。
//! 页面渲染缓存键（主题/DPR/画布尺寸）在 Phase 5 接入 `xy-reader-render`。

use serde::{Deserialize, Serialize};

use crate::fonts::sha256_hex;
use crate::parley_contract::ScriptIdentity;
use crate::{LayoutError, LayoutOptions};

/// 布局缓存键（SHA-256 十六进制字符串）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LayoutCacheKey(pub String);

#[derive(Serialize)]
struct CacheMaterial<'a> {
    engine_version: &'a str,
    text_sha256: String,
    viewport: (String, String),
    margins: (String, String, String, String),
    font_family: &'a str,
    font_size_px: String,
    line_height: String,
    paragraph_spacing_em: String,
    first_line_indent_em: String,
    alignment: String,
    letter_spacing_em: String,
    heading_gap_em: String,
    columns: u8,
    kinsoku: bool,
    punctuation_compression: bool,
    widow_control: bool,
    keep_heading_with_next: bool,
    heading_scale: String,
    font_stack_fingerprint: &'a str,
    script: &'a ScriptIdentity,
}

/// 计算布局缓存键。浮点参数用位模式转十六进制字符串，避免序列化精度差异。
pub fn layout_cache_key_sha256(
    text: &str,
    opts: &LayoutOptions,
    font_stack_fingerprint: &str,
    script: &ScriptIdentity,
    engine_version: &str,
) -> Result<String, LayoutError> {
    let f = |v: f32| format!("{:08x}", v.to_bits());
    let material = CacheMaterial {
        engine_version,
        text_sha256: sha256_hex(text.as_bytes()),
        viewport: (f(opts.viewport.0), f(opts.viewport.1)),
        margins: (
            f(opts.margins.top),
            f(opts.margins.right),
            f(opts.margins.bottom),
            f(opts.margins.left),
        ),
        font_family: opts.font_family.as_str(),
        font_size_px: f(opts.font_size_px),
        line_height: f(opts.line_height),
        paragraph_spacing_em: f(opts.paragraph_spacing_em),
        first_line_indent_em: f(opts.first_line_indent_em),
        alignment: format!("{:?}", opts.alignment),
        letter_spacing_em: f(opts.letter_spacing_em),
        heading_gap_em: f(opts.heading_gap_em),
        columns: opts.columns,
        kinsoku: opts.kinsoku,
        punctuation_compression: opts.punctuation_compression,
        widow_control: opts.widow_control,
        keep_heading_with_next: opts.keep_heading_with_next,
        heading_scale: f(opts.heading_scale),
        font_stack_fingerprint,
        script,
    };
    let bytes = serde_json::to_vec(&material)
        .map_err(|e| LayoutError::Internal(format!("layout cache key serialize failed: {e}")))?;
    Ok(sha256_hex(&bytes))
}

/// 一次性函数：传入 `LayoutCacheKey` 包装。
pub fn layout_cache_key(
    text: &str,
    opts: &LayoutOptions,
    font_stack_fingerprint: &str,
    script: &ScriptIdentity,
    engine_version: &str,
) -> Result<LayoutCacheKey, LayoutError> {
    layout_cache_key_sha256(text, opts, font_stack_fingerprint, script, engine_version)
        .map(LayoutCacheKey)
}
