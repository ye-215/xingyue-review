//! 繁简转换显示文本层（XY-PLAN-015 Phase 3）。
//!
//! 排版前按 `ReaderSettings.script_mode` / `script_convert` 生成显示文本：
//! 关闭保持原文；简体开启 `t2s`；繁体开启 `s2t`（OpenCC，`ferrous-opencc`）。
//! 不写回原文；同时生成显示偏移 ↔ 原文偏移映射（段落/行级分段，已知
//! ST/TS 词典为等长映射时恒等，非等长配置按比例最近字符回退）。
//! 转换结果与偏移映射进入有界缓存；转换失败回退原文并记录标记。

use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::Arc;

use ferrous_opencc::config::BuiltinConfig;
use ferrous_opencc::OpenCC;
use xy_reader_model::ScriptMode;

/// 生产 OpenCC 版本标识：写入排版缓存键（`ScriptIdentity.opencc_version`）。
pub const OPENCC_VERSION: &str = "ferrous-opencc 0.4.0";
pub const SCRIPT_CACHE_MAX_ENTRIES: usize = 32;
pub const SCRIPT_CACHE_MAX_DISPLAY_CHARS: usize = 400_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScriptConversion {
    None,
    SimplifiedT2s,
    TraditionalS2t,
}

impl ScriptConversion {
    pub fn from_settings(mode: ScriptMode, enabled: bool) -> Self {
        if !enabled {
            return Self::None;
        }
        match mode {
            ScriptMode::Simplified => Self::SimplifiedT2s,
            ScriptMode::Traditional => Self::TraditionalS2t,
        }
    }

    pub fn mode_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::SimplifiedT2s => "simplified",
            Self::TraditionalS2t => "traditional",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OffsetSegment {
    pub source_start: usize,
    pub source_end: usize,
    pub display_start: usize,
    pub display_end: usize,
}

/// 显示文本字符偏移 ↔ 原文（过滤后、转换前）字符偏移映射。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OffsetMap {
    segments: Vec<OffsetSegment>,
    source_chars: usize,
    display_chars: usize,
    identity: bool,
}

impl OffsetMap {
    pub fn new(segments: Vec<OffsetSegment>, source_chars: usize, display_chars: usize) -> Self {
        let identity = source_chars == display_chars
            && segments.iter().all(|seg| {
                seg.source_start == seg.display_start
                    && (seg.source_end - seg.source_start) == (seg.display_end - seg.display_start)
            });
        Self {
            segments,
            source_chars,
            display_chars,
            identity,
        }
    }

    pub fn identity(source_chars: usize) -> Self {
        Self::new(
            vec![OffsetSegment {
                source_start: 0,
                source_end: source_chars,
                display_start: 0,
                display_end: source_chars,
            }],
            source_chars,
            source_chars,
        )
    }

    pub fn is_identity(&self) -> bool {
        self.identity
    }

    pub fn source_chars(&self) -> usize {
        self.source_chars
    }

    pub fn display_chars(&self) -> usize {
        self.display_chars
    }

    pub fn segments(&self) -> &[OffsetSegment] {
        &self.segments
    }

    /// 显示文本字符偏移 → 原文（转换前）字符偏移。
    pub fn map_display_to_source(&self, offset: usize) -> usize {
        if self.identity {
            return offset.min(self.source_chars);
        }
        if offset >= self.display_chars {
            return self.source_chars;
        }
        if offset == 0 {
            return self.segments.first().map_or(0, |seg| seg.source_start);
        }
        for seg in &self.segments {
            if offset >= seg.display_start && offset < seg.display_end {
                let display_len = seg.display_end - seg.display_start;
                let source_len = seg.source_end - seg.source_start;
                if display_len == 0 {
                    return seg.source_start;
                }
                let rel = offset - seg.display_start;
                return (seg.source_start + (rel.saturating_mul(source_len) / display_len))
                    .min(seg.source_end);
            }
        }
        // 落在未纳入分段的分隔符（如换行）处：取前一段末尾，没有前段则取后一段开头。
        self.segments
            .iter()
            .rev()
            .find(|seg| seg.display_end <= offset)
            .map(|seg| seg.source_end)
            .or_else(|| {
                self.segments
                    .iter()
                    .find(|seg| seg.display_start >= offset)
                    .map(|seg| seg.source_start)
            })
            .unwrap_or(self.source_chars)
    }

    /// 原文（转换前）字符偏移 → 显示文本字符偏移。
    pub fn map_source_to_display(&self, offset: usize) -> usize {
        if self.identity {
            return offset.min(self.display_chars);
        }
        if offset >= self.source_chars {
            return self.display_chars;
        }
        if offset == 0 {
            return self.segments.first().map_or(0, |seg| seg.display_start);
        }
        for seg in &self.segments {
            if offset >= seg.source_start && offset < seg.source_end {
                let display_len = seg.display_end - seg.display_start;
                let source_len = seg.source_end - seg.source_start;
                if source_len == 0 {
                    return seg.display_start;
                }
                let rel = offset - seg.source_start;
                return (seg.display_start + (rel.saturating_mul(display_len) / source_len))
                    .min(seg.display_end);
            }
        }
        self.segments
            .iter()
            .rev()
            .find(|seg| seg.source_end <= offset)
            .map(|seg| seg.display_end)
            .or_else(|| {
                self.segments
                    .iter()
                    .find(|seg| seg.source_start >= offset)
                    .map(|seg| seg.display_start)
            })
            .unwrap_or(self.display_chars)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConvertedText {
    pub display_text: String,
    pub map: OffsetMap,
    pub conversion: ScriptConversion,
    pub opencc_version: &'static str,
    /// 转换层失败时回退原文（例如 OpenCC 词典不可用）。
    pub fallback_to_source: bool,
}

impl ConvertedText {
    pub fn map_display_to_source(&self, offset: usize) -> usize {
        self.map.map_display_to_source(offset)
    }

    pub fn map_source_to_display(&self, offset: usize) -> usize {
        self.map.map_source_to_display(offset)
    }
}

thread_local! {
    static T2S: RefCell<Option<OpenCC>> = const { RefCell::new(None) };
    static S2T: RefCell<Option<OpenCC>> = const { RefCell::new(None) };
}

fn convert_body(kind: ScriptConversion, body: &str) -> Result<String, ()> {
    if body.is_empty() {
        return Ok(String::new());
    }
    let cell = match kind {
        ScriptConversion::SimplifiedT2s => &T2S,
        ScriptConversion::TraditionalS2t => &S2T,
        ScriptConversion::None => return Ok(body.to_string()),
    };
    cell.with(|slot| {
        let mut guard = slot.borrow_mut();
        if guard.is_none() {
            let config = match kind {
                ScriptConversion::SimplifiedT2s => BuiltinConfig::T2s,
                ScriptConversion::TraditionalS2t => BuiltinConfig::S2t,
                ScriptConversion::None => unreachable!(),
            };
            *guard = OpenCC::from_config(config).ok();
        }
        guard
            .as_ref()
            .map(|converter| converter.convert(body))
            .ok_or(())
    })
}

fn identity_result(text: &str, conversion: ScriptConversion, fallback: bool) -> ConvertedText {
    let chars = text.chars().count();
    ConvertedText {
        display_text: text.to_string(),
        map: OffsetMap::identity(chars),
        conversion,
        opencc_version: OPENCC_VERSION,
        fallback_to_source: fallback,
    }
}

/// 按设置转换文本（无缓存）；逐行转换并保留原始换行符，生成行级偏移映射。
pub fn convert_text(text: &str, mode: ScriptMode, enabled: bool) -> ConvertedText {
    let conversion = ScriptConversion::from_settings(mode, enabled);
    convert_text_with(text, conversion, convert_body)
}

fn convert_text_with(
    text: &str,
    conversion: ScriptConversion,
    convert: impl Fn(ScriptConversion, &str) -> Result<String, ()>,
) -> ConvertedText {
    if conversion == ScriptConversion::None {
        return identity_result(text, conversion, false);
    }
    let mut display = String::with_capacity(text.len());
    let mut segments = Vec::new();
    let mut source_cursor = 0usize;
    let mut display_cursor = 0usize;
    for piece in text.split_inclusive('\n') {
        let (body, newline) = if let Some(body) = piece.strip_suffix("\r\n") {
            (body, "\r\n")
        } else if let Some(body) = piece.strip_suffix('\n') {
            (body, "\n")
        } else {
            (piece, "")
        };
        let converted = match convert(conversion, body) {
            Ok(converted) => converted,
            Err(()) => return identity_result(text, conversion, true),
        };
        let source_len = body.chars().count();
        let display_len = converted.chars().count();
        if source_len > 0 || display_len > 0 {
            segments.push(OffsetSegment {
                source_start: source_cursor,
                source_end: source_cursor + source_len,
                display_start: display_cursor,
                display_end: display_cursor + display_len,
            });
        }
        source_cursor += source_len + newline.chars().count();
        display_cursor += display_len + newline.chars().count();
        display.push_str(&converted);
        display.push_str(newline);
    }
    let map = OffsetMap::new(segments, source_cursor, display_cursor);
    ConvertedText {
        display_text: display,
        map,
        conversion,
        opencc_version: OPENCC_VERSION,
        fallback_to_source: false,
    }
}

/// 有界 FIFO 转换缓存：缓存显示文本与偏移映射，不写回原文。
pub struct ScriptConversionCache {
    entries: VecDeque<(ScriptConversion, String, Arc<ConvertedText>)>,
    total_display_chars: usize,
    max_entries: usize,
    max_display_chars: usize,
}

impl Default for ScriptConversionCache {
    fn default() -> Self {
        Self::new(SCRIPT_CACHE_MAX_ENTRIES, SCRIPT_CACHE_MAX_DISPLAY_CHARS)
    }
}

impl ScriptConversionCache {
    pub fn new(max_entries: usize, max_display_chars: usize) -> Self {
        Self {
            entries: VecDeque::new(),
            total_display_chars: 0,
            max_entries: max_entries.max(1),
            max_display_chars: max_display_chars.max(1),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn convert(&mut self, text: &str, mode: ScriptMode, enabled: bool) -> Arc<ConvertedText> {
        let conversion = ScriptConversion::from_settings(mode, enabled);
        if let Some(pos) = self
            .entries
            .iter()
            .position(|(kind, source, _)| *kind == conversion && source == text)
        {
            let (kind, source, value) = self.entries.remove(pos).expect("index from position");
            let value = Arc::clone(&value);
            self.entries.push_back((kind, source, Arc::clone(&value)));
            return value;
        }
        let converted = Arc::new(convert_text(text, mode, enabled));
        if converted.display_text.chars().count() > self.max_display_chars {
            return converted;
        }
        self.entries
            .push_back((conversion, text.to_string(), Arc::clone(&converted)));
        self.total_display_chars += converted.display_text.chars().count();
        while self.entries.len() > self.max_entries
            || self.total_display_chars > self.max_display_chars
        {
            let Some((_, _, evicted)) = self.entries.pop_front() else {
                break;
            };
            self.total_display_chars = self
                .total_display_chars
                .saturating_sub(evicted.display_text.chars().count());
        }
        converted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversion_failure_falls_back_to_source_with_identity_map() {
        let out = convert_text_with(
            "漢字\n測試",
            ScriptConversion::SimplifiedT2s,
            |_, body| {
                if body.contains('測') {
                    Err(())
                } else {
                    Ok(body.replace('漢', "汉"))
                }
            },
        );
        assert_eq!(out.display_text, "漢字\n測試");
        assert!(out.fallback_to_source);
        assert!(out.map.is_identity());
        assert_eq!(out.conversion, ScriptConversion::SimplifiedT2s);
        assert_eq!(out.map_display_to_source(3), 3);
    }
}
